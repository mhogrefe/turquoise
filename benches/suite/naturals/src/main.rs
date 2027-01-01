// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `naturals`.

// Written by benches/generate/gen.py.

#![allow(unused_imports)]

use base::arithmetic::*;
use base::bits::BitAccess;
use base::conversion::*;
use base::digits::Digits;
use base::rounding::*;
use base::strings::*;
use big_exponent_float::BigExponentFloat;
use big_exponent_float::cmp::ComparableBigExponentFloat;
use common::{Plan, Pool, main_with, time};
use core::hint::black_box;
use core::ops::*;
use core::str::FromStr;
use float::Float;
use float::cmp::ComparableFloat;
use integer::Integer;
use natural::Natural;
use rational::Rational;

fn run_0(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.add", p, |i: usize| { (&p.a[i]).add(&p.b[i]) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.increment", p, |i: usize| { p.a[i].clone().increment() });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.decrement", p, |i: usize| { p.a[i].clone().decrement() });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.sub", p, |i: usize| { (&p.hi[i]).sub(&p.lo[i]) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.checked_sub", p, |i: usize| { (&p.hi[i]).checked_sub(&p.lo[i]) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.saturating_sub", p, |i: usize| { (&p.hi[i]).saturating_sub(&p.lo[i]) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shl", p, |i: usize| { (&p.a[i]).shl(37) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shr", p, |i: usize| { (&p.a[i]).shr(37) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shl_i128", p, |i: usize| { (&p.a[i]).shl(37) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shr_i128", p, |i: usize| { (&p.a[i]).shr(37) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Natural.get_bit", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; p.a[i].get_bit(hs) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Natural.set_bit", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; { let mut r = p.a[i].clone(); let o = r.set_bit(hs); (o, r) } });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Natural.clear_bit", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; { let mut r = p.a[i].clone(); let o = r.clear_bit(hs); (o, r) } });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Natural.assign_bit", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; { let mut r = p.a[i].clone(); let o = r.assign_bit(hs, true); (o, r) } });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Natural.flip_bit", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; { let mut r = p.a[i].clone(); let o = r.flip_bit(hs); (o, r) } });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.trailing_zeros", p, |i: usize| { p.a[i].trailing_zeros() });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.to_digits_asc", p, |i: usize| { p.a[i].to_digits_asc(&10) });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.to_digits_desc", p, |i: usize| { p.a[i].to_digits_desc(&10) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.from_digits_asc", p, |i: usize| { Natural::from_digits_asc(&10, &p.da[i]) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.from_digits_desc", p, |i: usize| { Natural::from_digits_desc(&10, &p.da[i]) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div", p, |i: usize| { (&p.c[i]).div(&p.a[i]) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.rem", p, |i: usize| { (&p.c[i]).rem(&p.a[i]) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_rem", p, |i: usize| { (&p.c[i]).div_rem(&p.a[i]) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.mod_op", p, |i: usize| { (&p.c[i]).mod_op(&p.a[i]) });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_mod", p, |i: usize| { (&p.c[i]).div_mod(&p.a[i]) });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_round", p, |i: usize| { (&p.c[i]).div_round(&p.a[i], RoundingMode::Nearest) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.gcd", p, |i: usize| { (&p.a[i]).gcd(&p.b[i]) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.lcm", p, |i: usize| { (&p.a[i]).lcm(&p.b[i]) });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.to_limbs_asc", p, |i: usize| { p.a[i].to_limbs_asc() });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.limb_count", p, |i: usize| { p.a[i].limb_count() });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.significant_bits", p, |i: usize| { p.a[i].significant_bits() });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.from_u128", p, |i: usize| { Natural::from_u128(3) });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.low_u128", p, |i: usize| { p.a[i].low_u128() });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.from_owned_limbs_asc", p, |i: usize| { Natural::from_owned_limbs_asc(p.la[i].clone()) });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.clone", p, |i: usize| { p.a[i].clone() });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.eq", p, |i: usize| { p.a[i].eq(&p.a2[i]) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.partial_cmp", p, |i: usize| { p.a[i].partial_cmp(&p.a2[i]) });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.cmp", p, |i: usize| { p.a[i].cmp(&p.a2[i]) });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.mul", p, |i: usize| { (&p.a[i]).mul(&p.b[i]) });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.square", p, |i: usize| { (&p.a[i]).square() });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.pow", p, |i: usize| { (&p.a[i]).pow(10) });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Natural.mod_power_of_two", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; p.a[i].mod_power_of_two(hs as u128) });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Natural.divisible_by_power_of_two", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; p.a[i].divisible_by_power_of_two(hs as u128) });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.floor_sqrt", p, |i: usize| { (&p.c[i]).floor_sqrt() });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.ceiling_sqrt", p, |i: usize| { (&p.c[i]).ceiling_sqrt() });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.checked_sqrt", p, |i: usize| { (&p.aa[i]).checked_sqrt() });
}

fn run_46(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.sqrt_rem", p, |i: usize| { (&p.c[i]).sqrt_rem() });
}

fn run_47(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.decimal_string", p, |i: usize| { p.a[i].decimal_string() });
}

fn run_48(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.to_string_base", p, |i: usize| { p.a[i].to_string_base(10) });
}

fn run_49(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.from_string_base", p, |i: usize| { Natural::from_string_base(10, &p.sa[i]) });
}

fn run_50(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.fmt", p, |i: usize| { format!("{}", p.a[i]) });
}

fn run_51(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.from_str", p, |i: usize| { Natural::from_str(&p.sa[i]) });
}

fn run_52(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.bitand", p, |i: usize| { &p.a[i] & &p.b[i] });
}

fn run_53(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.bitor", p, |i: usize| { &p.a[i] | &p.b[i] });
}

fn run_54(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.bitxor", p, |i: usize| { &p.a[i] ^ &p.b[i] });
}

fn run_55(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shr_round", p, |i: usize| { (&p.a[i]).shr_round(37u64, RoundingMode::Nearest) });
}

fn run_56(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.from_u64", p, |i: usize| { Natural::from(black_box(12345678901u64)) });
}

fn run_57(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.checked_from_i64", p, |i: usize| { Natural::checked_from(black_box(12345678901i64)) });
}

fn run_58(o: Plan<'_>, p: &Pool) {
    time(o, "u64.convertible_from_natural", p, |i: usize| { u64::convertible_from(&p.a[i]) });
}

fn run_59(o: Plan<'_>, p: &Pool) {
    time(o, "u64.checked_from_natural", p, |i: usize| { u64::checked_from(&p.a[i]) });
}

fn run_60(o: Plan<'_>, p: &Pool) {
    time(o, "u64.wrapping_from_natural", p, |i: usize| { u64::wrapping_from(&p.a[i]) });
}

fn run_61(o: Plan<'_>, p: &Pool) {
    time(o, "u64.overflowing_from_natural", p, |i: usize| { u64::overflowing_from(&p.a[i]) });
}

fn run_62(o: Plan<'_>, p: &Pool) {
    time(o, "u64.saturating_from_natural", p, |i: usize| { u64::saturating_from(&p.a[i]) });
}

fn run(o: Plan<'_>, p: &Pool) {
    run_0(o, p);
    run_1(o, p);
    run_2(o, p);
    run_3(o, p);
    run_4(o, p);
    run_5(o, p);
    run_6(o, p);
    run_7(o, p);
    run_8(o, p);
    run_9(o, p);
    run_10(o, p);
    run_11(o, p);
    run_12(o, p);
    run_13(o, p);
    run_14(o, p);
    run_15(o, p);
    run_16(o, p);
    run_17(o, p);
    run_18(o, p);
    run_19(o, p);
    run_20(o, p);
    run_21(o, p);
    run_22(o, p);
    run_23(o, p);
    run_24(o, p);
    run_25(o, p);
    run_26(o, p);
    run_27(o, p);
    run_28(o, p);
    run_29(o, p);
    run_30(o, p);
    run_31(o, p);
    run_32(o, p);
    run_33(o, p);
    run_34(o, p);
    run_35(o, p);
    run_36(o, p);
    run_37(o, p);
    run_38(o, p);
    run_39(o, p);
    run_40(o, p);
    run_41(o, p);
    run_42(o, p);
    run_43(o, p);
    run_44(o, p);
    run_45(o, p);
    run_46(o, p);
    run_47(o, p);
    run_48(o, p);
    run_49(o, p);
    run_50(o, p);
    run_51(o, p);
    run_52(o, p);
    run_53(o, p);
    run_54(o, p);
    run_55(o, p);
    run_56(o, p);
    run_57(o, p);
    run_58(o, p);
    run_59(o, p);
    run_60(o, p);
    run_61(o, p);
    run_62(o, p);
}

fn main() {
    main_with(false, run);
}
