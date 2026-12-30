<p align="center">
  <img src="logo/turquoise_logo-and-name.svg" alt="Turquoise" width="480">
</p>

Arbitrary-precision arithmetic and computer algebra in [Rattle](https://github.com/anthropics/rattle),
with the functionality of [Malachite](https://github.com/mhogrefe/malachite) (Rust) and
[Azurite](https://github.com/mhogrefe/azurite) (Lean 4), and every public function proved to compute
its mathematical specification.

Status: early, and everything built so far is proved. `Natural` has comparison, conversions,
addition, subtraction, shifts, bitwise logic, multiplication and squaring (schoolbook, Karatsuba,
Toom-3, Toom-4 and a small-prime transform), division (schoolbook, Burnikel–Ziegler and
Newton–Barrett) with rounding and exact forms, powers, GCD (binary, with a subquadratic half-GCD
above 640 limbs) and LCM, square roots, and string conversion. `Integer` has comparison,
conversions, addition, subtraction, multiplication, truncating, floor, ceiling, rounded and exact
division, shifts, bitwise logic, powers and string conversion. `Rational` has its representation
(lowest terms, as Rattle's ℚ), construction, its parts, comparisons and arithmetic (negation,
absolute value, reciprocal, sums, differences, products and quotients). A `Modulus` has reduction,
sums, differences, negation, products, squares, powers and inverses modulo a fixed `Natural`, on
reduced arguments, with Montgomery's form and a sliding window for powers modulo an odd number, and
for powers modulo an even one the Chinese remainder theorem over its odd part and its power of 2
(short products for the power of 2; at one word, a division by a reciprocal), and inverses by
Euclid's algorithm with Lehmer's steps. Binary floats, after Azurite's `AzFloat` and
`AzBigExpFloat`, have begun: `Float` has its representation, special values, negation,
comparison, shifts, and correctly rounded conversion from integers and rationals, addition,
subtraction, multiplication, squaring, division, reciprocals, square roots and their reciprocals,
fused products and sums, π, ln 2, the exponential, powers `x^y` with float, rational and whole
exponents, powers of 2 and 10, logarithms with base e and any whole base, `ln (1 + x)`, `exp x − 1` and
their like with the other bases, the arithmetic-geometric mean, and the sine, cosine, tangent and
their reciprocals, with their inverses and `atan2`, in radians, of multiples of π and with a turn of
any whole length, and the hyperbolic sine, cosine, tangent and their reciprocals, with their inverses,
the functions also for rational operands, rounded once ([plan](docs/FLOAT_PLAN.md)).

"Proved" means that `bazel build` checks, for every function, a proof that its code meets its
contract: no overflow, no out-of-bounds access, termination, and a result equal to its
specification (for example, `value out ≡ value xs * value ys`). The machine-code kernels in
`limbs/asm` are proved against Rattle's model of x86-64. No crate adds axioms or skips a proof
(`axioms`, `unproved`, `proved = False`); what is trusted is Rattle itself, its checker, compiler
and machine model (see Rattle's threat model).

## Layout

- `limbs/*`: arithmetic on little-endian slices of `u64` limbs, one crate per family (`add`,
  `sub`, `mul`, `product` for the multiplication ladder, `ntt` for the small-prime transform,
  `div`, `quotient`, `sqrt`, `redc`, `shift`, `logic`, `cmp`), with the machine-code kernels in
  `limbs/asm` and the value of a limb list in `limbs/value`.
- `natural`, `integer`, `rational`, `modular`: the number types, on top of the limb crates.
- `big_exponent_float`, `float`: binary floats with an unbounded exponent and with Malachite
  `Float`'s range.
- `solver`: a copy of the ring and ideal solvers of AnTT's `solver` library, by Anthropic, for the proof of
  Schneider's theorem in `float/lemmas/Schneider` ([docs/SCHNEIDER.md](docs/SCHNEIDER.md)).
- `base`: traits and conversions shared by the number types (arithmetic, bits, conversions,
  digits, rounding, strings).
- `benches`: timing harnesses, each a proved Rattle binary; `tests`: comparison and differential
  tests.
- `docs`: [ALGORITHMS.md](docs/ALGORITHMS.md) gives each function's algorithm, its source, its cost
  and measured times, and what a faster version would do; [PROOF_NOTES.md](docs/PROOF_NOTES.md)
  records what proving here has taught; [PROVENANCE.md](docs/PROVENANCE.md) the licensing rules.

## Building

Rattle runs on x86-64 Linux with AVX2 and needs about 32 GiB of memory to build itself. Turquoise
expects a checkout of [Rattle](https://github.com/anthropics/rattle) beside it, at the commit named
in `MODULE.bazel`. `scripts/setup-vm.sh` prepares a fresh Debian or Ubuntu machine: it installs
the tools, clones Rattle at that commit, and prints the command for Rattle's bootstrap (four to
six hours). Then, from this repository:

```
bazel build //...                          # build and check every proof
bazel run //modular:modular.dev            # while working: one crate's open goals
./bazel-bin/benches/mod_pow/mod_pow        # a benchmark
```

The build is the proof check: it exits 0 only if every goal is proved.

## Performance

Multiplication of natural numbers is proved and faster than GMP from about 1,000 limbs (64,000
bits) up, and faster than Malachite from 1,000 to 500,000 limbs. Below 1,000 limbs GMP is still
ahead. Nanoseconds per limb of the result, for balanced products of random numbers on one x86-64
core (2026-12-23, `benches/natural_mul`, best of three; Malachite 0.14 and GMP run as black boxes
on the same operands):

| Limbs per operand | Turquoise | Malachite | GMP |
|---:|---:|---:|---:|
| 64 | 13.7 | 17.3 | 12.2 |
| 256 | 31.8 | 38.9 | 27.6 |
| 1,024 | 39.4 | 47.2 | 51.2 |
| 4,096 | 42.8 | 51.2 | 87.9 |
| 15,625 | 51.8 | 88.7 | 94.8 |
| 152,580 | 84.9 | 87.9 | 148.9 |
| 524,288 | 95.1 | 106.2 | 205.2 |
| 600,000 | 186.6 | 110.3 | 196.8 |
| 1,048,576 | 140.6 | 113.9 | 216.5 |

Squares follow the same pattern. Modular arithmetic against Malachite 0.14, same machine
(2026-12-25 and 26, `benches/mod_pow`; odd moduli; the inverse timed once each on many new bases):

| Limbs | `pow` | Malachite | `inverse` | Malachite |
|---:|---:|---:|---:|---:|
| 1 | 0.31 µs | 0.76 µs | 0.24 µs | 0.34 µs |
| 4 | 18.3 µs | 19.5 µs | 1.73 µs | 1.67 µs |
| 16 | 0.380 ms | 0.455 ms | 6.9 µs | 6.7 µs |
| 64 | 16.1 ms | 21.8 ms | 35.4 µs | 36.2 µs |

Large products use a small-prime number-theoretic transform
(three primes up to 2^20 limbs in all, four up to 2^42); see [docs/MUL_PLAN.md](docs/MUL_PLAN.md).

Turquoise is licensed under the Apache License 2.0. It contains no code derived from Malachite's LGPL sources, GMP, MPFR or
FLINT; see [docs/PROVENANCE.md](docs/PROVENANCE.md).
