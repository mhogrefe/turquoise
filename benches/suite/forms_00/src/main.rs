// Copyright 2027 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times the suite's operations of `forms_00`.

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
    time(o, "Natural.add:vv", p, |i: usize| { p.a[i].clone().add(p.b[i].clone()) });
}

fn run_1(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.add:vr", p, |i: usize| { p.a[i].clone().add(&p.b[i]) });
}

fn run_2(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.add:rv", p, |i: usize| { (&p.a[i]).add(p.b[i].clone()) });
}

fn run_3(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.add_assign:rv", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.add_assign(p.b[i].clone()); (o, r) } });
}

fn run_4(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.add_assign:rr", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.add_assign(&p.b[i]); (o, r) } });
}

fn run_5(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.sub:vv", p, |i: usize| { p.hi[i].clone().sub(p.lo[i].clone()) });
}

fn run_6(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.sub:vr", p, |i: usize| { p.hi[i].clone().sub(&p.lo[i]) });
}

fn run_7(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.sub:rv", p, |i: usize| { (&p.hi[i]).sub(p.lo[i].clone()) });
}

fn run_8(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.sub_assign:rv", p, |i: usize| { { let mut r = p.hi[i].clone(); let o = r.sub_assign(p.lo[i].clone()); (o, r) } });
}

fn run_9(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.sub_assign:rr", p, |i: usize| { { let mut r = p.hi[i].clone(); let o = r.sub_assign(&p.lo[i]); (o, r) } });
}

fn run_10(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.checked_sub:vv", p, |i: usize| { p.hi[i].clone().checked_sub(p.lo[i].clone()) });
}

fn run_11(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.saturating_sub:vv", p, |i: usize| { p.hi[i].clone().saturating_sub(p.lo[i].clone()) });
}

fn run_12(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shl:v", p, |i: usize| { p.a[i].clone().shl(37) });
}

fn run_13(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shl_assign:r", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.shl_assign(37); (o, r) } });
}

fn run_14(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shr:v", p, |i: usize| { p.a[i].clone().shr(37) });
}

fn run_15(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shr_assign:r", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.shr_assign(37); (o, r) } });
}

fn run_16(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shl:v2", p, |i: usize| { p.a[i].clone().shl(37) });
}

fn run_17(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shl_assign:r2", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.shl_assign(37); (o, r) } });
}

fn run_18(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shr:v2", p, |i: usize| { p.a[i].clone().shr(37) });
}

fn run_19(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.shr_assign:r2", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.shr_assign(37); (o, r) } });
}

fn run_20(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div:vv", p, |i: usize| { p.c[i].clone().div(p.a[i].clone()) });
}

fn run_21(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div:vr", p, |i: usize| { p.c[i].clone().div(&p.a[i]) });
}

fn run_22(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div:rv", p, |i: usize| { (&p.c[i]).div(p.a[i].clone()) });
}

fn run_23(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_assign:rv", p, |i: usize| { { let mut r = p.c[i].clone(); let o = r.div_assign(p.a[i].clone()); (o, r) } });
}

fn run_24(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_assign:rr", p, |i: usize| { { let mut r = p.c[i].clone(); let o = r.div_assign(&p.a[i]); (o, r) } });
}

fn run_25(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.rem:vv", p, |i: usize| { p.c[i].clone().rem(p.a[i].clone()) });
}

fn run_26(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.rem:vr", p, |i: usize| { p.c[i].clone().rem(&p.a[i]) });
}

fn run_27(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.rem:rv", p, |i: usize| { (&p.c[i]).rem(p.a[i].clone()) });
}

fn run_28(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.rem_assign:rv", p, |i: usize| { { let mut r = p.c[i].clone(); let o = r.rem_assign(p.a[i].clone()); (o, r) } });
}

fn run_29(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.rem_assign:rr", p, |i: usize| { { let mut r = p.c[i].clone(); let o = r.rem_assign(&p.a[i]); (o, r) } });
}

fn run_30(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_rem:vv", p, |i: usize| { p.c[i].clone().div_rem(p.a[i].clone()) });
}

fn run_31(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_rem:vr", p, |i: usize| { p.c[i].clone().div_rem(&p.a[i]) });
}

fn run_32(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_rem:rv", p, |i: usize| { (&p.c[i]).div_rem(p.a[i].clone()) });
}

fn run_33(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_assign_rem:rv", p, |i: usize| { { let mut r = p.c[i].clone(); let o = r.div_assign_rem(p.a[i].clone()); (o, r) } });
}

fn run_34(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_assign_rem:rr", p, |i: usize| { { let mut r = p.c[i].clone(); let o = r.div_assign_rem(&p.a[i]); (o, r) } });
}

fn run_35(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.mod_op:vv", p, |i: usize| { p.c[i].clone().mod_op(p.a[i].clone()) });
}

fn run_36(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_mod:vv", p, |i: usize| { p.c[i].clone().div_mod(p.a[i].clone()) });
}

fn run_37(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_round:rv", p, |i: usize| { (&p.c[i]).div_round(p.a[i].clone(), RoundingMode::Nearest) });
}

fn run_38(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_round:vr", p, |i: usize| { p.c[i].clone().div_round(&p.a[i], RoundingMode::Nearest) });
}

fn run_39(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_round:vv", p, |i: usize| { p.c[i].clone().div_round(p.a[i].clone(), RoundingMode::Nearest) });
}

fn run_40(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_round_assign:rr", p, |i: usize| { { let mut r = p.c[i].clone(); let o = r.div_round_assign(&p.a[i], RoundingMode::Nearest); (o, r) } });
}

fn run_41(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.div_round_assign:rv", p, |i: usize| { { let mut r = p.c[i].clone(); let o = r.div_round_assign(p.a[i].clone(), RoundingMode::Nearest); (o, r) } });
}

fn run_42(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.gcd:vv", p, |i: usize| { p.a[i].clone().gcd(p.b[i].clone()) });
}

fn run_43(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.gcd:vr", p, |i: usize| { p.a[i].clone().gcd(&p.b[i]) });
}

fn run_44(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.gcd:rv", p, |i: usize| { (&p.a[i]).gcd(p.b[i].clone()) });
}

fn run_45(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.gcd_assign:rv", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.gcd_assign(p.b[i].clone()); (o, r) } });
}

fn run_46(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.gcd_assign:rr", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.gcd_assign(&p.b[i]); (o, r) } });
}

fn run_47(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.lcm:vv", p, |i: usize| { p.a[i].clone().lcm(p.b[i].clone()) });
}

fn run_48(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.lcm:vr", p, |i: usize| { p.a[i].clone().lcm(&p.b[i]) });
}

fn run_49(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.lcm:rv", p, |i: usize| { (&p.a[i]).lcm(p.b[i].clone()) });
}

fn run_50(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.lcm_assign:rv", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.lcm_assign(p.b[i].clone()); (o, r) } });
}

fn run_51(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.lcm_assign:rr", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.lcm_assign(&p.b[i]); (o, r) } });
}

fn run_52(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.mul:vv", p, |i: usize| { p.a[i].clone().mul(p.b[i].clone()) });
}

fn run_53(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.mul:vr", p, |i: usize| { p.a[i].clone().mul(&p.b[i]) });
}

fn run_54(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.mul:rv", p, |i: usize| { (&p.a[i]).mul(p.b[i].clone()) });
}

fn run_55(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.mul_assign:rv", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.mul_assign(p.b[i].clone()); (o, r) } });
}

fn run_56(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.mul_assign:rr", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.mul_assign(&p.b[i]); (o, r) } });
}

fn run_57(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.square:v", p, |i: usize| { p.a[i].clone().square() });
}

fn run_58(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.square_assign:r", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.square_assign(); (o, r) } });
}

fn run_59(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.pow:v", p, |i: usize| { p.a[i].clone().pow(10u64) });
}

fn run_60(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.pow_assign:r", p, |i: usize| { { let mut r = p.a[i].clone(); let o = r.pow_assign(10u64); (o, r) } });
}

fn run_61(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.floor_sqrt:v", p, |i: usize| { p.c[i].clone().floor_sqrt() });
}

fn run_62(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.floor_sqrt_assign:r", p, |i: usize| { { let mut r = p.c[i].clone(); let o = r.floor_sqrt_assign(); (o, r) } });
}

fn run_63(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.ceiling_sqrt:v", p, |i: usize| { p.c[i].clone().ceiling_sqrt() });
}

fn run_64(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.ceiling_sqrt_assign:r", p, |i: usize| { { let mut r = p.c[i].clone(); let o = r.ceiling_sqrt_assign(); (o, r) } });
}

fn run_65(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.checked_sqrt:v", p, |i: usize| { p.aa[i].clone().checked_sqrt() });
}

fn run_66(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.sqrt_rem:v", p, |i: usize| { p.c[i].clone().sqrt_rem() });
}

fn run_67(o: Plan<'_>, p: &Pool) {
    time(o, "Natural.sqrt_assign_rem:r", p, |i: usize| { { let mut r = p.c[i].clone(); let o = r.sqrt_assign_rem(); (o, r) } });
}

fn run_68(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.add:vv", p, |i: usize| { p.i[i].clone().add(p.j[i].clone()) });
}

fn run_69(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.add:vr", p, |i: usize| { p.i[i].clone().add(&p.j[i]) });
}

fn run_70(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.add:rv", p, |i: usize| { (&p.i[i]).add(p.j[i].clone()) });
}

fn run_71(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.add_assign:rv", p, |i: usize| { { let mut r = p.i[i].clone(); let o = r.add_assign(p.j[i].clone()); (o, r) } });
}

fn run_72(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.add_assign:rr", p, |i: usize| { { let mut r = p.i[i].clone(); let o = r.add_assign(&p.j[i]); (o, r) } });
}

fn run_73(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.sub:vv", p, |i: usize| { p.i[i].clone().sub(p.j[i].clone()) });
}

fn run_74(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.sub:vr", p, |i: usize| { p.i[i].clone().sub(&p.j[i]) });
}

fn run_75(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.sub:rv", p, |i: usize| { (&p.i[i]).sub(p.j[i].clone()) });
}

fn run_76(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.sub_assign:rv", p, |i: usize| { { let mut r = p.i[i].clone(); let o = r.sub_assign(p.j[i].clone()); (o, r) } });
}

fn run_77(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.sub_assign:rr", p, |i: usize| { { let mut r = p.i[i].clone(); let o = r.sub_assign(&p.j[i]); (o, r) } });
}

fn run_78(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.mul:vv", p, |i: usize| { p.i[i].clone().mul(p.j[i].clone()) });
}

fn run_79(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.mul:vr", p, |i: usize| { p.i[i].clone().mul(&p.j[i]) });
}

fn run_80(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.mul:rv", p, |i: usize| { (&p.i[i]).mul(p.j[i].clone()) });
}

fn run_81(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.mul_assign:rv", p, |i: usize| { { let mut r = p.i[i].clone(); let o = r.mul_assign(p.j[i].clone()); (o, r) } });
}

fn run_82(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.mul_assign:rr", p, |i: usize| { { let mut r = p.i[i].clone(); let o = r.mul_assign(&p.j[i]); (o, r) } });
}

fn run_83(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.shl:v", p, |i: usize| { p.i[i].clone().shl(37) });
}

fn run_84(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.shr:v", p, |i: usize| { p.i[i].clone().shr(37) });
}

fn run_85(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.shr_round:v", p, |i: usize| { p.i[i].clone().shr_round(37, RoundingMode::Nearest) });
}

fn run_86(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.div:vv", p, |i: usize| { p.k[i].clone().div(p.j[i].clone()) });
}

fn run_87(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.rem:vv", p, |i: usize| { p.k[i].clone().rem(p.j[i].clone()) });
}

fn run_88(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.div_rem:vv", p, |i: usize| { p.k[i].clone().div_rem(p.j[i].clone()) });
}

fn run_89(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.div_round:vv", p, |i: usize| { p.k[i].clone().div_round(p.j[i].clone(), RoundingMode::Nearest) });
}

fn run_90(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.mod_op:vv", p, |i: usize| { p.k[i].clone().mod_op(p.j[i].clone()) });
}

fn run_91(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.div_mod:vv", p, |i: usize| { p.k[i].clone().div_mod(p.j[i].clone()) });
}

fn run_92(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.ceiling_mod:vv", p, |i: usize| { p.k[i].clone().ceiling_mod(p.j[i].clone()) });
}

fn run_93(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.ceiling_div_mod:vv", p, |i: usize| { p.k[i].clone().ceiling_div_mod(p.j[i].clone()) });
}

fn run_94(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.unsigned_abs_ref:r", p, |i: usize| { p.i[i].unsigned_abs_ref().clone() });
}

fn run_95(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.neg:v", p, |i: usize| { p.i[i].clone().neg() });
}

fn run_96(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.not:v", p, |i: usize| { p.i[i].clone().not() });
}

fn run_97(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.pow:v", p, |i: usize| { p.i[i].clone().pow(11u64) });
}

fn run_98(o: Plan<'_>, p: &Pool) {
    time(o, "Integer.square:v", p, |i: usize| { p.i[i].clone().square() });
}

fn run_99(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.add:vv", p, |i: usize| { p.p[i].clone().add(p.q[i].clone()) });
}

fn run_100(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.sub:vv", p, |i: usize| { p.p[i].clone().sub(p.q[i].clone()) });
}

fn run_101(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.neg:v", p, |i: usize| { p.p[i].clone().neg() });
}

fn run_102(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.mul:vv", p, |i: usize| { p.p[i].clone().mul(p.q[i].clone()) });
}

fn run_103(o: Plan<'_>, p: &Pool) {
    time(o, "Rational.div:vv", p, |i: usize| { p.p[i].clone().div(p.q[i].clone()) });
}

fn run_104(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].acos_prec_ref(s) });
}

fn run_105(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_round_ref:r", p, |i: usize| { p.f[i].acos_round_ref(RoundingMode::Nearest) });
}

fn run_106(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].clone().acos_prec_round(s, RoundingMode::Nearest) });
}

fn run_107(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.f[i].clone(); let o = r.acos_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_108(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].clone().acos_prec(s) });
}

fn run_109(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.f[i].clone(); let o = r.acos_prec_assign(s); (o, r) } });
}

fn run_110(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_round:v", p, |i: usize| { p.f[i].clone().acos_round(RoundingMode::Nearest) });
}

fn run_111(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_round_assign:r", p, |i: usize| { { let mut r = p.f[i].clone(); let o = r.acos_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_112(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos:v", p, |i: usize| { p.f[i].clone().acos() });
}

fn run_113(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos:r", p, |i: usize| { (&p.f[i]).acos() });
}

fn run_114(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_assign:r", p, |i: usize| { { let mut r = p.f[i].clone(); let o = r.acos_assign(); (o, r) } });
}

fn run_115(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acos_rational_prec_round(p.h[i].clone(), s, RoundingMode::Nearest) });
}

fn run_116(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acos_rational_prec_ref(&p.h[i], s) });
}

fn run_117(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acos_rational_prec(p.h[i].clone(), s) });
}

fn run_118(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_pi_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].acos_pi_prec_ref(s) });
}

fn run_119(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_pi_round_ref:r", p, |i: usize| { p.f[i].acos_pi_round_ref(RoundingMode::Nearest) });
}

fn run_120(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_pi_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].clone().acos_pi_prec_round(s, RoundingMode::Nearest) });
}

fn run_121(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_pi_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.f[i].clone(); let o = r.acos_pi_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
}

fn run_122(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_pi_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].clone().acos_pi_prec(s) });
}

fn run_123(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_pi_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.f[i].clone(); let o = r.acos_pi_prec_assign(s); (o, r) } });
}

fn run_124(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_pi_round:v", p, |i: usize| { p.f[i].clone().acos_pi_round(RoundingMode::Nearest) });
}

fn run_125(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_pi_round_assign:r", p, |i: usize| { { let mut r = p.f[i].clone(); let o = r.acos_pi_round_assign(RoundingMode::Nearest); (o, r) } });
}

fn run_126(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_pi:v", p, |i: usize| { p.f[i].clone().acos_pi() });
}

fn run_127(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_pi_ref:r", p, |i: usize| { p.f[i].acos_pi_ref() });
}

fn run_128(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_pi_assign:r", p, |i: usize| { { let mut r = p.f[i].clone(); let o = r.acos_pi_assign(); (o, r) } });
}

fn run_129(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_pi_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acos_pi_rational_prec_round(p.h[i].clone(), s, RoundingMode::Nearest) });
}

fn run_130(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_pi_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acos_pi_rational_prec_ref(&p.h[i], s) });
}

fn run_131(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_pi_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acos_pi_rational_prec(p.h[i].clone(), s) });
}

fn run_132(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_with_period_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].acos_with_period_prec_ref(360, s) });
}

fn run_133(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_with_period_round_ref:r", p, |i: usize| { p.f[i].acos_with_period_round_ref(360, RoundingMode::Nearest) });
}

fn run_134(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_with_period_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].clone().acos_with_period_prec_round(360, s, RoundingMode::Nearest) });
}

fn run_135(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_with_period_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.f[i].clone(); let o = r.acos_with_period_prec_round_assign(360, s, RoundingMode::Nearest); (o, r) } });
}

fn run_136(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_with_period_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.f[i].clone().acos_with_period_prec(360, s) });
}

fn run_137(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_with_period_prec_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.f[i].clone(); let o = r.acos_with_period_prec_assign(360, s); (o, r) } });
}

fn run_138(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_with_period_round:v", p, |i: usize| { p.f[i].clone().acos_with_period_round(360, RoundingMode::Nearest) });
}

fn run_139(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_with_period_round_assign:r", p, |i: usize| { { let mut r = p.f[i].clone(); let o = r.acos_with_period_round_assign(360, RoundingMode::Nearest); (o, r) } });
}

fn run_140(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_with_period:v", p, |i: usize| { p.f[i].clone().acos_with_period(360) });
}

fn run_141(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_with_period_ref:r", p, |i: usize| { p.f[i].acos_with_period_ref(360) });
}

fn run_142(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acos_with_period_assign:r", p, |i: usize| { { let mut r = p.f[i].clone(); let o = r.acos_with_period_assign(360); (o, r) } });
}

fn run_143(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_with_period_rational_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acos_with_period_rational_prec_round(p.h[i].clone(), 360, s, RoundingMode::Nearest) });
}

fn run_144(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_with_period_rational_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acos_with_period_rational_prec_ref(&p.h[i], 360, s) });
}

fn run_145(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acos_with_period_rational_prec:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; Float::acos_with_period_rational_prec(p.h[i].clone(), 360, s) });
}

fn run_146(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acosh_prec_ref:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].acosh_prec_ref(s) });
}

fn run_147(o: Plan<'_>, p: &Pool) {
    time(o, "Float.acosh_round_ref:r", p, |i: usize| { p.x[i].acosh_round_ref(RoundingMode::Nearest) });
}

fn run_148(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acosh_prec_round:v", p, |i: usize| { let s = if s < 4 { 4 } else { s }; p.x[i].clone().acosh_prec_round(s, RoundingMode::Nearest) });
}

fn run_149(o: Plan<'_>, p: &Pool) {
    let s = p.s;
    time(o, "Float.acosh_prec_round_assign:r", p, |i: usize| { let s = if s < 4 { 4 } else { s }; { let mut r = p.x[i].clone(); let o = r.acosh_prec_round_assign(s, RoundingMode::Nearest); (o, r) } });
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
