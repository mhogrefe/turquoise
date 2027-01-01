# Copyright 2027 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0
"""Groups the public functions into operations: forms that differ only in taking arguments by value or by reference, in working in place,
or in being given a precision and a rounding mode are one operation."""
import re
from api import functions

BIG = {"Natural", "Integer", "Rational", "Float", "BigExponentFloat"}


def bare(t):
    return re.sub(r"^&(mut )?", "", t)


def base_name(name):
    n = re.sub(r"(_ref|_val)+$", "", name)
    n = re.sub(r"_assign(_ref|_val)*$", "", n)
    n = re.sub(r"(_ref|_val)+$", "", n)
    n = re.sub(r"_assign(?=_rem$)", "", n)
    return re.sub(r"(?<!^from_float)(_prec)?(_round)?$", "", n) if n not in ("get_prec", "get_min_prec") else n


def key(f):
    """`(crate, type, operation, operands)`"""
    if f["crate"] == "big_exponent_float":
        # As the same function of `Float`s, whose names the tables have.
        to = lambda t: t and t.replace("BigExponentFloat", "Float")
        g = dict(f, crate="float", owner=to(f["owner"]), params=[(n, to(t) if t != "Float" else "AsFloat") for n, t in f["params"]],
                 name=re.sub(r"_big_exponent_float(?=_|$)", "_float", f["name"]))
        _, owner, name, kinds = key(g)
        back = {"Float": "BigExponentFloat", "AsFloat": "Float", "ComparableFloat": "ComparableBigExponentFloat"}
        return f["crate"], back.get(owner, owner), name, tuple(back.get(k, k) for k in kinds)
    owner = bare(f["owner"] or "")
    name = base_name(f["name"])
    kinds = [bare(t) for n, t in f["params"] if t != "RoundingMode" and n not in ("prec", "out_prec", "self", "f")]
    if f["trait"]:
        kinds = [owner if k == "Self" else k for k in kinds]
        # `add(Rational)` of floats is `add_rational`, and the like.
        if owner == "Float" and kinds and kinds[-1] == "Rational":
            name = {"agm": "agm_float"}.get(name, name) + "_rational"
        if owner == "Rational" and "Float" in kinds:
            owner, name, kinds = "Float", f"rational_{name}_float" if name != "pow" else "rational_pow", ["Rational", "Float"]
    if f["name"] in ("div_round", "div_round_assign", "shl_round", "shr_round") and f["crate"] in ("natural", "integer"):
        name = f["name"].replace("_assign", "")
    if owner == "Rational" and f["crate"] == "float" and not f["trait"]:
        owner = "Float"
    if owner == "Float":
        # The traits' names for what the methods name more exactly, and second outputs that aren't operands.
        name, kinds = {
            ("pow", ("Integer",)): ("pow_integer", ["Integer"]),
            ("pow", ("u64",)): ("pow_u", ["u64"]),
            ("pow", ("i64",)): ("pow_s", ["i64"]),
            ("power_of_2", ("Float",)): ("power_of_2_of_float", []),
            ("power_of_2", ()): ("power_of_2_of_float", []),
            ("power_of_10", ("Float",)): ("power_of_10_of_float", []),
            ("power_of_10", ()): ("power_of_10_of_float", []),
            ("power_of_2_of_float", ("Float",)): ("power_of_2_of_float", []),
            ("power_of_10_of_float", ("Float",)): ("power_of_10_of_float", []),
            ("power_of_2", ("u64",)): ("power_of_2", ["i64"]),
            ("integer_and_fractional_parts", ("u64", "u64")): (name, []),
            ("sin_cos", ("Float",)): (name, []),
            ("sin_cos_pi", ("Float",)): (name, []),
            ("sin_cos_with_period", ("Float", "u64")): (name, ["u64"]),
            ("sinh_cosh", ("Float",)): (name, []),
        }.get((name, tuple(kinds)), (name, kinds))
    return f["crate"], owner, name, tuple(kinds)


def operations():
    out = {}
    for f in functions():
        out.setdefault(key(f), []).append(f)
    return out


if __name__ == "__main__":
    import sys
    ops = operations()
    print(len(ops))
    for (c, o, n, k), fs in ops.items():
        if len(sys.argv) < 2 or c.startswith(sys.argv[1]):
            print(f"{c} {o} {n}({', '.join(k)}) {len(fs)}: {fs[0]['name']} -> {fs[0]['result']}")
