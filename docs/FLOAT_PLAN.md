# Plan: binary floating point

Status: draft, 2026-12-26.

## Goal

Two arbitrary-precision binary float types, each operation correctly rounded in every mode and
proved so, as fast as Malachite's:

- `Float`: Malachite's `Float`. A finite nonzero value has exponent `e` (`2^(e−1) ≤ |x| < 2^e`) in
  `[−(2^30 − 1), 2^30 − 1]`; zero is signed; results outside the range overflow to `±∞` or the
  largest finite value, or underflow to `±0` or the smallest positive value, by the rounding mode.
  There are no subnormals.
- `BigExponentFloat`: Malachite's big-exponent float. The exponent is an `Integer`, so nothing overflows
  or underflows, and there is no negative zero (nothing underflows to it).

Both have `NaN` and `±∞`, a precision `p ≥ 1` per value (bits of significand), and return with
each rounded result how it compares with the exact one (`Ordering`).

## Sources

[Azurite](https://github.com/mhogrefe/azurite)'s `AzBigExpFloat` and `AzFloat` (Apache-2.0, by
the same author) are the references for representation, specifications and algorithms; their
algorithms come from Brent and Zimmermann, *Modern Computer Arithmetic* (MCA), Chapter 3. Azurite's
`docs/azfloat_plan.md` records each one's source. `malachite-float` and MPFR are not read (see
[PROVENANCE.md](PROVENANCE.md)); Malachite's public documentation fixes names, the exponent range
and the overflow and underflow rules, and Malachite is timed and compared as a black box.

## Design

| Question | Proposal | Why |
|---|---|---|
| Representation | sign, exponent, precision `p` (`u64`), and a significand of `⌈p/64⌉` limbs, left-aligned: top bit set, the low `64⌈p/64⌉ − p` bits zero; `NaN`, `±∞` and zero as separate variants | Azurite's (after the author's Malachite layout). Same-exponent additions and comparisons go limb by limb with no shift; rounding happens at a fixed bit of the lowest limb. |
| Value | `to_val : BigExponentFloat → Val`, where `Val` is `nan`, `pos_inf`, `neg_inf` or `fin q` with `q : ℚ`: Azurite's `Option EReal` (`none` for `NaN`), restricted to rationals, since every finite float is a dyadic rational. `Float`'s value is its big float's, with the sign of a zero kept beside it, as in `AzFloat` | No reals are needed until square root. |
| Specification helpers | Azurite's, by name: `round_val p mode : Val → BigExponentFloat × Ordering` (Azurite's `roundVal`: the float of precision `p` nearest the value in the mode, with how it compares; `nan` and the infinities exact), then `lift_val f x p mode = round_val p mode (bind (to_val x) f)`, `lift_val2`, `lift_val3`, `lift_val0` for constants and `lift_e` for total functions, with spec functions on `Val` such as `spec_add` (`∞ + (−∞)` is `nan`), `spec_mul` (`0 · ∞` is `nan`) and `spec_div` (`x / 0` is `±∞`). Each operation's contract is an equality, `result ≡ specs.lift_val2 specs.spec_add x y p mode`, as Azurite proves `addPrecRound_eq_liftVal₂`; a value has one representation at a precision, so equality is the strongest claim. `round_val` is a function here: on a rational, the magnitude is `round_div` of the scaled value, Floor and Ceiling turned into Down or Up by the sign, and a carry to `2^p` halved with the exponent raised. | Every contract then has Azurite's shape, so each of its `…_eq_liftVal` proofs is a guide for ours; on rationals the helpers carry over with no change. |
| Real-valued results | square root now, the elementary functions later: a `RVal` over the Dedekind reals of Rattle's logic (`reals.Dedekind`), and `round_val` as a relation, `RoundsVal p mode v result`, with `lift_val`'s shape around it (`LiftsVal f x p mode result`). Constructively a real can't be rounded by a function, which is why Azurite's `ofEReal` uses choice; Rattle's own IEEE semantics states it relationally (`RattleFloats.Rounds`: the real lies between two rationals that round to the same float), and so can we. For square root, the relation follows from integer facts: the floor of the scaled root, exactness and the midpoint test (Azurite's `roundFromFloor`). | Keeps one shape for every operation's contract. Turquoise's `ℚ` is `native.Rat`'s; the reals' rationals are `reals.Rational.Rat`'s, so one bridge lemma joins them when square root arrives. |
| `Float` | the same helpers, then Azurite's `fit_range` (overflow to `±∞` or the largest finite value, underflow to `±0` or the smallest positive value, by the mode, with the zero's sign): `Float`'s add is specified as `fit_range (lift_val2 spec_add …) p mode zero_sign` | Azurite's `AzFloat` layering, at the level of specifications only: the code need not compute the big float first. |
| `Exact` | a precondition, as elsewhere in Turquoise | Malachite panics on an inexact `Exact`; here the caller proves exactness, so nothing checks it. |
| Layering | two crates, `float` and `big_exponent_float` (decided 2026-12-26), over a limb-level core in `limbs/float` that rounds and combines aligned significands and returns the new significand, a small exponent adjustment and the `Ordering`; `Float` keeps its exponent in an `i64` (decided 2026-12-26: fewer overflow checks inside an operation) and checks the range, `BigExponentFloat` keeps an `Integer` | Azurite builds `AzFloat` on `AzBigExpFloat`, so every `AzFloat` operation does `Integer` exponent arithmetic; with word exponents `Float` avoids that, and both types share every proof about significands. The core never sees an exponent, only gaps clamped to a word (a gap past `p + 2` is the far case of addition whatever its size). |
| Precision 0 | not a value: operations take `p ≥ 1` as a precondition | Azurite's `liftVal` takes `[NeZero p]`, and its operations give `NaN` at precision 0 outside the specification; a precondition matches the helpers and removes a case from every proof. |

## Milestones

1. **Representation and value.** The types, their invariants, the value specification, `NaN`,
   `±∞`, zeros, `one`, powers of two; classification and accessors; `neg`, `abs`; exact conversion
   from `Natural` and `Integer`; `to_rational` of a finite value.
2. **Rounding.** From `Natural`, `Integer` and `Rational` at a precision and mode, with the
   `Ordering` (Azurite's `ofAzRatRound`: one rounded division of the scaled numerator); changing
   a float's precision (`set_prec_round`); shifts (exponent only for `BigExponentFloat`; the range
   rule for `Float`); `Float`'s range rule itself.
3. **Comparison.** `partial_cmp` and equality (exponents, then significands), against the values.
4. **Addition and subtraction.** MCA §3.2 as Azurite reorganized it: the near case formed exactly
   on the common scale and rounded once, the far case by a representative `8B ± 2^(e_B − T − 3)`.
5. **Multiplication and squaring.** The full product of the significands rounded once; the short
   product (Azurite's `docs/float_mul_short_product_plan.md`) as a later fast path.
6. **Division.** MCA §3.4.2's single division of the shifted significands, the `Ordering` from
   the remainder.
7. **Square root and reciprocal square root.** MCA §3.5 with the integer square root of
   `natural`, exactness and the midpoint by integer comparisons.
8. **Text and primitive floats.** Malachite's hexadecimal debug format, shortest round-tripping
   decimal output, decimal input rounded at a precision; conversions to and from `f64` and `f32`.
9. **Benchmarks** against `malachite-float` as a black box (it has to be added to the harness).
10. Later: fused multiply-add, rounding to integers, and the elementary functions of MCA
    Chapter 4, in the order Azurite did them (`π`, `ln 2`, `exp`, `ln`, …).

## Special functions

The contracts keep `lift_val`'s shape for any real function, as a relation over the Dedekind reals
of Rattle's logic (`reals`, constructive). What each function needs:

- **A definition in the logic, with bounds.** `reals.Analysis` has `exp` (with its Taylor
  remainder), `log`, `sin`, `cos`, `tan` (with remainders), `π` (between 2 and 4, irrational),
  `asin`, `atan2`, `sqrt`, real powers, Taylor's theorem and integrals. What it lacks (first the arithmetic-geometric mean, on which
  Azurite's `ln` rests, then Gamma, `erf`, Lambert W, the polygammas, …) we define ourselves, in this repository's `lemmas/`, from
  series and integrals as Azurite did, with no change to Rattle.
- **An algorithm that brackets the value**, with an error bound proved from those bounds (MCA
  Chapter 4, as Azurite records for each function), and Ziv's loop around it: raise the working
  precision until no rounding boundary of precision `p` (a float of precision `p + 1`) lies in the
  bracket. Azurite's `Equiv/Ziv.lean` is the template: a bracket with no boundary in it rounds as
  the exact value does, and Rattle's own `RattleFloats.Rounds` has that form already.
- **Termination, for `#[total]`.** The loop ends once the bracket is narrower than the distance
  from the value to the nearest boundary, so it ends whenever the value is apart from every
  boundary: by irrationality (`π`, `ln x` for a float `x ≠ 1`, `exp q` for a rational `q ≠ 0`),
  with the exact cases (`exp 0`, `ln 1`, …) answered first. Whether rounding is possible at a
  working precision is a test the code runs, so from apartness a least working precision that
  passes exists constructively, and the measure counts down to it. Irrationality proofs that
  the library lacks (it has `π`'s and `cos` of a rational) are ours to write, with Azurite's as
  the guide (`irrational_log_rat`, the transcendence of `e`); where one is out of reach for now,
  the function can be left without `#[total]` (a correct result whenever it returns) until it
  is written.

## Open questions

- Names: `Float` and `BigExponentFloat`, Malachite's names (Azurite's `AzFloat` doc comment gives the second).
