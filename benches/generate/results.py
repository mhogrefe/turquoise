# Copyright 2027 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0
"""Writes `benches/results/` from what `run.py` measured: `results.py FORMS.json MAIN.json...`."""
import csv, json, math, os, sys
from coverage import rows
from suite import helper, suite
import table as T

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../results")
SHOWN = [64, 256, 1024, 4096, 16384, 65536, 1048576]


def counterparts():
    out = {x[1]: x[3] for x in suite()}
    out.update({n: v[1] for n, v in {**T.LIMBS, **T.MODULAR, **T.EXACT}.items()})
    return out


def text(ns):
    if ns < 1e3:
        return f"{ns:.3g}" if ns < 100 else f"{ns:.0f}"
    for unit, by in (("µs", 1e3), ("ms", 1e6), ("s", 1e9)):
        if ns < by * 1e3 or unit == "s":
            v = ns / by
            return (f"{v:.0f}" if v >= 100 else f"{v:.3g}") + " " + unit


def load(paths):
    ours, theirs = {}, {}
    for p in paths:
        d = json.load(open(p))
        ours.update(d["turquoise"])
        theirs.update(d.get("gmp_mpfr", {}))
    return ours, theirs


def pairs(ours, theirs, calls):
    """`(name, size, ours, theirs or None, spreads)`."""
    for k, (_, ns, spread) in ours.items():
        n, s = k.split()
        o = theirs.get(k) or theirs.get(k.replace("BigExponentFloat", "Float"))
        if (calls.get(n) or "-").startswith("-"):
            o = None
        yield n, int(s), ns, o and o[1], spread, o and o[2]


def main():
    forms, *mains = sys.argv[1:]
    calls = counterparts()
    ours, theirs = load(mains)
    os.makedirs(OUT, exist_ok=True)
    data = sorted(pairs(ours, theirs, calls))
    with open(f"{OUT}/gmp_mpfr.csv", "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow("operation bits turquoise_ns turquoise_spread gmp_mpfr_ns gmp_mpfr_spread ratio composed calls".split())
        for n, s, a, b, sa, sb in data:
            c = calls.get(n) or ""
            w.writerow([n, s, f"{a:.4g}", f"{sa:.2f}", f"{b:.4g}" if b else "", f"{sb:.2f}" if b else "", f"{a / b:.3f}" if b else "", int(c.startswith("~")), c.lstrip("~-").split(": ", 1)[-1] if b else ""])
    at = {}
    for n, s, a, b, *_ in data:
        at.setdefault(n, {})[s] = (a, b)
    t = "<!-- Written by benches/generate/results.py. -->\n\n# Turquoise beside GMP and MPFR\n\n"
    t += "Turquoise / GMP or MPFR, for operands of the given number of bits; no unit means nanoseconds. `~` marks operations that GMP and MPFR lack, and that are put together from their functions, not always correctly rounded. [gmp_mpfr.csv](gmp_mpfr.csv) has all sizes, the spreads and the calls; [../README.md](../README.md) says how it was measured. `limbs_mul` and `limbs_div` are the schoolbook methods that the larger products and quotients end in; GMP's functions choose the best method, so compare those only for short operands.\n"
    group = None
    for n in sorted(at, key=lambda n: (n.split(".")[0], n)):
        if not any(b for _, b in at[n].values()):
            continue
        g = n.split(".")[0]
        g = "Functions on limbs" if g.startswith("limbs") else g
        if g != group:
            group = g
            cols = [s for s in SHOWN if any(s in at[m] for m in at if m.split(".")[0] == n.split(".")[0])]
            t += f"\n## {g}\n\n| Operation | " + " | ".join(f"{s:,}" for s in cols) + " |\n|---|" + "---:|" * len(cols) + "\n"
        cells = [f"{text(at[n][s][0])} / {text(at[n][s][1])}" if s in at[n] and at[n][s][1] else "" for s in cols]
        t += f"| `{n if g.startswith('Func') else n.split('.', 1)[1]}`{' ~' if (calls.get(n) or '').startswith('~') else ''} | " + " | ".join(cells) + " |\n"
    open(f"{OUT}/GMP_MPFR.md", "w").write(t)
    d = json.load(open(forms))["turquoise"]
    base = {n: v.get(128, (None,))[0] for n, v in at.items()}
    from suite import forms as all_forms
    seen, op = {}, {}
    for _, label, name, _ in all_forms():
        seen[name] = seen.get(name, 0) + 1
        op[name if seen[name] == 1 else f"{name}{seen[name]}"] = label
    with open(f"{OUT}/forms.csv", "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow("form operation bits ns spread operation_ns".split())
        for k, (_, ns, sp) in sorted(d.items()):
            n, s = k.split()
            b = base.get(op[n])
            w.writerow([n, op[n], s, f"{ns:.4g}", f"{sp:.2f}", f"{b:.4g}" if b else ""])
    limbs = {n.split(".")[0].replace("limbs_", "limbs/") + "." + n.split(".")[1] for n in T.LIMBS}
    with open(f"{OUT}/coverage.csv", "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow("crate owner function parameters timed_by reason".split())
        for x, a in rows():
            why = ""
            if a is None and x["crate"].startswith("limbs"):
                a = f"{x['crate']}.{x['name']}"
                if a not in limbs:
                    a, why = "", "a part of the operations above it, with no counterpart in GMP's documented mpn functions"
            elif a is None and x["crate"] == "modular":
                a = "Modulus." + x["name"]
            elif a is None:
                a, why = "", helper(x["name"]) or "a helper of other crates"
            w.writerow([x["crate"], x["owner"] or "", x["name"], "; ".join(f"{n}: {ty}" for n, ty in x["params"]), a, why])


if __name__ == "__main__":
    main()
