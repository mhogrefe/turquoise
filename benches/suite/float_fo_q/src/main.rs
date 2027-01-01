// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `float_fo_q`.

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
    time(o, "Float.from_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::from_rational_prec_round(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.ln_1_plus_x_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::ln_1_plus_x_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.ln_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::ln_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_10_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::log_base_10_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_10_1_plus_x_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::log_base_10_1_plus_x_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_1_plus_x_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::log_base_1_plus_x_rational_prec_round_ref(&p.p[i], 7, s, RoundingMode::Nearest) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_2_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::log_base_2_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_2_1_plus_x_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::log_base_2_1_plus_x_rational_prec_round_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::log_base_rational_prec_round_ref(&p.p[i], 7, s, RoundingMode::Nearest) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_power_of_2_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::log_base_power_of_2_rational_prec_round_ref(&p.p[i], 3, s, RoundingMode::Nearest) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.log_base_power_of_2_1_plus_x_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::log_base_power_of_2_1_plus_x_rational_prec_round_ref(&p.p[i], 3, s, RoundingMode::Nearest) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.max_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].max_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.min_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].min_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.mul_add_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].mul_add_mul_rational_prec_round_ref_ref_ref_ref(&p.y[i], &p.z[i], &p.p[i], s, RoundingMode::Nearest) });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].mul_rational_prec_round_ref_ref(&p.p[i], s, RoundingMode::Nearest) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.mul_sub_mul_rational", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].mul_sub_mul_rational_prec_round_ref_ref_ref_ref(&p.y[i], &p.z[i], &p.p[i], s, RoundingMode::Nearest) });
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
}

fn main() {
    main_with(false, run);
}
