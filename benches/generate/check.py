# Copyright 2027 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0
"""Compares the hashes of the suite's results: `check.py OUT...` with one library's output in each file, or a directory for several files."""
import glob, os, sys


def read(path):
    files = glob.glob(path + "/*.txt") if os.path.isdir(path) else [path]
    return {tuple(l.split()[:2]): l.split()[2] for f in files for l in open(f)}


if __name__ == "__main__":
    first, *rest = [read(p) for p in sys.argv[1:]]
    for name, other in zip(sys.argv[2:], rest):
        same, bad, one = 0, [], set()
        for k, h in first.items():
            # GMP and MPFR have one float type.
            o = other.get(k) or other.get((k[0].replace("BigExponentFloat", "Float"), k[1]))
            if o is None or int(o, 16) == 0:
                one.add(k[0])
            elif o == h:
                same += 1
            else:
                bad.append(k)
        print(f"{name}: {same} hashes agree, {len(bad)} don't, {len(one)} operations aren't compared")
        for k in bad:
            print("  ", *k)
