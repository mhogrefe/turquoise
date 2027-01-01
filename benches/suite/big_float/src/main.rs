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
    time(o, "BigExponentFloat.partial_cmp_float", p, |i: usize| { p.e[i].partial_cmp_float(&p.y[i]) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_abs", p, |i: usize| { p.e[i].partial_cmp_abs(&p.e2[i]) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.eq_abs", p, |i: usize| { p.e[i].eq_abs(&p.e2[i]) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.total_cmp", p, |i: usize| { p.e[i].total_cmp(&p.e2[i]) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp", p, |i: usize| { p.e[i].partial_cmp(&p.e2[i]) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.eq", p, |i: usize| { p.e[i].eq(&p.e2[i]) });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    time(o, "ComparableBigExponentFloat.eq", p, |i: usize| { ComparableBigExponentFloat(p.e[i].clone()) == ComparableBigExponentFloat(p.e2[i].clone()) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    time(o, "ComparableBigExponentFloat.partial_cmp", p, |i: usize| { ComparableBigExponentFloat(p.e[i].clone()).partial_cmp(&ComparableBigExponentFloat(p.e2[i].clone())) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    time(o, "ComparableBigExponentFloat.cmp", p, |i: usize| { ComparableBigExponentFloat(p.e[i].clone()).cmp(&ComparableBigExponentFloat(p.e2[i].clone())) });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_natural", p, |i: usize| { p.en[i].partial_cmp_natural(&p.a[i]) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_integer", p, |i: usize| { p.en[i].partial_cmp_integer(&p.ia[i]) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_rational", p, |i: usize| { p.e[i].partial_cmp_rational(&p.px[i]) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_u64", p, |i: usize| { p.e[i].partial_cmp_u64(3) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_i64", p, |i: usize| { p.e[i].partial_cmp_i64(-3i64) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_u128", p, |i: usize| { p.e[i].partial_cmp_u128(3) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_i128", p, |i: usize| { p.e[i].partial_cmp_i128(-3) });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_f64", p, |i: usize| { p.e[i].partial_cmp_f64(p.fd[i]) });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_f32", p, |i: usize| { p.e[i].partial_cmp_f32(p.ff[i]) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_natural", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_natural_prec_round(p.a[i].clone(), s, RoundingMode::Nearest) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_integer", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_integer_prec_round(p.j[i].clone(), s, RoundingMode::Nearest) });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_rational_prec_round(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_float_prec", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; BigExponentFloat::from_float_prec_round_ref(&p.e[i], hs, RoundingMode::Nearest) });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.set", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; { let mut r = p.e[i].clone(); let o = r.set_prec_round(hs, RoundingMode::Nearest); (o, r) } });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_decimal_string", p, |i: usize| { p.e[i].to_decimal_string() });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_decimal_string_with_precision", p, |i: usize| { p.e[i].to_decimal_string_with_precision() });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_shortest_string", p, |i: usize| { p.e[i].to_shortest_string() });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_shortest_string_with_precision", p, |i: usize| { p.e[i].to_shortest_string_with_precision() });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_decimal_string", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_decimal_string_prec_round(&p.sx[i], s, RoundingMode::Nearest) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.fmt", p, |i: usize| { format!("{}", p.e[i]) });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_str", p, |i: usize| { BigExponentFloat::from_str(&p.sx[i]) });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.div", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].div_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.div_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ey[i].div_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.rational_div_float", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::rational_div_big_exponent_float_prec_round_ref_ref(&p.p[i], &p.e[i], s, RoundingMode::Nearest) });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].exp_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::exp_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.fractional_part", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].fractional_part_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.integer_and_fractional_parts", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].integer_and_fractional_parts_prec_round_ref(s, s, RoundingMode::Nearest) });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_hex_string", p, |i: usize| { p.e[i].to_hex_string() });
}

fn run_46(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_hex_string_upper", p, |i: usize| { p.e[i].to_hex_string_upper() });
}

fn run_47(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_hex_string", p, |i: usize| { BigExponentFloat::from_hex_string(&p.hx[i]) });
}

fn run_48(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_f64", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_f64_prec_round(p.fd[i], s, RoundingMode::Nearest) });
}

fn run_49(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_f32", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_f32_prec_round(p.ff[i], s, RoundingMode::Nearest) });
}

fn run_50(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_f64", p, |i: usize| { p.e[i].to_f64_round(RoundingMode::Nearest) });
}

fn run_51(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_f32", p, |i: usize| { p.e[i].to_f32_round(RoundingMode::Nearest) });
}

fn run_52(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.nan", p, |i: usize| { BigExponentFloat::nan() });
}

fn run_53(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.infinity", p, |i: usize| { BigExponentFloat::infinity() });
}

fn run_54(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.negative_infinity", p, |i: usize| { BigExponentFloat::negative_infinity() });
}

fn run_55(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.zero", p, |i: usize| { BigExponentFloat::zero() });
}

fn run_56(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.one", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::one_prec(s) });
}

fn run_57(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_nan", p, |i: usize| { p.e[i].is_nan() });
}

fn run_58(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_infinite", p, |i: usize| { p.e[i].is_infinite() });
}

fn run_59(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_zero", p, |i: usize| { p.e[i].is_zero() });
}

fn run_60(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_finite", p, |i: usize| { p.e[i].is_finite() });
}

fn run_61(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.get_prec", p, |i: usize| { p.e[i].get_prec() });
}

fn run_62(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.get_exponent", p, |i: usize| { p.e[i].get_exponent() });
}

fn run_63(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.abs", p, |i: usize| { p.e[i].clone().abs() });
}

fn run_64(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.clone", p, |i: usize| { p.e[i].clone() });
}

fn run_65(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.neg", p, |i: usize| { p.e[i].clone().neg() });
}

fn run_66(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.max", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].max_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_67(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.min", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].min_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_68(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.max_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].max_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_69(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.min_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].min_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_70(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_71(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_add_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_add_mul_prec_round_ref_ref_ref_ref(&p.ey[i], &p.ez[i], &p.ew[i], s, RoundingMode::Nearest) });
}

fn run_72(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_add_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_add_mul_rational_prec_round_ref_ref_ref_ref(&p.ey[i], &p.ez[i], &p.p[i], s, RoundingMode::Nearest) });
}

fn run_73(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_74(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.rational_mul_float", p, |i: usize| { (&p.p[i]).mul(&p.e[i]) });
}

fn run_75(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_sub_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_sub_mul_prec_round_ref_ref_ref_ref(&p.ey[i], &p.ez[i], &p.ew[i], s, RoundingMode::Nearest) });
}

fn run_76(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_sub_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_sub_mul_rational_prec_round_ref_ref_ref_ref(&p.ey[i], &p.ez[i], &p.p[i], s, RoundingMode::Nearest) });
}

fn run_77(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.power_of_2", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::power_of_2_prec(Integer::from(-5i64), s) });
}

fn run_78(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.two", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::two_prec(s) });
}

fn run_79(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.one_half", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::one_half_prec(s) });
}

fn run_80(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.negative_one", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::negative_one_prec(s) });
}

fn run_81(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.get_min_prec", p, |i: usize| { p.e[i].get_min_prec() });
}

fn run_82(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.significand", p, |i: usize| { p.e[i].significand_ref().is_some() });
}

fn run_83(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_significand", p, |i: usize| { p.e[i].to_significand() });
}

fn run_84(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.into_significand", p, |i: usize| { p.e[i].clone().into_significand() });
}

fn run_85(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_power_of_2", p, |i: usize| { p.e[i].is_power_of_2() });
}

fn run_86(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.power_of_2", p, |i: usize| { BigExponentFloat::power_of_2(-5i64) });
}

fn run_87(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.reciprocal", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].reciprocal_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_88(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.reciprocal_sqrt", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].reciprocal_sqrt_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_89(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sqrt", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sqrt_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_90(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sqrt_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sqrt_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_91(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.reciprocal_sqrt_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::reciprocal_sqrt_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_92(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.square", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].square_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_93(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_mul_prec_round_ref_ref_ref(&p.ey[i], &p.ez[i], s, RoundingMode::Nearest) });
}

fn run_94(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_mul_rational_prec_round_ref_ref_ref(&p.ey[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_95(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_integer", p, |i: usize| { guards::big_to_integer(&p.et[i]) });
}

fn run_96(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_natural", p, |i: usize| { guards::big_to_natural(&p.et[i]) });
}

fn run_97(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer_then", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].round_to_integer_then_prec_round_ref(RoundingMode::Nearest, s, RoundingMode::Nearest) });
}

fn run_98(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer_ties_away_then", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].round_to_integer_ties_away_then_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_99(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_integer", p, |i: usize| { p.et[i].is_integer() });
}

fn run_100(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].round_to_integer_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_101(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer_ties_away", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].round_to_integer_ties_away_prec_ref(s) });
}

fn run_102(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.shl", p, |i: usize| { p.e[i].clone() << 37u64 });
}

fn run_103(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.shr", p, |i: usize| { p.e[i].clone() >> 37u64 });
}

fn run_104(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.shl_i64", p, |i: usize| { p.e[i].clone() << -37i64 });
}

fn run_105(o: Plan<'_>, p: &Pool) {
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
    run_63(o, p);
    run_64(o, p);
    run_65(o, p);
    run_66(o, p);
    run_67(o, p);
    run_68(o, p);
    run_69(o, p);
    run_70(o, p);
    run_71(o, p);
    run_72(o, p);
    run_73(o, p);
    run_74(o, p);
    run_75(o, p);
    run_76(o, p);
    run_77(o, p);
    run_78(o, p);
    run_79(o, p);
    run_80(o, p);
    run_81(o, p);
    run_82(o, p);
    run_83(o, p);
    run_84(o, p);
    run_85(o, p);
    run_86(o, p);
    run_87(o, p);
    run_88(o, p);
    run_89(o, p);
    run_90(o, p);
    run_91(o, p);
    run_92(o, p);
    run_93(o, p);
    run_94(o, p);
    run_95(o, p);
    run_96(o, p);
    run_97(o, p);
    run_98(o, p);
    run_99(o, p);
    run_100(o, p);
    run_101(o, p);
    run_102(o, p);
    run_103(o, p);
    run_104(o, p);
    run_105(o, p);
}

fn main() {
    main_with(false, run);
}
