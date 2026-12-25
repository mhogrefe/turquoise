<p align="center">
  <img src="logo/turquoise_logo-and-name.svg" alt="Turquoise" width="480">
</p>

Arbitrary-precision arithmetic and computer algebra in [Rattle](https://github.com/anthropics/rattle),
with the functionality of [Malachite](https://github.com/mhogrefe/malachite) and Azurite, and every
public function proved to compute its mathematical specification.

Status: early, and everything built so far is proved. `Natural` has comparison, conversions,
addition, subtraction, shifts, bitwise logic, multiplication and squaring (schoolbook, Karatsuba,
Toom-3, Toom-4 and a small-prime transform), division (schoolbook, Burnikel–Ziegler and
Newton–Barrett) with rounding and exact forms, powers, GCD (binary, with a subquadratic half-GCD above 640 limbs) and LCM, square roots, and string
conversion. `Integer` has comparison, conversions, addition, subtraction, multiplication,
truncating, floor, ceiling, rounded and exact division, shifts, bitwise logic, powers and string conversion. `Rational` has
its representation (lowest terms, as Rattle's ℚ), construction, its parts, comparisons and
arithmetic (negation, absolute value, reciprocal, sums, differences, products and quotients). A `Modulus`
has reduction, sums, differences, negation, products, squares and powers modulo a fixed `Natural`, on
reduced arguments, with Montgomery's form and a sliding window for powers modulo an odd number, and for powers
modulo an even one the Chinese remainder theorem over its odd part and its power of 2 (short
products for the power of 2; at one word, a division by a reciprocal). `Float` is not started.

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

Squares follow the same pattern. Large products use a small-prime number-theoretic transform
(three primes up to 2^20 limbs in all, four up to 2^42); see [docs/MUL_PLAN.md](docs/MUL_PLAN.md).

Turquoise is licensed under the Apache License 2.0. It contains no code derived from Malachite's LGPL sources, GMP, MPFR or
FLINT; see [docs/PROVENANCE.md](docs/PROVENANCE.md).
