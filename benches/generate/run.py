# Copyright 2027 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0
"""Times the suite: `run.py OUT.json SIZE... [--with NAME=PROGRAM] [--programs PREFIX] [--only NAMES]`.

The libraries take turns, size by size, so that a slow spell of the machine meets all of them, and each time is the best of `PASSES` passes.
The spread is how much longer the median pass took, as a fraction. Each program runs alone, on one core: leave the machine idle.
"""
import glob, json, os, statistics, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "../..")
CORE, SAMPLE, SAMPLES, PASSES = "3", "1000000", "3", 3


def programs(prefix):
    names = sorted(os.path.basename(os.path.dirname(p)) for p in glob.glob(os.path.join(ROOT, "benches/suite/*/BUILD.bazel")))
    names = [n for n in names if n not in ("common", "guards") and n.startswith("forms") == (prefix == "forms") and (prefix == "forms" or n.startswith(prefix))]
    return [os.path.join(ROOT, "bazel-bin/benches/suite", n, n) for n in names]


def main():
    args, libraries, prefix, only = sys.argv[1:], {}, "", "-"
    while "--with" in args:
        k = args.index("--with")
        name, path = args[k + 1].split("=")
        libraries[name] = [path]
        del args[k:k + 2]
    if "--programs" in args:
        k = args.index("--programs")
        prefix = args[k + 1]
        del args[k:k + 2]
    if "--only" in args:
        k = args.index("--only")
        only = args[k + 1]
        del args[k:k + 2]
    out, sizes = args[0], args[1:]
    libraries = {"turquoise": programs(prefix), **libraries}
    if prefix != "forms":
        libraries["gmp_mpfr"] = [os.path.join(ROOT, "benches/suite/peers/target/release/peers")]
    times = {}
    for _ in range(PASSES):
        for s in sizes:
            for lib, ps in libraries.items():
                for p, o in ((p, o) for p in ps for o in only.split(",")):
                    r = subprocess.run(["taskset", "-c", CORE, p, SAMPLE, SAMPLES, o, s], capture_output=True, text=True)
                    if r.returncode:
                        print("failed:", lib, p, s, r.stderr[-300:], flush=True)
                    for l in r.stdout.split("\n"):
                        w = l.split()
                        if len(w) == 5:
                            t = times.setdefault(lib, {}).setdefault(w[0] + " " + w[1], [w[2], []])
                            t[1].append(float(w[3]))
        # What there is so far, in case the run is cut short.
        best = {lib: {k: [h, min(v), statistics.median(v) / min(v) - 1 if min(v) else 0] for k, (h, v) in t.items()} for lib, t in times.items()}
        json.dump(best, open(out, "w"))
        print("pass done", flush=True)


if __name__ == "__main__":
    main()
