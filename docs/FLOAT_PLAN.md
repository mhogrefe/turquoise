# Plan: binary floating point

Status, 2026-12-25 (milestone 2; what came later is below). Crates `float_core` (then called `big_exponent_float`) and `float` have:

- the representation, the model and value, the special values, classification, negation and
  absolute value;
- exact conversion from `Natural` and `Integer`, at the least precision that holds the number, as
  Malachite documents (Azurite's `ofAzNat` used the bit length; its author is changing it to match);
- the rounding target `float_set p`, and the binade lemmas: rounding in every mode, for either sign;
- the specification helpers `RoundsVal` and `LiftsVal`, and the uniqueness of their answers;
- the bridge from a rounded natural number to a float that satisfies `RoundsVal`.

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
and the overflow and underflow rules, and Malachite's results are compared as a black box's.

## Design

| Question | Proposal | Why |
|---|---|---|
| Representation | sign, exponent, precision `p` (`u64`), and a significand of `⌈p/64⌉` limbs, left-aligned: top bit set, the low `64⌈p/64⌉ − p` bits zero; `NaN`, `±∞` and zero as separate variants | Azurite's (after the author's Malachite layout). Same-exponent additions and comparisons go limb by limb with no shift; rounding happens at a fixed bit of the lowest limb. |
| Value | `to_val : BigFloat → Option (Ext R)` for any ordered field `R` (Rattle's `reals.Field.OrderedField`), with `Ext` the extended numbers of base's rounding targets (`specs/RoundingTarget.antt`): Azurite's `Option EReal`, `none` for `NaN`. A finite float's value is a rational (`finite_value`, in `native.Rat`, which the reals' ℚ is), put into `R` by `rat`. `Float`'s value is its big float's (`to_big`), the zero's sign kept beside it, as in `AzFloat`. Built in milestone 1; `to_val-of_nat` checks it. | One value type for rational and real results, in the same `Ext` as base's `Rounds`, which earlier sessions ported from Azurite's `Rounding/Basic.lean` generically over the ordered field. |
| Specification helpers | Azurite's, by name, as relations on base's `Rounds`: `RoundsVal p mode v (x, o)` (Azurite's `roundVal`: `x` is the float of precision `p` that `Rounds (float_set p) mode` gives for `v`, and `o` how it compares; `NaN` and the infinities exact), `LiftsVal f a p mode r = RoundsVal p mode (bind (to_val a) f) r`, `LiftsVal2`, `LiftsVal3`, `LiftsVal0` for constants and `LiftsE` for total functions, with spec functions on values such as `spec_add` (`∞ + (−∞)` is `NaN`), `spec_mul` (`0 · ∞` is `NaN`) and `spec_div` (`x / 0` is `±∞`). Each operation's contract is `LiftsVal2 spec_add a b p mode result`, Azurite's `addPrecRound_eq_liftVal₂`; base's uniqueness of roundings makes it as strong as an equality. For rational results a computable `round_val` on ℚ (the magnitude by `round_div` of the scaled value, Floor and Ceiling turned into Down or Up by the sign, a carry to `2^p` halved with the exponent raised) is proved to satisfy `RoundsVal`, and is what code follows. | Every contract has Azurite's shape, so each of its `…_eq_liftVal` proofs is a guide; the relation is needed anyway for real results, since constructively no function rounds every real. |
| Real-valued results | square root now, the elementary functions later: the same `LiftsVal`, with `R` the Dedekind reals (`reals.Dedekind`). For square root, `RoundsVal` follows from integer facts: the floor of the scaled root, exactness and the midpoint test (Azurite's `roundFromFloor`). | No second shape of contract: Rattle's own IEEE semantics also rounds reals by a relation (`RattleFloats.Rounds`). |
| `Float` | Azurite's `AzFloat` layering of specifications, with its overflow and underflow rules (Malachite's documented ones). `fit_range r p mode zero_sign` is Azurite's `fitRange`, a function on the model: an exponent above `2^30 − 1` gives `±∞` (Nearest, Up, and Ceiling or Floor toward the sign) or `±` the largest finite value of precision `p`; below `−(2^30 − 1)`, in a directed mode the smallest positive value (away from zero) or `±0`, and in Nearest the smallest positive value when `|r| > 2^(−2^30 − 1)`, or `= 2^(−2^30 − 1)` with the tag showing `|r|` below the exact magnitude, else `±0`; the tag is adjusted to match; an exact zero gets `zero_sign`. Each `Float` operation's contract is the big-float lift passed through it, as in Azurite's `addPrecRound_eq`: `LiftsValF2 f zs a b p mode result = (r : BigFloat × Ordering) × LiftsVal2 f (to_big a) (to_big b) p mode r × (result ≡ fit_range r p mode (zs a b mode))`, with Azurite's sign rules for exact zeros (`addZeroSign`: `−0` only for `(−0) + (−0)`, or for an exact cancellation in Floor; `x.signBit == y.signBit` for products). Azurite's `clampReal` (the same rules stated on the value) follows as a lemma: `clamp` and `to_val-fit` (`float/specs/Clamp.antt`, `float/lemmas/Clamp.antt`). | The overflow and underflow behaviour is part of every `Float` contract, in one place, and the big-float proofs carry over unchanged. |
| `Exact` | a precondition, as elsewhere in Turquoise | Malachite panics on an inexact `Exact`; here the caller proves exactness, so nothing checks it. |
| Layering | `float_core`, which has `CoreFloat` (called `big_exponent_float` until 2027-01-01), then `float`, then `big_exponent_float`, whose numbers are `Float`s except where the exponent is out of range; all over a limb-level core in `limbs/float` that rounds and combines aligned significands and returns the new significand, a small exponent adjustment and the `Ordering`; `Float` keeps its exponent in an `i64` (decided 2026-12-26: fewer overflow checks inside an operation) and checks the range, `BigExponentFloat` keeps an `Integer` | Azurite builds `AzFloat` on `AzBigExpFloat`, so every `AzFloat` operation does `Integer` exponent arithmetic; with word exponents `Float` avoids that, and both types share every proof about significands. The core never sees an exponent, only gaps clamped to a word (a gap past `p + 2` is the far case of addition whatever its size). |
| Precision 0 | not a value: operations take `p ≥ 1` as a precondition | Azurite's `liftVal` takes `[NeZero p]`, and its operations give `NaN` at precision 0 outside the specification; a precondition matches the helpers and removes a case from every proof. |

## Milestones

1. **Representation and value.** The types, their invariants, the value specification, `NaN`,
   `±∞`, zeros, `one`, powers of two; classification and accessors; `neg`, `abs`; exact conversion
   from `Natural` and `Integer`; `to_rational` of a finite value.
2. **Rounding.** From `Natural`, `Integer` and `Rational` at a precision and mode, with the
   `Ordering` (Azurite's `ofAzRatRound`: one rounded division of the scaled numerator); changing
   a float's precision (`set_prec_round`); shifts (exponent only for `BigExponentFloat`; the range
   rule for `Float`, done); `Float`'s range rule itself.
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
9. **Benchmarks.**
10. Later: fused multiply-add, rounding to integers, and the elementary functions of MCA
    Chapter 4, in the order Azurite did them (`π`, `ln 2`, `exp`, `ln`, …).

## Milestone 2 in detail

Done (2026-12-25):

- `lemmas/Dyadic.antt`: fractions of naturals and `pow2` with integer exponents in ℚ (products,
  equality and order by cross-multiplying, `pow2-add`, `pow2-le`), and where a float value lies
  against a binade's scale `2^k` (`on-scale`, `below-scale`, `top-scaled`, `tie-coord`).
- `specs/Target.antt`: `float_set p : Target R`, Azurite's `floatSet p`: `±∞` and numbers equal to
  `rat q` for a float value `q` of precision `p`; ties to the even coordinate on the neighbors'
  common scale.
- `lemmas/Binade.antt`, **the binade lemmas** (Azurite's `val_round_precisionSet`, for `x ≠ 0`).
  Constructively there is no `⌊log₂ |x|⌋` of a real, so the binade is a hypothesis, which code
  always has. For `x = y · 2^k` with `2^(p−1) ≤ y < 2^p`, `rounds-binade` gives
  `Rounds (float_set p) m x (fin (r · 2^k))` from `Rounds naturals-or-bot m y (fin r)` in every
  mode; `rounds-binade-neg` gives `Rounds (float_set p) (negate m) (−x) (fin (−r · 2^k))`. The
  ceiling may be `2^p · 2^k`, a float of the next binade. With base's `rounds-natural` this is
  `round_div` of the scaled numerator directly.
  - The negatives are proved directly. Base's `rounds-neg` wants a `RoundingTarget`, which needs
    floors of every real. It also wants `Symmetric`, whose tie rule would mean classifying every
    neighbouring pair of floats. Base's `floor-neg` and `ceiling-neg` now come as `floor-neg-of`
    and `ceiling-neg-of`, which need only closure under negation (`float-has-neg`).
- `specs/Lift.antt`, **the specification helpers**, Azurite's by name, generic over the ordered
  field: `RoundsVal p mode v (x, o)` (`roundVal`: NaN and the infinities exact; for a number `r`,
  `x`'s value is the rounding of `r` to `float_set p`, a finite nonzero `x` has precision `p`, and
  `o` compares the two), `LiftsVal`, `LiftsVal0`, `LiftsVal2`, `LiftsVal3` and `LiftsE`.
- `lemmas/Unique.antt`: `rounds_val-unique`, so `RoundsVal` has at most one answer among valid
  floats, and a contract stated with it is as strong as an equality. It rests on `to_val-unique`
  (a valid float of precision `p` is determined by its value) and `finite-inj` (a finite value
  determines sign, exponent and significand).
- `lemmas/Bridge.antt`, **the bridge from a rounded natural to a float**: `of_rounded s k p r` is
  the float of value `±r · 2^k` at precision `p` (for `r = 2^p`, the carry, `2^(p−1) · 2^(k+1)`).
  `rounds_num-of_rounded` shows that, for `x = y · 2^k` in the binade and `r` the naturals'
  rounding of `y` with comparison `o`, it satisfies `RoundsNum p mode x … o` and is valid;
  `rounds_num-of_rounded-neg` gives `−x` by `negate mode`, with `reversed o`.

- `src/conversion.rt`, **from `Rational` at a precision and mode** (Azurite's `ofAzRatRound`),
  `from_rational_prec_round`. Its contract is `RoundsVal {R = ℝ} p rm (some (fin (rat q)))`, over
  the Dedekind reals, so the function is level-polymorphic (`<level l> … where l >= 1`). In
  Exact the caller proves that `q` is a float of precision `p` (`allows_float`). It panics only
  when `p` or a bit length of `q` reaches `2^62` (`specs/Convert.antt`, `from_rational_panics`). Two private steps: `round_scaled` brings
  `N/D` into one binade, and `round_in_binade` divides once and builds the float, proved by
  `lemmas/Convert.antt`'s `rounds-div` (base's `rounds-natural`, then the bridge) and
  `member-divides` (a float in the binade has `D | N`: it is its own floor, `⌊N/D⌋ · 2^k`).

- `src/precision.rt`, **`from_float_prec_round` and `set_prec_round`** (Azurite's `setPrecRound`),
  with contract `LiftsE (λ v. v) x p rm`; in Exact the caller proves that the value is a float
  of precision `p` (`allows_float`). To fewer bits, the significand `m` of width `w` gives
  `N = m`, `D = 2^(w − p)` to `rounds-div` (`lemmas/Precision.antt`'s `value-shr`,
  `aligned-binade`), so a rounded shift replaces the division; to more, `rounds_num-widen`.

- `from_natural_prec_round` and `from_integer_prec_round` (`src/conversion.rt`), by one shift at
  the magnitude's bit length; contract `RoundsVal (some (fin (rat v)))` with `v` the number
  (`specs/Convert.antt`'s `int_value` for an integer). The rounding branch of all three is
  `round_parts` (`src/precision.rt`), whose contract is `rounds-div`'s for every exponent.
- `x << k` and `x >> k` for every primitive integer `k` (`src/shift.rt`): `shift_by`, exact, with
  `to_val-shift_by` for the value, `x · 2^k`.

- `float/src/range.rt`, **`fit_range`** (Azurite's `fitRange`, `specs/Range.antt`), proved equal to
  its spec by the tactic. One change from Azurite, which has no Exact mode: in Exact the
  caller proves that the result is in range, where Malachite panics.
- `float/src/conversion.rt`: `Float`'s `from_rational_prec_round`, `from_natural_prec_round`,
  `from_integer_prec_round`, `from_float_prec_round` and `set_prec_round`, with contracts
  `FitsVal` and `LiftsEF`: the big float's correct rounding `r`, and `result ≡ fit_range r p mode zs`
  (an exact zero is `+0`; rounding a float keeps a zero's sign).
- `float/src/shift.rt`, **shifts for `Float`** (2026-12-26; `specs/Shift.antt`): `shl_round`,
  `shr_round` and their `_assign` forms in a mode, `<<`, `>>`, `<<=`, `>>=` in Nearest, for every
  primitive integer amount, a negative one shifting the other way. `shift_round x k mode` is
  `fit (Big.finite s (e + k) p m) Equal p mode s` for a finite `x`, and keeps NaN, `±∞` and a
  signed zero with `Equal`; in Exact the caller proves that the result is in range
  (`allows_shift`). In range, only the `i64` exponent
  changes (in place for the `_assign` forms); otherwise the exponent is made as an `Integer` and
  `fit_range` applies the range rules. Every contract went through the default tactic. Probed
  against Malachite's public API at the edges (overflow and underflow in all five modes, a
  half-minimum product, `u64::MAX`, `i64::MIN` and `u128` amounts, a negative zero): the same
  results and orderings.

- `float/specs/Clamp.antt`, **Azurite's `clampReal`** (2026-12-26): `clamp p mode f o`, the
  table of Malachite's overflow and underflow rules on the value `f` of a correctly rounded
  nonzero result, written as Azurite's `if`/`else` chain with `native.Rat`'s tests (`f` is a
  rational, since every finite result is). `float/lemmas/Clamp.antt`, `to_val-fit`: for a finite
  nonzero aligned big float, `to_val (fit r o p mode zs).0 ≡ some (clamp p mode (value of r) o)`
  (Azurite's `toVal_fitRange_finite`). The proof puts an aligned float in its binade
  `[2^(e-1), 2^e)` over `ℚ`, so each exponent test of `fit` decides `clamp`'s comparisons, and
  shows Nearest's underflow test on the significand (`m` not a power of 2) to be `clamp`'s test
  against `2^(-2^30-1)`. The bounds are shut definitions named through `pow2`.
  **The `Ordering` of `fit`** (2026-12-26, `fit-compares`, Azurite's `tag_fitRange_roundVal`):
  for a correct rounding `(b, o)` of `x` (`RoundsNum`), the ordering `fit` returns compares its
  float's value with `x`. One assumption Azurite doesn't need: `x` is `Located`, comparable with
  every rational both ways (`located-rat`: every rational is). Where `fit` replaces `b` by a
  boundary `c`, the claim is strict (`c < x`, say), and the contradiction from monotonicity
  (`round-le`, `le-round`: Azurite's `round_le_of_le`) gives only `¬ (x ≤ c)`; for a constructive
  real that is `c < x` only by Markov's principle. All of today's operations have rational exact
  values; an irrational one (a square root) would need `x` apart from the few boundary values.

- `limbs/float` (crate `limbs_float`), **the limb-level core**, begun: `round(xs, b, p, rm)`
  rounds a number of exactly `b ≥ p` bits to an aligned significand of `⌈p/64⌉` limbs, with a
  `carry` flag (the rounding reached `2^p`: the significand is `2^(64l−1)` and the exponent rises
  by one) and the `Ordering`, all proved against `round_div rm N 2^(b−p)`; `widen(xs, b, p)` is the
  exact case `b ≤ p`. The mode is the caller's, already mirrored for a negative sign. It never sees
  an exponent. `limbs_add` gained `add_limb_in_place` (an increment whose carry runs up).

Next, in order:

1. **Use the core further**: `BigExponentFloat`'s `round_parts` calls `round`, or `round_word`
   for `p ≤ 64` (no allocation), through `round_significand`; Exact is decided from the core's
   `Ordering`. `limbs_shift::shr` makes each limb independently and pushes instead of zeroing
   (2026-12-26), which took 1024 limbs to 32775 bits from 343 ns to 84. Against MPFR
   (ALGORITHMS, `from_float_prec_round`): ahead for one-limb inputs to one word, 5–8 ns behind
   for longer ones, 2.3× behind at 256 limbs to 8199 bits and 15% behind at 1024. `Float`'s
   conversions from naturals, integers and floats have word-exponent paths (2026-12-26):
   `CoreFloat::magnitude_parts` and `prec_round_parts` return the significand, a carry
   flag and the ordering, with contracts that hold for every exponent (or name the bit length as
   a `u128`), so `Float` keeps an `i64` and calls `fit_range` only out of range. One limb to 53
   bits: 26 ns to 15 from a natural, 42 to 13 from a float. `BigExponentFloat`'s own conversions
   are now thin wrappers over the same functions. Rationals followed (`rational_parts`), with an `i128` exponent.
2. **Addition and subtraction** (step 4 above), done (2026-12-26): `add_prec_round_ref_ref`,
   `sub_prec_round_ref_ref` and their `prec` and `round` forms, against `specs/Add.antt` (the
   values' `spec_add`, NaN for `∞ − ∞`, Azurite's `addZeroSign`). The near case rounds the exact
   integer sum once (`integer_parts`); the far case reads `⌊2x⌋` from `b`'s top bits and reuses
   the rational conversion's `round_guarded`, so its cost does not grow with the gap. The same
   answers as Malachite on 930,250 mixed sums and differences, but slow
   (ALGORITHMS). The rational conversion and comparison were done before it.
3. **Faster addition**, done (2026-12-26): a word path (`add_words`: `p, p_b, p_c ≤ 64`, one-limb
   significands, `u128` arithmetic and `round_word`, no `Natural` until the result), a near case
   that shifts only the operand that needs it and adds the other into that buffer, a far case
   that rounds from `b`'s significand itself (`round_above`, through `limbs_float::round_fixed`),
   and `limbs_shift::shl` allocating once. One limb: 118 ns to 35; 256 limbs far:
   1102 to 404 (ALGORITHMS). Then (2026-12-26) the near sum is rounded in its own buffer
   (`limbs_float::round_owned`), two operands on one scale are added by reference with no shift,
   and the in-place right shift lost a branch per limb: a near addition now takes
   714 ns at 256 limbs. Then (2026-12-26)
   the gap: the limbs of `m_c` below the top `p + 2` bits of the sum are read only for a sticky
   bit (`limbs_float::gap_sum`, then `integer_parts_sticky`, which rounds `n` with that bit set as
   it would round `n·2^(64q) + lo`), and `limbs_add::add_in_place` and `limbs_sub::sub_in_place`
   carry in a loop of their own: a gap now takes 541 ns at 256 limbs. Then (2026-12-26) the gap in one pass: the sum is formed one limb below `b`'s
   scale, `m_c`'s limbs added or subtracted shifted as they are read (`limbs_float::gap_sum_split`),
   and rounded in the top part's own buffer with the guard limb below it (`round_pair`): a gap
   now takes 497 ns at 256 limbs. Then (2026-12-26) the shifted loops take two limbs a step, keeping the carry in the flag: a gap
   that is not a multiple of 64 bits is 17% faster at 256 limbs, 8% at 64.
4. **The traits and the by-value forms**, done (2026-12-26): `Add`, `Sub`, `AddAssign` and
   `SubAssign` for `Float` and `&Float`, and the `_val_val`, `_val_ref`, `_ref_val`, `_assign` and
   `_assign_ref` forms of `add_prec_round`, `add_prec`, `add_round` and their `sub_` twins, all
   through the `_ref_ref` forms. A trait's `gives` must be in `Type 0` and the rounding relation
   over ℝ is in `Type 1`, so `gives` states the rounding over ℚ (`specs.Add.AddGives`), and a
   transfer lemma carries a rounding over any ordered field down to ℚ (`base/lemmas/Transfer.antt`,
   then `big_exponent_float`'s and `float`'s). The lemma is generic, so multiplication, division
   and the square root can state their traits the same way. From 65 to 256 bits
   the by-value and assign forms of the sum write over an operand's limbs (2026-12-31); at other sizes they
   reuse no buffer yet (ALGORITHMS).
5. **Multiplication** (step 5 above), done (2026-12-26): `mul_prec_round`, `mul_prec`,
   `mul_round` in all the forms of addition, and `Mul` and `MulAssign`, as the full product of the
   significands rounded once by `integer_parts`, with a `u128` path for one-word significands.
   The same results as Malachite on 558,150 products of mixed floats (`benches/float_mul`).
   When the result has half the operands' precision, the product is still formed whole (ALGORITHMS).
6. **The short product for a low precision**, done (2026-12-26): for a precision well below the
   operands', only their top `⌊prec/64⌋ + 3` limbs are multiplied
   (`limbs_float::short_product_split`); the product brackets the exact one and nearly always
   decides the rounding, else the whole product is formed. To half the operands' precision this is
   1.4× faster at 16 limbs, 2× at 32 and 2.7× at 256. This is phase 3 of Azurite's `docs/float_mul_short_product_plan.md`; its phases
   1 and 2, a high-half product when the precision is the operands', were done on 2027-01-02
   (`float/src/high_product.rt`, `limbs_product::high_columns`), from 10 to 499 limbs.
7. **Squaring**, done (2026-12-26): `square_prec_round_ref` and its `_prec`, `_round`, by-value
   and `_assign` forms, and `Square`/`SquareAssign` (`src/square.rt`), with the spec of
   multiplication at `(x, x)`. The significand is squared (`Natural::square`), on the short path
   only its top limbs. The times are in ALGORITHMS.
8. **Division**, done (2026-12-26): `div_prec_round_ref_ref` and its `_prec`, `_round`, by-value,
   `_val_ref`, `_ref_val` and `_assign` forms, and `Div`/`DivAssign` (`src/div.rt`,
   `specs/Div.antt`). The quotient `⌊m_x·2^(64z) / m_y⌋` of the significands with a sticky bit
   (`limbs_float::quotient_split`) is rounded by `integer_parts_sticky`, whose new `ratio` clause
   says that such a quotient rounds as `N / D` does; one-word significands to at most 64 bits
   take one or two `u128` divisions and allocate nothing. The same results as Malachite on
   566,150 quotients (`benches/float_div`). **Slow** to half the precision from 16 limbs
   (no truncated division yet) and by a one-limb divisor below 256 limbs. See `docs/ALGORITHMS.md`.
9. **The truncated division**, done (2026-12-26): for a precision below the operands',
   `quotient_split` divides by only as many top limbs of the divisor as the quotient has. If the
   remainder is above the quotient, as it nearly always is, that is the quotient of the whole
   operands; else they are divided in full. To half the operands' precision: 1.4× faster at 16
   and 32 limbs, 1.7× at 64 and 2.3× at 256; about 2× behind MPFR from 16.
10. **The allocations of short operands**, done (2026-12-26), counted at 2 limbs with hardware
   breakpoints. Sums, products and squares already made one a result, about a fifth of their
   time; a quotient made four. Now it makes one: a divisor with its top bit set is not shifted or
   copied, and the division is done in the dividend's buffer, whose upper limbs become the
   quotient (`limbs_div::div_mod_in_place`, also the base case of `limbs_quotient::div_dc`). To
   the operands' precision: 139 ns to 71 at 2 limbs, 168 to 96 at 4, 287 to 193 at 8, 6% to 21%
   less above. The rounding helpers are inlined, which took 4 to 8 ns off a sum of 2 to 16 limbs.
11. **The reciprocal**, done (2026-12-26): `reciprocal_prec_round_ref` and its `_prec`, `_round`,
   by-value and `_assign` forms, and `Reciprocal`/`ReciprocalAssign` (`src/reciprocal.rt`,
   `reciprocal` in `specs/Div.antt`). It is `div_finite` with the dividend 1, so it needs only a proof that
   `2^63 · 2^(1 − 64)` is 1. The same results as Malachite on 252,630 reciprocals
   (`benches/float_recip`). Newton's reciprocal would be faster from about 1000 limbs (ALGORITHMS).
12. **Done 2026-12-27**: the square root (step 7 above), `Float::sqrt_prec_round_ref` and its forms
   and the traits `Sqrt` and `SqrtAssign`. A new crate, `limbs/sqrt`, takes integer roots in place
   on limbs, and `natural`'s roots go through it too. The spec is over ℝ, with `reals`' `sqrt`; a
   trait's claim about it is in `Type 1`, so the traits have a level. What rounds is not the root
   but an integer cell around it (`float_core/lemmas/Cell.antt`), which any function with a
   floor and a sticky bit can use. The same results as Malachite on 252,630 roots
   (`benches/float_sqrt`).
13. **Done 2026-12-27**: the reciprocal square root (the rest of step 7),
   `Float::reciprocal_sqrt_prec_round_ref` and its forms and the traits `ReciprocalSqrt` and
   `ReciprocalSqrtAssign`. Newton's method on limbs (`limbs/sqrt/src/reciprocal.rt`) proves a
   bracket for its own result from the last residual, and the rare result too near a boundary is
   settled in integers. The same results as Malachite on 252,630 of them
   (`benches/float_reciprocal_sqrt`).
14. **Done 2026-12-27**: `Exact` is a precondition in both float crates, as the plan's table says
   (they had panicked instead). `allows_exact p mode v` asks, in `Exact`, that `v` is a float of
   precision `p` and in range. `lemmas/Exact.antt` shows how to meet it: name a float with that
   value (`exact-of-float`), or see an `Equal` from another mode (`exact-if-equal`); `tests/exact`
   does both from another crate. Writing it showed that `FitsVal`, every `Float` operation's
   contract, had not said that the big float it fits is valid, so a significand that is not
   aligned, with an exponent as far out of range as one likes, met it too. It says so now, and
   `fits_val-unique` proves that it has at most one answer. Sums no longer panic for precisions
   of `2^62` or more (`shl_wide`).
15. **Done 2026-12-27**: short products in the reciprocal square root. A step below 380 limbs forms
   only the middle limbs of `x y²` and the high ones of the correction (`limbs_product::mul_from`):
   the bracket of the step before proves that the limbs it leaves out are 0. 1.04× faster at 16
   limbs, 1.17× at 32, 1.28× at 64 and 1.16× at 256, with the same results.
16. **Done 2026-12-27**: the hexadecimal format, for both float types. `to_hex_string` and `{:#x}`
   write the exact value and the precision (`0x1.8#2`), as Malachite does for its
   `ComparableFloat`; `from_hex_string` reads it back. The contracts name one text for each float
   (`hex_text`) and at most one float for each text (`ReadsHex`), and `hex-round-trip` proves that
   every valid float is read from its own text, in either case. The text of 16005 mixed floats is
   the same as Malachite's, in both cases (`benches/float_hex`). Malachite's plain `Float`
   leaves out the precision; Turquoise's has it.
17. **Done 2026-12-27**: conversions with `f64` and `f32`, for both float types. `from_f64` is exact,
   at the least precision that holds the value, as in Malachite; `from_f64_prec_round` rounds; and
   `to_f64_round` rounds once to what an `f64` holds at that size, subnormal values, overflow and
   underflow included, and returns how the result compares. The contract is `RoundsIeee`
   (`float_core/specs/Ieee.antt`): the rounding of the value to the format's set of numbers,
   as the `f64` of Rattle's own IEEE model that has it. `ieee-unique` proves that it has one
   answer, and `ieee-back` that every `f64` but NaN comes back from `Float` as it was, in every mode
   and with the sign of a zero. The same results as Malachite on 40,050 bit patterns and 60,005
   floats in five modes, and as MPFR on the latter (`benches/float_prim`). Malachite's `try_from`
   is left out: the ordering says whether the conversion was exact.
18. **Done 2026-12-27**: decimal input, for both float types. `from_decimal_string_prec_round` rounds
   the number in a text once, to any precision and in any mode; `from_decimal_string` and `FromStr`
   follow Malachite's rules for the precision (`0.1#53`, or by the number of digits). What a text
   denotes is Rattle's own grammar of an `f64`'s text (`float_core/specs/Decimal.antt`), and
   `None` means that it denotes nothing. The same results as Malachite on 60,000 texts and as MPFR
   on 160,000 in five modes, ties and the ends of the range among them (`benches/float_dec`).
   An exponent beyond an `i64` is read, where Malachite gives `None`.
19. **Done 2026-12-27**, the end of step 8: decimal output, for both float types. `{}` and
   `to_decimal_string` follow Malachite: `1 + ⌈p log₁₀ 2⌉` significant digits for the precision `p`,
   correctly rounded, a tie to the even digit, zeros at the end kept (`0.10000000000000001`,
   `1.0000000000000000`); `{:#}` and `to_decimal_string_with_precision` add the precision
   (`0.10000000000000001#53`), as Malachite's `ComparableFloat` does. The text is Malachite's on
   60,008 floats. The contract is `Digits` in `float_core/specs/Rounded.antt`.
   `to_shortest_string` instead writes the shortest decimal that rounds to the float, the nearest of
   several, and the greater on a tie (`IsShortest` in `specs/Shortest.antt`): Rust's digits for an
   `f64` at 53 bits. Azurite's differs at ties, which go to even. `decimal-round-trip` and
   `shortest-round-trip` prove that either text with the precision is read back as the same float,
   the sign of a zero included. Unlike Malachite, `{}` obeys the formatter's width and `+`, as an
   integer's text does; a precision (`{:.3}`) is ignored, as Malachite does.
20. (done 2026-12-27) `partial_cmp_abs` and `eq_abs`; the total order `total_cmp` and `ComparableFloat`
   (Malachite's); `Clone` for both float types; and exact comparisons by value with `Natural`, `Integer`,
   `Rational`, `u64`, `i64`, `u128`, `i128`, `f64` and `f32`. Rattle's `PartialOrd` compares values of one
   type only, so these are methods (`partial_cmp_natural`, …). `benches/float_cmp_numbers` agrees with
   Malachite 0.14 on all of them. Absolute comparisons with other types aren't there yet.
21. (done 2026-12-27) `is_integer` and Malachite's `round_to_integer_prec_round` family: a float rounded
   once to an integer that a precision holds. `benches/float_whole` agrees with Malachite 0.14 in value,
   precision, ordering and flag.
22. (done 2026-12-27) `Float` to `Integer` and `Natural`: rounded (`to_integer_round`, `to_natural_round`, with
   preconditions where Malachite's `rounding_from` panics) and exact (`to_integer`, `to_natural`, an
   `Option`). `benches/float_integer` agrees with Malachite 0.14 in value and ordering.
23. (done 2026-12-27) `round_to_integer_then_prec_round`: to an integer, then to a precision, two roundings
   in one pass. `benches/float_then` agrees with Malachite 0.14 in value, precision and ordering, in all 25
   pairs of modes other than Exact.
24. (done 2026-12-27) `round_to_integer_ties_away_then_prec_round`: the first rounding to the nearest integer
   with ties away from zero (`integers-away`, a target with that rule for ties). `benches/float_then` agrees
   with Malachite 0.14 on it too.
25. (done 2026-12-27) `round_to_integer_ties_away_prec` and `round_to_integer_ties_away`: one rounding to the
   nearest integer that a precision holds, with ties away from zero. `benches/float_whole` agrees with
   Malachite 0.14 on them too, in value, precision, ordering and flag.
26. (done 2026-12-27) `fractional_part` and `integer_and_fractional_parts`, at any precision and in any mode:
   `x` less the integer that it rounds to toward zero, rounded once (`specs/Fraction.antt`).
   `benches/float_fraction` agrees with Malachite 0.14 on both, in value, precision and ordering.
27. Fused operations, rounded once. (done 2026-12-28) `add_mul` and `sub_mul`: the exact product, then `add_finite`,
   whose exponents may now pass the range of a float (`specs.Add.Wide`) and whose precisions are `u128`; words
   without allocation, and a product far below the first operand isn't formed (`specs/AddMul.antt`).
   `benches/float_fused` agrees with Malachite 0.14 in value, precision and ordering. `mul_add_mul` and
   `mul_sub_mul`: one product is formed, and the other added as in `add_mul`, so only one is formed if the other is
   negligible (`specs/MulAddMul.antt`); `benches/float_products` agrees too. With a rational factor: item 29.
28. (done 2026-12-28) Small helpers: `ulp`, `increment` and `decrement`, `min` and `max` in every form, `is_power_of_2`,
    `power_of_2` at any precision, `get_min_prec`, the significand, and constants at any precision. `increment` and
    `decrement` ask for a finite nonzero float, where Malachite panics. Left out: `classify`, `complexity`,
    `to_non_nan`, `to_finite` and their like.
29. (done 2026-12-30) Functions with rational operands. A rational number is in general no float of any precision, so converting it first
    would round twice; Malachite's functions of these names give the exact result, rounded once. `Float` with `Rational`: the sum,
    difference, product and quotient, and the quotient the other way, with their operators; `max_rational` and `min_rational`; `add_mul_rational`,
    `sub_mul_rational`, `mul_add_mul_rational` and `mul_sub_mul_rational`; `agm_float_rational`. Of rationals alone: `sqrt_rational`,
    `reciprocal_sqrt_rational`, `exp_rational`, `ln_rational`, `ln_1_plus_x_rational`, `exp_x_minus_1_rational`, `log_base_2_rational`, `log_base_10_rational`, `log_base_rational`,
    `log_base_power_of_2_rational`, their `_1_plus_x` forms, `power_of_2_x_minus_1_rational`, `power_of_10_x_minus_1_rational`,
    `power_of_2_rational`, `power_of_10_rational`, `rational_pow_rational` and `agm_rational`, and `pow_rational` and `rational_pow` with a float. They agree with Malachite 0.14 in value, precision and ordering, in
    five rounding modes (`benches/float_with_rational`, `benches/float_of_rational`, `benches/float_fused_rational`). Three choices: `log_base_power_of_2_rational` of 1 is always `+0`, `Rational - Float` of
    equal numbers is `+0`, as Malachite's documentation says (0.14 gives `-0`, 0.15.0 `+0`), and no function panics on long operands.
    A new function of a float gets its rational variants in the same step, as `ln` did.
    `BigExponentFloat` has the arithmetic ones too (see "BigExponentFloat" below); the special functions are next.
30. **Done**: Elementary functions: `π`, `ln 2`, `exp`, `ln` and the AGM, each by the fastest algorithm known, not Azurite's where that
   is slower, however hard the proof is:
   - **`π`: Chudnovsky's series by binary splitting**, about 47 bits a term. Azurite sums Machin's formula (4.6 bits a
     term for `arctan(1/5)`) and doesn't prove Chudnovsky's identity (its `Theory/Chudnovsky` is another theorem, on algebraic
     independence). The identity is the hardest proof here. The published proofs use modular forms (L. Milla, arXiv
     1809.00533) or modular equations of degree 41 (J. Guillera, arXiv 2003.06668). The proof here uses neither, only real integrals
     of one curve `f x = 4x³ − g₂x − g₃`, `g₂ = 163 · 53360`, `g₃ = 163² · 185801`, whose real root is `e`. Let `A` be the integral of
     `1/√f` from `e` to `∞`, `B` that of `1/√(−f)` from `−∞` to `e`, and `C_A`, `C_B` those of `x/√(±f)` without their infinite
     parts, `C_A = lim (∫ − √R)` and `C_B = lim (∫ + √R)`. The steps, each checked numerically first (`B`, `A²` and the final series to 10⁻⁶⁶ or better, the relations with `C_A` and `C_B` to 10⁻⁹ or better):
     1. `B = √163 · A` and `C_B + √163 · C_A = − 1448 · √163 · A`, by the substitution `X = φ x`, the multiplication by `√−163`. It
        needs `(φ′)² f = g φ` for a rational function `φ` of degree 163. **Done**, all of it: `isogeny` in
        `float/lemmas/ChudnovskyMap.antt` is that equation, an identity of degree 489 that the checker computes at 490 numbers.
        `ChudnovskyGrowth.antt` shows that `φ` rises and goes to infinity, by comparing lists of coefficients. `ChudnovskyPeriods.antt` has the two relations,
        `first_kind` and `second_kind`, as equations between real numbers. There is no integral up to `∞`: with `x = e + s²`, `f` is
        `4 s² (s⁴ + p s² + h²)`, and `s ↦ h / s` folds the far half onto the near one, so `A` is twice an integral from 0 to `√h`
        (`EllipticIntegral.antt`). `excess` is the integral of the second kind less its infinite part, so `C_A = e · A + excess`. The twist is
        scaled by 163: `whole′ = whole` and `excess′ = 163 · excess + (326 r + 790876) · whole`, where `r = e − 1702`.
     2. Legendre's relation, `A · C_B − B · C_A = π`. **Done**. `PeriodFamily.antt` has the integrals of `y² = v⁴ + 2c v² + 1` as functions
        of `c`, `a c = 2 ∫₀¹ dv/y` and `e c = 2 ∫₀¹ v² dv/y − √(2 + 2c)`, and their equations `2(1 − c²) a′ = c a + e` and
        `2(1 − c²) e′ = − (a + c e)`. By those, `a c · e (−c) + a (−c) · e c` is constant. `Legendre.antt` shows that it is `− π`, its limit
        for `c → 1`. `ChudnovskyLegendre.antt` scales this to the curve and its twist, and with step 1 gets `periods-π`:
        `326 · Ω · Ξ + (326 r + 790876) · Ω² = − √163 · π`, where `Ω = A` and `Ξ` is the curve's `excess`.
     3. `A²` and `A · C_A` by the series, `A² √(12 g₂) = π² Σ (6k)! (−1)ᵏ / ((3k)! k!³ 640320³ᵏ)`. **Done**, for partial sums and with an
        explicit remainder, so there is no infinite series in it, and no Clausen's formula. `PeriodSeries.antt`: three combinations of the partial sums with the
        factors 1, `k` and `k²`, as functions of `c`, have the same linear differential equations as `a²`, `a (a + e)` and `(a + e)²`, but for one term
        with `n³ (α n) Xⁿ⁻¹`, where `α k = (6k)! / ((3k)! k!³)`. `Contraction.antt`: three functions with those equations that are 0 at `c = 1` are as small as
        that term, since the curve's `c` is only `1.2 · 10⁻¹⁶` from 1. `PeriodSquare.antt` joins the two. `ChudnovskySeries.antt` is the result for
        the curve, with `γ = (π/2)²`, `K = 6523260`, `h² = 3r² + 10212r + 6515992`, `p = 3r + 5106` and `ε = n³ (α n) / 640320³ⁿ`: `Ω²` is `γ s₀ / √K` up to `66 γ ε` (`Ω-series`),
        and `Ω Ξ` is `− γ p (h² s₀ + 2 (3 h² − 2 K) s₁) / (2 K √K)` up to `132 γ ε` (`Ξ-series`).
     4. The three together. **Done**: `chudnovsky` in `ChudnovskyFormula.antt` says that `426880 √10005 / π` is the sum over `k < n` of
        `(−1)ᵏ (6k)! (13591409 + 545140134 k) / ((3k)! k!³ 640320³ᵏ)`, up to `2³⁶ ε`, for each `n ≥ 1`. `ε` is at most `n³ / 151931373056000ⁿ`
        (`ε-size`), so a term gives 47 bits. The true remainder is smaller by a factor of about `126 n²`,
        measured up to `n = 20`; if that goes on, the slack costs at most two terms up to `n = 10¹²`. The two coefficients come out of `r` by its cubic equation (`coefficient₀`, `coefficient₁`),
        and `α k = (6k)! / ((3k)! k!³)` is `α-is`. The proof uses no axiom, no modular form and no infinite series.

     The code: **Done**. `natural::splitting::pi_split` sums pairs of terms, and `Float::pi_prec_round` (`float/src/pi.rt`) takes one square
     root, one product and one division, with the retry loop of `ziv.rt`. `PiSeries.antt` joins the splitting to the series (`S-whole`) and shows that the
     terms are enough (`rest-small`), `PiDigits.antt` has the error of the quotient (`pi-near`). From 128 bits on it is
     1.3 to 3.2 times as fast as MPFR, which is 15% faster at 64 bits.
   - **`ln 2`: Zuniga's series by binary splitting**, 11.9 bits a term, one series where Azurite sums three. Done: the sum as an
     exact fraction (`natural::splitting::ln_2_split`); and that `n` terms, `T / Q`, fall short of `2 · ln 2` by at most `(3/2) / 3888ⁿ`
     (`ln_2-bracket` in `float/lemmas/Ln2.antt`); and that `ln 2` is apart from each rational (`ln_2-rat_apart` in
     `float/lemmas/ExpApart.antt`); and the
     function, `Float::ln_2_prec_round`, with a retry loop whose end is proved (`float/src/ln_2.rt`). `float/src/ziv.rt` and `float/lemmas/Settles.antt` serve the other functions too.
   - **`exp`**: the method is chosen by measurement, 2026-12-29; the series, the tables, the halvings, the bit-burst splitting, the reduction and the function itself are done. `x = k ln 2 + r`, and then by the
     working precision `w`:
     1. To about 2,200 bits, stored tables ([Johansson 2014](https://arxiv.org/abs/1410.7176)): `exp r` is the product of table entries
        `exp(i / 2^(b (j+1)))`, for the leading digits of `r` in base `2ᵇ`, and of the Taylor series of what is left, below `2⁻¹⁶` or `2⁻¹⁸`.
     2. To about 9,000 bits, `r` is halved `s` times (8 to 24), `sinh` is summed (half the terms), `exp = sinh + √(1 + sinh²)`,
        and that is squared `s` times.
     3. Above that, bit-burst binary splitting (MCA §4.9).

     Both series share their products (Smith's splitting, `m` powers), divide by whole limbs of the factorials, and do each step of
     Horner's rule only to the bits that count: that saves 10% to 20% from 2,000 to 16,000 bits, and costs time below 1,000,
     where it is left out. Prototypes, unproved and without the rounding, `x` in `[1/2, 1)` at full length, µs; the best parameters found at each size. They
     work at up to 64 bits more than MPFR 4.2.1's precision beside them (its `ln 2` cached):

     | working bits | table 8 × 2 | table 6 × 3 | halvings and `sinh` | bit-burst | MPFR |
     |---|---|---|---|---|---|
     | 80 | 0.54 | 0.65 | 0.78 | | 0.92 (64) |
     | 128 | 0.67 | 0.78 | 0.98 | | 1.37 (128) |
     | 320 | 1.21 | 1.33 | 1.81 | | 2.11 (256) |
     | 576 | 2.34 | 2.33 | 3.30 | | 3.85 (512) |
     | 1088 | 6.06 | 6.07 | 8.05 | | 8.85 (1024) |
     | 2112 | 18.0 | 17.5 | 23.7 | 44.4 | 27.7 (2048) |
     | 4160 | 65.1 | 62.6 | 78.9 | | 94.8 (4096) |
     | 8256 | 251 | 242 | 276 | 345 | 301 (8192) |
     | 16448 | | | 1004 | 1044 | 1049 (16384) |
     | 65600 | | | | 8022 | 9241 (65536) |
     | 262208 | | | | 49265 | 71814 (262144) |
     | 1048640 | | | | 293658 | 492056 (1048576) |

     The `6 × 3` table (192 entries) to 2,240 bits takes 54 kB, and serves from one limb on: in the finished code an `8 × 2` one, tried to 384 bits, was no faster.

     **`ln 2` is stored to 32,832 bits (4 kB), and above that not used at all.** Computing it takes 40% to 85% of the time of `exp`, or as long as 30 to 65 squarings, and
     `|x| < 2³⁰` (more overflows) needs 30 more halvings and squarings at most. A negative `x` takes a reciprocal there, 4% to 8% of the time.
     A short `x`, such as an `f64`, goes that way from 9,000 bits on: `x − k ln 2` would be as long as the precision, and bit-burst is up to a third faster for a short number.
     Reduction by the logarithms of several primes ([Johansson 2022](https://arxiv.org/abs/2207.02501)) is reported to halve the time at high
     precision, but it wants those logarithms kept between calls, and Turquoise keeps nothing; so it is left out.

     The proof, in order: the two series. **Done**: `natural::taylor::series`, with `series-near`, `exp-tail` and `sinh-tail` in
     `float/lemmas/Taylor.antt` for its rounding and for the terms left out. **Done**: the tables, `natural::exp_table::exp_unit`,
     each entry computed again by the checker, with `exp_unit-near` in `float/lemmas/ExpTable.antt` for the error;
     and halving, the root and the squarings, `natural::exp_halved::exp_halved`, with `exp_halved-near` in `float/lemmas/ExpHalved.antt`
     (faster than the prototype above: 67 µs at 4160 bits, 236 at 8256, 856 at 16448);
     and the bit-burst splitting, `natural::exp_burst::exp_burst`, with `exp_burst-near` in `float/lemmas/ExpBurst.antt` (faster than the
     prototype too: 732 µs at 16448 bits, 6083 at 65600, 245589 at 1048640), which makes it the best from about 9,000 bits on instead of
     16,000. **Done**: the reduction, with negative `x`: `float::exp_fixed::exp_fixed` gives `2^w · exp r` for `exp x = 2^(± k) · exp r` and any `|x| < 2³⁰`, with
     `exp_fixed-near`, `exp-positive`, `exp-negative` and `rest-bounds` (`0 ≤ r ≤ 3/4`) in `float/lemmas/ExpFixed.antt`. `k` depends on `x` alone, so all tries come close to one
     number. **Done**: the function (`float/src/exp.rt`), with overflow, underflow and tiny `x` answered
     without computing, and the retry loop, which ends by `exp-rat_apart`. It agrees with Malachite in five rounding modes on 41,000 numbers (`benches/float_exp`).
   - **AGM** (`agm`, with Malachite's forms for two operands). Malachite, run as a black box, gives NaN if either operand is NaN;
     `+0` if either is a zero and the other finite, even negative; NaN for a zero with an infinity and for a negative operand otherwise;
     `+∞` for `+∞` with a positive number; and `x` for `agm(x, x)`, rounded. **Done**: the definition in the logic
     (`float/lemmas/Agm.antt`): the limit of the arithmetic means, between both means from the first step on, unchanged by a step,
     symmetric, homogeneous, increasing in each operand, positive, and `agm-relative`, which carries an error relative to the
     operands over to the mean. That is all the error analysis of the iteration needs: every operation rounds down, so the computed
     pair's mean is below the true one by a relative `4 · 2^(−w)` per step at most.
     The algorithm (Brent and Zimmermann, *Modern Computer Arithmetic*, §4.8), measured with a prototype against MPFR
     (µs; Turquoise's prototype / MPFR): 64 bits 0.57 / 0.43, 1088: 5.9 / 4.3, 16448: 393 / 288,
     262208: 24148 / 25591.
     - In fixed point, each step is a root and a square, not a root and a product: with `M = a + b` and `b'² + ρ = S = a_prev b_prev`
       (the root's remainder), `a b' = (M² − a² − S + ρ) / 2` exactly, and `(M / 2)²` follows from `M²`. That is the rounded-down step
       exactly, so the proof is that of the plain step.
     - The last steps are replaced by the series of `agm(1 + t, 1 − t) = G(t²)`, `G(x) = 1 − x/4 − 5x²/64 − 11x³/256 − …` (the inverse of
       Gauss's hypergeometric series `₂F₁(½, ½; 1; x)`), in `x = ((a − b)/(a + b))²`, once `x < 2^(−w/8)`: it leaves out 3 or 4 roots of
       about 11 at 16,000 bits, 7% of the time. Its error is proved without integrals: with `x = 4v / (1 + v)²` the AGM's step and
       homogeneity give `G(x) = G(v²) / (1 + v)`, so the error of the truncated series `P` at `x` is that at `v² ≈ x²/16`, divided by
       `1 + v`, plus the defect `P(x) − P(v²)/(1 + v)`, a rational function of `v` whose first terms vanish. Three such steps take the
       error from `x` to `O(x⁸)`: 7 terms. 15 terms (four steps) were 2% to 4% faster in the prototype. **Done**: `float/lemmas/AgmSeries.antt`,
       `series-near` (`|agm (1 + t) (1 − t) − P(t²)| ≤ t^16 / 32` for `t² ≤ 1/32`) and `agm-series`, its scaled form.
     - **Done**: the fixed-point iteration with this ending, `float::agm_fixed::agm_fixed`, with its error proved: `agm_fixed-near` in
       `float/lemmas/AgmFar.antt` (within 16,384 units of `2^(w + q)` times the AGM), from `near-near` in `AgmNear.antt` (1,464 units) and
       `series_end-near` in `AgmEnd.antt`. Up to 90 bits of precision the iteration and the series run in registers (`float/src/agm_words.rt`).
     - **Done**: the function (`float/src/agm.rt`), all of Malachite's forms and the `Agm` and `AgmAssign` traits, with the special values
       above. It agrees with Malachite in five rounding modes on 26,000 pairs, among them equal values and exponents up to `2^31` apart
       (`benches/float_agm`). The test asks for one unit more than the error on each side, so the cell it finds holds the AGM with no
       claim about the AGM, and the cell is turned into the result with `float/lemmas/AgmFloat.antt` (`agm-try`).
     - Operands far apart in size (`b < a / 4`) take steps with two exponents first, while each step takes a square root of the ratio;
       a single fixed point would need as many more bits as the exponents differ.
     - Turquoise's prototype trails MPFR from 128 to 65,000 bits because `Natural`'s square and root are slower there (16,448 bits:
       square 11.9 µs against MPFR's 7.5, root 23.4 against 15.8), not because of the algorithm; it is ahead at 262,000 bits.
     - **The retry loop ends for all operands.** The AGM of two different positive rationals is apart from every rational:
       Schneider's theorem on the periods of elliptic curves. Azurite proves it with Weierstrass's `℘`, complex analysis and Siegel's
       lemma (2,700 lines of Lean on Mathlib). AnTT's reals have no complex analysis, so `float/lemmas/Schneider/` proves it from
       the Fourier coefficients of theta functions instead (71 files, 11,100 lines, no axiom; outline in `docs/SCHNEIDER.md`), and
       every function has `total_if { ⊤ }`. Until 2026-12-29 the functions promised to end only if the AGM was apart from every
       rational. Since 2026-12-31 the theorem also carries the loops' measures, as in `exp` and `ln`: the tries left before one that
       is sure to settle (`float/lemmas/AgmTries.antt`). Before, the measure counted down from the cap of 50 tries, which every
       retry loop has and which stops the program as a failed allocation does.
   - **`ln`**: **done** (`float/src/ln.rt`, `ln_fixed.rt`, `ln_rational.rt`), in all of Malachite's forms, of floats and of rationals,
     and it ends for all operands. The plan was the AGM at high precision; measurement decided against it. With `π` and `ln 2` free, the
     AGM took 42 µs at 2048 bits, 1384 at 16384, 11341 at 65536 and 421626 at 1048576, where one exponential and a short series take 24, 917, 6791
     and 271507. So `ln x = y + 2 artanh ((x − exp y) / (x + exp y))` from a `y` with 1/8 or 1/16 of the bits, at every precision, and
     neither constant is needed. Next to 1 the series alone is used. It agrees with Malachite in five rounding modes on 33,000 floats and 36,000 rationals
     (`benches/float_ln`, `benches/float_of_rational`).
   - **What the contracts of a special function say.** The public one is always the correctly rounded real value. Internal ones are real
     error bounds (`Near x B B w n`: `n` is within `B` units of `2^w · x`), not integer formulas that mirror the code. An integer spec is
     a step of a proof, to be kept inside one module; for functions whose algorithm branches a lot, or changes, there will be none. A retry
     loop needs none either: `lemmas/TriesNear.antt` ends it from three facts, that each failed try was within a bound of one real number,
     that this number has a bounded size, and that it is apart from every rational. `exp` and `ln` promise bounds; `exp_fixed` and `ln_fixed`
     still have an integer spec each, private to them.
   - **`ln (1 + x)` and `exp x − 1`**: **done** (`float/src/ln_1_plus_x.rt`, `exp_x_minus_1.rt`), in all of Malachite's forms, of floats and of
     rationals (`ln_1_plus_x_rational_…` is new; Malachite has none), and they end for all operands. They agree with Malachite in five rounding modes on
     32,000 floats each and on the 36,000 rationals of `benches/float_of_rational` (`benches/float_one_off`).
   - **Logarithms and powers with bases 2 and 10**: **done** (`float/src/log_base.rt`, `log_base_2.rt`, `log_base_10.rt`, `power_base.rt`,
     `power_of_2_of_float.rt`, `power_of_10_of_float.rt`), in all of Malachite's forms, of floats and of rationals, and they end for all operands.
     Exact cases are found first: `log_b x` is rational only if `x` is a power of `b` with a whole exponent, and `b^x` only if `x` is whole. They agree with
     Malachite in five rounding modes on some 32,000 floats each, whole powers and results at the ends of the range among them (`benches/float_bases`), and on the
     36,000 rationals of `benches/float_of_rational`. `PowerOf2` now has a level, because for a float operand it speaks of a real number.
   - **Logarithms with any whole base, of `1 + x` too, and `2^x − 1` and `10^x − 1`**: **done** (`float/src/whole_base.rt`, `log_forms.rt`, `log_base_of_u64.rt`,
     `log_base_power_of_2.rt`, the four `log_base_…_1_plus_x.rt`, `power_less_one.rt`, `power_of_2_x_minus_1.rt`, `power_of_10_x_minus_1.rt`), in all of Malachite's forms, of floats and of
     rationals, and they end for all operands. `log_base_…_1_plus_x_rational_…` is new; Malachite has none. They agree with Malachite in five rounding modes on some 35,000 floats each
     (`benches/float_bases`) and on the 42,000 rationals of `benches/float_of_rational`, but for one choice: the logarithm of the rational 1 with base `2^k`, `k < 0`, is `+0`, as
     Malachite's documentation and its function of floats have it (0.14 gives `-0`, 0.15.0 `+0`). With Malachite's repository version of 2026-12-29 all results agree.
   - **`x^y`**: **done** (`float/src/pow_near.rt`, `pow_core.rt`, `pow.rt`, and the forms in `pow_float.rt`, `pow_integer.rt`, `pow_rational.rt`, `pow_word.rt`, `powr.rt`,
     `pow_of_number.rt`), Malachite's whole family: a float to a float, an `Integer`, a `Rational`, a `u64` and an `i64`; a `u64` to a `u64`, a float and a `Rational`; a `Rational` to a
     `Rational` and a float; and `powr`, where the base must not be negative. They end for all operands: whether a power is a float, or halfway between two, is decided exactly by
     unique factorization, and any other is apart from every such number. They agree with Malachite's repository version of 2026-12-29 in five rounding modes, with every pair of
     special values among some 25,000 pairs of operands for each of the 11 functions, and on four more sets of as many random ones (`benches/float_pow`). The traits are `RealPow` and
     `RealPowAssign`, beside `Pow`, whose claim stays one about whole numbers.
   - **`sin`, `cos`, `tan`, `cot`, `sec`, `csc` and `sin_cos`**: **done** (`float/src/quarter_turns.rt`, `sin_cos_table.rt`, `sin_cos_fixed.rt`, `sin_cos_burst.rt`, `trig.rt`,
     and a file of forms for each), in all of Malachite's forms, of floats and of rationals. They end for all operands: `float/lemmas/CosApart.antt` proves by Hermite's method
     that `cos q` is apart from every rational for `q ≠ 0`, and `TrigApart.antt` derives the others. They agree with Malachite's repository version (commit `3fc9838e1`) in five
     rounding modes, to 70,000 bits, on three sets of operands (`benches/float_trig`): random, short, tiny, huge, and next to multiples of `π/2`.
   - **The same seven with a period and of multiples of `π`** (`sin_with_period`, `sin_pi` and their like): **done** (`float/src/turns.rt`, and two files of forms for each), in all
     of Malachite's forms, of floats and of rationals. `specs/Turns.antt` states them: an exact fraction of a quarter turn, the value there, and the signs of zeros and infinities. They
     end for all operands: apart from the angles of 0, 30, 45 and 90 degrees, which are answered exactly or by one square root, `2 cos (2 π q)` is no rational number.
     `lemmas/Niven.antt` proves that by the Chebyshev recurrence, and `lemmas/Golden.antt` the values at 18 and 36 degrees. They agree with Malachite's repository version (commit
     `3fc9838e1`) in five rounding modes, to 20,000 bits, on five sets of operands (`benches/float_turns`): special values, small fractions of a turn, random, tiny, huge, and next to
     multiples of a 24th of a turn.
   - **`asin`, `acos`, `atan`, `acot`, `asec`, `acsc` and `atan2`**, in radians, with a period and as multiples of `π`: **done** (`float/src/arc_fixed.rt`, `arcs.rt`, and three files of
     forms for each), in all of Malachite's forms, of floats and of rationals. `specs/Arcs.antt` states them with the reals' `asin` and `atan`, and Malachite's odd `acot`. They end for
     all operands: an angle whose tangent squared is rational is a rational number of radians only at 0, by the irrationality of `cos q`, and a rational part of a turn only at multiples
     of 30 and 45 degrees, by Niven's theorem (`lemmas/ArcApart.antt`). They agree with Malachite's repository version (commit `3fc9838e1`) in five rounding modes, to 20,000 bits, on
     three sets of operands for each of the 42 functions (`benches/float_arcs`): special values, small fractions, random, tiny and huge ones, and next to numbers with a special angle.
   - **`sinh`, `cosh`, `tanh`, `coth`, `sech`, `csch` and `sinh_cosh`**: **done** (`float/src/hyperbolic.rt`, and a file of forms for each), in all of Malachite's forms, of floats and
     of rationals. `specs/Hyperbolic.antt` states them with the reals' `exp`. They end for all operands: `cosh q` is irrational for every rational `q ≠ 0`, by the same integrals as `cos q`
     with other signs (`lemmas/CosApart.antt`), and the others follow from it (`lemmas/HyperbolicApart.antt`). They agree with Malachite's repository version (commit `3fc9838e1`) in five
     rounding modes, to 20,000 bits, on two sets of operands for each of the 14 functions (`benches/float_hyperbolic`).
   - **`asinh`, `acosh`, `atanh`, `acoth`, `asech` and `acsch`**: **done** (`float/src/area.rt`, and a file of forms for each), in all of Malachite's forms, of floats and of
     rationals. `specs/Area.antt` states them with the reals' `ln` and square root. They end for all operands: no value at a rational number is rational but 0, since `sinh`
     and `cosh` of a rational number other than 0 are irrational, and so is the logarithm of one other than 1 (`lemmas/AreaApart.antt`). They agree with Malachite's repository version (commit `3fc9838e1`) in five rounding modes,
     to 20,000 bits, on four sets of operands for each of the 12 functions (`benches/float_area`): special values, short, random, tiny and huge ones, and next to ±1.
     Next: the Gudermannian and its inverse, whose termination needs more than these integrals (an argument of the Lindemann–Weierstrass kind), then logarithms with a float or rational
     base, and more constants.
   The precisions where one method overtakes another are measured, not guessed.
   Each works at some precision, brackets the value, and tries again with more bits if the bracket doesn't decide the
   rounding. That ends because the value isn't a float or halfway between two. Azurite takes the number of tries from
   irrationality, by classical logic. AnTT's reals are constructive, so here the fact has to be apartness from
   each rational (`x # rat q`, a positive distance), which gives a working precision that suffices.
   `Analysis/Pi.antt` of AnTT's reals has it for `π`. `float/lemmas/ExpApart.antt` proves it for `exp q` with `q ≠ 0` and `ln q` with `q ≠ 1`, by Hermite's method.
   `float/lemmas/Settles.antt` makes a loop's measure of it: close enough to `x`, all numbers are in one cell of any grid
   (`settles`), and the first try that passes is a number (`least`). That precision isn't computed in advance.

## Against MPFR

Measured 2026-12-26 with `benches/float_ops`, on an Intel Xeon Platinum 8481C, against the system's
MPFR 4.2.1 and GMP 6.3.0 as black boxes; both give the same results
and orderings on the timed inputs. Nanoseconds to the nearest, **Turquoise / MPFR into a
preallocated result / MPFR with `mpfr_init2` and `mpfr_clear` for each result**.
Operands of `n` limbs; the result has their precision, half of it or twice it; `gap` is a sum whose
second operand is smaller by half the width; `word` is a one-limb operand.

| limbs | add | sub | gap | mul | mul, half | mul by word |
|---|---|---|---|---|---|---|
| 1 | 22 / 10 / 33 | 16 / 9 / 32 | 27 / 12 / 36 | 20 / 15 / 36 | 22 / 20 / 44 | 21 / 15 / 36 |
| 2 | 52 / 10 / 33 | 44 / 10 / 33 | 55 / 14 / 38 | 61 / 21 / 47 | 56 / 20 / 46 | 51 / 20 / 45 |
| 4 | 58 / 15 / 41 | 47 / 15 / 40 | 55 / 19 / 40 | 69 / 31 / 63 | 69 / 31 / 62 | 53 / 27 / 54 |
| 8 | 62 / 18 / 43 | 53 / 18 / 42 | 56 / 21 / 44 | 101 / 62 / 86 | 103 / 62 / 88 | 54 / 28 / 58 |
| 16 | 70 / 25 / 50 | 65 / 29 / 51 | 60 / 24 / 47 | 215 / 170 / 193 | 148 / 78 / 102 | 60 / 35 / 64 |
| 32 | 90 / 44 / 67 | 92 / 50 / 68 | 68 / 33 / 53 | 582 / 463 / 487 | 276 / 160 / 187 | 77 / 53 / 74 |
| 64 | 123 / 88 / 105 | 142 / 88 / 103 | 76 / 48 / 66 | 1816 / 1384 / 1408 | 763 / 458 / 480 | 106 / 108 / 128 |
| 256 | 360 / 312 / 340 | 484 / 316 / 338 | 137 / 130 / 158 | 16503 / 11519 / 11601 | 5979 / 3824 / 3871 | 279 / 349 / 378 |

| limbs | square | square, half | div | div, half | div by word | div, double |
|---|---|---|---|---|---|---|
| 1 | 17 / 14 / 36 | 18 / 23 / 48 | 29 / 16 / 35 | 24 / 49 / 67 | 29 / 16 / 35 | 68 / 49 / 71 |
| 2 | 57 / 25 / 51 | 54 / 24 / 47 | 70 / 43 / 72 | 64 / 38 / 67 | 67 / 49 / 72 | 84 / 52 / 74 |
| 4 | 65 / 30 / 56 | 64 / 28 / 52 | 96 / 87 / 120 | 76 / 71 / 101 | 76 / 53 / 76 | 136 / 142 / 172 |
| 8 | 94 / 51 / 80 | 94 / 51 / 78 | 193 / 148 / 180 | 115 / 76 / 102 | 102 / 66 / 89 | 323 / 322 / 344 |
| 16 | 168 / 132 / 154 | 124 / 129 / 152 | 522 / 316 / 342 | 218 / 142 / 168 | 151 / 101 / 121 | 987 / 852 / 875 |
| 32 | 419 / 296 / 318 | 214 / 122 / 148 | 1613 / 855 / 881 | 609 / 305 / 342 | 246 / 170 / 190 | 3178 / 2543 / 2566 |
| 64 | 1291 / 833 / 862 | 494 / 291 / 311 | 4751 / 2538 / 2567 | 1712 / 841 / 862 | 440 / 303 / 322 | 9394 / 7414 / 7429 |
| 256 | 11781 / 7584 / 7650 | 4100 / 2437 / 2488 | 39179 / 22826 / 22893 | 13666 / 7426 / 7462 | 1622 / 1129 / 1157 | 77744 / 66575 / 66655 |

The reciprocal (`benches/float_recip`, against `mpfr_ui_div`), in the same order:

| limbs | reciprocal | to half | to double |
|---|---|---|---|
| 1 | 25 / 25 / 52 | 20 / 58 / 79 | 65 / 62 / 82 |
| 2 | 66 / 53 / 78 | 57 / 49 / 78 | 80 / 64 / 88 |
| 4 | 91 / 96 / 121 | 72 / 84 / 110 | 131 / 152 / 174 |
| 8 | 183 / 156 / 183 | 106 / 81 / 105 | 309 / 318 / 340 |
| 16 | 501 / 318 / 341 | 205 / 142 / 167 | 969 / 845 / 867 |
| 32 | 1584 / 843 / 865 | 577 / 302 / 325 | 3164 / 2518 / 2533 |
| 64 | 4616 / 2516 / 2534 | 1666 / 829 / 850 | 9175 / 7311 / 7342 |
| 256 | 39067 / 22615 / 22654 | 13698 / 7310 / 7374 | 77835 / 66204 / 66392 |
| 1024 | 332555 / 197985 / 197271 | 112459 / 66927 / 67006 | 664630 / 560526 / 559826 |
| 4096 | 2013995 / 1414189 / 1416656 | 867363 / 559471 / 559478 | 2856351 / 3816346 / 3824544 |

The square root (`benches/float_sqrt`, against `mpfr_sqrt`), in the same order:

| limbs | root | to half | to double |
|---|---|---|---|
| 1 | 33 / 20 / 39 | 32 / 48 / 80 | 112 / 101 / 130 |
| 2 | 114 / 101 / 131 | 66 / 72 / 106 | 155 / 135 / 168 |
| 4 | 161 / 140 / 170 | 112 / 101 / 130 | 254 / 225 / 259 |
| 8 | 250 / 233 / 265 | 162 / 143 / 173 | 474 / 394 / 431 |
| 16 | 470 / 397 / 443 | 244 / 234 / 266 | 1124 / 766 / 804 |
| 32 | 1150 / 783 / 814 | 480 / 395 / 444 | 3182 / 1844 / 1880 |
| 64 | 3225 / 1851 / 1887 | 1172 / 790 / 828 | 9496 / 5264 / 5276 |
| 256 | 27372 / 16074 / 16160 | 9552 / 5337 / 5361 | 79011 / 51274 / 51426 |
| 1024 | 226725 / 141182 / 141153 | 78484 / 51305 / 51384 | 625895 / 399638 / 400048 |
| 4096 | 1647991 / 1081326 / 1080146 | 626026 / 402161 / 402338 | 4123859 / 2832223 / 2828698 |

The reciprocal square root (`benches/float_reciprocal_sqrt`, against `mpfr_rec_sqrt`), in the same
order:

| limbs | reciprocal root | to half | to double |
|---|---|---|---|
| 1 | 45 / 129 / 158 | 45 / 97 / 134 | 97 / 171 / 206 |
| 2 | 106 / 173 / 210 | 61 / 130 / 163 | 164 / 231 / 264 |
| 4 | 182 / 243 / 275 | 110 / 181 / 214 | 288 / 335 / 370 |
| 8 | 317 / 368 / 398 | 185 / 248 / 283 | 558 / 571 / 605 |
| 16 | 631 / 653 / 689 | 323 / 374 / 407 | 1227 / 1309 / 1343 |
| 32 | 1405 / 1586 / 1620 | 640 / 669 / 707 | 3176 / 3752 / 3792 |
| 64 | 3678 / 4284 / 4316 | 1404 / 1597 / 1631 | 9646 / 10533 / 10592 |
| 256 | 36518 / 36584 / 36677 | 11223 / 12506 / 12506 | 102118 / 86637 / 86575 |
| 1024 | 313796 / 280271 / 280645 | 119942 / 101087 / 101010 | 644415 / 664823 / 665214 |
| 4096 | 1593897 / 1940790 / 1936594 | 717061 / 741975 / 741420 | 3056202 / 4506654 / 4511579 |

- **MPFR is faster than Turquoise nearly everywhere but in the reciprocal root.** Into a preallocated result: 1.1× to 5.2×
  for sums, 1.3× to 2.9× for products, 1.1× to 1.9× for quotients to the operands' precision.
- **At 1 to 8 limbs much of that is allocation.** An `init2` and `clear` cost MPFR 20 to 30 ns a
  result. Counting them, Turquoise is ahead at one limb, 1.1× to 1.6× behind on sums and
  products at 2 to 8, and level or ahead on quotients at 2 and 4. Each of its operations at 2
  limbs allocates once, for the result; what is left at these sizes is the general code's many
  small steps, which only paths written for two limbs would remove.
  Those paths now exist for precisions of 65 to 128 bits (2026-12-31): addition and subtraction
  (`src/add_three_words.rt`), multiplication and squaring (`src/product.rt`) and division
  (`src/quotient.rt`) work on words and build only the result. At 128 bits, ns, ours before, ours now
  and MPFR's: add 49, 17, 9.1; sub 43, 19, 9.3; mul 53, 23, 19; square 48, 21, 23; div 67, 42, 40.
  Up to 64 bits (`src/add_one_limb.rt`, `limbs_float::round_guarded` and `round_double_word`), at 53 bits, ns, the same way: add 22, 9.6, 9.1; sub 23, 11, 7.8;
  mul 18, 13.5, 12.3; square 12.6, 11.1, 13.2; div 21.5, 17, 12.9; sqrt 32, 28, 18.
  `x ± y·z` followed (`src/add_four_words.rt`): 115, 31 and 43. The square root
  (`src/sqrt_two_limbs.rt`): 110, 48, and MPFR's 19 to 100 bits, 36 at 127 and 94 at 128. `x·y ± z·w`
  (`src/add_four_words.rt` too): 135, 43 and 74. From 129 to 256 bits, addition and
  subtraction (`src/add_five_words.rt`): 48, 25 and 14. Multiplication at 256 bits
  (`src/product_four_words.rt`): 61, 39 and 29; squaring 59, 35 and 28. At 256 bits
  `x ± y·z` (`src/add_eight_words.rt`): 126, 53 and 50; `x·y ± z·w`: 171, 75 and 81. Division at 256
  bits (`src/quotient_four_words.rt`): 94, 73 and 84; the reciprocal 93, 72 and 91; the square root
  (`src/sqrt_four_limbs.rt`) 155, 73 and 136.
  Products and squares then got a function for each size, as sums have (`src/small_product.rt`), for operands of any
  lengths up to the precision's size, and with the result in an operand's own limbs where one is owned. Ours before, ours
  now and MPFR's: products at 53 bits 13.6, 7.6 and 12.6, at 128 bits 22.7,
  18.7 and 19.1, at 256 bits 40, 31 and 29; squares 11.2, 6.7 and 13.5, then 20.9, 16.5 and 23.7, then 34, 28 and 28.
  The fused operations followed (`src/small_fused.rt`), the same way: `x ± y·z` at 53 bits 23, 15 and 26, at 128 bits 32, 25 and 44,
  at 256 bits 53, 45 and 50; `x·y ± z·w` 30, 18 and 43, then 41, 30 and 75, then 75, 64 and 81.
  Above 256 bits, addition and subtraction work in one buffer (`src/long_sum.rt`), the larger
  operand's own where it is owned: at 257 bits 51, 38 and 15 (about 17 without the copy), at 1024
  59, 52 and 25. Products and squares of up to 1024 bits are formed on the stack (`src/long_product.rt`) by faster limb
  products at 4 to 8 limbs (`limbs_mul::mul`): at 257 bits 66, 50 and 35, at 512 about 105, 79 and 61; squares 62, 48 and 31.
  The fused operations of up to 1024 bits work there too (`src/long_fused.rt`): `x ± y·z` at 257 bits about 145, 75 and 56, at
  1024 310, 252 and 223; `x·y ± z·w` about 200, 93 and 86, then 469, 407 and 417.
  The other operations still take the general way there.
- **A quotient to half the precision** was once up to 4.7× behind; with the truncated division
  and the division in place it is 1.1× to 1.7× from 2 to 16 limbs and 1.8× to 2.0× above.
- **A quotient to the operands' precision** above 256 bits is level with MPFR or ahead up to 16384
  bits, but for 1.1× at 257 to 512, since the division leaves out what can't reach the quotient
  (`limbs_div::div_short_in_place`, 2027-01-01; to 900 limbs). Behind it again above: 1.2× at 32768
  bits and 1.4× at 65536, where a divide-and-conquer division of that kind is missing.
- **A square root** above 256 bits is level with MPFR at 257 and ahead from 320 (2027-01-01: 0.83× to
  0.94×), since its last step no longer forms the remainder (`limbs_sqrt::root_split`) and a root of two
  limbs in registers ends the recursion.
- **A rational number to a float**, and sums, products and quotients of a float and a rational number, take the
  quotient's division since 2027-01-01 (`CoreFloat::ratio_sticky`): the conversion is at 0.73× to 0.94× to 16384 bits, and a
  sum with a rational number ahead to 256 bits and 1.14× to 1.4× above.
- **Roots and reciprocal roots of rational numbers** take the leading bits of the quotient first (2027-01-01): 0.69× to 1.03× and
  0.56× to 0.67× from 53 to 4096 bits.
- **A reciprocal square root** is faster than MPFR's to 64 limbs at all three precisions (2.8× at
  one limb, 1.03× to 1.18× from 16), level at 256 and ahead at 4096. It is behind to twice 256 limbs
  (1.18×), whose last step is past the short products, and at 1024 (1.12×, to half 1.19×; to twice it
  is ahead).
- **From 32 limbs products and squares are 1.3× to 1.6× behind**, which allocation does not explain.
- These times read only the exponent and one limb of each result. `benches/float_add`,
  `float_mul` and `float_div` hash every limb of it on the clock, through a new `Vec`,
  so their times are longer.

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

## BigExponentFloat

Done in January 2027, each function in all of `Float`'s forms and with its variants for rational numbers: sums, differences, products,
squares, quotients, reciprocals, roots, the fused operations, comparisons with every number type and the total order, `max` and `min`,
rounding to integers (with either rule for ties, and then to a precision), fractional parts, conversions to `Integer` and `Natural`,
powers of 2 and the other simple constants, `exp` and `exp_x_minus_1`, `2^x` and `10^x` and those less 1, `x^y` and `powr`, the logarithms (also of `1 + x`, and to every base that `Float`
has), and the trigonometric, inverse trigonometric, hyperbolic and inverse hyperbolic functions, with those in turns (`_pi`,
`_with_period`), the AGM, and `π` and `ln 2`. That is every function that `Float` has, but for those about its range or the sign of a zero.

The special functions share `Float`'s cores. A core returns its result before any range is applied, as a cell or as a `CoreFloat`, and
each type rounds it in its own way. What is left for `BigExponentFloat` is tiny arguments, whose results are next to a simple number, huge
results, whose exponent is an integer part that is computed apart (`exp_far`), and arguments too large for any memory, which stop
as a failed allocation does.

Not planned, since the range has no ends: `min_positive_value`, `max_finite_value`, `increment`, `decrement`, `ulp`, `is_normal`, and
anything about a negative zero.
