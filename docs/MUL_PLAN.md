# Plan: subquadratic multiplication

Status: plan written 2026-12-21. Milestone 5 of [PLAN.md](PLAN.md).

## Goal

A multiplication ladder as fast as Malachite's and GMP's, both of which are timed here only as
black boxes. The ladder follows Brent–Zimmermann, *Modern Computer Arithmetic* (MCA), §1.3 and
§2.3:
- schoolbook for small operands;
- Toom–Cook variants of increasing order, balanced and unbalanced;
- Schönhage–Strassen for the largest operands;
- squaring versions of each.

Azurite has verified Karatsuba, Toom-3, Toom-4, Toom-(3,2), Toom-(4,2), a chunk loop and
Schönhage–Strassen (`~/azurite/Azurite/AzNat/Mul/`, `~/azurite/docs/toom_cook_plan.md`,
`docs/fft_plan.md`); those are the references for structure and proofs. Azurite found little
gain above Toom-4 because its boxed arrays make every linear pass expensive. Turquoise's limbs
are unboxed `u64`s in a `Vec`, so a linear pass costs about a nanosecond a limb and higher Toom
variants should pay off, as they do in C libraries. Whether they do is measured here, not
assumed.

## Sources

No implementation code of another library is read: not GMP's, Malachite's or FLINT's, and not
GMP's manual, which describes GMP's sequences.
- MCA §1.3 (Karatsuba, Toom–Cook, Algorithm 1.4; unbalanced operands §1.3.5), §1.4.7 and
  Algorithm 1.10 (exact division), §2.3 (Schönhage–Strassen).
- M. Bodrato, A. Zanoni, *Integer and polynomial multiplication: towards optimal Toom–Cook
  matrices*, ISSAC 2007: the point set `0, ±1, ±2, 1/2, ∞` for Toom-4.
- M. Bodrato, *Towards optimal Toom–Cook multiplication for univariate and multivariate
  polynomials in characteristic 2 and 0*, WAIFI 2007: the points `∞` and fractions, and the
  symmetric points `±x` (after Zimmermann and Quercia).
- M. Bodrato, *High degree Toom'n'half for balanced and unbalanced multiplication*, ARITH 2011:
  splitting the operands into a whole and a half number of blocks (Toom-6.5, Toom-8.5).
- A. Zanoni, *Iterative Toom–Cook methods for very unbalanced long integer multiplication*,
  ISSAC 2010.
- T. Jebelean, *An algorithm for exact division*, J. Symbolic Computation 15 (1993):
  `limbs_div::div_exact_limb` already has it.

Only the published ideas are used: point sets, the even/odd split of symmetric points, and
splitting into a whole and a half number of blocks. Every interpolation sequence is derived and
checked here by `scripts/toom.py`, with exact rational arithmetic.

## Interpolation data (`python3 scripts/toom.py`)

| variant | blocks | points | odd denominators of the closed form | sequence here |
|---|---|---|---|---|
| Toom-2 (Karatsuba) | 2 × 2 | `0, 1, ∞` | none | 2 passes |
| Toom-(3,2) | 3 × 2 | `0, ±1, ∞` | none | – |
| Toom-3 | 3 × 3 | `0, ±1, 2, ∞` | 3 | 13 passes; divides by 2, 2, 3, 2 |
| Toom-(4,2) | 4 × 2 | as Toom-3 | 3 | Toom-3's |
| Toom-(4,3) | 4 × 3 | `0, ±1, ±2, ∞` | 3 | – |
| Toom-4, Toom-(5,3) | 4 × 4, 5 × 3 | `0, ±1, ±2, 1/2, ∞` | 3, 9, 45 | 31 passes; divides by powers of 2, 3 and 5 only |
| Toom-(5,4), Toom-(6,3) | 5 × 4, 6 × 3 | `0, ±1, ±2, ±1/2, ∞` | 9, 45 | – |
| Toom-6 | 6 × 6 | `0, ±1, ±2, ±4, ±1/2, ±1/4` (no `∞`) | up to 722925 | 83 passes; odd divisors 9, 15, 189, 225, 255 |
| Toom-6.5 | 7 × 6 | `0, ±1, ±2, ±1/2, ±4, ±1/4, ∞` | up to 722925 | – |
| Toom-8.5 | 9 × 8 | `… ±8, ±1/8, ∞` | up to about 3·10¹² | – |

A pass is one linear operation over a block: an addition, a subtraction, a small multiple or an
exact division. The closed forms of Toom-6.5 and Toom-8.5 are unusable. Their sequences will be
derived systematically:
1. even and odd parts of each `±x` pair, with `±1/x` taken as reversed polynomials;
2. the known coefficients `c₀` and `c_top` taken out;
3. divided differences over `x²`, which divide only by differences of the squares, such as
   3, 15 and 63.

The tool checks every sequence, so a sequence needs to be correct, not optimal.

Toom-6 (`toom66`, `sym5` in the tool) is derived this way:
- The even and odd parts of the five pairs give two 5 × 5 systems of the same shape: `F(t) = Σ uᵢ tⁱ` at `t = 1, 4, 16`, and its reversal `G(t) = Σ uᵢ t⁴⁻ⁱ` at `t = 4, 16`.
- `F + G` and `F − G` split each system into a symmetric 3 × 3 and an antisymmetric 2 × 2.
- The antisymmetric half is signed, so the interpolation registers are two's complement of a
  fixed width. Exact division by an odd constant (Jebelean's method works modulo `2^64w`) and
  arithmetic shifts both stay exact there.

## Design

1. **Prototype before proving.** Following Rattle's guide (`references/large.md`), the ladder is
   first written as an unproved `rattle_binary` (`proved = False`, `o3 = True`) in
   `benches/mul_proto`. That binary:
   - is tested against the proved schoolbook `limbs_mul::mul`;
   - is timed against Malachite and GMP as black boxes, on the pairs `benches/gcd` uses;
   - settles which variants, point sets and thresholds pay off, and whether scratch space beats
     allocating per level.

   Only that design is then proved, so no proof is redone after a change of design.
2. **Slices, out and scratch.** Each variant writes its product into `&mut [u64]` and takes a
   scratch slice for its evaluations, with one allocation at the top. The alternative, a fresh
   `Vec` per level as the GCD's kernels have, is simpler to prove; the prototype measures the
   difference first.
3. **Signed evaluations as a magnitude and a sign.** Points `−1`, `−2` and `−1/2` give signed
   values. Rattle's ℤ has few lemmas, and `omega` does not read it, so a signed limb value is a
   magnitude and a `bool`. Each interpolation identity is stated in ℕ with the negative terms
   moved across, and `omega` multiplies it out, as it did for the GCD's
   `elim-a`/`elim-b` (ten variables). A ℤ lemma library in `base`, as the user suggested,
   remains an option if the ℕ statements grow too large at seven or more points.
4. **Exact divisions** by 3, 5, 9, 15 and 45 through `div_exact_limb`, made in place. The
   powers of two are shifts.
5. **Proof shape, from Azurite:**
   - one lemma per variant: the polynomial identity from the point values to the product, over
     ℕ, with no limbs;
   - lemmas for the evaluation and assembly kernels;
   - the recursion, with the multiplier passed in, so each variant is proved once against
     whatever multiplies its pieces.

## Prototype results (2026-12-21)

`benches/mul_proto` has a two-row schoolbook (`addmul_2`), Karatsuba, Toom-3, Toom-4 and Toom-6.
`mul_proto test` checks them against `limbs_mul::mul` on 2,457 products over nine sets of
thresholds, some low enough that every variant recurses at small sizes. The machine is a Xeon
Platinum 8481C. Times are ns per balanced product of random limbs, best of three; Malachite 0.14
and GMP are timed as black boxes on the same operands.

| limbs | schoolbook | best ladder here | Malachite | GMP |
|---|---|---|---|---|
| 16 | 220 | 220 | 246 | 159 |
| 64 | 3,305 | 2,278 (Karatsuba from 32) | 2,201 | 1,558 |
| 256 | 54,244 | 21,607 | 19,911 | 14,211 |
| 1024 | – | 175,574 (Toom-3 from 130, Toom-4 from 400, Toom-6 from 300) | 95,885 | 104,399 |
| 2048 | – | 470,638 | 201,343 | 275,173 |
| 4096 | – | 1,218,522 | 419,312 | 721,978 |

What they say:
- The two-row schoolbook is 18–23% faster than one row at a time at 64–128 limbs. Ordering the
  additions in `addmul_1` by hand was slower.
- Toom-4 gains 5–10% over Toom-3, and Toom-6 another 10–12% from 2,048 limbs. The Toom-6
  threshold is flat between 200 and 450 limbs.
- GMP's lead is a steady factor of 1.5 to 1.8, the mark of faster kernels.
- Malachite's lead grows from 1.8 at 1,024 limbs to 2.9 at 4,096. Its time rises by only 1.69
  from 512 to 1,024 limbs and by 2.1 for each doubling after, so it uses an FFT-class algorithm
  from about 1,000 limbs. Matching it there needs such an algorithm, not more Toom variants.

## Milestones

1. **Prototype ladder (unproved):**
   - Karatsuba;
   - Toom-3 and Toom-4;
   - Toom-(3,2) and Toom-(4,2), with the ratio dispatcher and the chunk loop;
   - squaring for each;
   - measured against schoolbook, Malachite and GMP.
2. **The rest, prototyped and measured:** Toom-6.5 and Toom-8.5, with the systematic sequence
   in `scripts/toom.py`, and Toom-(4,3), (5,3) and (6,3) if the ratio sweep leaves gaps.
3. **Proofs, in ladder order:** Karatsuba, Toom-3, the unbalanced variants and the dispatcher,
   Toom-4, then the higher variants that milestones 1 and 2 kept. Each proof is followed by the
   differential test and planted bugs.
4. **Schönhage–Strassen** after Azurite's verified version (`Mul/SchonhageStrassen.lean`), with
   its crossover measured.
5. **Users of multiplication:** division (Burnikel–Ziegler or Newton), the square root and
   radix conversion then become subquadratic, as Azurite's are.
