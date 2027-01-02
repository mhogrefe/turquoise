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
    time(o, "BigExponentFloat.acos", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ef[i].acos_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acos_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acos_rational_prec_round_ref(&p.h[i], s, RoundingMode::Nearest) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acos_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ef[i].acos_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acos_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acos_pi_rational_prec_round_ref(&p.h[i], s, RoundingMode::Nearest) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acos_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ef[i].acos_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acos_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acos_with_period_rational_prec_round_ref(&p.h[i], 360, s, RoundingMode::Nearest) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acosh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].acosh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acosh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acosh_rational_prec_round_ref(&p.g[i], s, RoundingMode::Nearest) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acot", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].acot_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acot_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acot_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acot_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].acot_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acot_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acot_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acot_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].acot_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acot_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acot_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acoth", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].acoth_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acoth_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acoth_rational_prec_round_ref(&p.g[i], s, RoundingMode::Nearest) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].acsc_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsc_rational_prec_round_ref(&p.g[i], s, RoundingMode::Nearest) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].acsc_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsc_pi_rational_prec_round_ref(&p.g[i], s, RoundingMode::Nearest) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].acsc_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsc_with_period_rational_prec_round_ref(&p.g[i], 360, s, RoundingMode::Nearest) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsch", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].acsch_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsch_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsch_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_prec_round_ref_ref_ref(&p.ey[i], &p.ez[i], s, RoundingMode::Nearest) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_rational_prec_round_ref_ref_ref(&p.ey[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.rational_add_float", p, |i: usize| { (&p.p[i]).add(&p.e[i]) });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.rational_sub_float", p, |i: usize| { (&p.p[i]).sub(&p.e[i]) });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.agm", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].agm_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.agm_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::agm_rational_prec_round_ref_ref(&p.p[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.agm_float_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].agm_big_exponent_float_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asec", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].asec_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asec_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::asec_rational_prec_round_ref(&p.g[i], s, RoundingMode::Nearest) });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asec_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].asec_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asec_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::asec_pi_rational_prec_round_ref(&p.g[i], s, RoundingMode::Nearest) });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asec_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].asec_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asec_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::asec_with_period_rational_prec_round_ref(&p.g[i], 360, s, RoundingMode::Nearest) });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asech", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ef[i].asech_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asech_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::asech_rational_prec_round_ref(&p.h[i], s, RoundingMode::Nearest) });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asin", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ef[i].asin_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asin_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::asin_rational_prec_round_ref(&p.h[i], s, RoundingMode::Nearest) });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asin_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ef[i].asin_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_46(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asin_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::asin_pi_rational_prec_round_ref(&p.h[i], s, RoundingMode::Nearest) });
}

fn run_47(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asin_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ef[i].asin_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_48(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asin_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::asin_with_period_rational_prec_round_ref(&p.h[i], 360, s, RoundingMode::Nearest) });
}

fn run_49(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asinh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].asinh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_50(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.asinh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::asinh_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_51(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].atan_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_52(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_53(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].atan2_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_54(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan2_rational_prec_round_ref(&p.p[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_55(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].atan2_pi_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_56(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan2_pi_rational_prec_round_ref(&p.p[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_57(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].atan2_with_period_prec_round_ref_ref(&p.ey[i], 360, s, RoundingMode::Nearest) });
}

fn run_58(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan2_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan2_with_period_rational_prec_round_ref(&p.p[i], &p.q[i], 360, s, RoundingMode::Nearest) });
}

fn run_59(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].atan_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_60(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_61(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].atan_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_62(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atan_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atan_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_63(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atanh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ef[i].atanh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_64(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.atanh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::atanh_rational_prec_round_ref(&p.h[i], s, RoundingMode::Nearest) });
}

fn run_65(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_float", p, |i: usize| { p.e[i].partial_cmp_float(&p.y[i]) });
}

fn run_66(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_abs", p, |i: usize| { p.e[i].partial_cmp_abs(&p.e2[i]) });
}

fn run_67(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.eq_abs", p, |i: usize| { p.e[i].eq_abs(&p.e2[i]) });
}

fn run_68(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.total_cmp", p, |i: usize| { p.e[i].total_cmp(&p.e2[i]) });
}

fn run_69(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp", p, |i: usize| { p.e[i].partial_cmp(&p.e2[i]) });
}

fn run_70(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.eq", p, |i: usize| { p.e[i].eq(&p.e2[i]) });
}

fn run_71(o: Plan<'_>, p: &Pool) {
    time(o, "ComparableBigExponentFloat.eq", p, |i: usize| { ComparableBigExponentFloat(p.e[i].clone()) == ComparableBigExponentFloat(p.e2[i].clone()) });
}

fn run_72(o: Plan<'_>, p: &Pool) {
    time(o, "ComparableBigExponentFloat.partial_cmp", p, |i: usize| { ComparableBigExponentFloat(p.e[i].clone()).partial_cmp(&ComparableBigExponentFloat(p.e2[i].clone())) });
}

fn run_73(o: Plan<'_>, p: &Pool) {
    time(o, "ComparableBigExponentFloat.cmp", p, |i: usize| { ComparableBigExponentFloat(p.e[i].clone()).cmp(&ComparableBigExponentFloat(p.e2[i].clone())) });
}

fn run_74(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_natural", p, |i: usize| { p.en[i].partial_cmp_natural(&p.a[i]) });
}

fn run_75(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_integer", p, |i: usize| { p.en[i].partial_cmp_integer(&p.ia[i]) });
}

fn run_76(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_rational", p, |i: usize| { p.e[i].partial_cmp_rational(&p.px[i]) });
}

fn run_77(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_u64", p, |i: usize| { p.e[i].partial_cmp_u64(3) });
}

fn run_78(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_i64", p, |i: usize| { p.e[i].partial_cmp_i64(-3i64) });
}

fn run_79(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_u128", p, |i: usize| { p.e[i].partial_cmp_u128(3) });
}

fn run_80(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_i128", p, |i: usize| { p.e[i].partial_cmp_i128(-3) });
}

fn run_81(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_f64", p, |i: usize| { p.e[i].partial_cmp_f64(p.fd[i]) });
}

fn run_82(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.partial_cmp_f32", p, |i: usize| { p.e[i].partial_cmp_f32(p.ff[i]) });
}

fn run_83(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::pi_prec_round(s, RoundingMode::Nearest) });
}

fn run_84(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_2", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::ln_2_prec_round(s, RoundingMode::Nearest) });
}

fn run_85(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_natural", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_natural_prec_round(p.a[i].clone(), s, RoundingMode::Nearest) });
}

fn run_86(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_integer", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_integer_prec_round(p.j[i].clone(), s, RoundingMode::Nearest) });
}

fn run_87(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_rational_prec_round(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_88(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_float_prec", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; BigExponentFloat::from_float_prec_round_ref(&p.e[i], hs, RoundingMode::Nearest) });
}

fn run_89(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.set", p, |i: usize| { let s = if s < 4 { 4 } else { s }; let hs = s / 2; { let mut r = p.e[i].clone(); let o = r.set_prec_round(hs, RoundingMode::Nearest); (o, r) } });
}

fn run_90(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cos_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_91(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cos_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_92(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cos_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_93(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cos_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_94(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cos_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_95(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cos_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cos_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_96(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cosh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cosh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_97(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cosh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cosh_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_98(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cot_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_99(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cot_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_100(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cot_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_101(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cot_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_102(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].cot_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_103(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.cot_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::cot_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_104(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.coth", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].coth_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_105(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.coth_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::coth_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_106(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.csc", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].csc_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_107(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.csc_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::csc_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_108(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.csc_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].csc_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_109(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.csc_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::csc_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_110(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.csc_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].csc_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_111(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.csc_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::csc_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_112(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.csch", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].csch_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_113(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.csch_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::csch_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_114(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_decimal_string", p, |i: usize| { p.e[i].to_decimal_string() });
}

fn run_115(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_decimal_string_with_precision", p, |i: usize| { p.e[i].to_decimal_string_with_precision() });
}

fn run_116(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_shortest_string", p, |i: usize| { p.e[i].to_shortest_string() });
}

fn run_117(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_shortest_string_with_precision", p, |i: usize| { p.e[i].to_shortest_string_with_precision() });
}

fn run_118(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_decimal_string", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_decimal_string_prec_round(&p.sx[i], s, RoundingMode::Nearest) });
}

fn run_119(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.fmt", p, |i: usize| { format!("{}", p.e[i]) });
}

fn run_120(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_str", p, |i: usize| { BigExponentFloat::from_str(&p.sx[i]) });
}

fn run_121(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.div", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].div_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_122(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.div_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.ey[i].div_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_123(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.rational_div_float", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::rational_div_big_exponent_float_prec_round_ref_ref(&p.p[i], &p.e[i], s, RoundingMode::Nearest) });
}

fn run_124(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].exp_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_125(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::exp_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_126(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_x_minus_1", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].exp_x_minus_1_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_127(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.exp_x_minus_1_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::exp_x_minus_1_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_128(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.fractional_part", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].fractional_part_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_129(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.integer_and_fractional_parts", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].integer_and_fractional_parts_prec_round_ref(s, s, RoundingMode::Nearest) });
}

fn run_130(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_hex_string", p, |i: usize| { p.e[i].to_hex_string() });
}

fn run_131(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_hex_string_upper", p, |i: usize| { p.e[i].to_hex_string_upper() });
}

fn run_132(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_hex_string", p, |i: usize| { BigExponentFloat::from_hex_string(&p.hx[i]) });
}

fn run_133(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_f64", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_f64_prec_round(p.fd[i], s, RoundingMode::Nearest) });
}

fn run_134(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.from_f32", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::from_f32_prec_round(p.ff[i], s, RoundingMode::Nearest) });
}

fn run_135(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_f64", p, |i: usize| { p.e[i].to_f64_round(RoundingMode::Nearest) });
}

fn run_136(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_f32", p, |i: usize| { p.e[i].to_f32_round(RoundingMode::Nearest) });
}

fn run_137(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.nan", p, |i: usize| { BigExponentFloat::nan() });
}

fn run_138(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.infinity", p, |i: usize| { BigExponentFloat::infinity() });
}

fn run_139(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.negative_infinity", p, |i: usize| { BigExponentFloat::negative_infinity() });
}

fn run_140(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.zero", p, |i: usize| { BigExponentFloat::zero() });
}

fn run_141(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.one", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::one_prec(s) });
}

fn run_142(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_nan", p, |i: usize| { p.e[i].is_nan() });
}

fn run_143(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_infinite", p, |i: usize| { p.e[i].is_infinite() });
}

fn run_144(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_zero", p, |i: usize| { p.e[i].is_zero() });
}

fn run_145(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_finite", p, |i: usize| { p.e[i].is_finite() });
}

fn run_146(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.get_prec", p, |i: usize| { p.e[i].get_prec() });
}

fn run_147(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.get_exponent", p, |i: usize| { p.e[i].get_exponent() });
}

fn run_148(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.abs", p, |i: usize| { p.e[i].clone().abs() });
}

fn run_149(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.clone", p, |i: usize| { p.e[i].clone() });
}

fn run_150(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.neg", p, |i: usize| { p.e[i].clone().neg() });
}

fn run_151(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].ln_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_152(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_1_plus_x", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].ln_1_plus_x_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_153(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_1_plus_x_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::ln_1_plus_x_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_154(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.ln_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::ln_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_155(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_10_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_156(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_10_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_157(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_1_plus_x", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_10_1_plus_x_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_158(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_10_1_plus_x_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_10_1_plus_x_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_159(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_1_plus_x", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_1_plus_x_prec_round_ref(7, s, RoundingMode::Nearest) });
}

fn run_160(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_1_plus_x_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_1_plus_x_rational_prec_round_ref(&p.p[i], 7, s, RoundingMode::Nearest) });
}

fn run_161(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_2_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_162(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_2_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_163(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_1_plus_x", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_2_1_plus_x_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_164(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_2_1_plus_x_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_2_1_plus_x_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_165(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_prec_round_ref(7, s, RoundingMode::Nearest) });
}

fn run_166(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_rational_prec_round_ref(&p.p[i], 7, s, RoundingMode::Nearest) });
}

fn run_167(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_power_of_2", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_power_of_2_prec_round_ref(3, s, RoundingMode::Nearest) });
}

fn run_168(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_power_of_2_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_power_of_2_rational_prec_round_ref(&p.p[i], 3, s, RoundingMode::Nearest) });
}

fn run_169(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_power_of_2_1_plus_x", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].log_base_power_of_2_1_plus_x_prec_round_ref(3, s, RoundingMode::Nearest) });
}

fn run_170(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.log_base_power_of_2_1_plus_x_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::log_base_power_of_2_1_plus_x_rational_prec_round_ref(&p.p[i], 3, s, RoundingMode::Nearest) });
}

fn run_171(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.max", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].max_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_172(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.min", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].min_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_173(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.max_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].max_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_174(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.min_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].min_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_175(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_176(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_add_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_add_mul_prec_round_ref_ref_ref_ref(&p.ey[i], &p.ez[i], &p.ew[i], s, RoundingMode::Nearest) });
}

fn run_177(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_add_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_add_mul_rational_prec_round_ref_ref_ref_ref(&p.ey[i], &p.ez[i], &p.p[i], s, RoundingMode::Nearest) });
}

fn run_178(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_179(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.rational_mul_float", p, |i: usize| { (&p.p[i]).mul(&p.e[i]) });
}

fn run_180(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_sub_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_sub_mul_prec_round_ref_ref_ref_ref(&p.ey[i], &p.ez[i], &p.ew[i], s, RoundingMode::Nearest) });
}

fn run_181(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.mul_sub_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].mul_sub_mul_rational_prec_round_ref_ref_ref_ref(&p.ey[i], &p.ez[i], &p.p[i], s, RoundingMode::Nearest) });
}

fn run_182(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.pow", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].pow_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_183(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.pow_integer", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].pow_integer_prec_round_ref_ref(&p.l[i], s, RoundingMode::Nearest) });
}

fn run_184(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.unsigned_pow_unsigned", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::unsigned_pow_unsigned_prec_round(7, 1000, s, RoundingMode::Nearest) });
}

fn run_185(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.unsigned_pow", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::unsigned_pow_prec_round_ref(7, &p.e[i], s, RoundingMode::Nearest) });
}

fn run_186(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.unsigned_pow_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::unsigned_pow_rational_prec_round_ref(7, &p.p[i], s, RoundingMode::Nearest) });
}

fn run_187(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.rational_pow_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::rational_pow_rational_prec_round_ref(&p.p[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_188(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.rational_pow", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::rational_pow_prec_round_ref_ref(&p.p[i], &p.e[i], s, RoundingMode::Nearest) });
}

fn run_189(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.pow_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].pow_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_190(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.pow_u", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].pow_u_prec_round_ref(1000, s, RoundingMode::Nearest) });
}

fn run_191(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.pow_s", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].pow_s_prec_round_ref(-1000i64, s, RoundingMode::Nearest) });
}

fn run_192(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.power_of_10_of_float", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::power_of_10_of_big_exponent_float_prec_round_ref(&p.e[i], s, RoundingMode::Nearest) });
}

fn run_193(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.power_of_10_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::power_of_10_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_194(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.power_of_10_x_minus_1", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].power_of_10_x_minus_1_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_195(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.power_of_10_x_minus_1_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::power_of_10_x_minus_1_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_196(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.power_of_2", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::power_of_2_prec(Integer::from(-5i64), s) });
}

fn run_197(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.two", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::two_prec(s) });
}

fn run_198(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.one_half", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::one_half_prec(s) });
}

fn run_199(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.negative_one", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::negative_one_prec(s) });
}

fn run_200(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.get_min_prec", p, |i: usize| { p.e[i].get_min_prec() });
}

fn run_201(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.significand", p, |i: usize| { p.e[i].significand_ref().is_some() });
}

fn run_202(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_significand", p, |i: usize| { p.e[i].to_significand() });
}

fn run_203(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.into_significand", p, |i: usize| { p.e[i].clone().into_significand() });
}

fn run_204(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_power_of_2", p, |i: usize| { p.e[i].is_power_of_2() });
}

fn run_205(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.power_of_2", p, |i: usize| { BigExponentFloat::power_of_2(-5i64) });
}

fn run_206(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.power_of_2_of_float", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::power_of_2_of_big_exponent_float_prec_round_ref(&p.e[i], s, RoundingMode::Nearest) });
}

fn run_207(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.power_of_2_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::power_of_2_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_208(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.power_of_2_x_minus_1", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].power_of_2_x_minus_1_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_209(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.power_of_2_x_minus_1_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::power_of_2_x_minus_1_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_210(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.powr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].powr_prec_round_ref_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_211(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.reciprocal", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].reciprocal_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_212(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.reciprocal_sqrt", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].reciprocal_sqrt_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_213(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sec", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sec_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_214(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sec_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sec_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_215(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sec_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sec_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_216(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sec_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sec_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_217(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sec_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sec_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_218(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sec_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sec_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_219(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sech", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sech_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_220(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sech_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sech_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_221(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sin", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sin_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_222(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sin_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sin_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_223(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sin_cos", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sin_cos_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_224(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sin_cos_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sin_cos_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_225(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sin_cos_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sin_cos_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_226(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sin_cos_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sin_cos_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_227(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sin_cos_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sin_cos_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_228(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sin_cos_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sin_cos_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_229(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sin_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sin_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_230(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sin_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sin_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_231(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sin_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sin_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_232(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sin_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sin_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_233(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sinh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sinh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_234(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sinh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sinh_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_235(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sinh_cosh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sinh_cosh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_236(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sinh_cosh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sinh_cosh_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_237(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sqrt", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sqrt_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_238(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sqrt_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::sqrt_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_239(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.reciprocal_sqrt_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::reciprocal_sqrt_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_240(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.square", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].square_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_241(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_mul", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_mul_prec_round_ref_ref_ref(&p.ey[i], &p.ez[i], s, RoundingMode::Nearest) });
}

fn run_242(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_mul_rational_prec_round_ref_ref_ref(&p.ey[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_243(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.tan", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].tan_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_244(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.tan_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::tan_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_245(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.tan_pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].tan_pi_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_246(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.tan_pi_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::tan_pi_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_247(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.tan_with_period", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].tan_with_period_prec_round_ref(360, s, RoundingMode::Nearest) });
}

fn run_248(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.tan_with_period_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::tan_with_period_rational_prec_round_ref(&p.p[i], 360, s, RoundingMode::Nearest) });
}

fn run_249(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.tanh", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].tanh_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_250(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.tanh_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::tanh_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_251(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_integer", p, |i: usize| { guards::big_to_integer(&p.et[i]) });
}

fn run_252(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_natural", p, |i: usize| { guards::big_to_natural(&p.et[i]) });
}

fn run_253(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer_then", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].round_to_integer_then_prec_round_ref(RoundingMode::Nearest, s, RoundingMode::Nearest) });
}

fn run_254(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer_ties_away_then", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].round_to_integer_ties_away_then_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_255(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.is_integer", p, |i: usize| { p.et[i].is_integer() });
}

fn run_256(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].round_to_integer_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_257(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer_ties_away", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].round_to_integer_ties_away_prec_ref(s) });
}

fn run_258(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.shl", p, |i: usize| { p.e[i].clone() << 37u64 });
}

fn run_259(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.shr", p, |i: usize| { p.e[i].clone() >> 37u64 });
}

fn run_260(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.shl_i64", p, |i: usize| { p.e[i].clone() << -37i64 });
}

fn run_261(o: Plan<'_>, p: &Pool) {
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
    run_106(o, p);
    run_107(o, p);
    run_108(o, p);
    run_109(o, p);
    run_110(o, p);
    run_111(o, p);
    run_112(o, p);
    run_113(o, p);
    run_114(o, p);
    run_115(o, p);
    run_116(o, p);
    run_117(o, p);
    run_118(o, p);
    run_119(o, p);
    run_120(o, p);
    run_121(o, p);
    run_122(o, p);
    run_123(o, p);
    run_124(o, p);
    run_125(o, p);
    run_126(o, p);
    run_127(o, p);
    run_128(o, p);
    run_129(o, p);
    run_130(o, p);
    run_131(o, p);
    run_132(o, p);
    run_133(o, p);
    run_134(o, p);
    run_135(o, p);
    run_136(o, p);
    run_137(o, p);
    run_138(o, p);
    run_139(o, p);
    run_140(o, p);
    run_141(o, p);
    run_142(o, p);
    run_143(o, p);
    run_144(o, p);
    run_145(o, p);
    run_146(o, p);
    run_147(o, p);
    run_148(o, p);
    run_149(o, p);
    run_150(o, p);
    run_151(o, p);
    run_152(o, p);
    run_153(o, p);
    run_154(o, p);
    run_155(o, p);
    run_156(o, p);
    run_157(o, p);
    run_158(o, p);
    run_159(o, p);
    run_160(o, p);
    run_161(o, p);
    run_162(o, p);
    run_163(o, p);
    run_164(o, p);
    run_165(o, p);
    run_166(o, p);
    run_167(o, p);
    run_168(o, p);
    run_169(o, p);
    run_170(o, p);
    run_171(o, p);
    run_172(o, p);
    run_173(o, p);
    run_174(o, p);
    run_175(o, p);
    run_176(o, p);
    run_177(o, p);
    run_178(o, p);
    run_179(o, p);
    run_180(o, p);
    run_181(o, p);
    run_182(o, p);
    run_183(o, p);
    run_184(o, p);
    run_185(o, p);
    run_186(o, p);
    run_187(o, p);
    run_188(o, p);
    run_189(o, p);
    run_190(o, p);
    run_191(o, p);
    run_192(o, p);
    run_193(o, p);
    run_194(o, p);
    run_195(o, p);
    run_196(o, p);
    run_197(o, p);
    run_198(o, p);
    run_199(o, p);
    run_200(o, p);
    run_201(o, p);
    run_202(o, p);
    run_203(o, p);
    run_204(o, p);
    run_205(o, p);
    run_206(o, p);
    run_207(o, p);
    run_208(o, p);
    run_209(o, p);
    run_210(o, p);
    run_211(o, p);
    run_212(o, p);
    run_213(o, p);
    run_214(o, p);
    run_215(o, p);
    run_216(o, p);
    run_217(o, p);
    run_218(o, p);
    run_219(o, p);
    run_220(o, p);
    run_221(o, p);
    run_222(o, p);
    run_223(o, p);
    run_224(o, p);
    run_225(o, p);
    run_226(o, p);
    run_227(o, p);
    run_228(o, p);
    run_229(o, p);
    run_230(o, p);
    run_231(o, p);
    run_232(o, p);
    run_233(o, p);
    run_234(o, p);
    run_235(o, p);
    run_236(o, p);
    run_237(o, p);
    run_238(o, p);
    run_239(o, p);
    run_240(o, p);
    run_241(o, p);
    run_242(o, p);
    run_243(o, p);
    run_244(o, p);
    run_245(o, p);
    run_246(o, p);
    run_247(o, p);
    run_248(o, p);
    run_249(o, p);
    run_250(o, p);
    run_251(o, p);
    run_252(o, p);
    run_253(o, p);
    run_254(o, p);
    run_255(o, p);
    run_256(o, p);
    run_257(o, p);
    run_258(o, p);
    run_259(o, p);
    run_260(o, p);
    run_261(o, p);
}

fn main() {
    main_with(false, run);
}
