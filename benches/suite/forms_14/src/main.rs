// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `forms_14`.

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
    time(o, "Float.to_integer_ref:r", p, |i: usize| { p.t[i].to_integer_ref() });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_integer_round:v", p, |i: usize| { { let r = p.t[i].clone(); if !r.is_finite() { panic!(); } r.to_integer_round(RoundingMode::Nearest) } });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_integer:v", p, |i: usize| { p.t[i].clone().to_integer() });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_natural_ref:r", p, |i: usize| { p.t[i].to_natural_ref() });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_natural_round:v", p, |i: usize| { { let r = p.t[i].clone(); if !r.is_finite() || r.is_sign_negative() { panic!(); } r.to_natural_round(RoundingMode::Nearest) } });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    time(o, "Float.to_natural:v", p, |i: usize| { p.t[i].clone().to_natural() });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_then_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].clone().round_to_integer_then_prec_round(RoundingMode::Nearest, s, RoundingMode::Nearest) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_ties_away_then_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].clone().round_to_integer_ties_away_then_prec_round(s, RoundingMode::Nearest) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].clone().round_to_integer_prec_round(s, RoundingMode::Nearest) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].clone().round_to_integer_prec(s) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].round_to_integer_prec_ref(s) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    time(o, "Float.round_to_integer_round:v", p, |i: usize| { p.t[i].clone().round_to_integer_round(RoundingMode::Nearest) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    time(o, "Float.round_to_integer_round_ref:r", p, |i: usize| { p.t[i].round_to_integer_round_ref(RoundingMode::Nearest) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    time(o, "Float.round_to_integer:v", p, |i: usize| { p.t[i].clone().round_to_integer() });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    time(o, "Float.round_to_integer_ref:r", p, |i: usize| { p.t[i].round_to_integer_ref() });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.round_to_integer_ties_away_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.t[i].clone().round_to_integer_ties_away_prec(s) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    time(o, "Float.round_to_integer_ties_away_ref:r", p, |i: usize| { p.t[i].round_to_integer_ties_away_ref() });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    time(o, "Float.round_to_integer_ties_away:v", p, |i: usize| { p.t[i].clone().round_to_integer_ties_away() });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_natural:v", p, |i: usize| { BigExponentFloat::from_natural(p.a[i].clone()) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_integer:v", p, |i: usize| { BigExponentFloat::from_integer(p.j[i].clone()) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_decimal_string:r", p, |i: usize| { BigExponentFloat::from_decimal_string(&p.sx[i]) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_f64:v", p, |i: usize| { BigExponentFloat::from_f64(p.fd[i]) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.from_f32:v", p, |i: usize| { BigExponentFloat::from_f32(p.ff[i]) });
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
}

fn main() {
    main_with(false, run);
}
