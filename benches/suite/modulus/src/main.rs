// Copyright 2026 Mikhail Hogrefe
// SPDX-License-Identifier: Apache-2.0

//! Times `Modulus` and exact division. Each operand has its own loop, since only a check of it gives the preconditions.

// Written by benches/generate/gen.py.

use common::{Code, Plan, Pool, Tally, main_with};
use core::hint::black_box;
use base::rounding::DivExact;
use modular::Modulus;
use std::time::Instant;

fn run_0(o: Plan<'_>, p: &Pool) {
    if !"Modulus.new".starts_with(o.only) {
        return;
    }
    let mut tally = Tally::new(o);
    for i in 0..p.count {
        let m = &p.m[i];
        if m.limb_count() == 0 {
            return;
        }
        tally.hash(Modulus::new(m.clone()).modulus().code(tally.h));
        while tally.more() {
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(Modulus::new(m.clone()).modulus());
            }
            tally.add(start.elapsed().as_nanos() as u64);
        }
    }
    tally.print("Modulus.new", p);
}

fn run_1(o: Plan<'_>, p: &Pool) {
    if !"Modulus.modulus".starts_with(o.only) {
        return;
    }
    let mut tally = Tally::new(o);
    for i in 0..p.count {
        let m = &p.m[i];
        if m.limb_count() == 0 {
            return;
        }
        let md = Modulus::new(m.clone());
        tally.hash(md.modulus().code(tally.h));
        while tally.more() {
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(md.modulus());
            }
            tally.add(start.elapsed().as_nanos() as u64);
        }
    }
    tally.print("Modulus.modulus", p);
}

fn run_2(o: Plan<'_>, p: &Pool) {
    if !"Modulus.reduce".starts_with(o.only) {
        return;
    }
    let mut tally = Tally::new(o);
    for i in 0..p.count {
        let m = &p.m[i];
        if m.limb_count() == 0 {
            return;
        }
        let md = Modulus::new(m.clone());
        tally.hash(md.reduce(&p.c[i]).code(tally.h));
        while tally.more() {
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(md.reduce(&p.c[i]));
            }
            tally.add(start.elapsed().as_nanos() as u64);
        }
    }
    tally.print("Modulus.reduce", p);
}

fn run_3(o: Plan<'_>, p: &Pool) {
    if !"Modulus.add".starts_with(o.only) {
        return;
    }
    let mut tally = Tally::new(o);
    for i in 0..p.count {
        let m = &p.m[i];
        if m.limb_count() == 0 {
            return;
        }
        let md = Modulus::new(m.clone());
        let x = md.reduce(&p.u[i]);
        let y = md.reduce(&p.v[i]);
        tally.hash(md.add(&x, &y).code(tally.h));
        while tally.more() {
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(md.add(&x, &y));
            }
            tally.add(start.elapsed().as_nanos() as u64);
        }
    }
    tally.print("Modulus.add", p);
}

fn run_4(o: Plan<'_>, p: &Pool) {
    if !"Modulus.sub".starts_with(o.only) {
        return;
    }
    let mut tally = Tally::new(o);
    for i in 0..p.count {
        let m = &p.m[i];
        if m.limb_count() == 0 {
            return;
        }
        let md = Modulus::new(m.clone());
        let x = md.reduce(&p.u[i]);
        let y = md.reduce(&p.v[i]);
        tally.hash(md.sub(&x, &y).code(tally.h));
        while tally.more() {
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(md.sub(&x, &y));
            }
            tally.add(start.elapsed().as_nanos() as u64);
        }
    }
    tally.print("Modulus.sub", p);
}

fn run_5(o: Plan<'_>, p: &Pool) {
    if !"Modulus.neg".starts_with(o.only) {
        return;
    }
    let mut tally = Tally::new(o);
    for i in 0..p.count {
        let m = &p.m[i];
        if m.limb_count() == 0 {
            return;
        }
        let md = Modulus::new(m.clone());
        let x = md.reduce(&p.u[i]);
        tally.hash(md.neg(&x).code(tally.h));
        while tally.more() {
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(md.neg(&x));
            }
            tally.add(start.elapsed().as_nanos() as u64);
        }
    }
    tally.print("Modulus.neg", p);
}

fn run_6(o: Plan<'_>, p: &Pool) {
    if !"Modulus.mul".starts_with(o.only) {
        return;
    }
    let mut tally = Tally::new(o);
    for i in 0..p.count {
        let m = &p.m[i];
        if m.limb_count() == 0 {
            return;
        }
        let md = Modulus::new(m.clone());
        let x = md.reduce(&p.u[i]);
        let y = md.reduce(&p.v[i]);
        tally.hash(md.mul(&x, &y).code(tally.h));
        while tally.more() {
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(md.mul(&x, &y));
            }
            tally.add(start.elapsed().as_nanos() as u64);
        }
    }
    tally.print("Modulus.mul", p);
}

fn run_7(o: Plan<'_>, p: &Pool) {
    if !"Modulus.square".starts_with(o.only) {
        return;
    }
    let mut tally = Tally::new(o);
    for i in 0..p.count {
        let m = &p.m[i];
        if m.limb_count() == 0 {
            return;
        }
        let md = Modulus::new(m.clone());
        let x = md.reduce(&p.u[i]);
        tally.hash(md.square(&x).code(tally.h));
        while tally.more() {
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(md.square(&x));
            }
            tally.add(start.elapsed().as_nanos() as u64);
        }
    }
    tally.print("Modulus.square", p);
}

fn run_8(o: Plan<'_>, p: &Pool) {
    if !"Modulus.inverse".starts_with(o.only) {
        return;
    }
    let mut tally = Tally::new(o);
    for i in 0..p.count {
        let m = &p.m[i];
        if m.limb_count() == 0 {
            return;
        }
        let md = Modulus::new(m.clone());
        let x = md.reduce(&p.u[i]);
        tally.hash(md.inverse(&x).code(tally.h));
        while tally.more() {
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(md.inverse(&x));
            }
            tally.add(start.elapsed().as_nanos() as u64);
        }
    }
    tally.print("Modulus.inverse", p);
}

fn run_9(o: Plan<'_>, p: &Pool) {
    if !"Modulus.pow".starts_with(o.only) {
        return;
    }
    if p.s > 16384 {
        return;
    }
    let mut tally = Tally::new(o);
    for i in 0..p.count {
        let m = &p.m[i];
        if m.limb_count() == 0 {
            return;
        }
        let md = Modulus::new(m.clone());
        let x = md.reduce(&p.u[i]);
        let y = md.reduce(&p.v[i]);
        tally.hash(md.pow(&x, &y).code(tally.h));
        while tally.more() {
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(md.pow(&x, &y));
            }
            tally.add(start.elapsed().as_nanos() as u64);
        }
    }
    tally.print("Modulus.pow", p);
}

fn run_10(o: Plan<'_>, p: &Pool) {
    if !"Natural.div_exact".starts_with(o.only) {
        return;
    }
    let mut tally = Tally::new(o);
    for i in 0..p.count {
        let m = &p.m[i];
        if m.limb_count() == 0 {
            return;
        }
        let b = &p.b[i]; let c = &p.ab[i]; let r = c % b; if !guards::is_zero(&r) { return; }
        tally.hash(c.div_exact(b).code(tally.h));
        while tally.more() {
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(c.div_exact(b));
            }
            tally.add(start.elapsed().as_nanos() as u64);
        }
    }
    tally.print("Natural.div_exact", p);
}

fn run_11(o: Plan<'_>, p: &Pool) {
    if !"Integer.div_exact".starts_with(o.only) {
        return;
    }
    let mut tally = Tally::new(o);
    for i in 0..p.count {
        let m = &p.m[i];
        if m.limb_count() == 0 {
            return;
        }
        let b = &p.j[i]; let c = &p.ij[i]; let r = c % b; if !guards::is_zero_integer(&r) { return; }
        tally.hash(c.div_exact(b).code(tally.h));
        while tally.more() {
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {
                black_box(c.div_exact(b));
            }
            tally.add(start.elapsed().as_nanos() as u64);
        }
    }
    tally.print("Integer.div_exact", p);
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
}

fn main() {
    main_with(false, run);
}
