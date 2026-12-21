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

## Transforms (2026-12-21)

Both FFT candidates are in `benches/mul_proto`. `mul_proto test` checks 240 more products of up to
3,000 limbs against the schoolbook, Schönhage–Strassen at random `k` from 2 to 9.
`mul_proto fft` times them:

| limbs | Toom ladder | small primes | Schönhage–Strassen (best `k`) | Malachite |
|---|---|---|---|---|
| 256 | 21,688 | 25,562 | 43,447 (5) | 19,911 |
| 512 | 62,667 | 51,226 | 94,982 (6) | 56,821 |
| 1024 | 175,266 | 106,934 | 210,293 (7) | 95,885 |
| 1100 | 192,253 | 220,064 | 243,087 (7) | – |
| 2048 | 475,008 | 240,809 | 480,058 (8) | 201,343 |
| 3000 | 781,142 | 484,060 | 782,551 (8) | – |
| 4096 | 1,225,740 | 509,498 | 1,086,297 (8) | 419,312 |
| 8192 | 3,126,895 | 1,053,218 | 2,345,796 (9) | – |

**Small primes**, the method chosen (Malachite uses it too):
- Three primes below `2^50`:
  - `63·2^44 + 1`, `75·2^43 + 1` and `247·2^42 + 1`;
  - the generators are 11, 11 and 3.
- Each limb is one coefficient. A coefficient of the product is below `L·2^128`, and the primes'
  product is above `2^149`, so lengths up to `2^21` are exact.
- Residues are doubles kept near zero, and reducing them needs no comparison:
  - a sum is reduced as `x − p·round(x/p)`, with `round` done by adding and subtracting
    `1.5·2^52`;
  - a product is `h = ab`, then `l = fma(a, b, −h)`, `q = round(h/p)`, and
    `r = fma(−q, p, h) + l`, which is exact for `p < 2^50`;
  - the forward transform leaves differences unreduced before a twiddle, and values stay below
    `0.65p`.
- The forward transform runs from natural to bit-reversed order and the inverse transform back,
  so there is no permutation pass. One twiddle table serves every length.
- Everything runs in four `f64` lanes (x86-64-v3), including the smallest levels (`shuffle`,
  `deinterleave`), the pointwise products and Garner's method. Only recomposing the 150-bit
  values into limbs is scalar.

The steps that mattered, at 1,024 limbs:

| step | time (ns) |
|---|---|
| scalar code with branches | 2,416,000 |
| no comparisons (symmetric residues) | 271,000 |
| four lanes for the larger levels | 232,000 |
| Garner's method and the pointwise products in lanes | 163,000 |
| the two smallest levels in lanes | 117,000 |
| lazy differences | 107,000 |

The branches alone cost a factor of 9, because about half of them were mispredicted.

**Schönhage–Strassen**, after MCA §2.3:
- `K = 2^k` pieces in `ℤ/(2^N + 1)`, with `ω = 2^(2N/K)`;
- the Toom ladder does the pointwise products.

It is about 2× slower than the small primes from 2,048 limbs up, and only beats the Toom ladder
from 4,096. Neither the `√2` trick nor a negacyclic transform would close that gap, so it is
dropped.

### Lengths `3·2^k`, and radix 4 (2026-12-21)

The primes are now `63·2^44 + 1`, `75·2^43 + 1` and `207·2^42 + 1`:
- each `p − 1` is divisible by `3·2^42`;
- the generators are 11, 11 and 7;
- the product is above `2^148.9`, so lengths up to `2^20` are exact.

A transform of length `3m` does one radix-3 pass, `yᵣ[j] = Σₛ xₛ[j] ω₃^(rs) ω_L^(rj)`, then three
transforms of length `m`. Block `r`, position `t` then holds the value at `ω_L^(r + 3t)`. The
pass costs three products per three points:
- `y₁ = (x₀ − x₂) + ω₃(x₁ − x₂)`;
- `y₂ = (x₀ − x₁) − ω₃(x₁ − x₂)`;
- then the two twiddles.

The inverse mirrors it, and the scale `1/L` stays in the pointwise products. The worst padding
falls from 2× to 1.5×.

Fusing two levels per pass (radix 4, with the same arithmetic as two radix-2 levels) gains about
4% from 4,096 points and loses 3–4% below. The butterflies are compute-bound, about 13
floating-point operations per four lanes, so it is used from 4,096 points only. The two smallest
levels (`h = 2, 1`) are always fused, with shuffles.

| limbs | Toom ladder | power-of-two lengths | with `3·2^k` and radix 4 | Malachite |
|---|---|---|---|---|
| 1024 | 175,266 | 106,934 | 109,049 | 95,885 |
| 1100 | 192,253 | 220,064 | 162,262 | – |
| 2048 | 475,008 | 240,809 | 232,476 | 201,343 |
| 3000 | 781,142 | 484,060 | 372,690 | – |
| 4096 | 1,225,740 | 509,498 | 495,907 | 419,312 |
| 8192 | 3,126,895 | 1,053,218 | 1,051,757 | – |

The sweep below (`mul_proto sweep`) shows the crossover from the Toom ladder at about 600–650
limbs for balanced operands. The ratio is a sawtooth: it rises by up to 1.3 just past each `2^k`
and `3·2^k`.

| limbs | 255 | 361 | 456 | 513 | 649 | 730 | 923 | 1038 | 1312 | 1476 |
|---|---|---|---|---|---|---|---|---|---|---|
| transform / Toom | 1.21 | 1.04 | 0.99 | 1.22 | 0.88 | 0.76 | 0.70 | 0.90 | 0.70 | 0.60 |

Left for the small-prime transform:
1. Smoothing the sawtooth, with one of:
   - a fifth length, `5·2^k`, which needs three primes with `15 | p − 1`;
   - a truncated transform (van der Hoeven, *The truncated Fourier transform and applications*,
     ISSAC 2004).
2. Fewer operations per butterfly. Lazily reducing the sums at alternate levels would grow the
   bounds, which then need checking against exactness.
3. Squaring with two transforms instead of three, and unbalanced operands.
4. Beyond `2^20` points, a fourth prime.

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
4. **The small-prime transform**, after the prototype above. Azurite's DFT and
   convolution-theorem results (`Mul/SchonhageStrassen.lean` and its ring lemmas) are the
   starting point for the proofs. The new parts are:
   - correctness of the floating-point modular product: the exactness of `fma` and the error
     bounds, which need Rattle's float semantics;
   - the Chinese remainder theorem.
5. **Users of multiplication:** division (Burnikel–Ziegler or Newton), the square root and
   radix conversion then become subquadratic, as Azurite's are.
