// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `forms_15`.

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
    time(o, "BigExponentFloat.acsc_pi_round:v", p, |i: usize| { p.e[i].clone().acsc_pi_round(RoundingMode::Nearest) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsc_pi_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.acsc_pi_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsc_pi:v", p, |i: usize| { p.e[i].clone().acsc_pi() });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsc_pi_ref:r", p, |i: usize| { p.e[i].acsc_pi_ref() });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsc_pi_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.acsc_pi_assign(); (o, r) } });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_pi_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsc_pi_rational_prec_round(p.g[i].clone(), s, RoundingMode::Nearest) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_pi_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsc_pi_rational_prec_ref(&p.g[i], s) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_pi_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsc_pi_rational_prec(p.g[i].clone(), s) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_with_period_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].acsc_with_period_prec_ref(360, s) });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsc_with_period_round_ref:r", p, |i: usize| { p.e[i].acsc_with_period_round_ref(360, RoundingMode::Nearest) });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_with_period_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().acsc_with_period_prec_round(360, s, RoundingMode::Nearest) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_with_period_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.acsc_with_period_prec_round_assign(360, s, RoundingMode::Nearest); (o, r) } });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_with_period_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().acsc_with_period_prec(360, s) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_with_period_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.acsc_with_period_prec_assign(360, s); (o, r) } });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsc_with_period_round:v", p, |i: usize| { p.e[i].clone().acsc_with_period_round(360, RoundingMode::Nearest) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsc_with_period_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.acsc_with_period_round_assign(360, RoundingMode::Nearest); (o, r) } });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsc_with_period:v", p, |i: usize| { p.e[i].clone().acsc_with_period(360) });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsc_with_period_ref:r", p, |i: usize| { p.e[i].acsc_with_period_ref(360) });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsc_with_period_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.acsc_with_period_assign(360); (o, r) } });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_with_period_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsc_with_period_rational_prec_round(p.g[i].clone(), 360, s, RoundingMode::Nearest) });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_with_period_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsc_with_period_rational_prec_ref(&p.g[i], 360, s) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsc_with_period_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsc_with_period_rational_prec(p.g[i].clone(), 360, s) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsch_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].acsch_prec_ref(s) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsch_round_ref:r", p, |i: usize| { p.e[i].acsch_round_ref(RoundingMode::Nearest) });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsch_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().acsch_prec_round(s, RoundingMode::Nearest) });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsch_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.acsch_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsch_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().acsch_prec(s) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsch_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.acsch_prec_assign(s); (o, r) } });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsch_round:v", p, |i: usize| { p.e[i].clone().acsch_round(RoundingMode::Nearest) });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsch_round_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.acsch_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsch:v", p, |i: usize| { p.e[i].clone().acsch() });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsch:r", p, |i: usize| { (&p.e[i]).acsch() });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.acsch_assign:r", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.acsch_assign(); (o, r) } });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsch_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsch_rational_prec_round(p.p[i].clone(), s, RoundingMode::Nearest) });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsch_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsch_rational_prec_ref(&p.p[i], s) });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.acsch_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; BigExponentFloat::acsch_rational_prec(p.p[i].clone(), s) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_ref_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_prec_ref_ref(&p.ey[i], s) });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_round_ref_ref:rr", p, |i: usize| { p.e[i].add_round_ref_ref(&p.ey[i], RoundingMode::Nearest) });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_round:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_prec_round(p.ey[i].clone(), s, RoundingMode::Nearest) });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_round_val_ref:vr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_prec_round_val_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_round_ref_val:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_prec_round_ref_val(p.ey[i].clone(), s, RoundingMode::Nearest) });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_round_assign:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_prec_round_assign(p.ey[i].clone(), s, RoundingMode::Nearest); (o, r) } });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_round_assign_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_prec_round_assign_ref(&p.ey[i], s, RoundingMode::Nearest); (o, r) } });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_prec(p.ey[i].clone(), s) });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_val_ref:vr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_prec_val_ref(&p.ey[i], s) });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_ref_val:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_prec_ref_val(p.ey[i].clone(), s) });
}

fn run_46(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_assign:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_prec_assign(p.ey[i].clone(), s); (o, r) } });
}

fn run_47(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_prec_assign_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_prec_assign_ref(&p.ey[i], s); (o, r) } });
}

fn run_48(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_round:vv", p, |i: usize| { p.e[i].clone().add_round(p.ey[i].clone(), RoundingMode::Nearest) });
}

fn run_49(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_round_val_ref:vr", p, |i: usize| { p.e[i].clone().add_round_val_ref(&p.ey[i], RoundingMode::Nearest) });
}

fn run_50(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_round_ref_val:rv", p, |i: usize| { p.e[i].add_round_ref_val(p.ey[i].clone(), RoundingMode::Nearest) });
}

fn run_51(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_round_assign:rv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_round_assign(p.ey[i].clone(), RoundingMode::Nearest); (o, r) } });
}

fn run_52(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_round_assign_ref:rr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_round_assign_ref(&p.ey[i], RoundingMode::Nearest); (o, r) } });
}

fn run_53(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add:vv", p, |i: usize| { p.e[i].clone().add(p.ey[i].clone()) });
}

fn run_54(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add:vr", p, |i: usize| { p.e[i].clone().add(&p.ey[i]) });
}

fn run_55(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add:rv", p, |i: usize| { (&p.e[i]).add(p.ey[i].clone()) });
}

fn run_56(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add:rr", p, |i: usize| { (&p.e[i]).add(&p.ey[i]) });
}

fn run_57(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_assign:rv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_assign(p.ey[i].clone()); (o, r) } });
}

fn run_58(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_assign:rr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_assign(&p.ey[i]); (o, r) } });
}

fn run_59(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_ref_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_prec_ref_ref(&p.ey[i], s) });
}

fn run_60(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_round_ref_ref:rr", p, |i: usize| { p.e[i].sub_round_ref_ref(&p.ey[i], RoundingMode::Nearest) });
}

fn run_61(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_round:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().sub_prec_round(p.ey[i].clone(), s, RoundingMode::Nearest) });
}

fn run_62(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_round_val_ref:vr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().sub_prec_round_val_ref(&p.ey[i], s, RoundingMode::Nearest) });
}

fn run_63(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_round_ref_val:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_prec_round_ref_val(p.ey[i].clone(), s, RoundingMode::Nearest) });
}

fn run_64(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_round_assign:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.sub_prec_round_assign(p.ey[i].clone(), s, RoundingMode::Nearest); (o, r) } });
}

fn run_65(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_round_assign_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.sub_prec_round_assign_ref(&p.ey[i], s, RoundingMode::Nearest); (o, r) } });
}

fn run_66(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec:vv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().sub_prec(p.ey[i].clone(), s) });
}

fn run_67(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_val_ref:vr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().sub_prec_val_ref(&p.ey[i], s) });
}

fn run_68(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_ref_val:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].sub_prec_ref_val(p.ey[i].clone(), s) });
}

fn run_69(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_assign:rv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.sub_prec_assign(p.ey[i].clone(), s); (o, r) } });
}

fn run_70(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.sub_prec_assign_ref:rr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.sub_prec_assign_ref(&p.ey[i], s); (o, r) } });
}

fn run_71(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_round:vv", p, |i: usize| { p.e[i].clone().sub_round(p.ey[i].clone(), RoundingMode::Nearest) });
}

fn run_72(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_round_val_ref:vr", p, |i: usize| { p.e[i].clone().sub_round_val_ref(&p.ey[i], RoundingMode::Nearest) });
}

fn run_73(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_round_ref_val:rv", p, |i: usize| { p.e[i].sub_round_ref_val(p.ey[i].clone(), RoundingMode::Nearest) });
}

fn run_74(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_round_assign:rv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.sub_round_assign(p.ey[i].clone(), RoundingMode::Nearest); (o, r) } });
}

fn run_75(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_round_assign_ref:rr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.sub_round_assign_ref(&p.ey[i], RoundingMode::Nearest); (o, r) } });
}

fn run_76(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub:vv", p, |i: usize| { p.e[i].clone().sub(p.ey[i].clone()) });
}

fn run_77(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub:vr", p, |i: usize| { p.e[i].clone().sub(&p.ey[i]) });
}

fn run_78(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub:rv", p, |i: usize| { (&p.e[i]).sub(p.ey[i].clone()) });
}

fn run_79(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub:rr", p, |i: usize| { (&p.e[i]).sub(&p.ey[i]) });
}

fn run_80(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.sub_assign:rv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.sub_assign(p.ey[i].clone()); (o, r) } });
}

fn run_81(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_round:vvv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_prec_round(p.ey[i].clone(), p.ez[i].clone(), s, RoundingMode::Nearest) });
}

fn run_82(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_round_val_val_ref:vvr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_prec_round_val_val_ref(p.ey[i].clone(), &p.ez[i], s, RoundingMode::Nearest) });
}

fn run_83(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_round_val_ref_val:vrv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_prec_round_val_ref_val(&p.ey[i], p.ez[i].clone(), s, RoundingMode::Nearest) });
}

fn run_84(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_round_val_ref_ref:vrr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_prec_round_val_ref_ref(&p.ey[i], &p.ez[i], s, RoundingMode::Nearest) });
}

fn run_85(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_round_ref_val_val:rvv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_prec_round_ref_val_val(p.ey[i].clone(), p.ez[i].clone(), s, RoundingMode::Nearest) });
}

fn run_86(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_round_ref_val_ref:rvr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_prec_round_ref_val_ref(p.ey[i].clone(), &p.ez[i], s, RoundingMode::Nearest) });
}

fn run_87(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_round_ref_ref_val:rrv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_prec_round_ref_ref_val(&p.ey[i], p.ez[i].clone(), s, RoundingMode::Nearest) });
}

fn run_88(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_round_assign:rvv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_prec_round_assign(p.ey[i].clone(), p.ez[i].clone(), s, RoundingMode::Nearest); (o, r) } });
}

fn run_89(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_round_assign_val_ref:rvr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_prec_round_assign_val_ref(p.ey[i].clone(), &p.ez[i], s, RoundingMode::Nearest); (o, r) } });
}

fn run_90(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_round_assign_ref_val:rrv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_prec_round_assign_ref_val(&p.ey[i], p.ez[i].clone(), s, RoundingMode::Nearest); (o, r) } });
}

fn run_91(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_round_assign_ref_ref:rrr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_prec_round_assign_ref_ref(&p.ey[i], &p.ez[i], s, RoundingMode::Nearest); (o, r) } });
}

fn run_92(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_ref_ref_ref:rrr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_prec_ref_ref_ref(&p.ey[i], &p.ez[i], s) });
}

fn run_93(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec:vvv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_prec(p.ey[i].clone(), p.ez[i].clone(), s) });
}

fn run_94(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_val_val_ref:vvr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_prec_val_val_ref(p.ey[i].clone(), &p.ez[i], s) });
}

fn run_95(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_val_ref_val:vrv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_prec_val_ref_val(&p.ey[i], p.ez[i].clone(), s) });
}

fn run_96(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_val_ref_ref:vrr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_prec_val_ref_ref(&p.ey[i], &p.ez[i], s) });
}

fn run_97(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_ref_val_val:rvv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_prec_ref_val_val(p.ey[i].clone(), p.ez[i].clone(), s) });
}

fn run_98(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_ref_val_ref:rvr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_prec_ref_val_ref(p.ey[i].clone(), &p.ez[i], s) });
}

fn run_99(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_ref_ref_val:rrv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_prec_ref_ref_val(&p.ey[i], p.ez[i].clone(), s) });
}

fn run_100(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_assign:rvv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_prec_assign(p.ey[i].clone(), p.ez[i].clone(), s); (o, r) } });
}

fn run_101(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_assign_val_ref:rvr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_prec_assign_val_ref(p.ey[i].clone(), &p.ez[i], s); (o, r) } });
}

fn run_102(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_assign_ref_val:rrv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_prec_assign_ref_val(&p.ey[i], p.ez[i].clone(), s); (o, r) } });
}

fn run_103(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_prec_assign_ref_ref:rrr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_prec_assign_ref_ref(&p.ey[i], &p.ez[i], s); (o, r) } });
}

fn run_104(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_round_ref_ref_ref:rrr", p, |i: usize| { p.e[i].add_mul_round_ref_ref_ref(&p.ey[i], &p.ez[i], RoundingMode::Nearest) });
}

fn run_105(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_round:vvv", p, |i: usize| { p.e[i].clone().add_mul_round(p.ey[i].clone(), p.ez[i].clone(), RoundingMode::Nearest) });
}

fn run_106(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_round_val_val_ref:vvr", p, |i: usize| { p.e[i].clone().add_mul_round_val_val_ref(p.ey[i].clone(), &p.ez[i], RoundingMode::Nearest) });
}

fn run_107(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_round_val_ref_val:vrv", p, |i: usize| { p.e[i].clone().add_mul_round_val_ref_val(&p.ey[i], p.ez[i].clone(), RoundingMode::Nearest) });
}

fn run_108(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_round_val_ref_ref:vrr", p, |i: usize| { p.e[i].clone().add_mul_round_val_ref_ref(&p.ey[i], &p.ez[i], RoundingMode::Nearest) });
}

fn run_109(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_round_ref_val_val:rvv", p, |i: usize| { p.e[i].add_mul_round_ref_val_val(p.ey[i].clone(), p.ez[i].clone(), RoundingMode::Nearest) });
}

fn run_110(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_round_ref_val_ref:rvr", p, |i: usize| { p.e[i].add_mul_round_ref_val_ref(p.ey[i].clone(), &p.ez[i], RoundingMode::Nearest) });
}

fn run_111(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_round_ref_ref_val:rrv", p, |i: usize| { p.e[i].add_mul_round_ref_ref_val(&p.ey[i], p.ez[i].clone(), RoundingMode::Nearest) });
}

fn run_112(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_round_assign:rvv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_mul_round_assign(p.ey[i].clone(), p.ez[i].clone(), RoundingMode::Nearest); (o, r) } });
}

fn run_113(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_round_assign_val_ref:rvr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_mul_round_assign_val_ref(p.ey[i].clone(), &p.ez[i], RoundingMode::Nearest); (o, r) } });
}

fn run_114(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_round_assign_ref_val:rrv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_mul_round_assign_ref_val(&p.ey[i], p.ez[i].clone(), RoundingMode::Nearest); (o, r) } });
}

fn run_115(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_round_assign_ref_ref:rrr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_mul_round_assign_ref_ref(&p.ey[i], &p.ez[i], RoundingMode::Nearest); (o, r) } });
}

fn run_116(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul:vvv", p, |i: usize| { p.e[i].clone().add_mul(p.ey[i].clone(), p.ez[i].clone()) });
}

fn run_117(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul:vvr", p, |i: usize| { p.e[i].clone().add_mul(p.ey[i].clone(), &p.ez[i]) });
}

fn run_118(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul:vrv", p, |i: usize| { p.e[i].clone().add_mul(&p.ey[i], p.ez[i].clone()) });
}

fn run_119(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul:vrr", p, |i: usize| { p.e[i].clone().add_mul(&p.ey[i], &p.ez[i]) });
}

fn run_120(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul:rvv", p, |i: usize| { (&p.e[i]).add_mul(p.ey[i].clone(), p.ez[i].clone()) });
}

fn run_121(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul:rvr", p, |i: usize| { (&p.e[i]).add_mul(p.ey[i].clone(), &p.ez[i]) });
}

fn run_122(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul:rrv", p, |i: usize| { (&p.e[i]).add_mul(&p.ey[i], p.ez[i].clone()) });
}

fn run_123(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul:rrr", p, |i: usize| { (&p.e[i]).add_mul(&p.ey[i], &p.ez[i]) });
}

fn run_124(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_assign:rvv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_mul_assign(p.ey[i].clone(), p.ez[i].clone()); (o, r) } });
}

fn run_125(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_assign:rvr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_mul_assign(p.ey[i].clone(), &p.ez[i]); (o, r) } });
}

fn run_126(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_assign:rrv", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_mul_assign(&p.ey[i], p.ez[i].clone()); (o, r) } });
}

fn run_127(o: Plan<'_>, p: &Pool) {
    time(o, "BigExponentFloat.add_mul_assign:rrr", p, |i: usize| { { let mut r = p.e[i].clone(); let o = r.add_mul_assign(&p.ey[i], &p.ez[i]); (o, r) } });
}

fn run_128(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_round:vvv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_rational_prec_round(p.ey[i].clone(), p.q[i].clone(), s, RoundingMode::Nearest) });
}

fn run_129(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_round_val_val_ref:vvr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_rational_prec_round_val_val_ref(p.ey[i].clone(), &p.q[i], s, RoundingMode::Nearest) });
}

fn run_130(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_round_val_ref_val:vrv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_rational_prec_round_val_ref_val(&p.ey[i], p.q[i].clone(), s, RoundingMode::Nearest) });
}

fn run_131(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_round_val_ref_ref:vrr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_rational_prec_round_val_ref_ref(&p.ey[i], &p.q[i], s, RoundingMode::Nearest) });
}

fn run_132(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_round_ref_val_val:rvv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_rational_prec_round_ref_val_val(p.ey[i].clone(), p.q[i].clone(), s, RoundingMode::Nearest) });
}

fn run_133(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_round_ref_val_ref:rvr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_rational_prec_round_ref_val_ref(p.ey[i].clone(), &p.q[i], s, RoundingMode::Nearest) });
}

fn run_134(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_round_ref_ref_val:rrv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_rational_prec_round_ref_ref_val(&p.ey[i], p.q[i].clone(), s, RoundingMode::Nearest) });
}

fn run_135(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_round_assign:rvv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_rational_prec_round_assign(p.ey[i].clone(), p.q[i].clone(), s, RoundingMode::Nearest); (o, r) } });
}

fn run_136(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_round_assign_val_ref:rvr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_rational_prec_round_assign_val_ref(p.ey[i].clone(), &p.q[i], s, RoundingMode::Nearest); (o, r) } });
}

fn run_137(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_round_assign_ref_val:rrv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_rational_prec_round_assign_ref_val(&p.ey[i], p.q[i].clone(), s, RoundingMode::Nearest); (o, r) } });
}

fn run_138(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_round_assign_ref_ref:rrr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_rational_prec_round_assign_ref_ref(&p.ey[i], &p.q[i], s, RoundingMode::Nearest); (o, r) } });
}

fn run_139(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_ref_ref_ref:rrr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_rational_prec_ref_ref_ref(&p.ey[i], &p.q[i], s) });
}

fn run_140(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec:vvv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_rational_prec(p.ey[i].clone(), p.q[i].clone(), s) });
}

fn run_141(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_val_val_ref:vvr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_rational_prec_val_val_ref(p.ey[i].clone(), &p.q[i], s) });
}

fn run_142(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_val_ref_val:vrv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_rational_prec_val_ref_val(&p.ey[i], p.q[i].clone(), s) });
}

fn run_143(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_val_ref_ref:vrr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].clone().add_mul_rational_prec_val_ref_ref(&p.ey[i], &p.q[i], s) });
}

fn run_144(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_ref_val_val:rvv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_rational_prec_ref_val_val(p.ey[i].clone(), p.q[i].clone(), s) });
}

fn run_145(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_ref_val_ref:rvr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_rational_prec_ref_val_ref(p.ey[i].clone(), &p.q[i], s) });
}

fn run_146(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_ref_ref_val:rrv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.e[i].add_mul_rational_prec_ref_ref_val(&p.ey[i], p.q[i].clone(), s) });
}

fn run_147(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_assign:rvv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_rational_prec_assign(p.ey[i].clone(), p.q[i].clone(), s); (o, r) } });
}

fn run_148(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_assign_val_ref:rvr", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_rational_prec_assign_val_ref(p.ey[i].clone(), &p.q[i], s); (o, r) } });
}

fn run_149(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "BigExponentFloat.add_mul_rational_prec_assign_ref_val:rrv", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.e[i].clone(); let o = r.add_mul_rational_prec_assign_ref_val(&p.ey[i], p.q[i].clone(), s); (o, r) } });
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
}

fn main() {
    main_with(false, run);
}
