# Copyright 2027 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0
"""Writes `benches/results/coverage.csv`: every public function of the library, and the operation that times it or why none does."""
import csv, os
from api import functions
from suite import HELPERS, forms, helper, suite
import table as T

HERE = os.path.dirname(os.path.abspath(__file__))


def key(f):
    return f["crate"], f["owner"] or "", f["name"], str(f["params"])


def rows():
    at = {}
    for x in suite():
        for f in x[4]:
            at[key(f)] = x[1]
    for f in functions():
        yield f, at.get(key(f))


if __name__ == "__main__":
    import collections
    left = collections.defaultdict(set)
    n = 0
    for f, a in rows():
        if a is None:
            left[f["crate"], (f["owner"] or "")].add(f["name"])
        else:
            n += 1
    print(n, "timed by an operation")
    for k, v in left.items():
        print(k, len(v), " ".join(sorted(v)))
