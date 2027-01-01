// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `integers`.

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
    time(o, "Integer.add", p, |i: usize| { (&p.i[i]).add(&p.j[i]) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.sub", p, |i: usize| { (&p.i[i]).sub(&p.j[i]) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.mul", p, |i: usize| { (&p.i[i]).mul(&p.j[i]) });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.shl", p, |i: usize| { (&p.i[i]).shl(37) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.shr", p, |i: usize| { (&p.i[i]).shr(37) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.shr_round", p, |i: usize| { (&p.i[i]).shr_round(37, RoundingMode::Nearest) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.convertible_from", p, |i: usize| { Natural::convertible_from(&p.j[i]) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.checked_from", p, |i: usize| { Natural::checked_from(&p.j[i]) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.saturating_from", p, |i: usize| { Natural::saturating_from(&p.j[i]) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.div", p, |i: usize| { (&p.k[i]).div(&p.j[i]) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.rem", p, |i: usize| { (&p.k[i]).rem(&p.j[i]) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.div_rem", p, |i: usize| { (&p.k[i]).div_rem(&p.j[i]) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.div_round", p, |i: usize| { (&p.k[i]).div_round(&p.j[i], RoundingMode::Nearest) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.mod_op", p, |i: usize| { (&p.k[i]).mod_op(&p.j[i]) });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.div_mod", p, |i: usize| { (&p.k[i]).div_mod(&p.j[i]) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.ceiling_mod", p, |i: usize| { (&p.k[i]).ceiling_mod(&p.j[i]) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.ceiling_div_mod", p, |i: usize| { (&p.k[i]).ceiling_div_mod(&p.j[i]) });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.from_sign_and_abs", p, |i: usize| { Integer::from_sign_and_abs(false, p.a[i].clone()) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.sign", p, |i: usize| { p.i[i].sign() });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.is_negative", p, |i: usize| { p.i[i].is_negative() });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.abs", p, |i: usize| { p.i[i].abs() });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.unsigned_abs", p, |i: usize| { p.i[i].unsigned_abs() });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.into_unsigned_abs", p, |i: usize| { p.i[i].clone().into_unsigned_abs() });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.eq_natural", p, |i: usize| { p.ia[i].eq_natural(&p.a[i]) });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.cmp_natural", p, |i: usize| { p.ia[i].cmp_natural(&p.a[i]) });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.from", p, |i: usize| { Integer::from(p.a[i].clone()) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.clone", p, |i: usize| { p.i[i].clone() });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.eq", p, |i: usize| { p.i[i].eq(&p.i2[i]) });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.partial_cmp", p, |i: usize| { p.i[i].partial_cmp(&p.i2[i]) });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.cmp", p, |i: usize| { p.i[i].cmp(&p.i2[i]) });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.neg", p, |i: usize| { (&p.i[i]).neg() });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.not", p, |i: usize| { (&p.i[i]).not() });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.pow", p, |i: usize| { (&p.i[i]).pow(11) });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.square", p, |i: usize| { (&p.i[i]).square() });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.fmt", p, |i: usize| { format!("{}", p.i[i]) });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.from_str", p, |i: usize| { Integer::from_str(&p.si[i]) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.zero", p, |i: usize| { Rational::zero() });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.abs", p, |i: usize| { p.p[i].abs() });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.reciprocal", p, |i: usize| { p.p[i].reciprocal() });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.add", p, |i: usize| { (&p.p[i]).add(&p.q[i]) });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.sub", p, |i: usize| { (&p.p[i]).sub(&p.q[i]) });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.neg", p, |i: usize| { (&p.p[i]).neg() });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.mul", p, |i: usize| { (&p.p[i]).mul(&p.q[i]) });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.div", p, |i: usize| { (&p.p[i]).div(&p.q[i]) });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.numerator", p, |i: usize| { p.p[i].numerator() });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.denominator", p, |i: usize| { p.p[i].denominator() });
}

fn run_46(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.from_naturals", p, |i: usize| { Rational::from_naturals(p.a[i].clone(), p.b[i].clone()) });
}

fn run_47(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.from_natural", p, |i: usize| { Rational::from(p.a[i].clone()) });
}

fn run_48(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.from_integer", p, |i: usize| { Rational::from(p.i[i].clone()) });
}

fn run_49(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.clone", p, |i: usize| { p.p[i].clone() });
}

fn run_50(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.eq", p, |i: usize| { p.p[i].eq(&p.p2[i]) });
}

fn run_51(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.partial_cmp", p, |i: usize| { p.p[i].partial_cmp(&p.p2[i]) });
}

fn run_52(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.cmp", p, |i: usize| { p.p[i].cmp(&p.p2[i]) });
}

fn run_53(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.bitand", p, |i: usize| { &p.i[i] & &p.j[i] });
}

fn run_54(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.bitor", p, |i: usize| { &p.i[i] | &p.j[i] });
}

fn run_55(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.bitxor", p, |i: usize| { &p.i[i] ^ &p.j[i] });
}

fn run_56(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.from_i64", p, |i: usize| { Integer::from(black_box(-12345678901i64)) });
}

fn run_57(o: Plan<'_>, p: &Pool) {
    time(o, "i64.convertible_from_integer", p, |i: usize| { i64::convertible_from(&p.i[i]) });
}

fn run_58(o: Plan<'_>, p: &Pool) {
    time(o, "i64.checked_from_integer", p, |i: usize| { i64::checked_from(&p.i[i]) });
}

fn run_59(o: Plan<'_>, p: &Pool) {
    time(o, "i64.wrapping_from_integer", p, |i: usize| { i64::wrapping_from(&p.i[i]) });
}

fn run_60(o: Plan<'_>, p: &Pool) {
    time(o, "i64.overflowing_from_integer", p, |i: usize| { i64::overflowing_from(&p.i[i]) });
}

fn run_61(o: Plan<'_>, p: &Pool) {
    time(o, "i64.saturating_from_integer", p, |i: usize| { i64::saturating_from(&p.i[i]) });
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
}

fn main() {
    main_with(false, run);
}
