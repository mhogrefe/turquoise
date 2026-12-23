# Turquoise plan

Turquoise is a Rattle library with the functionality of Malachite and Azurite: arbitrary-precision
naturals, integers, rationals and floats, and later the computer algebra that Azurite builds on
them. Because Rattle verifies programs down to the executable, the goal for every public function
is Malachite's speed with Azurite's guarantee: a contract that says the result *is* the
mathematical value, proved.

Licensing rules are in [PROVENANCE.md](PROVENANCE.md) and override everything here.

## Status (2026-12-20)

Planning was done on the author's Mac, which cannot run Rattle. Work continues on a Google
Compute Engine VM (`turquoise`, x86-64 Ubuntu 24.04), where:

- Rattle is at `~/rattle` (commit `3237c14`). Its compiler bootstrap
  (`./bootstrap.sh > ~/bootstrap.log`) finished on 2026-12-20, as reported by the author. On the
  first session, confirm that `~/bootstrap.log` ends with "Stages 4 and 5 are equal" and that
  `~/rattle/rattle/build/rattle` exists; there should be no need to bootstrap again.
- The disk was snapshotted after the bootstrap as `turquoise-bootstrapped` (zone
  `us-central1-a`). Restore from it rather than repeating the bootstrap.
- The VM was then resized from `c3-standard-22` to `c3-standard-8` (8 vCPUs, 32 GB). A new
  bootstrap would want the larger machine again.
- Azurite is cloned at `~/azurite` (not yet built; it needs Lean via `elan` and a Mathlib build
  before it can serve as the test oracle).
- Malachite is not on the VM. It may be built and run as an oracle, never read.

Milestone 0 is done: `bazel build //hello` exits 0 on the VM (2026-12-20), and a planted bug in
`hello` is rejected. The bootstrap was confirmed from `~/bootstrap.log`. What the builds teach
us goes in [PROOF_NOTES.md](PROOF_NOTES.md).

**Milestone 1 is done (2026-12-20).** `bazel build //...` exits 0, and nothing uses `axioms`,
`unproved` or `proved = False`. Proved:

- `limbs/value`: `value`, `AreLimbs`, and lemmas on append, bounds, the top limb, take/drop/set,
  injectivity, the first two limbs, and comparison by top differing limb and by length.
- `limbs/cmp`: `cmp_same_length`, comparing equal-length limb slices.
- `base`: the conversion traits `CheckedFrom`, `WrappingFrom`, `OverflowingFrom`,
  `SaturatingFrom`, `ConvertibleFrom`, with their meaning in ℤ (`base/specs/Conversions.antt`),
  between all twelve primitive integer types.
- `natural`: the type with its invariant and model; `from_owned_limbs_asc`, `to_limbs_asc`,
  `limb_count`, `significant_bits`; `From` each unsigned type, `CheckedFrom`/`SaturatingFrom`/
  `ConvertibleFrom` each signed type, and all five conversions to all twelve primitive types;
  `Clone`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, with the order laws.
- `tests/conversions`, `tests/comparison`: proved examples that pin answers from another crate.
- `tests/differential`: a harness in Rattle's Rust dialect (proved safe, so it needs no
  `proved = False`) and `check.py`, which compares it with Python's integers:
  `bazel build //tests/differential && python3 tests/differential/check.py
  bazel-bin/tests/differential/differential`. 13,780 requests by default; 0 disagreements on
  seeds 0–3.

Milestone 2 is under way:

- `limbs/add`, `limbs/sub`: schoolbook addition and subtraction of limb slices (Knuth §4.3.1,
  Algorithms A and S); `limbs/value` gains `value-take-suc`, and `weight-suc` is public.
- `base/src/arithmetic.rt`: the traits `CheckedSub` and `SaturatingSub`.
- `natural`: `Add` and `AddAssign` in all forms (by value and by reference); `Sub` and
  `SubAssign`, which panic only if the difference is negative, as the primitive types' do, and say
  so with `panics_only_if`; `CheckedSub` and `SaturatingSub`, total. All through an internal
  `sub_ref` that requires `other ≤ self`.
- `limbs/shift`, `natural`: `<<`, `>>`, `<<=`, `>>=` by `u8`…`u64` and `usize`.
- `limbs/logic`, `natural`: `&`, `|`, `^` and their assign forms; `base`'s `BitAccess`
  (`get_bit`, `set_bit`, `clear_bit`, `assign_bit`, `flip_bit`) for `Natural`.
- `limbs/mul`, `limbs/div`, and internal `Natural::mul_limb` and `div_mod_limb`.
- `tests/differential` covers all of these; [ALGORITHMS.md](ALGORITHMS.md) lists each function's
  algorithm and known costs.

- `limbs/div`: division by one limb uses the hardware division below 5 limbs and Möller–Granlund
  above (Algorithms 4 and 7, the 64-bit form, after Azurite), with on-the-fly normalization;
  Theorem 2 and its sharper bounds are proved in `limbs/div/proofs/Estimate.antt`. About 25%
  faster than the hardware division on long dividends on this machine (`benches/div_limb`).

The reciprocal by Algorithm 2 is proved too (`reciprocal_by_table`, error bounds in
`limbs/div/proofs/Reciprocal.antt`), but slower than one hardware division on this machine, so
unused.

- `base`: `RoundingMode` (Down, Up, Floor, Ceiling, Nearest, Exact) and the trait `ShrRound`.
  The meaning of each mode for a ratio of naturals is `specs/Rounding.antt` (`round_div`), and
  its theory, after Azurite's `Azurite/Rounding` (Basic, Nat, NatDivPow), is
  `lemmas/Rounding.antt`: the floor is the greatest and the ceiling the least, every mode gives
  one of them, Nearest is closest and even on a tie, an exact ratio stays, and the bit tests of a
  shift.
- `base`: Azurite's general rounding theory, rounding to any target in the extended numbers of any
  ordered field (AnTT's constructive `reals`), for the float specs to come. Azurite's `round` is a
  classical function; here **rounding is a relation**, `Rounds T mode x s`
  (`specs/RoundingTarget.antt`), and there are no axioms. A target says which extended numbers
  are in it, and its tie rule is a proposition (no function on the reals can test evenness). The
  modes are stated as implications with membership (Down: `0 ≤ x → floor`, `x < 0 → ceiling`),
  so that every part is ¬¬-stable; existence is double-negated, and the rest is not.
  - `lemmas/RoundingTarget.antt` (Basic, Extent): the order on extended numbers; floors and
    ceilings are unique, and a member is its own; every mode gives the floor or the ceiling, at
    most one value, and, on a rounding target, one exists (¬¬, every mode but Exact); neighboring
    pairs; a target is `+∞` or unbounded above, and likewise below (¬¬).
  - `lemmas/RoundingSymmetric.antt` (Symmetric): for a target closed under negation, with a tie
    rule that mirrors, rounding `-x` by the negated mode gives the negated result.
  - `lemmas/RoundingReal.antt` (Real): the numbers themselves are a symmetric target with no
    neighbors, and every number rounds to itself.
  - `lemmas/RoundingNat.antt` (Nat): the naturals with `-∞`, ties to even, and the bridge: for
    `x * m ≡ n`, `round_div rm n m` is the rounding of `x` there in every mode (in Exact, when `m`
    divides `n`, as callers prove). So the contracts of `ShrRound` and `DivRound` are this
    rounding.
  - Not yet ported: that the naturals with `-∞` are a rounding target for every `x` (it needs the
    Archimedean property), Extent's finiteness results, Rat (no rational target: `√2`), and Int,
    IntIcc, IntPrecision, Sci, SciPrecision, FixedWidth: they come with integers and floats.
- `natural`: `ShrRound` by `u8`…`u64` and `usize`, by value and by reference, and
  `ShrRoundAssign` (a new trait in `base`), returning the result and its order against the exact
  quotient. Since 2026-12-21, `Exact` is a precondition, not a panic (see below).
- In place: `limbs_add::add_in_place`, `limbs_sub::sub_in_place`,
  `limbs_shift::{shl,shr}_in_place` (with `{shl,shr}_bits_in_place`),
  `limbs_logic::{and,or,xor}_in_place` and `{set,clear,flip}_bit_in_place`. Every assign
  operator of `Natural` (`+=`, `-=`, `<<=`, `>>=`, `&=`, `|=`, `^=`, `set_bit`, `clear_bit`,
  `flip_bit`, `shr_round_assign`) and every by-value form works in the limbs it owns.

- Shifts by every primitive integer type: `<<`, `>>` and their assign forms by `u128` and by
  signed amounts (negative shifts the other way); `ShrRound` and `ShrRoundAssign` by `u128` and
  signed amounts; `ShlRound` and `ShlRoundAssign` (new traits in `base`) by signed amounts. A
  shift left by 2 ^ 64 bits or more panics unless the number is zero. `&a - b` subtracts into
  `b`'s limbs (`limbs_sub::sub_in_place_right`).

Milestone 3 is under way:

- `limbs/mul`: `add_mul_limb_at` (one row of Algorithm M), `mul` (schoolbook, Knuth §4.3.1
  Algorithm M) and `square` (after Azurite's `schoolbookSquareLimbs`: off-diagonal rows,
  doubled, then the diagonal), with the spec `diagonal`.
- `limbs/add`: `add_at`; `limbs/mul`: `sub_mul_limb_at`; `limbs/shift`: `shl` states its length.
- `limbs/div`: Möller–Granlund's `reciprocal_3_by_2` (Algorithm 6) and `div_3_by_2`
  (Algorithm 5, Theorem 3), proved after Azurite's `Reciprocal3By2` and `Div3By2`
  (`proofs/ThreeByTwo.antt`); `div_mod`, Knuth's Algorithm D with the 3-by-2 step, after
  Azurite's `schoolbookDivModLimbs` (`proofs/Schoolbook.antt`).
- `limbs/shift`: `trailing_zeros`.
- `base`: the traits `Square`, `SquareAssign`, `DivRem`, `DivAssignRem`, `Pow`, `PowAssign`,
  `Gcd`, `GcdAssign`, `Lcm` and `LcmAssign`.
- `natural`: `Mul` and `MulAssign` in all forms; `Square` and `SquareAssign`; `Div`, `Rem`,
  `DivRem`, `DivAssign`, `RemAssign` and `DivAssignRem` in all forms, panicking on a zero divisor;
  `Pow<u64>` and `PowAssign` (left-to-right binary); `Gcd`, `Lcm` and their assign forms (Stein's
  binary GCD after Azurite's `gcdBinary`, lemmas in `proofs/Gcd.antt`); `trailing_zeros`.

Decided 2026-12-21 (the author): **`Exact` is a precondition.** Every rounding trait (`DivRound`,
`ShrRound`, `ShlRound` and their assign forms) has a ghost member `allows`, which its method
requires; for `Natural` it is `allows_round rm n m` (`base/specs/Rounding.antt`): in `Exact`, that
`m` divides `n`, and nothing in the other modes. So no rounding operation checks exactness or
panics for it, and `Exact` can dispatch straight to exact division, which Malachite can't do
since its callers may pass `Exact` wrongly. `DivExact` and `DivExactAssign` do the same as
`div_round(…, Exact)`, under a name that is easier to find. A divisor of zero still panics, as
for `/`.

- `limbs/div`: `limb_inverse`, `div_exact_limb` (Jebelean, one odd limb) and `div_exact`
  (Jebelean's rows, an odd divisor of two limbs or more), after Azurite's `DivExact.lean`, with
  the uniqueness argument (`proofs/Exact.antt`): a quotient right modulo `2 ^ (64 m)` and below
  it is the quotient, since an odd divisor can't help a power of 2 divide.
- `natural`: `DivExact`, `DivExactAssign`, `DivRound` and `DivRoundAssign` in all forms, and
  `lcm` by exact division.

Decided 2026-12-21: no Euclidean GCD (the author: it is slow). The quadratic GCD is binary; the
faster quadratic form is the half-binary GCD's word rounds (Azurite's `HalfBinary`), next to do.

- `base`: the traits `FloorSqrt`, `CeilingSqrt`, `CheckedSqrt`, `SqrtRem`, and the assign forms
  `FloorSqrtAssign`, `CeilingSqrtAssign` and `SqrtAssignRem`.
- `natural`: square roots in all those forms, by Zimmermann's divide-and-conquer step (MCA
  Algorithm 1.12, Azurite's `sqrtRem`) down to the core library's `u128::isqrt`
  (`proofs/Sqrt.antt`: the step's identity, and why one correction is enough).

Decided 2026-12-21: radix conversion is divide-and-conquer from the start (the author), with
base 10's limb power `10 ^ 19` as a constant. It is subquadratic once multiplication and division
are (Milestone 5); until then it costs about as much as the quadratic method.

- `base`: the trait `Digits` (`to_digits_asc`, `to_digits_desc`, `from_digits_asc`,
  `from_digits_desc`, with `u64` digits), and `specs/Digits.antt`: `digits_value`, `all_below`,
  `trimmed`, `are_digits`, with lemmas in `lemmas/Digits.antt`.
- `natural`: all four, by divide-and-conquer over a table of `b ^ (e · 2 ^ i)` (MCA §1.7), with
  limb-sized groups of `e` digits at the bottom (`proofs/Digits.antt`).

- `base`: the traits `ToStringBase` and `FromStringBase` (bases 2 through 62; the alphabet from
  Malachite's `to_string_base` docs, cleared in PROVENANCE.md), and `specs/Strings.antt`:
  `digit_char`, `char_digit`, `in_base`, `reads_in_base`.
- `natural`: both, with `Display` proved to write exactly what Rattle's `decimal.of_natural`
  writes (as `u64` does), and `FromStr` proved to accept exactly `decimal.ReadsAs` (an optional
  `+`, then decimal digits), like Rust's integers (`proofs/Strings.antt`).

Decided 2026-12-21: `from_string_base` reads `A` to `Z` as `a` to `z` up to base 36, allows
leading zeros, and takes no sign or spaces; `FromStr`'s error is `()`.

- `natural`: the GCD with word rounds (MCA §1.6.3, as Azurite's half-binary GCD in the
  quadratic range) and a word-sized binary finish; `limbs_mul::mul_sub_mul` and `mul_add_mul`
  apply a cofactor matrix's row in one pass (`proofs/Gcd.antt`). `benches/gcd` times it;
  Malachite and GMP were timed as black boxes on the same pairs (results in ALGORITHMS.md).
- `limbs/asm`: `add_into`, `mul_1` and `add_mul_1` in machine code for x86-64-v3, proved against
  Rattle's assembly model; `limbs_mul::mul` and `square` run their rows on `add_mul_1`.
- `limbs/product` (named `limbs/toom` until 2026-12-23; Milestone 5 begins): Karatsuba's method (MCA Algorithm 1.2, subtractive) and
  its squaring form on slices, Toom-3 (MCA Algorithm 1.4) from 300 limbs, and `mul`, which cuts
  the longer operand into pieces as long as the shorter. `natural` multiplies and squares
  through it. Plan and measurements: [MUL_PLAN.md](MUL_PLAN.md).
- `limbs/quotient`: Burnikel–Ziegler division (MCA Algorithm 1.8, after Azurite's
  `recursiveDivModLimbs`) in place on slices, over `limbs_div::div_mod` below 60 limbs of divisor
  or quotient, and Newton–Barrett division (MCA Algorithms 3.5 and 2.5) from 3200 limbs of divisor
  with a quotient as long; `natural` divides through it. Correctness is proved without
  normalization or the reciprocal's accuracy (each correction loop ends by a measure), which only
  decide the speed. Next for division: wrap-around and short products in the reciprocal and in
  Barrett's step, Newton for long quotients over shorter divisors (Azurite's ranges), and an
  in-place schoolbook base case.

Next: faster linear kernels for Toom, then Toom-3 squaring and Toom-4 (MUL_PLAN.md).

Decided 2026-12-20: multiplication and division of a `Natural` by one limb are internal
(`pub(crate)` or in `limbs/`), not public mixed operations. As in Malachite, mixed
`Natural`-by-primitive operations are left out to keep the API from multiplying; users convert
the limb to a `Natural`, which is cheap.

Decided 2026-12-20: `significant_bits` returns `u128`, not `u64`. Rattle bounds a `Vec`'s length
only by `2 * length < 2 ^ 64`, so a `u64` count can't be proved not to overflow; the author chose
a wider result over an invariant capping the number of limbs.

## What Rattle gives us, and what it costs

Findings from reading `anthropics/rattle` at commit `3237c14` (2026-12-17):

- **Contracts over mathematical values.** In a clause a `u64` is a natural number (`ℕ`) and a
  `Vec<u64>` is a `List ℕ`. A type can carry `ghost` invariants and a `Model` that says what
  contracts see. `Natural`'s model is simply `ℕ`, so `add`'s contract can read
  `ensures { result ≡ self.now + other.now }`.
- **The primitives we need exist with contracts:** `u64::carrying_add`, `borrowing_sub`,
  `carrying_mul`, `carrying_mul_add` (all specified as exact equations over `ℕ`),
  `leading_zeros`, `trailing_zeros`, `count_ones`, wrapping ops, `u128`, `Simd<T, N>`, and
  verified inline assembly (`asm fn`) for the hottest loops.
- **No run-time checks.** `+`, `[i]`, `as`, `<<` are proof obligations, not panics. Good for
  speed; every limb loop needs its bounds proved.
- **AnTT has nearly all of Mathlib translated**, so later specifications (ℤ, ℚ, ℝ, primes,
  polynomials) have a library to be stated against, as Azurite's are against Mathlib.

Costs and risks:

| Risk | Consequence | Mitigation |
|---|---|---|
| Only x86-64 Linux with AVX2; bootstrapping the compiler needs 32 GiB and 4–6 h on 12 cores | **This Mac (arm64, 18 GB) cannot build or check Turquoise.** | A Linux x86-64 machine is step 0. See open question 2. |
| "Research preview. Not maintained"; known soundness holes | Language may never change, or break without notice | Pin the Rattle commit; record it here; keep proofs free of anything the threat model lists as a hole. |
| Bazel only, no package manager | Turquoise is a Bazel module with `local_path_override` to a Rattle checkout | Copy `rattle/tests/outside`. |
| A build reproves a whole crate after any edit; per-declaration step limit can't be raised | Big crates are slow, big functions fail | Many small crates (~1,000 lines each); small functions with named clauses; mathematics in `lemmas/`. |
| Raw pointers need hand-written separation-logic proofs | In-place limb code is expensive to prove | Use slices, indices, `split_at_mut`; raw pointers and `asm fn` only in a tiny kernel crate, last. |
| Tactics do no induction; library contracts are incomplete (iterators especially) | More hand-written lemmas than in Lean | `for` loops with invariants; build a limb-arithmetic lemma library early. |
| Types are linear unless `Drop` | `Natural` needs `#[derive(Drop)]`; generic code needs `T: Drop` | Convention. |

## Crate layout

One Bazel module, crates layered so that an edit reproves little:

```
turquoise/
  MODULE.bazel              rattle via local_path_override, pinned commit
  limbs/                    slice-level kernels on &[u64] / &mut [u64]; no Natural
    value/                    specs + lemmas only: the value of a limb list (shared by all)
    add/ sub/ cmp/ shift/ mul1/ div1/ logic/ ...   one crate per kernel family
  natural/                  the Natural type and its API, calling limbs/*
  integer/  rational/  float/
  base/                     traits, RoundingMode, generators (Malachite-base's role)
  ...                       polynomials, matrices, residue rings, primality (Azurite's scope)
  tests/  bench/            unproved binaries: differential tests and timing
  docs/
```

Each crate has `src/` (`.rt`), `specs/`, `proofs/`, and `lemmas/` where other crates need its
mathematics.

## Milestone 1: `Natural`

The representation the author specified: `Small(u64)` or `Large(Vec<u64>)`, where a `Large`
vector has at least two limbs and a nonzero last limb. Limbs are little-endian.

The sketch below was written before any build. It compiled almost as written; the proved
version is `natural/src/lib.rt`, whose `Large` invariant states the top limb with `get_or`.

```rattle
#![targets("x86_64-linux")]
#![total]

use std::marker::Model;

#[derive(Drop)]
pub enum Natural {
    Small(u64),
    Large {
        limbs: Vec<u64>,
        ghost long: { 2 ≤ length limbs },
        ghost trimmed: { get_elem? limbs (length limbs - 1) ≢ Some 0 },
    },
}

impl Model for Natural {
    ghost Value = { ℕ };
    ghost Small = { λ it. it };
    ghost Large = { λ limbs. specs.value limbs };
}
```

```antt
-- specs/Lib.antt (in limbs/value, re-exported)
abbrev pub value : List ℕ → ℕ
value [] = 0
value (x ∷ rest) = x + 2 ^ 64 * value rest
```

Notes on the design:

- Ghost fields are shown in Rattle's tests only on struct-like variants, so `Large` is written
  `Large { limbs }` rather than `Large(Vec<u64>)`. To confirm on first build whether a tuple
  variant can carry them.
- **The invariant makes the representation canonical.** A `Large` value is at least `2^64`
  (two limbs, top one nonzero) and a `Small` value is below it, so the model function is
  injective. This is the first real lemma, and it is what lets `==` compare representations.
- Because contracts see only `ℕ`, callers in other crates never see limbs; the invariant reaches
  them only through `ensures` clauses.

Deliverables, in order:

1. `limbs/value`: `value`, and the lemmas everything else will lean on — `value (xs ++ ys)`,
   `value xs < 2 ^ (64 * length xs)`, `value` of `take`/`drop`/`set`, top-limb-nonzero ⇒ lower
   bound, and injectivity on equal-length lists.
2. `natural`: the type; `ZERO`, `ONE`, `from(u64)`; `try_into u64`; `limb_count`,
   `significant_bits`; an internal `from_limbs(Vec<u64>) -> Natural` that trims and demotes
   (`ensures { result ≡ specs.value limbs.old }`) — every later operation finishes through it;
   `clone`; `PartialEq`/`Eq`/`Ord` with their law proofs.
3. A differential test binary (`proved = False`) against an independent oracle, and a
   planted-bug check that the proofs reject wrong code.

Exit criterion: `bazel build //natural` exits 0 with no `axioms`, no `unproved`.

## Later milestones

| # | Scope | Published sources (to go in `bibliography.md`) |
|---|---|---|
| 0 | Toolchain on Linux; `MODULE.bazel`; a hello crate that proves | — |
| 1 | `Natural` core (above) | — |
| 2 | Linear-time: add, sub (checked / saturating / requiring `a ≥ b`), compare, shifts, bitwise logic, bit access, mul and div by one limb, `u128`/primitive conversions | Knuth TAOCP vol. 2 §4.3.1 |
| 3 | Quadratic: schoolbook mul and square, long division, pow, binary and Euclidean GCD, sqrt, quadratic radix conversion and `Display`/parse | Knuth §4.3.1 Algorithm D; Möller–Granlund (division by invariant integers); Brent–Zimmermann |
| 4 | `Integer` (sign + `Natural`), `Rational` (reduced pair); floor/ceiling/rounding division families; `RoundingMode` | — |
| 5 | Subquadratic: Karatsuba, Toom-3 and up, FFT/NTT multiplication, Burnikel–Ziegler and Newton division, Lehmer / half-GCD, subquadratic radix conversion, modular arithmetic (Montgomery, `mod 2^k`) | Karatsuba; Toom; Bodrato–Zanoni; Schönhage–Strassen / Harvey; Burnikel–Ziegler; Brent–Zimmermann |
| 6 | `base`: numeric traits, exhaustive and random generators, `to_sci`/`from_sci_string` | Azurite; Malachite-base items only once cleared in PROVENANCE.md |
| 7 | `Float`: arbitrary-precision, correctly rounded arithmetic, then elementary and special functions | Azurite's `AzBigExpFloat` (design and proofs); MPFR and `malachite-float` algorithms are off limits |
| 8 | Azurite's wider scope: `ZMod`, polynomials (uni- and multivariate), matrices, Gaussian integers, primality (Miller–Rabin + ECPP checker, APR-CL), factoring | Azurite and its bibliography |
| 9 | Kernel tuning: thresholds measured here, SIMD, `asm fn` for the addition, multiply-by-limb and multiply-add kernels | own measurements |

Milestones 2–4 give a usable, fully proved library. 5 and 9 are what make it competitive with
Malachite. 7 and 8 are each as large as everything before them.

## Workflow for each function

Adapted from the `rattle` skill's `references/large.md`:

1. **Settle the contract** in terms of the model (`result ≡ a.now * b.now`). Ask what a lazy
   implementation could return and still satisfy it.
2. **Check provenance**: name the paper or the Azurite file the algorithm comes from.
3. **Plain version first** — follows the spec, easy to prove, becomes the oracle and the source
   of lemmas. Run and test it unproved before proving.
4. **Prove**: loop invariants first, then the goals the default tactic leaves, with the
   mathematics in `lemmas/` citing no goal.
5. **Fast version under the identical contract**; heuristics (thresholds, splits) kept out of
   the proof behind narrow functions whose `requires` asks only for validity.
6. **Plant bugs** and watch the proof fail; time on inputs not tuned on.
7. Update the module map and bibliography.

Azurite's proofs are the map for step 4: for each `Azurite/AzNat/Foo.lean` there is an
`Equiv/Foo.lean` whose lemma statements show which invariants worked. The proofs do not port
mechanically (Lean tactics vs. AnTT terms), but the statements and induction structure do.

Machine rules: builds capped at 4 jobs (`bazel --jobs=4`) on the author's machines; the author is
told before any benchmark is run so the machine can be kept quiet.

## Conventions (proposed, following Azurite)

- Every source file starts with a copyright header with `SPDX-License-Identifier: Apache-2.0`.
- `docs/module_map.md` lists every crate; `docs/bibliography.md` every source.
- No `axioms`, no `unproved`, no `proved = False` outside `tests/` and `bench/`.
- Public functions are `#[total]`.

## Open questions for the author

1. ~~**Azurite's license.**~~ Resolved 2026-12-20: Turquoise is Apache-2.0, the same license as
   Azurite and Rattle, and the Turquoise author is Azurite's author, so Azurite material may be
   used freely.
2. ~~**Where does Rattle run?**~~ Resolved: on a Google Compute Engine x86-64 Linux VM,
   prepared by `scripts/setup-vm.sh`. Work moves there; sessions run inside `tmux`.
3. ~~**Where should the Rattle checkout live?**~~ Resolved: `~/rattle`, at commit `3237c14`
   (a shallow clone). Skill paths such as `rattle/docs/GUIDE.md` are relative to it. The Bazel
   module is the `rattle/` folder inside it, so `MODULE.bazel` overrides to `../rattle/rattle`.
4. **Which parts of Malachite are entirely yours?** Likely candidates to ask about when we reach
   them: `malachite-base` traits and generators, `RoundingMode`, the public API shape of
   `Natural`/`Integer`/`Rational`. Nothing is assumed cleared.
5. ~~**Test oracle.**~~ Resolved: prefer Azurite as the oracle (`AzNat` already matches all of
   Malachite's `Natural` functionality). Malachite may also be run as a black box — executed,
   never read.
6. ~~**Scope of "Azurite's functionality".**~~ Resolved: the computable types, plus only the
   formalized theory those types actually need for their proofs. Azurite's `Texts/` and
   `Theory/` are not ported for their own sake.
7. **API naming:** Malachite's names (`Natural`, `div_mod`, `significant_bits`) throughout?
