# Copyright 2027 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0
"""The benchmark suite's operations: `suite()` gives `(group, name, Turquoise's expression, counterpart, functions covered)` for each, and `skipped()` the
public functions that no operation covers, with the reason."""
import re
import table as T
from ops import bare, operations

COPY = {"u64", "i64", "u128", "i128", "f64", "f32", "bool", "u8", "usize"}
LITERAL = re.compile(r"-?\d+$|true$|false$|HS$|S$")


def operand(tok, ty):
    """The text of an operand for a parameter of the type `ty`."""
    if LITERAL.match(tok):
        t = {"HS": "hs", "S": "s"}.get(tok, tok)
        if bare(ty) == "u128" and t in ("hs", "s"):
            t += " as u128"
        if bare(ty) == "Integer":
            t = f"Integer::from({t}i64)"
        if t.startswith("-") and bare(ty) in ("i64", "T"):
            t += "i64"
        return "&" + t if ty.startswith("&") else t
    v = f"p.{tok}[i]"
    if ty.startswith("&"):
        return "&" + v
    return v if ty in COPY else v + ".clone()"


def call(f, toks, prec="s"):
    """A call of the function `f` with the operands `toks`."""
    toks = list(toks)
    args, recv, pre, post = [], None, "", ""
    owner = f["owner"] or ""
    for n, t in f["params"]:
        if t == "RoundingMode":
            args.append("RoundingMode::Nearest")
        elif n in ("prec", "out_prec") or f["name"].startswith("integer_and_fractional_parts") and t == "u64":
            args.append(prec)
        elif t.startswith("&mut"):
            v = "r" if n == "self" else "r2"
            pre += f"let mut {v} = {operand(toks.pop(0) if n == 'self' else 'e' if bare(owner) == 'BigExponentFloat' else 'x', 'T')}; "
            post += f", {v}"
            if n == "self":
                recv = v
            else:
                args.append("&mut " + v)
        elif n == "self":
            tok = toks.pop(0)
            if t == "&T":
                recv = f"p.{tok}[i]"
            elif owner.startswith("&"):
                recv = f"(&p.{tok}[i])"
            else:
                recv = f"p.{tok}[i].clone()"
        else:
            ty = t if t not in ("Self", "&Self") else t.replace("Self", bare(owner))
            args.append(operand(toks.pop(0), ty))
    a = ", ".join(args)
    e = f"{recv}.{f['name']}({a})" if recv else f"{bare(owner)}::{f['name']}({a})"
    return f"{{ {pre}let o = {e}; (o{post}) }}" if pre else e


def representative(fs):
    """By reference and with a precision and a rounding mode, if there is such a form."""
    def score(f):
        n = f["name"]
        return ("assign" not in n and not any(t.startswith("&mut") for _, t in f["params"]), "_prec_round" in n, "_prec" in n or "_round" in n,
                sum(t.startswith("&") for _, t in f["params"]) + (f["owner"] or "").startswith("&"))
    return max(fs, key=score)


def float_operands(name, kinds):
    """The operands of an operation of floats, `self` first."""
    if name in T.FLOAT_OPERANDS:
        return T.FLOAT_OPERANDS[name]
    base = re.sub(r"_(pi|with_period)$", "", re.sub(r"_rational$", "", name))
    pools = {k: list(v) for k, v in T.FLOATS.items()}
    if base in T.BELOW_1:
        pools["Float"], pools["Rational"] = ["f"], ["h"]
    if base in T.ABOVE_1:
        pools["Rational"] = ["g"]
    if name in T.WHOLE:
        pools["Float"] = ["t"]
    literal = T.OPERANDS.get("with_period" if "with_period" in name else re.sub(r"_rational$", "", name), [])
    out, literal = [], list(literal)
    for k in kinds:
        out.append(literal.pop(0) if k in ("u64", "i64") else pools[k].pop(0))
    return out


def big(toks, kinds):
    """The pools of `BigExponentFloat`s in place of the `Float`s, for the operands of that type."""
    return [{"x": "e", "x2": "e2", "n": "en", "t": "et", "y": "ey", "z": "ez", "w": "ew", "f": "ef"}.get(t, t) if k in ("BigExponentFloat", "Self") else t for t, k in zip(toks, kinds)]


def counterpart(name, toks):
    """GMP's or MPFR's calls for an operation of floats."""
    if name in T.FLOAT:
        return T.FLOAT[name]
    if name.endswith("_rational"):
        b = name[:-9]
        c = T.unary(b + "_of_float" if b in ("power_of_2", "power_of_10") else b, "t3")
        if c:
            k, e = c.lstrip("~").split(":", 1)
            return f"~{k}: mpfr_set_q(t3, {toks[0]}, N);{e}"
    return T.unary(name, toks[0]) if toks else None


HELPERS = [
    (r"(^into_core|^from_float|^out_of_memory|^mul_finite|_parts|_parts_owned|_word|_parts_sticky|_two_words|_four_words|_words_four|_words_two|_words_one|_high_words)$|^(bit\w+_less$|and_not_less$|sub_ref$|set_u128$|ones_from$|sub_owned$|sub_from_owned$|round_guarded|round_cell$|exp_far$|round_limbs|round_above|mirror|finite_|raised_to_one$|^sound$|^binade$|agm_far$|shl_any|power_of_five|round_decimal|round_natural|read_|f64_|f32_|rounded_digits|shortest_digits|term_count$|count$|halvings|exp_burst|exp_halved|exp_unit|series|waves|ln_2_split|pi_split|ascii_string|in_base_bytes|from_base_bytes|decimal_bytes|from_numeral|fmt_to|agm_fixed|exponent$|exp_fixed|ln_fixed|fit_range|add_in_width|sub_in_width|bit_at$|sin_cos_|floor_|table|unit$|cmp_(limbs|whole|ratio|significands|finite)$|partial_cmp_(limbs|signed)$)",
     "a helper of other crates, public only because Rattle has no visibility between a crate and the world"),
]
KEEP = {"integer_and_fractional_parts", "from_sign_and_abs", "floor_sqrt", "sin_cos_pi", "sin_cos_with_period", "sin_cos_rational", "sin_cos_pi_rational",
        "sin_cos_with_period_rational", "sign_and_parts"}


def helper(name):
    if name in KEEP:
        return None
    for r, why in HELPERS:
        if re.search(r, name):
            return why
    return None


def suite():
    out = []
    for (crate, owner, name, kinds), fs in operations().items():
        if crate.startswith("limbs") or crate == "modular" or helper(name) or not owner:
            continue
        # `Natural::sub_ref` isn't a form of `-`: its caller proves that the difference isn't negative.
        fs = [f for f in fs if f["name"] != "sub_ref"]
        label = f"{owner}.{name}"
        f = representative(fs)
        prec = "s"
        if crate in ("float", "big_exponent_float"):
            has_self = any(n == "self" for n, _ in f["params"])
            if name == "fmt":
                f = next(x for x in fs if x["trait"].startswith("Display"))
            taken = [bare(t) for n, t in f["params"] if t != "RoundingMode" and n not in ("self", "prec", "out_prec") and not name.startswith("integer_and")]
            full = (["Rational" if bare(f["owner"]) == "Rational" else "Float"] if has_self else []) + ["Float" if k in ("BigExponentFloat", "ComparableFloat", "ComparableBigExponentFloat", "Self") else k for k in taken]
            toks = ["x"] if name == "fmt" else float_operands(name, full)
            if name in ("add_mul_rational", "sub_mul_rational"):
                toks = ["x", "y", "q"]  # y · p is x.
            if name in ("from_float_prec", "set"):
                prec = "hs"
            comparable = owner in ("ComparableFloat", "ComparableBigExponentFloat")
            peer = T.FLOAT.get("ComparableFloat." + name) if comparable else counterpart(name, toks)
            if crate == "big_exponent_float":
                toks = big(toks, (["Rational" if bare(f["owner"]) == "Rational" else "Self"] if has_self else []) + taken)
            if comparable:
                k = "x" if owner == "ComparableFloat" else "e"
                m = {"eq": "==", "partial_cmp": "partial_cmp", "cmp": "cmp"}[name]
                a, b = f"{owner}(p.{k}[i].clone())", f"{owner}(p.{k}2[i].clone())"
                e = f"{a} == {b}" if m == "==" else f"{a}.{m}(&{b})"
                out.append((crate, label, e, peer, fs))
                continue
        else:
            k = f"{owner} {name}({', '.join(kinds)})"
            if k not in T.NUMBERS:
                if k == "Rational sign_and_parts()":
                    continue
                raise SystemExit("not in the table: " + k)
            if name == "div_exact":
                out.append(("exact", label, T.EXACT[label][0], T.EXACT[label][1], fs))
                continue
            toks, peer = T.NUMBERS[k]
            toks = toks.split()
            if any(n == x for n, x in [(name, "shl"), (name, "shr")]) and "i128" in kinds:
                label += "_i128"
        if label == "Rational.from":
            label += "_" + kinds[0].lower()
        if name == "fmt":
            e = f'format!("{{}}", p.{toks[0]}[i])'
        else:
            try:
                e = call(f, toks, prec)
                if name == "significand":
                    e += ".is_some()"
                if label in ("Float.to_integer", "Float.to_natural"):
                    e = f"guards::{name}(&p.{toks[0]}[i])"
                if label in ("BigExponentFloat.to_integer", "BigExponentFloat.to_natural"):
                    e = f"guards::big_{name}(&p.{toks[0]}[i])"
                if name in ("increment", "decrement"):
                    e = e.replace("let o = ", "if !r.is_normal() { panic!(); } let o = ")
            except IndexError:
                raise SystemExit(f'too few operands for {label}: {toks} {f}')
        out.append((crate, label, e, peer, fs))
    for crate, d in T.EXTRA.items():
        for n, x in d.items():
            out.append((crate, n, x[0], x[1], []))
    for t, k in (("Float", "x"), ("BigExponentFloat", "e")):
        c = "float" if t == "Float" else "big_exponent_float"
        for n, e in (("shl", f"p.{k}[i].clone() << 37u64"), ("shr", f"p.{k}[i].clone() >> 37u64"), ("shl_i64", f"p.{k}[i].clone() << -37i64"), ("shr_i64", f"p.{k}[i].clone() >> -37i64")):
            out.append((c, f"{t}.{n}", e, T.FLOAT[n], []))
    for n in ("shl_round", "shr_round"):
        out.append(("float", f"Float.{n}", f"p.x[i].clone().{n}(37u64, RoundingMode::Nearest)", T.FLOAT[n], []))
    return out


def operand_types(f):
    """The types of the operands, without `self`, precisions and rounding modes."""
    return [bare(t) for n, t in f["params"] if t != "RoundingMode" and n not in ("self", "prec", "out_prec") and not f["name"].startswith("integer_and")]


def forms():
    """`(group, operation, label, call)` for every form of the operations of floats and numbers that isn't the one `suite` times."""
    out = []
    for x in suite():
        fs = x[4]
        if len(fs) < 2 or x[0] == "exact":
            continue
        rep = representative(fs)
        owner, name = x[1].split(".")
        for f in fs:
            if f is rep or name == "fmt":
                continue
            if x[0] in ("float", "big_exponent_float"):
                has_self = any(n == "self" for n, _ in f["params"])
                full = (["Rational" if bare(f["owner"]) == "Rational" else "Float"] if has_self else [])
                full += ["Float" if k in ("BigExponentFloat", "Self") else k for k in operand_types(f)]
                # A second place for the result isn't an operand.
                raw = (["Rational" if bare(f["owner"]) == "Rational" else "Self"] if has_self else []) + operand_types(f)
                full, raw = [[k for k, t in zip(l, (["T"] if has_self else []) + [t for n, t in f["params"] if n != "self" and t != "RoundingMode" and n not in ("prec", "out_prec")]) if not (t.startswith("&mut") and has_self)] for l in (full, raw)]
                if name == "power_of_2" and "u64" in full:
                    toks = ["5"]
                else:
                    toks = float_operands(name, full)
                if name in ("add_mul_rational", "sub_mul_rational"):
                    toks = ["x", "y", "q"]
                if x[0] == "big_exponent_float":
                    toks = big(toks, raw)
            else:
                toks = T.NUMBERS[f"{owner} {name.replace('_i128', '')}({', '.join(k if k != 'Self' else owner for k in operand_types(f))})"][0].split()
            if name == "to_integer" or name == "to_natural":
                sign = "" if name == "to_integer" else "|| r.is_sign_negative() "
                if f["name"].endswith("_round"):
                    out.append((x[0], x[1], f"{owner}.{f['name']}:v", f"{{ let r = p.t[i].clone(); if !r.is_finite() {sign}{{ panic!(); }} r.{f['name']}(RoundingMode::Nearest) }}"))
                    continue
            # `add` of `&Natural` and `&Natural`, and so on.
            kinds = "".join("r" if t.startswith("&") else "m" if t.startswith("&mut") else "v" for n, t in ((n, (f["owner"] if n == "self" and t == "T" and (f["owner"] or "").startswith("&") else t)) for n, t in f["params"]) if t not in ("RoundingMode", "u64", "i64", "u128", "i128"))
            try:
                e = call(f, toks, "hs" if name in ("from_float_prec", "set") else "s")
            except IndexError:
                raise SystemExit(f"too few operands for {x[1]}: {toks} {f}")
            if f["name"] in ("pow", "pow_assign", "power_of_2"):
                e = re.sub(r"\((-?)(\d+)\)", lambda m: f"({m[1]}{m[2]}{'i64' if m[1] else 'u64'})", e)
            if f["name"] == "unsigned_abs_ref":
                e += ".clone()"
            out.append((x[0], x[1], f"{owner}.{f['name']}:{kinds}", e))
    return out


if __name__ == "__main__":
    import collections
    s = suite()
    print(len(s), collections.Counter(x[0] for x in s))
    names = collections.Counter(x[1] for x in s)
    print([n for n, c in names.items() if c > 1])
    print("no counterpart given:", [x[1] for x in s if x[3] is None])
    for x in s:
        print(x[1], "|", x[2], "|", x[3])
