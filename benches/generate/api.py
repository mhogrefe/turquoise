# Copyright 2027 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0
"""Reads the public functions of Turquoise's crates from their sources: `functions()` gives one entry for each, with the types and names of
its parameters. Macro-made functions are not seen, and the parts that `Float` and `BigExponentFloat` share (they return a `CoreFloat` or a cell)
are left out."""
import glob, os, re

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def split(s):
    """`s` at the commas that are in no brackets."""
    out, depth, cur = [], 0, ""
    for ch in s:
        if ch in "(<[":
            depth += 1
        if ch in ")>]":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    return [x for x in out + [cur.strip()] if x]


def signature(text):
    """The parameters `(name, type)` and the result type of what follows a function's name."""
    text = re.sub(r"^<.*?>(?=\()", "", text.replace("->", "→"))
    depth = 0
    for i, ch in enumerate(text):
        depth += ch == "("
        depth -= ch == ")"
        if depth == 0:
            break
    params = []
    for p in split(text[1:i]):
        if p in ("self", "mut self"):
            params.append(("self", "T"))
        elif p in ("&self", "&'a self"):
            params.append(("self", "&T"))
        elif p == "&mut self":
            params.append(("self", "&mut T"))
        else:
            n, t = p.split(":", 1)
            params.append((n.replace("mut ", "").strip(), re.sub(r"&'\w+ ", "&", t.strip())))
    rest = text[i + 1:].strip()
    result = re.sub(r"\s*(\{|where).*$", "", rest[1:].strip()) if rest.startswith("→") else ""
    return params, result.replace("→", "->")


def functions():
    out = []
    crates = ["natural", "integer", "rational", "float", "big_exponent_float", "modular"] + sorted(glob.glob("limbs/*", root_dir=ROOT))
    for crate in crates:
        for path in sorted(glob.glob(f"{ROOT}/{crate}/src/*.rt")):
            owner = trait = None
            module = os.path.basename(path)[:-3]
            lines = open(path).read().split("\n")
            for i, line in enumerate(lines):
                m = re.match(r"(?:unsafe )?impl\b\s*(?:<[^{]*?>\s+(?=[A-Z&]))?(.*?)\s*(?:where.*)?\{?$", line)
                if m:
                    head = m[1]
                    trait, owner = head.rsplit(" for ", 1) if " for " in head else (None, head)
                    owner = re.sub(r"&'\w+ ", "&", owner).strip()
                    if trait:
                        trait = re.sub(r"\bl\b, |<l>|&'\w+ ", lambda k: "&" if k[0][0] == "&" else "", trait).strip()
                elif line.startswith("}"):
                    owner = trait = None
                m = re.match(r"(\s*)pub (?:const |asm )?fn (\w+)(.*)", line)
                if not m and trait:
                    m = re.match(r"(    )fn (\w+)(.*)", line)
                if m and (m[1] == "" or owner):
                    params, result = signature(m[3])
                    if re.search(r"\b(CoreFloat|Found|Raising)\b", " ".join([result] + [t for _, t in params])) and crate == "float" and m[2] != "from_core":
                        continue
                    out.append(dict(crate=crate, module=module, owner=owner if m[1] else None, trait=trait if m[1] else None, name=m[2], params=params, result=result))
    return out


if __name__ == "__main__":
    import collections
    fs = functions()
    print(len(fs), collections.Counter(f["crate"] for f in fs))
    print(collections.Counter(f["result"] for f in fs if f["crate"] in ("natural", "integer", "rational", "float")).most_common())
    print(collections.Counter(t for f in fs if f["crate"] in ("natural", "integer", "rational", "float") for _, t in f["params"]).most_common())
