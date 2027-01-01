// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `forms_27`.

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
    time(o, "BigExponentFloat.tanh_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.tanh_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.tanh:v", p, |i: usize| { p.e[i].clone().tanh() });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.tanh:r", p, |i: usize| { (&p.e[i]).tanh() });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.tanh_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.tanh_assign(); (o, r) } });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.tanh_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::tanh_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.tanh_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::tanh_rational_prec_ref(&p.p[i], s) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.tanh_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::tanh_rational_prec(p.p[i].clone(), s) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_integer_ref:r", p, |i: usize| { p.et[i].to_integer_ref() });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_integer_round:v", p, |i: usize| { { let r = p.t[i].clone(); if !r.is_finite() { panic!(); } r.to_integer_round(RoundingMode::Nearest) } });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_integer:v", p, |i: usize| { p.et[i].clone().to_integer() });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_natural_ref:r", p, |i: usize| { p.et[i].to_natural_ref() });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_natural_round:v", p, |i: usize| { { let r = p.t[i].clone(); if !r.is_finite() || r.is_sign_negative() { panic!(); } r.to_natural_round(RoundingMode::Nearest) } });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.to_natural:v", p, |i: usize| { p.et[i].clone().to_natural() });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer_then_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].clone().round_to_integer_then_prec_round(RoundingMode::Nearest, s, RoundingMode::Nearest) });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer_ties_away_then_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].clone().round_to_integer_ties_away_then_prec_round(s, RoundingMode::Nearest) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].clone().round_to_integer_prec_round(s, RoundingMode::Nearest) });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].clone().round_to_integer_prec(s) });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].round_to_integer_prec_ref(s) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.round_to_integer_round:v", p, |i: usize| { p.et[i].clone().round_to_integer_round(RoundingMode::Nearest) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.round_to_integer_round_ref:r", p, |i: usize| { p.et[i].round_to_integer_round_ref(RoundingMode::Nearest) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.round_to_integer:v", p, |i: usize| { p.et[i].clone().round_to_integer() });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.round_to_integer_ref:r", p, |i: usize| { p.et[i].round_to_integer_ref() });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.round_to_integer_ties_away_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.et[i].clone().round_to_integer_ties_away_prec(s) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.round_to_integer_ties_away_ref:r", p, |i: usize| { p.et[i].round_to_integer_ties_away_ref() });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.round_to_integer_ties_away:v", p, |i: usize| { p.et[i].clone().round_to_integer_ties_away() });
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
}

fn main() {
    main_with(false, run);
}
