// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Reads one request per line and prints one answer per line, for `check.py` to compare with
//! Python's integers. Numbers are decimal, and a `Natural` is written as its limbs, least
//! significant first, joined by commas (`-` for zero).
//!
//! - `n L…`: build a `Natural` from limbs `L…`; print its limbs, `limb_count`,
//!   `significant_bits`, then for each primitive type the five conversions out of it.
//! - `c A… ; B…`: compare two `Natural`s; print `cmp`, `==`, `<`, `<=`, `>`, `>=`, and whether a
//!   clone of the first equals it.
//! - `a A… ; B…`: add and subtract two `Natural`s; print `A + B` by reference and by value,
//!   `+=`, `checked_sub`, `saturating_sub`, and `A - B` when it isn't negative (else `-`); then
//!   `A + B` with each one owned, `+=` by value, and when `A - B` isn't negative, `A - B` with
//!   each one owned and `-=` both ways (else `-` for each).
//! - `s K A…`: shift a `Natural` by `K`; print `<<` by reference, by value and `<<=`, the same
//!   for `>>`, and `<<` and `>>` with `K` as a `u32`.
//! - `l A… ; B…`: `&`, `|`, `^` (by reference, by value, assigned), and for each bit index in
//!   0..(bits of A) + 2: `get_bit`, then A after `set_bit`, `clear_bit`, `flip_bit`; then `&`,
//!   `|`, `^` with each one owned in turn, and assigned by value.
//! - `m D A…`: `limbs_mul::mul_limb` and `limbs_div::div_mod_limb` of A by the limb D (D > 0).
//! - `r K E A…`: `shr_round` of A by K in the modes Down, Up, Floor, Ceiling and Nearest, each
//!   as the result's limbs and the order (-1, 0, 1); then Nearest by value and with K as a
//!   `u32`; then the five modes by value, and in place with `shr_round_assign`; then, if `E` is
//!   1, Exact by reference, by value and in place.
//! - `t K A…`: shift by a signed `K` (an `i128`): `<<` and `>>` by reference, by value and
//!   assigned, as `i128`, then as `i64` (or `-` ×6 if it doesn't fit), then as `u128` (`>>`
//!   first; `-` ×6 if `K` is negative); then `shr_round` and `shl_round` by `K` in the five
//!   modes, each by reference, by value and assigned, followed by Exact ×3 when the Down result
//!   is exact; then Nearest by reference with `K` as an `i64` for both (or `-` ×2). A shift left
//!   of a nonzero number by more than 100,000 bits prints `-` for each form, as would panic or
//!   run out of memory.
//! - `x A… ; B…`: `A * B` by reference, with each one owned, both owned, and `*=` by value
//!   and by reference; then `A` squared by reference, by value and with `square_assign`.
//! - `v A… ; B…` (B > 0): `A / B` by reference, with each one owned and both owned; the same
//!   for `A % B`, then `div_rem` (quotient and remainder) the same four ways; then `/=`, `%=`
//!   and `div_assign_rem` (quotient and remainder), each by value and by reference.
//! - `w E A…`: `A` to the power `E` (a `u64`) by reference, by value and with `pow_assign`.
//! - `g A… ; B…`: `gcd` by reference, with each one owned and both owned, then `gcd_assign` by
//!   value and by reference; the same six for `lcm`; then `A.trailing_zeros()` (`-` for none).
//! - `p T V`: convert `V` of primitive type `T` into a `Natural`.
//! - `q S T V`: the five conversions from `V` of type `S` to type `T`.

use base::arithmetic::{CheckedSub, DivAssignRem, DivRem, Gcd, GcdAssign, Lcm, LcmAssign, Pow, PowAssign, SaturatingSub, Square, SquareAssign};
use base::bits::BitAccess;
use base::rounding::{RoundingMode, ShlRound, ShlRoundAssign, ShrRound, ShrRoundAssign};
use base::conversion::{CheckedFrom, ConvertibleFrom, OverflowingFrom, SaturatingFrom, WrappingFrom};
use natural::Natural;
use std::cmp::Ordering;

fn limbs_text(n: &Natural) -> String {
    let limbs: Vec<String> = n.to_limbs_asc().iter().map(|l| l.to_string()).collect();
    if limbs.is_empty() { "-".to_string() } else { limbs.join(",") }
}

fn parse_natural(words: &[&str]) -> Natural {
    Natural::from_owned_limbs_asc(words.iter().map(|w| w.parse().unwrap()).collect())
}

fn bit(b: bool) -> u8 {
    if b { 1 } else { 0 }
}

/// The five conversions of `$v` to `$T`, as `checked wrapping overflowed saturating convertible`.
macro_rules! five {
    ($T:ident, $v:expr) => {{
        let checked = match <$T>::checked_from($v) {
            Some(x) => x.to_string(),
            None => "none".to_string(),
        };
        format!(
            "{} {} {} {} {}",
            checked,
            <$T>::wrapping_from($v),
            bit(<$T>::overflowing_from($v).1),
            <$T>::saturating_from($v),
            bit(<$T>::convertible_from($v))
        )
    }};
}

fn natural_line(words: &[&str]) -> String {
    let n = parse_natural(words);
    let mut parts = vec![limbs_text(&n), n.limb_count().to_string(), n.significant_bits().to_string()];
    parts.push(five!(u8, &n));
    parts.push(five!(u16, &n));
    parts.push(five!(u32, &n));
    parts.push(five!(u64, &n));
    parts.push(five!(u128, &n));
    parts.push(five!(usize, &n));
    parts.push(five!(i8, &n));
    parts.push(five!(i16, &n));
    parts.push(five!(i32, &n));
    parts.push(five!(i64, &n));
    parts.push(five!(i128, &n));
    parts.push(five!(isize, &n));
    parts.join(" | ")
}

fn compare_line(words: &[&str]) -> String {
    let split = words.iter().position(|w| *w == ";").unwrap();
    let a = parse_natural(&words[..split]);
    let b = parse_natural(&words[split + 1..]);
    let order: i8 = match a.cmp(&b) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    };
    let c = a.clone();
    format!(
        "{} {} {} {} {} {} {}",
        order,
        bit(a == b),
        bit(a < b),
        bit(a <= b),
        bit(a > b),
        bit(a >= b),
        bit(c == a)
    )
}

fn arithmetic_line(words: &[&str]) -> String {
    let split = words.iter().position(|w| *w == ";").unwrap();
    let a = parse_natural(&words[..split]);
    let b = parse_natural(&words[split + 1..]);
    let by_value = a.clone() + b.clone();
    let mut assigned = a.clone();
    assigned += &b;
    let difference = if a >= b { limbs_text(&(&a - &b)) } else { "-".to_string() };
    let mut assigned_by_value = a.clone();
    assigned_by_value += b.clone();
    let owned_differences = if a >= b {
        let mut less = a.clone();
        less -= &b;
        let mut less_by_value = a.clone();
        less_by_value -= b.clone();
        format!(
            "{} {} {} {} {}",
            limbs_text(&(a.clone() - b.clone())),
            limbs_text(&(a.clone() - &b)),
            limbs_text(&(&a - b.clone())),
            limbs_text(&less),
            limbs_text(&less_by_value)
        )
    } else {
        "- - - - -".to_string()
    };
    format!(
        "{} {} {} {} {} {} {} {} {} {}",
        limbs_text(&(&a + &b)),
        limbs_text(&by_value),
        limbs_text(&assigned),
        checked_text((&a).checked_sub(&b)),
        limbs_text(&(&a).saturating_sub(&b)),
        difference,
        limbs_text(&(a.clone() + &b)),
        limbs_text(&(&a + b.clone())),
        limbs_text(&assigned_by_value),
        owned_differences
    )
}

fn order_text(o: Ordering) -> i8 {
    match o {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

fn rounded_text(r: (Natural, Ordering)) -> String {
    format!("{}:{}", limbs_text(&r.0), order_text(r.1))
}

fn round_line(words: &[&str]) -> String {
    let k: u64 = words[0].parse().unwrap();
    let exact = words[1] == "1";
    let a = parse_natural(&words[2..]);
    let mut parts = Vec::new();
    for rm in [RoundingMode::Down, RoundingMode::Up, RoundingMode::Floor, RoundingMode::Ceiling, RoundingMode::Nearest] {
        parts.push(rounded_text((&a).shr_round(k, rm)));
    }
    parts.push(rounded_text(a.clone().shr_round(k, RoundingMode::Nearest)));
    parts.push(rounded_text((&a).shr_round(k as u32, RoundingMode::Nearest)));
    for rm in [RoundingMode::Down, RoundingMode::Up, RoundingMode::Floor, RoundingMode::Ceiling, RoundingMode::Nearest] {
        parts.push(rounded_text(a.clone().shr_round(k, rm)));
        let mut b = a.clone();
        let order = b.shr_round_assign(k, rm);
        parts.push(rounded_text((b, order)));
    }
    if exact {
        parts.push(rounded_text((&a).shr_round(k, RoundingMode::Exact)));
        parts.push(rounded_text(a.clone().shr_round(k, RoundingMode::Exact)));
        let mut b = a.clone();
        let order = b.shr_round_assign(k, RoundingMode::Exact);
        parts.push(rounded_text((b, order)));
    }
    parts.join(" ")
}

fn shift_line(words: &[&str]) -> String {
    let k: u64 = words[0].parse().unwrap();
    let a = parse_natural(&words[1..]);
    let mut left = a.clone();
    left <<= k;
    let mut right = a.clone();
    right >>= k;
    let k32 = k as u32;
    format!(
        "{} {} {} {} {} {} {} {}",
        limbs_text(&(&a << k)),
        limbs_text(&(a.clone() << k)),
        limbs_text(&left),
        limbs_text(&(&a >> k)),
        limbs_text(&(a.clone() >> k)),
        limbs_text(&right),
        limbs_text(&(&a << k32)),
        limbs_text(&(&a >> k32))
    )
}

fn product_line(words: &[&str]) -> String {
    let split = words.iter().position(|w| *w == ";").unwrap();
    let a = parse_natural(&words[..split]);
    let b = parse_natural(&words[split + 1..]);
    let mut c = a.clone();
    c *= b.clone();
    let mut d = a.clone();
    d *= &b;
    let mut e = a.clone();
    e.square_assign();
    [&a * &b, a.clone() * &b, &a * b.clone(), a.clone() * b.clone(), c, d, (&a).square(), a.clone().square(), e]
        .iter()
        .map(limbs_text)
        .collect::<Vec<_>>()
        .join(" ")
}

fn quotient_line(words: &[&str]) -> String {
    let split = words.iter().position(|w| *w == ";").unwrap();
    let a = parse_natural(&words[..split]);
    let b = parse_natural(&words[split + 1..]);
    let mut out = vec![&a / &b, a.clone() / &b, &a / b.clone(), a.clone() / b.clone()];
    out.extend([&a % &b, a.clone() % &b, &a % b.clone(), a.clone() % b.clone()]);
    for (q, r) in [(&a).div_rem(&b), a.clone().div_rem(&b), (&a).div_rem(b.clone()), a.clone().div_rem(b.clone())] {
        out.push(q);
        out.push(r);
    }
    let mut c = a.clone();
    c /= b.clone();
    let mut d = a.clone();
    d /= &b;
    let mut e = a.clone();
    e %= b.clone();
    let mut f = a.clone();
    f %= &b;
    out.extend([c, d, e, f]);
    let mut g = a.clone();
    let r = g.div_assign_rem(b.clone());
    out.extend([g, r]);
    let mut h = a.clone();
    let r = h.div_assign_rem(&b);
    out.extend([h, r]);
    out.iter().map(limbs_text).collect::<Vec<_>>().join(" ")
}

fn power_line(words: &[&str]) -> String {
    let e: u64 = words[0].parse().unwrap();
    let a = parse_natural(&words[1..]);
    let mut b = a.clone();
    b.pow_assign(e);
    [(&a).pow(e), a.clone().pow(e), b].iter().map(limbs_text).collect::<Vec<_>>().join(" ")
}

fn gcd_line(words: &[&str]) -> String {
    let split = words.iter().position(|w| *w == ";").unwrap();
    let a = parse_natural(&words[..split]);
    let b = parse_natural(&words[split + 1..]);
    let mut c = a.clone();
    c.gcd_assign(b.clone());
    let mut d = a.clone();
    d.gcd_assign(&b);
    let mut e = a.clone();
    e.lcm_assign(b.clone());
    let mut f = a.clone();
    f.lcm_assign(&b);
    let mut parts: Vec<String> = [
        (&a).gcd(&b), a.clone().gcd(&b), (&a).gcd(b.clone()), a.clone().gcd(b.clone()), c, d,
        (&a).lcm(&b), a.clone().lcm(&b), (&a).lcm(b.clone()), a.clone().lcm(b.clone()), e, f,
    ]
    .iter()
    .map(limbs_text)
    .collect();
    parts.push(match a.trailing_zeros() {
        Some(t) => t.to_string(),
        None => "-".to_string(),
    });
    parts.join(" ")
}

fn dashes(parts: &mut Vec<String>, count: usize) {
    for _ in 0..count {
        parts.push("-".to_string());
    }
}

fn signed_line(words: &[&str]) -> String {
    let k: i128 = words[0].parse().unwrap();
    let a = parse_natural(&words[1..]);
    let big = k.unsigned_abs() > 100_000 && a != Natural::from(0u64);
    // Whether a shift that moves left by `k` (positive `k`), or right (negative), is printed.
    let left_ok = !(big && k >= 0);
    let right_ok = !(big && k < 0);
    let modes = [RoundingMode::Down, RoundingMode::Up, RoundingMode::Floor, RoundingMode::Ceiling, RoundingMode::Nearest];
    let mut parts: Vec<String> = Vec::new();
    if left_ok {
        let mut b = a.clone();
        b <<= k;
        parts.extend([limbs_text(&(&a << k)), limbs_text(&(a.clone() << k)), limbs_text(&b)]);
    } else {
        dashes(&mut parts, 3);
    }
    if right_ok {
        let mut b = a.clone();
        b >>= k;
        parts.extend([limbs_text(&(&a >> k)), limbs_text(&(a.clone() >> k)), limbs_text(&b)]);
    } else {
        dashes(&mut parts, 3);
    }
    match i64::try_from(k) {
        Ok(k64) if left_ok && right_ok => {
            let mut b = a.clone();
            b <<= k64;
            let mut c = a.clone();
            c >>= k64;
            parts.extend([
                limbs_text(&(&a << k64)), limbs_text(&(a.clone() << k64)), limbs_text(&b),
                limbs_text(&(&a >> k64)), limbs_text(&(a.clone() >> k64)), limbs_text(&c),
            ]);
        }
        _ => dashes(&mut parts, 6),
    }
    if k >= 0 {
        let u = k as u128;
        let mut b = a.clone();
        b >>= u;
        parts.extend([limbs_text(&(&a >> u)), limbs_text(&(a.clone() >> u)), limbs_text(&b)]);
        if left_ok {
            let mut c = a.clone();
            c <<= u;
            parts.extend([limbs_text(&(&a << u)), limbs_text(&(a.clone() << u)), limbs_text(&c)]);
        } else {
            dashes(&mut parts, 3);
        }
    } else {
        dashes(&mut parts, 6);
    }
    for (ok, right) in [(right_ok, true), (left_ok, false)] {
        if !ok {
            dashes(&mut parts, 15);
            continue;
        }
        let mut exact = false;
        for rm in modes {
            let mut b = a.clone();
            let (by_ref, by_value, order) = if right {
                ((&a).shr_round(k, rm), a.clone().shr_round(k, rm), b.shr_round_assign(k, rm))
            } else {
                ((&a).shl_round(k, rm), a.clone().shl_round(k, rm), b.shl_round_assign(k, rm))
            };
            if rm == RoundingMode::Down {
                exact = by_ref.1 == Ordering::Equal;
            }
            parts.extend([rounded_text(by_ref), rounded_text(by_value), rounded_text((b, order))]);
        }
        if exact {
            let rm = RoundingMode::Exact;
            let mut b = a.clone();
            let (by_ref, by_value, order) = if right {
                ((&a).shr_round(k, rm), a.clone().shr_round(k, rm), b.shr_round_assign(k, rm))
            } else {
                ((&a).shl_round(k, rm), a.clone().shl_round(k, rm), b.shl_round_assign(k, rm))
            };
            parts.extend([rounded_text(by_ref), rounded_text(by_value), rounded_text((b, order))]);
        }
    }
    match i64::try_from(k) {
        Ok(k64) if left_ok && right_ok => {
            parts.push(rounded_text((&a).shr_round(k64, RoundingMode::Nearest)));
            parts.push(rounded_text((&a).shl_round(k64, RoundingMode::Nearest)));
        }
        _ => dashes(&mut parts, 2),
    }
    parts.join(" ")
}

fn logic_line(words: &[&str]) -> String {
    let split = words.iter().position(|w| *w == ";").unwrap();
    let a = parse_natural(&words[..split]);
    let b = parse_natural(&words[split + 1..]);
    let mut and = a.clone();
    and &= &b;
    let mut or = a.clone();
    or |= b.clone();
    let mut xor = a.clone();
    xor ^= &b;
    let mut parts = vec![
        limbs_text(&(&a & &b)),
        limbs_text(&(a.clone() & b.clone())),
        limbs_text(&and),
        limbs_text(&(&a | &b)),
        limbs_text(&(a.clone() | &b)),
        limbs_text(&or),
        limbs_text(&(&a ^ &b)),
        limbs_text(&(&a ^ b.clone())),
        limbs_text(&xor),
    ];
    let top = a.significant_bits() as u64 + 2;
    let mut i = 0;
    while i < top {
        let mut set = a.clone();
        set.set_bit(i);
        let mut clear = a.clone();
        clear.clear_bit(i);
        let mut flip = a.clone();
        flip.flip_bit(i);
        let mut assigned = a.clone();
        assigned.assign_bit(i, i % 3 == 0);
        parts.push(format!(
            "{}:{}:{}:{}:{}",
            bit(a.get_bit(i)),
            limbs_text(&set),
            limbs_text(&clear),
            limbs_text(&flip),
            limbs_text(&assigned)
        ));
        i += 1;
    }
    let mut and_by_value = a.clone();
    and_by_value &= b.clone();
    let mut xor_by_value = a.clone();
    xor_by_value ^= b.clone();
    let mut or_by_reference = a.clone();
    or_by_reference |= &b;
    parts.push(limbs_text(&(a.clone() & &b)));
    parts.push(limbs_text(&(&a & b.clone())));
    parts.push(limbs_text(&and_by_value));
    parts.push(limbs_text(&(a.clone() | b.clone())));
    parts.push(limbs_text(&(&a | b.clone())));
    parts.push(limbs_text(&or_by_reference));
    parts.push(limbs_text(&(a.clone() ^ b.clone())));
    parts.push(limbs_text(&(a.clone() ^ &b)));
    parts.push(limbs_text(&xor_by_value));
    parts.join(" ")
}

fn limb_line(words: &[&str]) -> String {
    let d: u64 = words[0].parse().unwrap();
    if d == 0 {
        panic!("division by zero requested")
    } else {
        let xs: Vec<u64> = words[1..].iter().map(|w| w.parse().unwrap()).collect();
        let product = Natural::from_owned_limbs_asc(limbs_mul::mul_limb(&xs, d));
        let (quotient, remainder) = limbs_div::div_mod_limb(&xs, d);
        format!(
            "{} {} {}",
            limbs_text(&product),
            limbs_text(&Natural::from_owned_limbs_asc(quotient)),
            remainder
        )
    }
}

fn checked_text(n: Option<Natural>) -> String {
    match n {
        Some(n) => limbs_text(&n),
        None => "none".to_string(),
    }
}

macro_rules! into_unsigned {
    ($T:ident, $value:expr) => {{
        let v: $T = $value.parse().unwrap();
        limbs_text(&Natural::from(v))
    }};
}

macro_rules! into_signed {
    ($T:ident, $value:expr) => {{
        let v: $T = $value.parse().unwrap();
        format!(
            "{} {} {}",
            checked_text(Natural::checked_from(v)),
            limbs_text(&Natural::saturating_from(v)),
            bit(Natural::convertible_from(v))
        )
    }};
}

fn into_line(words: &[&str]) -> String {
    let value = words[1];
    match words[0] {
        "u8" => into_unsigned!(u8, value),
        "u16" => into_unsigned!(u16, value),
        "u32" => into_unsigned!(u32, value),
        "u64" => into_unsigned!(u64, value),
        "u128" => into_unsigned!(u128, value),
        "usize" => into_unsigned!(usize, value),
        "i8" => into_signed!(i8, value),
        "i16" => into_signed!(i16, value),
        "i32" => into_signed!(i32, value),
        "i64" => into_signed!(i64, value),
        "i128" => into_signed!(i128, value),
        "isize" => into_signed!(isize, value),
        other => panic!("unknown type {}", other),
    }
}

/// The five conversions from `$v` to the type named `$t`.
macro_rules! to_named {
    ($t:expr, $v:expr) => {
        match $t {
            "u8" => five!(u8, $v),
            "u16" => five!(u16, $v),
            "u32" => five!(u32, $v),
            "u64" => five!(u64, $v),
            "u128" => five!(u128, $v),
            "usize" => five!(usize, $v),
            "i8" => five!(i8, $v),
            "i16" => five!(i16, $v),
            "i32" => five!(i32, $v),
            "i64" => five!(i64, $v),
            "i128" => five!(i128, $v),
            "isize" => five!(isize, $v),
            other => panic!("unknown type {}", other),
        }
    };
}

macro_rules! from_named {
    ($S:ident, $t:expr, $value:expr) => {{
        let v: $S = $value.parse().unwrap();
        to_named!($t, v)
    }};
}

fn primitive_line(words: &[&str]) -> String {
    let (t, value) = (words[1], words[2]);
    match words[0] {
        "u8" => from_named!(u8, t, value),
        "u16" => from_named!(u16, t, value),
        "u32" => from_named!(u32, t, value),
        "u64" => from_named!(u64, t, value),
        "u128" => from_named!(u128, t, value),
        "usize" => from_named!(usize, t, value),
        "i8" => from_named!(i8, t, value),
        "i16" => from_named!(i16, t, value),
        "i32" => from_named!(i32, t, value),
        "i64" => from_named!(i64, t, value),
        "i128" => from_named!(i128, t, value),
        "isize" => from_named!(isize, t, value),
        other => panic!("unknown type {}", other),
    }
}

fn main() {
    let mut line = String::new();
    while std::io::stdin().read_line(&mut line).unwrap() > 0 {
        let words: Vec<&str> = line.split_whitespace().collect();
        let answer = match words[0] {
            "n" => natural_line(&words[1..]),
            "c" => compare_line(&words[1..]),
            "a" => arithmetic_line(&words[1..]),
            "s" => shift_line(&words[1..]),
            "l" => logic_line(&words[1..]),
            "r" => round_line(&words[1..]),
            "t" => signed_line(&words[1..]),
            "x" => product_line(&words[1..]),
            "v" => quotient_line(&words[1..]),
            "w" => power_line(&words[1..]),
            "g" => gcd_line(&words[1..]),
            "m" => limb_line(&words[1..]),
            "p" => into_line(&words[1..]),
            "q" => primitive_line(&words[1..]),
            other => panic!("unknown request {}", other),
        };
        println!("{}", answer);
        line.clear();
    }
}
