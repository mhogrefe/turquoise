// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `big_float`.

// Written by benches/generate/gen.py.

#![allow(unused_imports)]

use base::arithmetic::*;
use base::bits::BitAccess;
use base::conversion::*;
use base::digits::Digits;
use base::rounding::*;
use base::strings::*;
use big_exponent_float::BigExponentFloat;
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
    let s = p.s;
    time(o, "BigExponentFloat.add", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_prec_round_ref_ref_ref(&p.ey[i], &p.ez[i], s, RoundingMode::Nearest) });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_rational_prec_round_ref_ref_ref(&p.ey[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.rational_add_float", p, |i: usize| { (&p.p[i]).add(&p.e[i]) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.rational_sub_float", p, |i: usize| { (&p.p[i]).sub(&p.e[i]) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_natural", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_natural_prec_round(p.a[i].clone(), s, RoundingMode::Nearest) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_integer", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_integer_prec_round(p.j[i].clone(), s, RoundingMode::Nearest) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_rational_prec_round(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_float_prec", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; BigExponentFloat::from_float_prec_round(p.e[i].clone(), hs, RoundingMode::Nearest) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.set", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; { let mut r = p.e[i].clone(); let o = r.set_prec_round(hs, RoundingMode::Nearest); (o, r) } });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_decimal_string", p, |i: usize| { p.e[i].to_decimal_string() });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_decimal_string_with_precision", p, |i: usize| { p.e[i].to_decimal_string_with_precision() });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_shortest_string", p, |i: usize| { p.e[i].to_shortest_string() });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_shortest_string_with_precision", p, |i: usize| { p.e[i].to_shortest_string_with_precision() });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_decimal_string", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_decimal_string_prec_round(&p.sx[i], s, RoundingMode::Nearest) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.fmt", p, |i: usize| { format!("{}", p.e[i]) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_str", p, |i: usize| { BigExponentFloat::from_str(&p.sx[i]) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.div", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].div_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.div_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ey[i].div_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.rational_div_float", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::rational_div_big_exponent_float_prec_round_ref_ref(&p.p[i], &p.e[i], s, RoundingMode::Nearest) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_hex_string", p, |i: usize| { p.e[i].to_hex_string() });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_hex_string_upper", p, |i: usize| { p.e[i].to_hex_string_upper() });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_hex_string", p, |i: usize| { BigExponentFloat::from_hex_string(&p.hx[i]) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_f64", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_f64_prec_round(p.fd[i], s, RoundingMode::Nearest) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_f32", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_f32_prec_round(p.ff[i], s, RoundingMode::Nearest) });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_f64", p, |i: usize| { p.e[i].to_f64_round(RoundingMode::Nearest) });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_f32", p, |i: usize| { p.e[i].to_f32_round(RoundingMode::Nearest) });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.nan", p, |i: usize| { BigExponentFloat::nan() });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.infinity", p, |i: usize| { BigExponentFloat::infinity() });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.negative_infinity", p, |i: usize| { BigExponentFloat::negative_infinity() });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.zero", p, |i: usize| { BigExponentFloat::zero() });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.one", p, |i: usize| { BigExponentFloat::one() });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_nan", p, |i: usize| { p.e[i].is_nan() });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_infinite", p, |i: usize| { p.e[i].is_infinite() });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_zero", p, |i: usize| { p.e[i].is_zero() });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_finite", p, |i: usize| { p.e[i].is_finite() });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.get_prec", p, |i: usize| { p.e[i].get_prec() });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.get_exponent", p, |i: usize| { p.e[i].get_exponent() });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.abs", p, |i: usize| { p.e[i].clone().abs() });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.clone", p, |i: usize| { p.e[i].clone() });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.neg", p, |i: usize| { p.e[i].clone().neg() });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_add_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_add_mul_prec_round_ref_ref_ref_ref(&p.ey[i], &p.ez[i], &p.ew[i], s, RoundingMode::Nearest) });
}

fn run_46(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_add_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_add_mul_rational_prec_round_ref_ref_ref_ref(&p.ey[i], &p.ez[i], &p.p[i], s, RoundingMode::Nearest) });
}

fn run_47(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_48(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.rational_mul_float", p, |i: usize| { (&p.p[i]).mul(&p.e[i]) });
}

fn run_49(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_sub_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_sub_mul_prec_round_ref_ref_ref_ref(&p.ey[i], &p.ez[i], &p.ew[i], s, RoundingMode::Nearest) });
}

fn run_50(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_sub_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_sub_mul_rational_prec_round_ref_ref_ref_ref(&p.ey[i], &p.ez[i], &p.p[i], s, RoundingMode::Nearest) });
}

fn run_51(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.reciprocal", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].reciprocal_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_52(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.reciprocal_sqrt", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].reciprocal_sqrt_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_53(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sqrt", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sqrt_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_54(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sqrt_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sqrt_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_55(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.reciprocal_sqrt_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::reciprocal_sqrt_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_56(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.square", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].square_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_57(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_mul_prec_round_ref_ref_ref(&p.ey[i], &p.ez[i], s, RoundingMode::Nearest) });
}

fn run_58(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_mul_rational_prec_round_ref_ref_ref(&p.ey[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_59(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.shl", p, |i: usize| { p.e[i].clone() << 37u64 });
}

fn run_60(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.shr", p, |i: usize| { p.e[i].clone() >> 37u64 });
}

fn run_61(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.shl_i64", p, |i: usize| { p.e[i].clone() << -37i64 });
}

fn run_62(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.shr_i64", p, |i: usize| { p.e[i].clone() >> -37i64 });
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
