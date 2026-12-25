# Plan: subquadratic multiplication

Status: plan written 2026-12-21; Karatsuba, Toom-3, Toom-4 and the small-prime transform are done
and proved (see [ALGORITHMS.md](ALGORITHMS.md) for where each stands). The unproved prototype
`benches/mul_proto` that the measurements below come from was removed on 2026-12-26; its last
version is in commit `943be32`.

## Goal

A multiplication ladder as fast as Malachite's and GMP's, both of which are timed here only as
black boxes. The ladder follows Brent–Zimmermann, *Modern Computer Arithmetic* (MCA), §1.3 and
§2.3:
- schoolbook for small operands;
- Toom–Cook variants of increasing order, balanced and unbalanced;
- Schönhage–Strassen for the largest operands;
- squaring versions of each.

Azurite has verified Karatsuba, Toom-3, Toom-4, Toom-(3,2), Toom-(4,2), a chunk loop and
Schönhage–Strassen ([`Azurite/AzNat/Mul/`](https://github.com/mhogrefe/azurite/tree/main/Azurite/AzNat/Mul),
and Azurite's `docs/toom_cook_plan.md` and `docs/fft_plan.md`); those are the references for structure and proofs. Azurite found little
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

### Butterfly cost and the sawtooth (2026-12-21)

**Butterfly cost.** A four-lane butterfly is about 15 operations:
- a sum, reduced in four;
- a difference fed straight into a modular product of about eight.

Lazy reduction of sums is ruled out by the worst-case bounds:
- A modular product of an input `Kp` by a twiddle below `p/2` returns at most `(0.5 + 0.19K)p`.
  Of the `0.19`, `0.125` comes from rounding `h/p` and `0.0625` from the low part `l`.
- Skipping the reduction of sums every other level makes the bound grow by `0.5 + 0.76B` for
  each pair of levels.
- After four levels a difference reaches `4.6p`, past the `3.5p` the rounding trick allows.

Fusing two levels with the `±i` trick has the same problem. So the butterfly stays as it is.

The profile at 1,024 limbs showed the stages around the transforms taking a third of the time:
- residues 16%;
- the Chinese remainder step 15%.

Splitting each limb into 32-bit halves as doubles once per operand, rather than once per prime,
lets the residues run in lanes. That took 1,024 limbs from 109,049 to 103,623 ns.

Depth-first transforms (one level across the array, then each half on its own, below 4,096 points
in L1) made no difference up to 8,192 limbs. They stay for larger sizes, where they should.

**The sawtooth.** The cyclic modulus is split into pieces (Bernstein, *Fast multiplication and its
applications*, 2008):
- `x^T' − 1` becomes the coprime `x^(2^j) − 1` and `x^(2^i) + 1` (`i ≥ j`, distinct), whose
  degrees add up to any multiple of `2^j`.
- A negacyclic piece of size `n` is a cyclic transform after a twist by `ω_{2n}^i`, which is the
  forward table's level `n`.
- The pieces are combined smallest first, by a polynomial CRT derived here. If `B`, the product of
  the smaller pieces, divides `x^N − 1`, then `c ≡ u (mod x^N + 1)` and `c ≡ v (mod B)` give
  `c = u + (x^N + 1)·w` with `w = (v − u mod B)/2 (mod B)`. `u mod B` comes from folding `u`
  into the smaller pieces and combining those.
- The same works with every size multiplied by 3, with the radix-3 pass in each piece and twists
  from the radix-3 tables.
- A cost estimate chooses among both families. It charges `n·(log₂ n + 3)` per piece, plus two
  levels for a radix-3 pass, plus `2·T'` per extra piece for folding and combining.
- Up to 6,000 coefficients it uses one to three pieces of `2^k` and one or two of `3·2^k`.
  `mul_proto test` checks a product of every shape it makes.

| limbs | 1,024 | 1,100 | 2,048 | 3,000 | 4,096 | 8,192 |
|---|---|---|---|---|---|---|
| before (ns) | 109,049 | 162,262 | 232,476 | 372,690 | 495,907 | 1,051,757 |
| now (ns) | 104,714 | 131,285 | 224,352 | 366,767 | 473,565 | 1,001,239 |
| Malachite (ns) | 95,885 | – | 201,343 | – | 419,312 | – |

| limbs | 255 | 361 | 456 | 513 | 577 | 649 | 730 | 923 | 1,038 | 1,167 | 1,312 | 1,476 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| transform / Toom, before | 1.21 | 1.04 | 0.99 | 1.22 | 1.04 | 0.88 | 0.76 | 0.70 | 0.90 | – | 0.70 | 0.60 |
| transform / Toom, now | 1.18 | 0.99 | 0.96 | 1.06 | 0.94 | 0.86 | 0.74 | 0.69 | 0.70 | 0.73 | 0.71 | 0.58 |

The crossover from the Toom ladder is now about 450–550 limbs for balanced operands. Above 650
limbs the ratio stays between 0.58 and 0.86.

### Squaring and unbalanced operands (2026-12-21)

**Squaring:**
- A schoolbook square computes each `aᵢaⱼ` (`i < j`) once by rows, then doubles and adds the
  diagonal squares.
- Karatsuba and Toom-3/4/6 take a square mode: the second operand's evaluation is skipped, and the
  pointwise products are squares, recursively.
- The transform does one forward transform per prime instead of two, so a square costs about 0.75
  of a product.
- `mul_proto test` checks 736 squares against `limbs_mul::square`, over seven sets of thresholds
  and the transform.

**Unbalanced operands, Toom range.** `mul` dispatches on the ratio `la/lb` with Azurite's bands:
- up to 5/4, the shorter is padded and the product is balanced;
- below 15/8, Toom-(3,2) on the points `0, ±1, ∞`, whose interpolation needs no division by 3;
- up to 21/8, Toom-(4,2), with Toom-3's points and interpolation;
- beyond, chunks of `2·lb` limbs of the longer.

The Toom variants, and chunks of `2·lb`, apply only from `lb ≥ 96`. Below that, one Toom-(4,2)
of `2·lb × lb` loses to two balanced `lb × lb` products (at `256 × 64`, 10.8k against 9.3k ns),
so chunks are `lb`.

**Unbalanced operands, transform range.** For a much longer `a`, `b` is transformed once per prime
(with the scale `1/L` folded in), and `a` goes in chunks of `L − m`:
- each chunk costs two transforms, and the chunk products are added together;
- a cost estimate chooses `L` (`2^k` or `3·2^k`), or the whole product in one go, which it costs
  by the pieces `choose_pieces` would take;
- fixed tests in `mul_proto test` take the chunked path.

Times in ns. "Ladder" is the Toom ladder with the dispatcher; the best of ladder and transform is
compared with Malachite. Shapes are `la × lb` limbs.

| shape | ladder | transform | best / Malachite | Malachite | GMP |
|---|---|---|---|---|---|
| square 64 | 1,707 | – | 0.93 | 1,830 | 1,144 |
| square 256 | 15,963 | 20,115 | 0.96 | 16,691 | 9,701 |
| square 1024 | 133,131 | 78,801 | 1.01 | 77,914 | 73,450 |
| square 4096 | 940,265 | 357,082 | 1.11 | 321,278 | 553,974 |
| square 8192 | – | 760,322 | 0.66 | 1,153,649 | 1,042,124 |
| 256 × 128 | 14,219 | 20,922 | 1.12 | 12,746 | 8,910 |
| 256 × 16 | 3,464 | 15,892 | 0.78 | 4,465 | 2,783 |
| 1024 × 256 | 80,994 | 71,341 | 1.10 | 64,839 | 50,609 |
| 1024 × 64 | 38,414 | 51,068 | 1.09 | 35,237 | 24,585 |
| 4096 × 1024 | 668,503 | 311,517 | 1.15 | 270,184 | 397,632 |
| 4096 × 256 | 328,967 | 214,246 | 1.04 | 205,502 | 203,324 |
| 16384 × 4096 | – | 1,436,717 | 1.17 | 1,227,089 | 2,571,571 |
| 16384 × 1024 | – | 969,968 | 1.03 | 938,741 | 1,593,108 |

Effects of the changes:
- Chunking the transform took `4096 × 256` from 268,016 to 214,246 ns, and `16384 × 1024` from
  1,198,029 to 969,968.
- The unbalanced Toom variants took `1024 × 256` from 87,213 to 80,994 ns, and `4096 × 256` from
  349,611 to 328,967.

What is left is about the balanced constant factor of the transform (1.10–1.17) and of the
ladder. The transform is ahead at `16384 × 8192` and at the square of 8,192 limbs.

### The switch-over, and the transform's constant (2026-12-21)

Five changes took the transform from 10–17% behind Malachite to ahead of it at every timed shape in
its range.

1. **Rounding by one FMA.** `q = fma(x, 1/p, 1.5·2^52) − 1.5·2^52` replaces a multiply, an add and
   a subtract.
   - It rounds once, so `q` is the integer nearest the exact `x·(1/p)`.
   - `mulmod(a, w)` with `|a| ≤ Kp`, `|w| ≤ p/2` is then within `(1/2 + K/8)p` (before, about
     `(1/2 + 0.19K)p`), and exact while `K < 4`.
   - A butterfly drops from 13 vector operations to 11.
2. **Lazy sums.** These are bounded by item 1's tighter constant.
   - In each pair of levels the first leaves its sums unreduced.
   - Forward, a pair maps an input bound `B` (in units of `p`) to `1/2 + B/2`. From residues
     (`B ≈ 1/2`) it never reaches 1, so every product's input stays below `4p`.
   - Backward, outputs reach at most `1.07p`. Every consumer (the next level, twists, combining
     pieces, the CRT) reduces or multiplies inputs of that size within the same bounds.
   - Sums stay below `8p < 2^53`, so they are exact.
   - Together with radix-4 from 64 points (it was 4,096), forward went from 6.5k to 5.3k ns at
     2,048 points, and backward from 7.8k to 6.1k.
   - That is about 0.47 ns a butterfly, close to the two floating-point ports' limit at 11
     operations a butterfly.
3. **Halves from bits.** `from_bits(0x4330… | lo) − 2^52` and `from_bits(0x4530… | hi) − 2^84`
   give `lo` and `hi·2^32` exactly.
   - The loop vectorizes (Rattle's lane casts to float go a lane at a time), and it went from
     1,455 to 415 ns at 1,024 limbs.
   - A residue is then `fma(−q, p, hi) + lo`: 4 operations instead of 10.
4. **Scale in Garner.** The CRT multiplies by `1/n₀` (`n₀` the longest piece) inside the constants
   it multiplies by anyway:
   - `t₀ = r₀s₀`, `t₁ = r₁(s₁/p₀) − t₀/p₀`, `t₂ = r₂(s₂/p₀p₁) − t₀/p₀p₁ − t₁(p₀/p₀p₁)`;
   - this saves the pointwise scale on the longest piece, and three reductions a point in the CRT.
5. **Reused buffers** in the stage timings (`mul_proto parts N`). At 1,024 limbs:

   | stage | ns |
   |---|---|
   | forward | 5,300 |
   | backward | 6,100 |
   | CRT, lanes | about 8,000 |
   | CRT, scalar recomposition | about 5,000 |
   | `halves` | 415 |
   | residues | 400 |
   | pointwise | 500 |

   The CRT is now the largest piece after the transforms, about 16% of a product.

**Switch-over** (`mul_proto crossover`): the length of the shorter operand from which the transform
beats the ladder, by the ratio `la/lb`. The second row was measured before these changes, the third
after.

| ratio | square | 1 | 2 | 3–4 | 8 | 16 | 64 | 256 | 1024 |
|---|---|---|---|---|---|---|---|---|---|
| before | ~480 | ~460 | ~290 | ~200 | ~120 | ~95 | ~72 | ~62 | – |
| now | ~320 | ~300 | ~200 | ~140 | ~85 | ~60 | ~40 | ~36 | ~30 |

`use_transform` encodes the third row, and `multiply` dispatches by it. Because transform lengths
jump, the timings have a sawtooth, so these values are the points past which the transform stays
ahead.

Times in ns. "Best / Malachite" divides the faster of the ladder and the transform by Malachite's
time; below 1 we are faster.

| shape | ladder | transform | best / Malachite | Malachite | GMP |
|---|---|---|---|---|---|
| square 256 | 15,884 | 15,133 | 0.91 | 16,691 | 9,701 |
| square 512 | 47,203 | 29,510 | 0.74 | 40,114 | 29,593 |
| square 1024 | 132,910 | 57,710 | 0.74 | 77,914 | 73,450 |
| square 4096 | – | 256,576 | 0.80 | 321,278 | 553,974 |
| square 8192 | – | 583,984 | 0.51 | 1,153,649 | 1,042,124 |
| 1024 × 1024 | – | 77,273 | 0.81 | 95,885 | 104,399 |
| 4096 × 4096 | – | 366,678 | 0.87 | 419,312 | 721,978 |
| 256 × 128 | 14,081 | 15,941 | 1.10 | 12,746 | 8,910 |
| 256 × 64 | 9,474 | 16,877 | 1.09 | 8,669 | 6,056 |
| 1024 × 64 | 37,828 | 37,293 | 1.06 | 35,237 | 24,585 |
| 1024 × 256 | 80,516 | 54,891 | 0.85 | 64,839 | 50,609 |
| 4096 × 1024 | – | 251,650 | 0.93 | 270,184 | 397,632 |
| 4096 × 256 | – | 158,722 | 0.77 | 205,502 | 203,324 |
| 16384 × 4096 | – | 1,177,458 | 0.96 | 1,227,089 | 2,571,571 |
| 16384 × 1024 | – | 735,051 | 0.78 | 938,741 | 1,593,108 |

What is behind is now the ladder: shapes below the switch-over, at 1.06–1.10. There the basecase
and the small Toom variants set the time, and GMP is faster than both of us.

Left for the small-prime transform:
1. Beyond `2^20` points, a fourth prime.
2. The CRT, about 16% of a product.
   - The scalar recomposition does three 64×64 multiplications a point. Lane bit casts, which
     Rattle doesn't offer, would let it run in lanes.
   - With symmetric digits and a signed recomposition, the three sign fixes would go.
3. Residues, twists and the first level of the forward transform in one pass, and the last
   backward level with the inverse twist (together about 7% now).
4. AVX-512 (eight lanes), where the build allows it.

Left for the ladder: the basecase and the small Toom variants, against GMP's 0.6–0.7 of our time
below a few hundred limbs.

### The basecase in machine code (2026-12-21)

The machine is a Sapphire Rapids Xeon at about 2.98 GHz, run as a VM. Measured with probe loops:

- `mulx` issues one a cycle.
- `adc` shares two ports with taken branches: four independent add/adc pairs take 2.5 cycles.
- One carry chain is bound by `adc`'s latency, one cycle a limb.
- Without ADX there is one carry flag. A row of `addmul_1` therefore needs two chains (the
  product's high words, and the sum into the accumulator), and a straight single pass serializes
  them.

Rattle's `asm fn` runs its machine code only in a proved build whose binary names the processor,
here `processor = "x86-64-v3"`. An unproved build, such as `mul_proto`, runs the reference body.
So the kernels sit in a proved crate, `limbs_asm`, and are timed from proved binaries
(`benches/add_into`, `benches/basecase`).

| kernel | cycles a limb | compiled Rattle |
|---|---|---|
| `add_into`, 128 limbs | 1.04 | 1.28 |
| `add_into`, 1024 limbs | 1.03 | 1.51 |
| `mul_1` | about 1 | — |

`limbs_mul::mul_basecase` does each row as `mul_1` into a scratch row, then `add_into`. In ns
a limb product:

| shape | `mul_basecase` | `mul` (compiled) | GMP `mul_n` |
|---|---|---|---|
| 8×8 | 1.43 | 1.09 | 0.59 |
| 16×16 | 1.04 | 0.95 | 0.60 |
| 24×24 | 0.90 | 0.96 | 0.61 |
| 32×32 | 0.84 | 0.94 | 0.48 (Karatsuba) |
| 64×64 | 0.77 | 0.97 | — |

At 64 limbs a row takes about 130 cycles: both passes are at the one-chain floor.

#### One pass: `add_mul_1`

`limbs_asm::add_mul_1` adds a row in one pass. Each block of 8 limbs runs two chains in turn:

- **Chain A** forms the products, each plus the high word before, into r8–r15.
- **Chain B** adds those products into the accumulator.

B's carry is kept in a register as 0 or 1 between blocks. Flags are renamed, so A's next block
runs under B's. The kernel needs every general register, so the six callee-saved ones go to
vector registers for the call: the model has no stack.

Measured in a C harness, against the two-pass rows (cycles a limb product):

| variant | 16 limbs | 64 limbs |
|---|---|---|
| two passes | 1.82 | 1.78 |
| blocks of 4 | 1.55 | 1.72 |
| blocks of 8 | 1.45 | 1.49 |
| blocks of 8, products in vector registers | 2.14 | 2.11 |

`mul_basecase` on `add_mul_1`, from Rattle, in ns a limb product:

| shape | `mul_basecase` | `mul` (compiled) | GMP `mul_n` |
|---|---|---|---|
| 4×4 | 1.59 | 1.66 | 0.73 |
| 8×8 | 0.90 | 1.00 | 0.60 |
| 16×16 | 0.69 | 0.93 | 0.60 |
| 24×24 | 0.59 | 0.95 | 0.61 |
| 32×32 | 0.55 | 0.94 | 0.48 (Karatsuba) |
| 64×64 | 0.505 | 0.97 | 0.38 (Karatsuba) |

From 24 limbs on, this is faster than GMP's schoolbook. Below that, what is left is per call:

- allocating and zeroing the output;
- the Rattle loop;
- each row's 14 register saves and restores.

A kernel for the whole product, measured in C against one `add_mul_1` call a row (ns a limb
product): 4 limbs 1.12 against 1.38, 8 limbs 0.75 against 0.78, 16 limbs 0.60 against 0.62, and
the same from 24 up. Most of the small-size gap to GMP is in the block code itself, not in the
calls, so that kernel isn't worth its proof.

`mul` and `square` now use `add_mul_1` for rows of 4 limbs or more, so `Natural` multiplication
runs on it too.

- `mul` decides once for the whole product.
- `square` decides row by row, since its rows shrink to one limb.
- Moving the choice inside `add_mul_limb_at` made every row a call deeper and small products
  slower, by about 6 ns at 2×2.

### Karatsuba, proved (2026-12-21)

`limbs/product` holds the proved ladder, and `Natural` multiplies and squares through it:
- `karatsuba`: MCA's Algorithm 1.2, subtractive, on slices with one scratch slice of `3n` limbs.
  The middle coefficient is formed in the `2k + 1` limbs of `t = |a₀ − a₁| |b₀ − b₁|` itself,
  modulo `2^(64(2k+1))`: negated when the differences have the same sign, then `a₀b₀` and `a₁b₁`
  added with `limbs_asm::add_into`. The coefficient is below that modulus, so the result is exact
  and no comparison is needed.
- `karatsuba_square`: the same with one difference.
- `mul`: pieces of the longer operand as long as the shorter, each a Karatsuba product.

Thresholds (`benches/karatsuba`, ns a limb product):

| balanced `n` | schoolbook | Karatsuba below 32 | below 40 | below 48 | below 64 |
|---|---|---|---|---|---|
| 64 | 0.496 | 0.487 | 0.454 | 0.460 | 0.456 |
| 96 | 0.500 | 0.413 | 0.411 | 0.419 | 0.453 |
| 128 | 0.502 | 0.387 | 0.365 | 0.364 | 0.363 |

Squaring's threshold is 80: at 128 limbs 0.278 against 0.294 with 48 or 64, and schoolbook
squaring's 0.291.

Against Malachite 0.14 and GMP (black boxes, ns a limb product):

| shape | ours | Malachite | GMP | ours, square | Malachite | GMP |
|---|---|---|---|---|---|---|
| 64 | 0.477 | 0.542 | 0.379 | 0.341 | 0.460 | 0.278 |
| 128 | 0.367 | 0.406 | 0.307 | 0.278 | 0.358 | 0.198 |
| 256 | 0.291 | 0.307 | 0.216 | 0.223 | 0.255 | 0.148 |
| 512 | 0.221 | 0.217 | 0.148 | 0.171 | 0.152 | 0.113 |
| 1024 | 0.169 | 0.095 | 0.099 | 0.131 | 0.074 | 0.070 |
| 256 × 64 | 0.464 | 0.537 | 0.370 | | | |
| 1024 × 256 | 0.290 | 0.255 | 0.194 | | | |

We are ahead of Malachite up to 256 limbs and behind from 512, where Toom-3 and Toom-4 take over
in the prototype.

### Toom-3, proved (2026-12-21)

`toom3_step` is MCA's Algorithm 1.4 at 0, 1, −1, 2 and ∞; `karatsuba` hands it sizes from 300
limbs, and it calls `karatsuba` for its five products, which chooses again. Its interpolation never
wraps: it branches on the sign of `v(−1)`, so `v(2) − v(−1)` and `v(1) − v(−1)` are an addition or
a subtraction of magnitudes, and every later step subtracts something no larger. Then the exact
division by 3 and the two halvings are exact by construction, and the proof needs no modular
reasoning.

The threshold, in the proved build (ns a limb product, `benches/karatsuba`):

| balanced `n` | Karatsuba only | Toom-3 from 120 | from 200 | from 300 | from 400 |
|---|---|---|---|---|---|
| 256 | 0.287 | 0.287 | 0.286 | 0.290 | 0.287 |
| 512 | 0.213 | 0.222 | 0.214 | 0.213 | 0.217 |
| 1024 | 0.166 | 0.156 | 0.157 | 0.156 | 0.157 |
| 1024 × 256 | 0.281 | 0.292 | 0.292 | 0.282 | 0.282 |

Toom-3 wins only from about 500 limbs, and by 6% at 1024. A C mirror of the same code, with
plain C linear loops, crossed over at about the same size. The products are not the cost: the interpolation and the evaluations make about 30 passes over
`2k + 2` limbs, mostly in Rattle loops, against Karatsuba's 6. Faster linear kernels are the next
gain, before Toom-4.

Against Malachite and GMP, 512² is now 0.213 against 0.217 and 0.148, and 1024² 0.156 against
0.095 and 0.099.

### Subtraction in machine code (2026-12-21)

Two proved kernels in `limbs_asm`: `sub_from` (`xs[at..] -= ys`, `add_into`'s code with `sbb`) and
`sub_n` (`out = xs − ys`). Toom's `sub_to` is `sub_from` plus `sub_carry`; `abs_diff` compares from
the top (`all_zero` on the high limbs, then `limbs_cmp::cmp_same_length`) and subtracts the smaller
from the larger with `sub_n`, so it no longer negates.

A third, `rsub_n` (`xs = ys − xs`), makes `rsub_to` (then `negate`, which now takes a borrow in),
and Karatsuba's middle sum is `t = a₀b₀ − t` when the signs agree, else `t += a₀b₀`, then
`t += a₁b₁`: the negation pass is gone. The proof reuses the `middle` lemma by reading the
subtracted case as `T = L − P`.

| balanced `n` | before | `sub_to` on `sub_from` | `abs_diff` on `sub_n` | `rsub_n` in the middle |
|---|---|---|---|---|
| 160 | 0.341 | 0.341 | 0.319 | 0.306 |
| 256 | 0.290 | 0.282 | 0.271 | 0.259 |
| 512 | 0.213 | 0.208 | 0.204 | 0.189 |
| 1024 | 0.156 | 0.148 | 0.143 | 0.138 |

Squares: 512 0.171 → 0.160, 1024 0.131 → 0.122. At 512 limbs we are now 13% ahead of Malachite
(0.217); at 1024 still behind (0.095). The thresholds, measured again: Karatsuba at 32 and 48 no
better than 40; Toom-3 at 200, 300 and 400 the same within noise, so 300 stays.

Before `rsub_n`, at 1024 limbs, `karatsuba` and its inlined helpers had fallen from 36% of the time
to 22%; `add_mul_1` is 63%. The rest of the 22%: `div_exact_limb_in_place` and the leaves'
row-call overhead.

### Toom-3 squaring (2026-12-21)

`toom3_step` takes a `square` flag, and its five products go through `product`, which calls
`karatsuba_square` when it is set. `product`'s contract is `out = xs · cond square xs ys`, so it needs
nothing more than `karatsuba`; `toom3_step` requires `square → ys ≡ xs`, and the two answers that
read the products get `ys`'s pieces equal to `xs`'s from the splits (`parts-same`, `sq-prod`). Its
size floor is now 30 limbs (the scratch claim needs 25), not `TOOM3_THRESHOLD`.

Squares: 512 0.160 → 0.156, 1024 0.122 → 0.116 (GMP 0.113, 0.070). The threshold is flat from 200
to 400 limbs, 150 is worse; it stays at 300. At 1024 limbs the square's time is 55% `add_mul_1`,
14% `limbs_mul::square`'s own passes (doubling, diagonal, row calls) and 13% `toom3_step`.

The exact division by 3 was measured in C first: the multiply-free carry is no faster (2.97 against
2.98 ns a limb), since the chain is the subtraction and the multiplication by the inverse. It is
about 2% of a 1024-limb product, so it waits.

### The doubling and the diagonal in one pass (2026-12-21)

`limbs_asm::double_add_diagonal` replaces `limbs_mul::square`'s doubling (`shl_bits_in_place`)
and its diagonal loop. Without `adcx`/`adox`, two carry chains can't share the flags, so the
doubling has none: doubled limb `j` is `2 o_j + (o_{j−1} >> 63)`, which `lea` forms (with scale 2)
and `shrx` feeds, and neither touches the flags. One `adc` chain then adds the halves of each
square from `mulx`. In a C prototype the loop ran at 1.0 ns a limb of `xs` against 2.3 for the
two passes; unrolled by two, 0.88, not taken. The proof follows `mul_1`'s: the result as a
tabulated list (`res`, even and odd limbs), a prefix lemma by pairs, and a `Mid` record at each
pair, with the pointers stepped by `lea` in place of an index (nine registers are all the
caller-saved ones).

Squares (ns a limb product): 32 0.413 → 0.353, 64 0.341 → 0.308; Karatsuba and Toom-3 squares
128 0.278 → 0.244, 256 0.212 → 0.187, 512 0.156 → 0.142, 1024 0.116 → 0.108 (Malachite 0.074,
GMP 0.070). `SQUARE_KARATSUBA_THRESHOLD` moved from 80 to 64.

### Toom-4, proved (2026-12-21)

`toom4_step` evaluates at 0, ±1, ±2, 1/2 and ∞ (Bodrato and Zanoni; the half point is taken as
`2³A(1/2) = 8a₀ + 4a₁ + 2a₂ + a₃`, so the value of the product is `2⁶` times the true one and
every coefficient stays whole). The interpolation sequence was derived here and checked with exact
arithmetic over 20,000 random and all-ones cases (`scripts/toom4_check.py`, a model of the in-place steps) before it
was written in Rattle. It never wraps: each pair `v(±t)` is split by the sign of `v(−t)` into
add-or-reverse-subtract, so every later subtraction is of a smaller number, and the four
divisions (by 3, 3, 3, 5) are exact.

Threshold sweep (ns a limb product; Toom-3 alone, then Toom-4 from 400, 600, 800):

| n | Toom-3 | 400 | 600 | 800 |
|---|---|---|---|---|
| 500 | 0.187 | 0.193 | 0.188 | 0.187 |
| 640 | 0.170 | 0.167 | 0.167 | 0.169 |
| 800 | 0.157 | 0.150 | 0.150 | 0.150 |
| 1024 | 0.137 | 0.133 | 0.133 | 0.133 |
| 1300 | 0.127 | 0.119 | 0.119 | 0.119 |
| 2048 | 0.099 | 0.095 | 0.093 | 0.093 |

`TOOM4_THRESHOLD` is 600. Squares gain only at 1024 and above (2048: 0.077 → 0.074), and lose at
800 and 1300 by 2–3%, since the squaring form still evaluated `ys`: `TOOM4_SQUARE_THRESHOLD` was
1500 until it didn't (below). Against Malachite and GMP (black boxes): 768² 0.152 against 0.166 and
0.115; 1024² 0.133 against 0.095 and 0.100; 2048² 0.093 against 0.049 and 0.066. From 1024
limbs, Malachite's transform is ahead, and the gap grows with `n`. Closing it is milestone 4's
job; Toom-6.5 and Toom-8.5 would only narrow it.

### Squares evaluate once (2026-12-22)

Toom-3 and Toom-4 now evaluate a square's one operand once and square each value: in each
helper that evaluates and multiplies (`values3_one`, `values3_minus`, `values3_two`,
`values_pm1`, `values_pm2`, `value_half`), a `square` branch skips the second evaluation, and
the sign of `v(−t)` is then positive. Squares (ns a limb product): 384 0.165 → 0.159, 512 0.142 →
0.138, 1024 0.109 → 0.102, 2048 0.074 → 0.070, 4096 0.053 → 0.050. `TOOM4_SQUARE_THRESHOLD`
moved from 1500 to 1000; Toom-3's stays at 300.

Next:

1. Fused evaluation passes (`a + 2b`, `a + 4b`, one pass for both parts of an evaluation), and
   the shifts in machine code: most of `toom4_step`'s 50 linear passes are Rattle loops.
2. Toom-(3,2) and Toom-(4,2) for unbalanced operands, in place of equal pieces.
3. `limbs_mul::square` into a slice, so that Karatsuba's leaves don't allocate.
4. A basecase on two rows at a time (`add_mul_2`), since `add_mul_1` is 63% of a 1024-limb
   product.
5. The small-prime transform (milestone 4), which is where the large sizes are decided.

### Proving the small-prime transform: plan (2026-12-22)

The prototype (`benches/mul_proto`, unproved) is the target. It is to be proved in stages, each
built, tested against the ladder and committed on its own. A new crate `limbs/ntt` holds it.

1. **The algebra, in native ℕ modulo `p`.** No ℤ: a difference `a − b` is `a + (p − 1)·b`, and
   facts are congruences `x % p ≡ y % p`.
   - The DFT `â_k = Σ_j a_j ω^(jk)`.
   - The principal-root sums `Σ_{j<K} ω^(ij) ≡ 0` for `0 < i < K`, from `ω^(K/2) ≡ −1` alone, by
     halving `K` (Brent–Zimmermann §2.3; Azurite's `Texts/BrentZimmermann/Chapter2`). No
     primality is needed.
   - The inverse: `DFT_{ω^(K−1)}(DFT_ω a) ≡ K·a`, and `1/K ≡ p − (p − 1)/K`.
   - The cyclic convolution theorem.
   - The radix-2 network by levels, natural order in and bit-reversed out, and its mirror (Azurite's
     `forwardFFT`, `backwardFFT`, `bitrev`).
   - The roots: `ω_{2h} = g^((p−1)/2h)`, with `g^((p−1)/2) ≡ −1` checked by computation for each
     prime.
2. **The float kernel.** Residues are `f64` holding integers, kept near zero.
   - `mulmod`: the product `h` and its exact error `l` (`product_exact` in `RattleFloats`), then
     `q = fl(h·(1/p) + 1.5·2^52) − 1.5·2^52`, a whole number by Sterbenz's lemma, then
     `fl(h − q·p) + l`. Both of those steps are exact (integers below `2^52`).
   - The result is `≡ a·b (mod p)`, with a bound in units of `p`. `reduce` is the same.
   - Scalar first, then the same lemmas a lane at a time for `Simd<f64, 4>`.
3. **The transform, as simple as is fast enough.**
   - Power-of-two lengths, radix 2, every sum reduced, the three primes.
   - The CRT in integers: canonical residues as `u64`, then Garner's method and the recomposition
     in limb arithmetic.
   - Dispatch from `limbs_product::mul` and `square` above a measured threshold.
4. **The prototype's speed, a proved step at a time.**
   - Lazy sums.
   - Radix 4, and the two smallest levels by shuffles.
   - Lengths `3·2^k` and the Bernstein pieces.
   - The CRT in lanes, with the scale in Garner's constants.
   - Chunked unbalanced products.
   - Squares by one forward transform.

Progress (2026-12-22):
- The kernels are proved: `mulmod`, `reduce`, and `vmulmod`, `vreduce` a lane at a time.
- The forward transform is proved, against `specs.dft`: `level`, `forward` and `proofs/Dft.antt`.
- The plan changed in one way: the ghost of `forward` is the root `w` itself, with
  `w^(2^(k−1)) ≡ −1`, and the table's level `m` holds the powers of `w^(2^(k−m))`. Halving passes
  `w²` down, so no fact about `(p − 1)/2^m` is needed. The caller proves the root by computation.
- The inverse transform is proved against `specs.idft`: `level_back` and `backward`.
  The convolution theorem is proved against `specs.cconv`: the inverse at `w^(2^k−1)` of a pointwise
  product of two transforms at `w` is `2^k` times the cyclic convolution. The algebra needed no
  primality and no inverse of `2^k`.
- The pointwise product and the twiddle tables are proved (`pointwise`, `center`, `powers`,
  `table`). A table's spec is in terms of the residue of its root, so no ghost is needed there.
- The roots are proved (`prime`, `square`, `roots`): for `k ≤ 20`, `roots(i, k)` gives prime `i`,
  `1/p`, a root of order `2^k` and its inverse. The constants' facts are checked by computation.
- Limbs into residues (`limb`, `load`), the scale by `2^(−k)` (`inverse_power`, `finish`) and
  residues back into integers (`to_residue`) are proved.
- The CRT is proved (`crt`, Garner's method in `u128`) by the default tactic alone, since every
  modulus is a literal: no coprimality theory was needed.
- The product is proved (`residues`, `mul_ntt`, `product`), with `proofs/Conv.antt`:
  `Σ_j cconv_j 2^(64j) = value xs · value ys` when `len xs + len ys ≤ 2^k`, coefficients zero from
  `len xs + len ys − 1`, each at most `2^k (2^64 − 1)^2 < p0 p1 p2`, and the carry left at the end
  zero.
- Dispatch: `limbs_product::mul` and `square` call `limbs_ntt::product` from 12,000 and 24,000 limbs,
  when the total nearly fills its power of two or is large (see ALGORITHMS). Checked by
  `benches/ntt` against Toom below the threshold and modulo `2^61 − 1` everywhere, up to
  524,287 × 524,289 limbs: 0 wrong of 738.
- Speed now: about 200 ns a limb of the product against the prototype's 45, so the transform wins
  over Toom only from about 12,000 limbs (the prototype: about 1,000).
- Speed, step 1: `powers` in eight chains (190 → 160 ns a limb at 4096²), then the levels in
  four lanes (`butterflies4`, `butterflies_back4`; 160 → 157). Profile after: the levels 48% of the
  transform's time (stores dominate), `residues`' own passes 19%, the CRT 11% (no division calls:
  the `u128` remainders by constants compile to products), the recursion 13%, `powers` 7%.
- Speed, step 2: `forward` and `backward` of two points as one scalar butterfly (157 → 141), and
  `to_residue` without a branch on the sign (141 → 126). The transform now wins over Toom from
  4,096² (it was 12,000), so the dispatch moved to 4,000 limbs (7,500 for squares), at a fill above
  3/4 of the power of two. `benches/ntt` adds exact checks against schoolbook above the threshold:
  0 wrong of 750.
- Speed, step 3: base cases of eight points in `forward` and `backward`, with the two levels
  next to the leaves done in lanes across both blocks of four by shuffles (`tail8`,
  `tail8_back`): 126 → 103 ns a limb at 4096², `residues` at 2^13 from 274 to 214 µs. The
  transform now wins from about 10,000² at any fill, so `NTT_ANY_FILL` is 20,000 and
  `NTT_SQUARE_ANY_FILL` 36,000.
- Speed, step 4: the twiddle tables from the top level's powers alone (`evens`), and the scale by
  2^-k fused into the output loop with no `finish` pass: 103 → 98 ns a limb at 4096², `residues`
  at 2^13 from 214 to 199 µs. Left out for now: the inverse table by negation
  (`v^j = −w^(h−j)`, about 3%) and `pointwise` in lanes (about 2%).
- Speed, step 5: the eight-point inverse in registers (`back8`), which removes a failed store
  forwarding per block: 98 → 95 ns a limb at 4096², `residues` at 2^13 from 199 to 193 µs.
- Speed, step 6: the twiddle tables 32 bytes into their blocks, against 4K aliasing with the
  arrays: 95 → 94 ns a limb at 4096², 121 → 114 at 30516², `residues` at 2^13 from 193 to 188 µs.
- Speed, step 7: `to_residue` casts through `i64`, one conversion instead of an unsigned one that
  x86-64 emulates: 93.6 → 92.1 ns a limb at 4096², `residues` at 2^13 from 188.5 to 183.6 µs.
- Speed, step 8: squares by one forward transform for each prime (`residues_square`, a `square`
  flag through `residues`, `mul_ntt` and `product`): 152580² from 200 to 143 ns a limb, 8000²
  from 100 to 78. The dispatch was retuned against Toom alone, since the transform had become
  much faster: products from 3,000 limbs at a good fill and 10,240 in all at any fill, squares
  from 3,200 and 9,728. The bench now checks squares too (1,497 checks).
- Speed, step 9: `load` four limbs at a time in lanes (`limbs4`): `residues` at `2^13` from 182
  to 178.5 µs, 152580² from 197 to 184 ns a limb.
- Speed, step 10: the inverse twiddle table by negation (`table_inverse`, `negated`):
  `v^j ≡ −w^(n/2 − j)`, so no products for it. `residues` at `2^13` from 178.5 to 170.5 µs.
  Tried and dropped: `load` in three 22-bit pieces cast from `i32` lanes (one `vcvtdq2pd`
  each): `load` 16% faster in a model, about 1% of `residues`, not worth a new kernel proof.
- Transforms of `3·2^k` points (started 2026-12-22), for products just past a power of two,
  which cost up to 1.5 times one just below it. All three primes have `3 | p − 1`. The design:
  with `N = 2^k`, `ζ` a root of order `3N` and `ω = ζ^N`, fold each operand into three of
  length `N`, `A_m[j] = ζ^(mj)(a_j + ω^m a_(j+N) + ω^(2m) a_(j+2N))`, run the existing `forward`,
  `pointwise` and `backward` on each third, then untwist by `ζ^(−mj)` and recombine with
  `Σ_m ω^(2tm) Y_m ≡ 3N d_(j+tN)`. Nothing ties `ζ` to the root of the transforms: each third is
  an ordinary cyclic convolution of length `N`.
  - Step 1, done: the math (`proofs/Three.antt`, `specs.Dft.cconvn`). `fold3`: the convolution
    of the folds at `j` is `ζ^(mj) Σ_u ω^(mu) d_(j+uN)`; `unfold3`: the inverse by
    `1 + ω + ω² ≡ 0`. Positive coefficients throughout, so no subtraction modulo `n`.
  - Step 2, done: `cube(i)` gives constants `ζ`, `ζ⁻¹`, `ω`, `ω²` for prime `i`, with `ζ` of
    order `3·2^20`, proved (`specs.Cube`) by computation in `proofs/Primes.antt`: `ζ^(2^20) ≡ ω`
    by 20 squarings, `ζζ⁻¹ ≡ 1`, `ω² ≡ ω·ω`, `ω³ ≡ 1`, `1 + ω + ω² ≡ 0`. `roots3(i, k)` squares
    `ζ` and `ζ⁻¹` `20 − k` times. `inverse_power3`: the inverse of `3·2^k`, by the kernel's
    `inverse_spec`, now stated for any divisor `A` of `p − 1` (`inverse_power_spec` is its case
    `A = 2^k`).
  - Step 3, done: `split3` and `join3`, in place over `3N` lanes, proved place by place
    (`specs.Split3`, `specs.Join3`), with the twist factors from tables `zt`, `z2t` (`ζ^j`,
    `ζ^(2j)`) and their inverses. Helpers `add3` (two `reduce`s) and `comb`
    (`x0 + c1 x1 + c2 x2`: two `mulmod`s and `add3`). `cyclic`: forward, forward, pointwise,
    backward on one pair, proved `2^k · cconv` by `convolution`; `cyclic3` runs it on the thirds
    through `split_at_mut`. `residues3(i, k, xs, ys)`: tables, twists by `powers`, load, `split3`
    on both, `cyclic3`, `join3`, then `to_residue(mulmod(x, (3N)⁻¹))`; proved
    `≡ cconvn (3·2^k) xs ys j (mod q i)` by `proofs/Pipe3.antt`'s `pipeline3`, which chains the
    steps through `fold3` and `unfold3`. Checked against the direct convolution for every prime at
    `k ≤ 6`. One prime at `3·2^12` points: 300 µs, against 351 µs for `residues` at `2^14`
    (15% less; the transforms alone would give 25%: the scalar `split3`/`join3` passes and the four
    twist tables built per call take the rest).
  - Step 4, done: `recompose` (the CRT and carry loop that was `mul_ntt`'s), proved for a
    convolution of any length `L ≤ 3·2^19` through a ghost `len`, after `proofs/Conv.antt`'s
    lemmas were restated for `cconvn K` (none used that `K` is a power of two). `mul_ntt` and
    `mul_ntt3` are now three `residues` or `residues3` calls and `recompose`. `product` takes
    `3·2^(k−2)` points when they hold a product (not a square). Products just past a power of two
    are 16–18% faster: 5120² from 128 to 112 ns a limb, 152580² from 177 to 150. The Toom
    dispatch was retuned by a sweep against Toom alone (`limbs_product::uses_ntt`, see ALGORITHMS):
    from 2,500 limbs the transform wins at every shape, and from 1,000 in many.
- Speed, step 11 (2026-12-22): the CRT without 128-bit division. The compiler turned `crt`'s
  `u128 % Q` into a hardware `divq`, two a coefficient: `recompose` was 20% of the `ntt` bench.
  `mulmod_shoup` (Shoup's precomputed quotient, proved in `proofs/Shoup.antt`) does the three
  products modulo a prime, and `u mod p2` is taken as `r0 mod p2 + t1·(p0 mod p2) mod p2`.
  `recompose` fell to 11%; 4096² from 87 to 75.5 ns a limb, its square from 71 to 59.5. The
  dispatch was swept again against Toom alone: products now go to the transform from 850 limbs
  (with `n ≥ 3m`) to 2,500, by shape, and squares from 1,800 (at 7/8 fill) to 4,400
  (`uses_ntt_square`).
- Speed, step 12 (2026-12-22): `mulmod` and `reduce` as `fma(q, −p, h)` instead of
  `fma(−q, p, h)`. Rattle's float negation is a bit operation LLVM does not fold into an FMA;
  `−p` is loop-invariant and hoisted. 14 to 12 vector operations a four-lane butterfly; 4096² from
  75.5 to 71 ns a limb, 38145² from 125 to 111, `residues` at `2^13` from 172 to 158 µs. The
  dispatch was swept again (products from 850 to 2,500 limbs by shape, squares from 1,000 to
  4,200 by fill). Also, ahead of lazy sums: `mulmod`'s proved bounds relaxed to
  `|a b| ≤ (2^51 − 2) p` in and `p/2 + |a b|/(2^52 − 1)` out, which a pair of levels with
  unreduced sums needs (`4p` times a twiddle of `p/2` is `2p²`). Lazy sums themselves would save
  about 5%: a `reduce` is 3 of the 12 operations, on about 38% of the levels.
- Speed, step 13 (2026-12-22): lazy sums in `backward`. Its levels alternate: a lazy one stores
  `x ± t` unreduced (at most `2p`), the one above reduces, taking inputs up to `2p`. A flag
  `lazy` passed down (`backward(…, !lazy)` for the halves) keeps one copy of each function. 4096²
  from 71.4 to 69.9 ns a limb, 152580² from 124.3 to 121.5. The dispatch was not swept again: the
  transform moved by 2%, less than the spacing of the sweep.
- Speed, step 14 (2026-12-22): lazy sums in `forward`, the mirror of step 13. A lazy level stores
  its sums unreduced, the level below reduces, taking inputs up to `2p`: its differences reach
  `4p`, and `4p · p/2` fits `mulmod`. 4096² from 69.9 to 68.7 ns a limb, 152580² from 121.5 to
  119.7, `residues` at `2^13` from 158.9 to 155.7 µs.
- Speed, step 15 (2026-12-22): `powers` in lanes, `u^j = u^(j−32)·u^32` four at a time, with
  `vcenter` (comparisons and `select` instead of branches). 4096² from 68.7 to 67.6 ns a limb,
  38145² from 107.7 to 101.3, 152580² from 119.7 to 114. `pointwise` in lanes was tried and
  measured no faster; it was not kept.
- Speed, step 16 (2026-12-22): Garner's CRT in lanes. `residues` now returns its scaled doubles
  (`Flight`: below `q` in size, holding the residue), with no conversion to integers. `recompose`
  runs `digits` over the three arrays in place (`garner4`: four coefficients by three `vmulmod`s
  and lifts into `[0, q)`, each digit kept as `q + d`, positive, so that a cast reads it with no
  test), then `crt_digits` a coefficient at a time: three casts and `d0 + q0 d1 + q0q1 d2` as
  three limbs, then the carries. `crt`, `mulmod_shoup`, `to_residue` and `proofs/Shoup.antt` are
  gone. `product` starts at `2^2` points and takes `3·2^(k−2)` from 12, so that every length is a
  multiple of 4; `mul_ntt` and `mul_ntt3` require `2 ≤ k`. Products 3–14% faster (1024² 59.3 to
  51.2 ns a limb, 4096² 67.5 to 59.7, 38145² 102.5 to 94.3, 152580² 116.3 to 112.3), squares
  7–18%. The Toom dispatch was not swept again, though the gain is largest near its thresholds.
- Dispatch (2026-12-22), swept again after step 16 against Toom alone: products go to the
  transform from 500 limbs (unbalanced, 7/8 full) to 1,150 (nearly balanced, any fill), squares
  from 850 (3/4 full) to 2,150 (any fill); before, products from 850 to 2,500 and squares from
  1,000 to 4,200. The rule `n ≥ 2m` gave way to fill: 1400×700 at 5/8 fill still loses. Gains
  where the dispatch moved: 1500² from 83 to 58.5 ns a limb, 2300² 99 to 76, squares of 3000
  limbs 89 to 54. A profile after it (perf, products): the three transforms of each prime are
  65% of 4096² (`backward` 28, `level` 20, `forward` 17), `load` 13%, `recompose` 7.4%,
  `residues`' own loops 7%, the tables 6.7%; at 38145², transforms 59%, `residues3` 12%, `load`
  8%, `split3` 6.8%, `recompose` 6.5%, tables 4.3%.
- Speed, step 17 (2026-12-22): each operand loaded once for the three primes. `loaded` fills
  three arrays (`load3`: `limbs4_3` casts the halves of four limbs once, then `mulmod(hi, 2^32) +
  lo` for each prime, without `reduce`, since the sum is already below `p`), and `residues`,
  `residues_square` and `residues3` take the arrays (`Loaded`) instead of the limbs. `load` and
  `limbs4` are gone. Products 4–9% faster to 38145² (1024² 51.3 to 46.5 ns a limb, 4096² 59.7 to
  54.9, 38145² 95.3 to 91.5), under 1% from 76290²; squares 4–6% everywhere (152580² 111.8 to
  105).
- Speed, step 18 (2026-12-22): radix 4 in both transforms, from 32 points. `level4` and
  `level_back4` do two levels in one pass over the four quarters (`quad4`, `quad_back4`: four
  butterflies on four lanes each, the first pair lazy and the second reducing), and the
  recursion goes to the quarters at `w⁴`. Sixteen points in `forward` are `level4` and two
  `tail8`s; eight points are `eight`, which is not recursive, so LLVM inlines it. Proved by the
  two-level lemmas `forward-step2` and `backward-step2`. Products 2–11% faster than step 17
  (4096² 54.9 to 49.9 ns a limb, 6400² 72.5 to 64.5, 152580² 111.5 to 101.9), squares 2–12%.
  Allocation was measured first and left alone: system time is under 1% of a product even at
  152580², and the allocator 1–1.5% of the profile. A Rust prototype puts the next gain at the
  base cases: fused blocks of 16 and 32 points with no call per 8 points, up to 15% more of a
  transform.
- Speed, step 19 (2026-12-22): `split3` and `join3` in lanes, and squares at `3·2^k`. `fold4`
  and `unfold4` do four places of each third (`vadd3`, `vcomb`), and the loops step by 4, so
  `residues3` now requires `2 ≤ k` (`mul_ntt3` already did) and `split3`/`join3` a length that is
  a multiple of 4. That gained only 0–2.5%: the scalar loops were near memory speed. The profile
  then showed the real cost: squares never used `3·2^k`. `residues3_square` (one `split3`,
  `cyclic3_square` with one forward transform a third) and a `square` flag on `mul_ntt3` made
  squares at `3·2^k` sizes 18–25% faster (10000² 65.7 to 52.7 ns a limb, 38145² 81.6 to 60.8,
  152580² 92.5 to 76.1). Malachite still leads on products at 5120 and 152580 limbs and on
  squares at 5120, 12500 and 19531.
  The square dispatch was then retuned: `eighths` counts a square's fill at `3·2^k` too, so a
  square fills at least 5/8 and two tiers remain, from 700 limbs at 3/4 and from 1,100 at any
  fill (from 850 and 2,150 before). Squares of 1,100 to 2,150 limbs that Toom kept are now 10–20%
  faster (1200 57.7 to 50.1 ns a limb, 2050 73.4 to 59.7).
- Speed, step 20 (2026-12-22): the truncated transform (van der Hoeven 2004). `tfwd` computes
  the first `t` places of a `2^k`-point transform, and `tinv` recovers the first `t` values from
  them and the rest of `2^k x`; `residues_t` runs both at `t`, the product's length rounded up
  to 16, with the tail of the pointwise product set to zero (the convolution is zero there), and
  `product` always calls `mul_ntt_t`. Proved through the forward convolution theorem and
  `cconvn-grow`; `tinv` takes 31 answers, written by a script. Faster than `mul_ntt` and
  `mul_ntt3` at every length measured, 4–26% (squares 1100 52.4 to 41.6 ns a limb, 2050 57.9 to
  44.9, 131200 88.4 to 76.0), also at lengths that fill `3·2^k`. Toom's dispatch was retuned
  (products from 500 limbs a side at any fill, unbalanced from 400, squares from 600), and
  `eighths` counts the fill against `2^k` alone. Malachite still leads just above a power of
  two (squares 1100 41.7 against 36.4) and on products at 152580.
- Speed, step 21 (2026-12-23): one pair of twiddle buffers for the three primes. `mul_ntt_t`
  allocates `tw` and `tv` once and `residues_t` overwrites them (`table`, `table_inverse`), so
  two of the three zero fills go. 1–4% at every length (squares 2050 44.8 to 43.9 ns a limb,
  products 131200 103.6 to 98.3). A profile of 2050² squares after it: `backward` 29%, `forward`
  21%, `residues_t`'s own loops 15% (the zero fills, the powers), `recompose` 12%, `tfwd` and
  `tinv` 10%, `evens` 5%, `loaded` 4.6%. The jump at a power of two is mostly the transforms'
  own work (about 8 butterflies a point at 2050² against 6.5 at 1600²), not the tables.
- Measured and not taken (2026-12-23): truncation at `3·2^k` lengths. For `2N < t ≤ 3N`
  (`N = 2^k`), thirds 0 and 1 would be full `cyclic`s and third 2 truncated to `e = t − 2N`,
  its tail past `e` filled from the other two (`X[2N + j] = 0` there, so
  `S_2[j] = −(o S_0[j] z^{2j} + o² S_1[j] z^j)`, by `fold3`). But even with third 2 free, the
  full `3·2^11` product (`mul_ntt3`) costs 77.3 ns a limb at 2050² against 59.6 for the
  truncated `2^13`, and squares 58.3 against 45.6. A profile of the `3·2^11` square: transforms
  55%, `recompose` 11%, the twist tables (`powers`) 7.9%, `join3` 6.1%, `split3` 5.5%. Dropping a
  third of the transforms and of `recompose` and adding the tail fills gives about 47.5 against
  45.6: the radix-3 steps over all `3N` points cost as much as the level that truncation saves.
  It would need `split3`, `join3` and the twist tables to be truncated too, or far cheaper.
- Speed, step 22 (2026-12-23): a base case of 32 points in both directions. `forward` at
  `k = 5` does `level4`, then `eight` on each quarter (inlined) and returns, instead of four
  recursive calls that each test `k`; `backward` at `k = 5` calls `back32`, the radix-4 step with
  `back8` on the quarters (a function of its own, `requires k ≡ 5`, so that `backward`'s later
  steps keep their names). Sixteen points already were `level4` and two `tail8`s. In an A/B run
  against the build before it, 2–4% at most lengths (squares 1100 40.6 to 39.1 ns a limb, 4100
  45.6 to 43.8; products 4100 60.3 to 58.1, 16400 73.5 to 71.1), the same at 2050, 8200 and
  32800, and 2% slower at 131200² (97.6–98.1 to 99.4–100.4; that row is the noisiest). The
  prototype's gain was larger (up to 10% at odd `k`); there the base cases were in registers
  across all levels, here `eight`'s `level` still stores before `tail8` loads.
- Measured and not taken (2026-12-23): a 32-point kernel with all five levels in registers.
  Measured in a proved scratch binary at O3 (the unproved build ignores `processor`, and its code
  differed), ns a block of 32 points: the present path through memory 44.7, all in registers
  46.2–50.4, the first three levels in registers and `tail8` through memory 49.7. Rattle's O3
  selects each 32-byte vector operation as two 16-byte ones, and `x86/double` joins the pairs
  back. In the kernel in registers no pair was joined (0 `ymm` instructions, 130 stack accesses for 19
  live vectors as halves). With `lazy` a run-time flag, each `butterfly4` branches, and a block
  outside loops is searched only from 12 vector operations (`MIN_STRAIGHT`). Fixing `lazy` gave
  the three-level variant `ymm` code, but it was still slower. The memory path wins because its
  store and load are joined into 32-byte accesses and the blocks stay small.
- Speed, step 23 (2026-12-23): radix 4 in `tfwd`. For `n` above half of `2^k` points and
  `k ≥ 6`, `tfwd4` does `level4` over the whole, `forward` on the first two quarters and `tfwd`
  on the last two, truncated to their shares of `n`. Before, it was a radix-2 `level`, `forward` of
  the low half, and `adds` then `tfwd` on the high half. Proved through `quarter-dft`. A/B over
  two runs: products 1–7% faster (2050² 57.7 to 55.4 ns a limb, 10000² 64.1 to 60.1, 32800²
  76.5 to 72.5, 65600² 83.1 to 78–80), squares 0.5–5% (2050² 43.7 to 42.6, 32800² 55.8 to 54.0).
  A profile of 2050² products after it: `level4` 24.1%, `forward` 12.7%, `backward` 12.2%,
  `level_back4` 9.9%, `recompose` 9.2%, `residues_t`'s own loops 8.5% (`pointwise` and the scale
  by `2^−k`, a point at a time, and the zero fills), `loaded` 7.6%, `evens` 6.8%, `tinv`'s own
  loops 4.1%, `tfwd`'s 1.2%. Radix 4 in `tinv` would save about one of its passes, 1–2%.
- Speed, step 24 (2026-12-23): `pointwise`, `pointwise_square` and the scale by `2^−k` in
  lanes (`mul4`, `square4`, `scale4` over `muls`, `squares`, `scales`), the scale in place with
  `truncate(t)` instead of pushes onto a new vector. A/B over two runs: products and squares 2–4%
  faster at every size (2050² 55.3 to 53.7 ns a limb, 10000² 59.9 to 58.6, 16400² 69.2 to 67.0,
  32800² 72.8 to 71.4; squares 2050² 42.5 to 41.0, 16400² 51.5 to 49.2). A profile of 2050²
  products after it: `level4` 24.8%, `backward` 13.8%, `forward` 13.0%, `level_back4` 10.9%,
  `recompose` 9.8%, `residues_t` 8.7%, `loaded` 7.8%, `tinv` 4.1%, `evens` 4.1%. Most of what is
  left in `residues_t` is `table_inverse`, inlined (its reversal and sign flip are the hot loop):
  each prime builds both tables again for every product.
- Speed, step 25 (2026-12-23): the twiddle tables' `evens` four at a time (`evens4`, `even4`).
  Tables are about 9% of a 2050² product (`evens` 4.1%, `powers` and `negated` inside
  `residues_t` about 4.9%). A/B over two runs: products 1–2% faster from 1100 to 2600 limbs
  (1100² 50.2 to 49.4 ns a limb, 2050² 53.7 to 53.1), squares too (1100 37.8 to 37.0, 2050 40.9 to
  40.3), under 1% above. `evens` fell to 2.9%: the shuffle compiles to scalar moves.
- Not taken (2026-12-23): tables shared between products. A per-thread cache needs
  `thread_local!`, and `LocalKey`'s methods are all `#[partial]`, so `product` and its callers
  would lose `#[total]`. Passing tables in from the caller would change the API. Kept: each
  product builds its own, as cheaply as it can.
- Speed, step 26 (2026-12-23): half-length operands. When both operands fit in half of the
  `2^k` points and more than half are wanted, `mul_ntt_t` loads them to `h = 2^(k−1)` places
  (`load_length`) with room for `2^k`, and `residues_t` calls `tfwd_from`: the high half is the
  low one copied up (`extend_from_within`) and multiplied by `w^j` (`muls`), in place of a level
  over `2^k` points and the zero fill, then `forward` of the low half and `tfwd` of the high one.
  The first version, at every `k ≥ 5`, was mixed: a capacity of exactly `h` made the copy
  reallocate (up to 9% slower at 131200), and with the room fixed, odd `k` lost 1–3%. Why, by
  passes: at even `k` the twist (over `h`) and one more level inside the in-cache base kernel stand
  in for a `level4` pass over all `2^k` points; at odd `k` the twist is two passes over `h` that
  save only one in-cache level. (First taken to mean the 16-point base was slow; the experiment
  below says not.) A sweep
  of `product` over 51% to 94% of `2^k` (prof harness, best of three runs each) gave: `k` 8, 10,
  12, 16 2–5.5% faster at every fill; `k` 14 2–3% faster from 9/16, 1–2.3% slower below; odd `k`
  unchanged; `k = 18` 1–4% slower (2 MB a vector). `load_length` takes the half only where it
  paid: even `k` from 6 to 16, and at 14 from 9/16. A/B over two runs (`benches/ntt`): products
  1100² 49.4 to 47.6 ns a limb, 5000² 51.6 to 49.8, 7200² 48.3 to 47.1, 16400² 66.5 to 64.9,
  20000² 62.1 to 60.9; squares 1100 37.0 to 36.2, 5000 38.7 to 37.9, 16400 48.8 to 47.7;
  elsewhere within noise.
- Not taken (2026-12-23): a radix-2 top level in `forward` at even `k ≥ 6`, so that every
  transform ends at the 32-point kernel rather than the 16-point one (`level4` and two `tail8`).
  Proved (the answers of the four-point branch, renamed), then swept over fills of `2^k` for `k`
  10 to 19 (best of three runs each): within ±0.7% up to `k = 17` but for two noisy points at 15,
  1.4–2.9% faster at 18, from −1.4% to +5% at 19; `benches/ntt` the same (2050² 0.6% slower,
  131200² 2–3% faster). The extra pass costs what the larger base saves: the 16-point base is not
  slow per point.
- Speed, step 27 (2026-12-23): the half load at odd `k`, by a radix-4 top pass that knows the
  high half is zero. `quad4z` is `quad4` with its last two inputs zero and unread: two lazy
  `butterfly4` against a zero vector (their sums unused, their differences `x0 ta` and `x1 tb`),
  then the second level as before; `level4z` and `tfwd4z` are `level4` and `tfwd4` over it.
  `tfwd_from` at odd `k ≥ 7` fills the high half with zeros (`resize_with_copies`, written only)
  and calls `tfwd4z`; at even `k` it keeps the copy and twist, which a sweep measured faster there
  (the radix-4 path was 1–3% slower than it at even `k`, since the twist takes each half to the
  32-point kernel). `load_length` now takes the half at every odd `k` from 7, and as before at
  even `k`. Sweep of `product` against step 26 (fills of `2^k` from 51% to 100%, best of three):
  odd `k` 11 to 19 0.3–2.2% faster at fills below full, even `k` within ±0.4%. A/B (`benches/ntt`):
  products 2050² 53.1 to 52.1 ns a limb, 3100² 47.2 to 46.6, 8200² 63.9 to 62.7, 10000² 58.2 to
  56.3–57.0, 32800² 71.4 to 70.5, 131200² 88.4 to 86.9; squares 2050 40.3 to 39.9, 8200 47.6 to
  47.0, 32800 52.5 to 51.9.
- Measured and not taken (2026-12-23): `powers` by blocks of 32. A profile of 2050² products
  after step 27 put the twiddle tables at about 7%: inside `residues_t` (9.4%), the chain in
  `powers` (each vector from the one 32 places back) about a third, `pointwise` 11%, the scale
  9%, `table_inverse`'s reversal 8%, a zero fill 4%; `evens` 3.0% besides. The variant: after the
  first 32 powers, each block of 32 is the first block times `u^j` (`times_all`, eight
  independent vectors a block, one scalar product a block). Proved; `residues_t` fell from 9.44%
  to 9.01% of the product, but `backward`, its code unchanged and its hot loop at the same offset
  in a 64-byte line, rose from 13.2% to 14.8%, cause not found. Sweep against step 27 (best of
  three, alternating): `k` 10 to 16 0.4–0.9% slower, 17 and 18 0.5% faster, 19 1.5% slower;
  `benches/ntt` 0.3–1% slower at most sizes. The chain was not the limit the profile suggested:
  one product a twiddle is the cost either way.
- `Natural` products and squares against Malachite 0.14 and GMP (2026-12-23, `benches/natural_mul`;
  Malachite and GMP as black boxes on the same xorshift operands; ns a limb of the result, best of
  three; ours / Malachite / GMP). Products: 64² 13.7 / 17.3 / 12.2, 256² 31.8 / 38.9 / 27.6, 1024²
  39.4 / 47.2 / 51.2, 4096² 42.8 / 51.2 / 87.9, 15625² 51.8 / 88.7 / 94.8, 76290² 74.6 / 95.5 /
  142.7, 152580² 84.9 / 87.9 / 148.9, 262144² 68.0 / 86.0 / 169.5, 524288² 95.1 / 106.2 / 205.2,
  600000² 1105 / 110.3 / 196.8, 1048576² 1410 / 113.9 / 216.5. Squares: 64 10.4 / 14.7 / 9.0, 256
  24.3 / 32.9 / 19.0, 1024 30.0 / 37.1 / 36.0, 4096 32.4 / 40.7 / 67.8, 15625 37.1 / 49.5 / 67.6,
  152580 60.4 / 84.7 / 97.2, 524288 67.4 / 86.7 / 130.0, 600000 867 / 91.1 / 131.1. Fastest from
  1024 limbs to the bound; past `2^20` limbs in all the product was Toom-4's, about 10 times slower (see the next item).
  At low fills (152580², 58% of `2^19` points) the lead is smallest.
- A fourth prime (2026-12-23): `159·2^42 + 1`, and roots of order `2^42` for all four, so the
  transform reaches `2^42` limbs in all (a coefficient below `2^170`, the four primes' product about
  `2^199`). `product` keeps three primes up to `2^20` limbs and takes four above (`mul_ntt_t4`,
  `recompose4`, `tops`, `crt_digits4`); `uses_ntt` and `uses_ntt_square` move to `2^42` and `2^41`,
  Toom beyond, so multiplication stays total. `benches/natural_mul` (ours / Malachite / GMP):
  products 600000² 186.6 / 110.3 / 196.8 (from 1105), 1048576² 140.6 / 113.9 / 216.5 (from 1410);
  squares 600000 127.1 / 91.1 / 131.1 (from 867), 1048576 97.5. Ahead of GMP, behind Malachite by
  23–69%: four transforms against three, a scalar load for the fourth prime, and at 600000² a
  `2^21`-point transform 57% full. The rest of the table is unchanged within noise.
- Next, stage 4 above, a proved step at a time: radix 4 in `tinv`'s truncated
  levels; the scale folded into `pointwise` (one pass instead of two over `t`); `evens` by a
  permute once the selector emits one; `finish` folded into `pointwise`; the zero fill before `tfwd4z` (a write pass over `h`) folded into
  `quad4z`'s stores, which would need a `Vec` grown without initialising; chunked unbalanced products (a product above `2^20` limbs now stays with Toom, even
  when its pieces would fit); squares by one forward transform.

## Milestones

1. **Prototype ladder (unproved):**
   - Karatsuba;
   - Toom-3 and Toom-4;
   - Toom-(3,2) and Toom-(4,2), with the ratio dispatcher and the chunk loop;
   - squaring for each;
   - measured against schoolbook, Malachite and GMP.
2. **The rest, prototyped and measured:** Toom-6.5 and Toom-8.5, with the systematic sequence
   in `scripts/toom.py`, and Toom-(4,3), (5,3) and (6,3) if the ratio sweep leaves gaps.
3. **Proofs, in ladder order:** Karatsuba, Toom-3 and Toom-4 (done, `limbs/product`), the unbalanced variants and the dispatcher, then the higher variants that milestones 1 and 2 kept. Each proof is followed by the
   differential test and planted bugs.
4. **The small-prime transform**, after the prototype above. Azurite's DFT and
   convolution-theorem results (`Mul/SchonhageStrassen.lean` and its ring lemmas) are the
   starting point for the proofs. The new parts are:
   - correctness of the floating-point modular product: the exactness of `fma` and the error
     bounds, which need Rattle's float semantics;
   - the Chinese remainder theorem.
5. **Users of multiplication:** division (Burnikel–Ziegler or Newton), the square root and
   radix conversion then become subquadratic, as Azurite's are.
