# Copyright 2027 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0
"""Writes the programs of the benchmark suite: `benches/suite/*` in Rattle's Rust dialect, and `benches/suite/peers/src/main.rs`, which calls GMP and
MPFR as black boxes through their documented functions."""
import os, re
import table as T
from suite import forms, suite

HERE = os.path.dirname(os.path.abspath(__file__))
SUITE = os.path.join(os.path.dirname(HERE), "suite")
HEAD = "// Copyright 2027 Mikhail Hogrefe\n// SPDX-License-Identifier: Apache-2.0\n\n// Written by benches/generate/gen.py.\n\n"
DEPS = ["//base", "//benches/suite/common", "//benches/suite/guards", "//big_exponent_float", "//float", "//integer", "//natural", "//rational", "@rattle//library/std"]


def groups():
    """The operations by program: one for each of the small crates and four for floats."""
    out = {}
    for x in suite():
        g = {"natural": "naturals", "integer": "integers", "rational": "integers", "big_exponent_float": "big_float", "exact": "exact"}.get(x[0])
        if g is None:
            c = x[1].split(".")[1][0]
            r = "rational" in x[1]
            g = "float_ae" if c < "f" else "float_fo" if c < "p" else "float_pr" if c < "s" else "float_sz"
            g += "_q" if r else ""
        out.setdefault(g, []).append(x)
    return out


def programs():
    """The groups that are written as closures."""
    return {g: [x for x in xs if x[0] != "exact"] for g, xs in groups().items()}


def closure(e):
    pre = "let s = if s < 4 { 4 } else { s }; " if re.search(r"\b(s|hs)\b", re.sub(r"p\.\w+", "", e)) else ""
    if re.search(r"\bhs\b", e):
        pre += "let hs = s / 2; "
    return f"|i: usize| {{ {pre}{e} }}"


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if not os.path.exists(path) or open(path).read() != text:
        open(path, "w").write(text)


def form_programs():
    """All other forms, 150 to a program."""
    xs = [(c, label, e, None, None) for c, _, label, e in forms()]
    seen = {}
    for k, x in enumerate(xs):
        seen.setdefault(x[1], 0)
        seen[x[1]] += 1
        if seen[x[1]] > 1:
            xs[k] = (x[0], f"{x[1]}{seen[x[1]]}", *x[2:])
    return {f"forms_{k // 150:02}": xs[k:k + 150] for k in range(0, len(xs), 150)}


def turquoise():
    for g, xs in {**programs(), **form_programs()}.items():
        if not xs:
            continue
        body = HEAD.replace("// Written", f"//! Times the suite's operations of `{g}`.\n\n// Written")
        text = "\n".join(x[2] for x in xs)
        body += "#![allow(unused_imports)]\n\nuse base::arithmetic::*;\nuse base::bits::BitAccess;\nuse base::conversion::*;\nuse base::digits::Digits;\nuse base::rounding::*;\nuse base::strings::*;\n"
        body += "use big_exponent_float::BigExponentFloat;\nuse big_exponent_float::cmp::ComparableBigExponentFloat;\nuse common::{Plan, Pool, main_with, time};\nuse core::hint::black_box;\nuse core::ops::*;\nuse core::str::FromStr;\n"
        body += "use float::Float;\nuse float::cmp::ComparableFloat;\nuse integer::Integer;\nuse natural::Natural;\nuse rational::Rational;\n\n"
        for k, x in enumerate(xs):
            sized = "    let s = p.s;\n" if "let s = " in closure(x[2]) else ""
            body += f"fn run_{k}(o: Plan<'_>, p: &Pool) {{\n{sized}    time(o, \"{x[1]}\", p, {closure(x[2])});\n}}\n\n"
        body += "fn run(o: Plan<'_>, p: &Pool) {\n" + "".join(f"    run_{k}(o, p);\n" for k in range(len(xs))) + "}\n\nfn main() {\n    main_with(false, run);\n}\n"
        write(f"{SUITE}/{g}/src/main.rs", body)
        build(g, DEPS)


def limbs():
    body = HEAD.replace("// Written", "//! Times the functions on limbs that have a counterpart in GMP's `mpn`.\n\n// Written")
    body += "use common::{Plan, Pool, main_with, time};\n\n"
    for k, (n, (e, _)) in enumerate(T.LIMBS.items()):
        guard = "    if p.s > 65536 {\n        return;\n    }\n" if n in T.QUADRATIC else ""
        lets = "".join(f"let {v}: &[u64] = &p.{w}[i]; " for v, w in (("x", "la"), ("y", "lb"), ("z", "lc")) if re.search(rf"\b{v}\b", e))
        body += f"fn run_{k}(o: Plan<'_>, p: &Pool) {{\n{guard}    time(o, \"{n}\", p, |i: usize| {{ {lets}{e} }});\n}}\n\n"
    body += "fn run(o: Plan<'_>, p: &Pool) {\n    if p.s < 128 {\n        return;\n    }\n" + "".join(f"    run_{k}(o, p);\n" for k in range(len(T.LIMBS))) + "}\n\nfn main() {\n    main_with(true, run);\n}\n"
    write(f"{SUITE}/limb/src/main.rs", body)
    build("limb", ["//benches/suite/common", "//benches/suite/guards"] + [f"//limbs/{c}:limbs_{c}" for c in sorted({n.split(".")[0][6:] for n in T.LIMBS})] + ["@rattle//library/std"])


def modular():
    loops = {**T.MODULAR, **T.EXACT}
    body = HEAD.replace("// Written", "//! Times `Modulus` and exact division. Each operand has its own loop, since only a check of it gives the preconditions.\n\n// Written")
    body += "use common::{Code, Plan, Pool, Tally, main_with};\nuse core::hint::black_box;\nuse base::rounding::DivExact;\nuse modular::Modulus;\nuse std::time::Instant;\n\n"
    for k, (n, (e, _, *setup)) in enumerate(loops.items()):
        guard = "    if p.s > 16384 {\n        return;\n    }\n" if n.endswith("pow") else ""
        lets = "        let md = Modulus::new(m.clone());\n" if "md" in e else ""
        lets += "".join(f"        let {v} = md.reduce(&p.{w}[i]);\n" for v, w in (("x", "u"), ("y", "v")) if re.search(rf"&{v}\b", e))
        lets += "".join(f"        {t}\n" for t in setup)
        body += f"""fn run_{k}(o: Plan<'_>, p: &Pool) {{
    if !"{n}".starts_with(o.only) {{
        return;
    }}
{guard}    let mut tally = Tally::new(o);
    for i in 0..p.count {{
        let m = &p.m[i];
        if m.limb_count() == 0 {{
            return;
        }}
{lets}        tally.hash({e}.code(tally.h));
        while tally.more() {{
            let rounds = tally.rounds;
            let start = Instant::now();
            for _ in 0..rounds {{
                black_box({e});
            }}
            tally.add(start.elapsed().as_nanos() as u64);
        }}
    }}
    tally.print("{n}", p);
}}

"""
    body += "fn run(o: Plan<'_>, p: &Pool) {\n" + "".join(f"    run_{k}(o, p);\n" for k in range(len(loops))) + "}\n\nfn main() {\n    main_with(false, run);\n}\n"
    write(f"{SUITE}/modulus/src/main.rs", body)
    build("modulus", ["//base", "//benches/suite/common", "//benches/suite/guards", "//modular", "//natural", "@rattle//library/std"])


def build(g, deps):
    write(f"{SUITE}/{g}/BUILD.bazel", "# Copyright 2027 Mikhail Hogrefe\n# SPDX-License-Identifier: Apache-2.0\n\nload(\"@rattle//bazel:rules.bzl\", \"rattle_binary\")\n\n"
          f"# Part of the benchmark suite; see benches/README.md.\nrattle_binary(\n    name = \"{g}\",\n    o3 = True,\n    deps = [\n" + "".join(f"        \"{d}\",\n" for d in deps) + "    ],\n)\n")
    write(f"{SUITE}/{g}/proofs/Lib.antt", open(f"{SUITE}/common/proofs/Lib.antt").read())


# ---- GMP and MPFR

FLOATS = "x y z w f t n x2".split()
RATIONALS = "p q g h p2 px".split()
INTEGERS = "a b c d m u v ab aa hi lo a2 i j k ij ia i2 l".split()
OUT = {"r": "&mut o.r", "s": "&mut o.s", "rh": "&mut o.rh", "t0": "&mut o.t0", "tp": "&mut o.tp", "t1": "&mut o.t1", "t2": "&mut o.t2", "t3": "&mut o.t3",
       "rz": "&mut o.rz", "sz": "&mut o.sz", "rq": "&mut o.rq"}
VOID = re.compile(r"mpn_(mul_n|sqr|tdiv_qr|and_n|ior_n|xor_n|copyi)|mpz_(add|sub|mul|neg|abs|set|tdiv_q|tdiv_r|tdiv_qr|fdiv|cdiv|mod|divexact|gcd|lcm|sqrt|sqrtrem|pow_ui|mul_2exp|and|ior|xor|com|setbit|clrbit|combit|set_ui|set_si|import|invert|powm|swap|init|clear)|mpq_(?!cmp|equal)|mpfr_(init|clear|set_prec|set_nan|set_inf|set_zero|nextabove|nextbelow|free_cache)")
# What is hashed, the same as for Turquoise's results.
KINDS = {
    "f": "(Fl(&o.r), ord(e))", "F": "Fl(&o.r)", "h": "(Fl(&o.rh), ord(e))", "-f": "(Fl(&o.r), ord(-e1))", "ff": "(Fl(&o.r), Fl(&o.s), ord(e1), ord(e))", "sc": "(Fl(&o.r), Fl(&o.s), two(e & 3), two(e >> 2))",
    "z": "Nat(&o.rz)", "zz": "(Nat(&o.rz), Nat(&o.sz))", "zi": "Int(&o.rz)", "zzi": "(Int(&o.rz), Int(&o.sz))", "zio": "(Int(&o.rz), ord(e))", "zno": "(Nat(&o.rz), ord(e))",
    "q": "Rat(&o.rq)", "o": "ord(e)", "b": "e != 0", "d": "(e, Any)", "e": "(e, Any)", "v": "Any",
}


def argument(a):
    a = a.strip()
    if a in OUT:
        return "ptr", f"{OUT[a]} as *mut _ as P"
    if a in FLOATS + RATIONALS + INTEGERS:
        return "ptr", f"&p.{a}[i] as *const _ as P"
    if a in ("sa", "si", "sx", "hx"):
        return "ptr", f"p.{a}[i].as_ptr() as P"
    if a == "la":
        return "ptr", "p.la[i].as_ptr() as P"
    special = {"N": ("int", "0"), "S": ("int", "p.s as i64"), "HS": ("int", "p.s as i64 / 2"), "LN": ("int", "p.la[i].len() as i64"), "NULL": ("ptr", "std::ptr::null_mut()"),
               "buf": ("ptr", "o.buf.as_mut_ptr() as P"), "exp": ("ptr", "&mut o.exp as *mut _ as P"), "count": ("ptr", "&mut o.exp as *mut _ as P"),
               "x_": ("ptr", "p.la[i].as_ptr() as P"), "y_": ("ptr", "p.lb[i].as_ptr() as P"), "z_": ("ptr", "p.lc[i].as_ptr() as P"), "lz": ("ptr", "p.lz[i].as_ptr() as P"),
               "n_": ("int", "p.la[i].len() as i64"), "n2_": ("int", "p.lc[i].len() as i64"), "L0": ("ptr", "o.l0.as_mut_ptr() as P"), "L1": ("ptr", "o.l1.as_mut_ptr() as P"),
               "K": ("int", "0x9e3779b97f4a7c15u64 as i64"), "fd": ("f64", "p.fd[i]"), "FF": ("f64", "p.ff[i] as f64"), "ff": ("f32", "p.ff[i]")}
    return special.get(a) or ("int", a)


def peer_body(peer, names):
    kind, calls = peer.lstrip("~").split(":", 1)
    calls = [c.strip() for c in calls.split(";")]
    out = []
    for k, c in enumerate(calls):
        m = re.match(r"(\w+)\((.*)\)$", c)
        args = [argument(a.strip() + "_" if m[1].startswith("mpn") and a.strip() in ("x", "y", "z", "n", "n2") else a) for a in m[2].split(",")] if m[2] else []
        names[m[1]] = [t for t, _ in args]
        lhs = "let e = " if k == len(calls) - 1 else "let e1 = " if k == len(calls) - 2 and kind in ("ff", "-f") else ""
        out.append(f"{lhs}{m[1]}({', '.join(v for _, v in args)});")
    used = KINDS[kind.strip()]
    if not re.search(r"\be\b", used):
        out[-1] = out[-1].replace("let e = ", "black_box(").replace(");", "));")
    return " ".join(out) + " " + used


def declarations(names):
    out = "extern \"C\" {\n"
    for n, ts in sorted(names.items()):
        real = n if n.startswith("mpfr") else "__g" + n
        ret = "" if VOID.match(n) and n != "mpz_set_str" else " -> f64" if n == "mpfr_get_d" else " -> f32" if n == "mpfr_get_flt" else " -> c_int" if not re.search("get_str|export|mpn_[almsd]|sqrtrem|get_[us]i|size|scan1|get_prec|min_prec|get_exp", n) else " -> i64"
        ps = ", ".join(f"a{k}: " + {"ptr": "P", "int": "i64", "f64": "f64", "f32": "f32"}[t] for k, t in enumerate(ts))
        out += f"    #[link_name = \"{real}\"] fn {n}({ps}){ret};\n"
    return out + "}\n"


def peers():
    names, runs, k = {}, "", 0
    names.update({"mpfr_init2": ["ptr", "int"], "mpfr_set_z_2exp": ["ptr", "ptr", "int", "int"], "mpz_init": ["ptr"], "mpq_init": ["ptr"], "mpz_import": ["ptr"] + ["int"] * 5 + ["ptr"],
                  "mpq_set_num": ["ptr", "ptr"], "mpq_set_den": ["ptr", "ptr"], "mpq_canonicalize": ["ptr"], "mpz_get_str": ["ptr", "int", "ptr"], "mpz_neg": ["ptr", "ptr"], "mpz_mul": ["ptr"] * 3,
                  "mpz_fdiv_r": ["ptr"] * 3, "mpz_set": ["ptr"] * 2, "mpfr_get_str": ["ptr", "ptr", "int", "int", "ptr", "int"], "mpfr_get_d": ["ptr", "int"], "mpfr_get_flt": ["ptr", "int"],
                  "mpz_setbit": ["ptr", "int"], "mpz_mul_2exp": ["ptr", "ptr", "int"]})
    for g, xs in groups().items():
        for x in xs:
            if not x[3] or x[3].startswith("-") or x[0] == "big_exponent_float":
                continue
            runs += f"fn run_{k}(l: &Plan, p: &Pool, o: &mut Out) {{\n    time(l, \"{x[1]}\", p, |i| unsafe {{ {peer_body(x[3], names)} }});\n}}\n"
            k += 1
    for d in (T.MODULAR, T.LIMBS):
        for n, x in d.items():
            if x[1].startswith("-"):
                continue
            limit = "if p.s > 65536 { return; } " if n in T.QUADRATIC else "if p.s > 16384 { return; } " if n == "Modulus.pow" else ""
            limit += "if p.s < 128 { return; } " if d is T.LIMBS else ""
            runs += f"fn run_{k}(l: &Plan, p: &Pool, o: &mut Out) {{\n    {limit}time(l, \"{n}\", p, |i| unsafe {{ {peer_body(x[1], names)} }});\n}}\n"
            k += 1
    text = open(f"{HERE}/peers.rs").read()
    text = HEAD + text + "\n" + declarations(names) + "\n" + runs + "\nfn run(l: &Plan, p: &Pool, o: &mut Out) {\n" + "".join(f"    run_{j}(l, p, o);\n" for j in range(k)) + "}\n"
    write(f"{SUITE}/peers/src/main.rs", text)


if __name__ == "__main__":
    turquoise()
    limbs()
    modular()
    peers()
    print({g: len(x) for g, x in groups().items()})
