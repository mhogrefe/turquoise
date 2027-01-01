// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `float_pr`.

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
    time(o, "Float.partial_cmp", p, |i: usize| { p.x[i].partial_cmp(&p.x2[i]) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    time(o, "Float.partial_cmp_abs", p, |i: usize| { p.x[i].partial_cmp_abs(&p.x2[i]) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    time(o, "ComparableFloat.partial_cmp", p, |i: usize| { ComparableFloat(p.x[i].clone()).partial_cmp(&ComparableFloat(p.x2[i].clone())) });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    time(o, "Float.partial_cmp_natural", p, |i: usize| { p.n[i].partial_cmp_natural(&p.a[i]) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    time(o, "Float.partial_cmp_integer", p, |i: usize| { p.n[i].partial_cmp_integer(&p.ia[i]) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    time(o, "Float.partial_cmp_u64", p, |i: usize| { p.x[i].partial_cmp_u64(3) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    time(o, "Float.partial_cmp_i64", p, |i: usize| { p.x[i].partial_cmp_i64(-3i64) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    time(o, "Float.partial_cmp_u128", p, |i: usize| { p.x[i].partial_cmp_u128(3) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    time(o, "Float.partial_cmp_i128", p, |i: usize| { p.x[i].partial_cmp_i128(-3) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    time(o, "Float.partial_cmp_f64", p, |i: usize| { p.x[i].partial_cmp_f64(p.fd[i]) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    time(o, "Float.partial_cmp_f32", p, |i: usize| { p.x[i].partial_cmp_f32(p.ff[i]) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.pi", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::pi_prec_round(s, RoundingMode::Nearest) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.pow", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].pow_prec_round_ref_ref(&p.y[i], s, RoundingMode::Nearest) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.pow_integer", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].pow_integer_prec_round_ref_ref(&p.l[i], s, RoundingMode::Nearest) });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.pow_u", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].pow_u_prec_round_ref(1000, s, RoundingMode::Nearest) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.pow_s", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].pow_s_prec_round_ref(-1000i64, s, RoundingMode::Nearest) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.power_of_10_of_float", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::power_of_10_of_float_prec_round_ref(&p.x[i], s, RoundingMode::Nearest) });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.power_of_10_x_minus_1", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].power_of_10_x_minus_1_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.power_of_2", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::power_of_2_prec_round(-5i64, s, RoundingMode::Nearest) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.power_of_2_of_float", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::power_of_2_of_float_prec_round_ref(&p.x[i], s, RoundingMode::Nearest) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.power_of_2_x_minus_1", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].power_of_2_x_minus_1_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.powr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].powr_prec_round_ref_ref(&p.y[i], s, RoundingMode::Nearest) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.reciprocal", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].reciprocal_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.reciprocal_sqrt", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].reciprocal_sqrt_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_then", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].round_to_integer_then_prec_round_ref(RoundingMode::Nearest, s, RoundingMode::Nearest) });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_ties_away_then", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].round_to_integer_ties_away_then_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].round_to_integer_prec_round_ref(s, RoundingMode::Nearest) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_ties_away", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].round_to_integer_ties_away_prec_ref(s) });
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
}

fn main() {
    main_with(false, run);
}
