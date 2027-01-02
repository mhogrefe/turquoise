# Benchmarks

`suite/` times every public operation of Turquoise beside GMP and MPFR. The results are in [results/](results/):

- [GMP_MPFR.md](results/GMP_MPFR.md): tables, for operands from 64 bits to 2^20 bits
- [gmp_mpfr.csv](results/gmp_mpfr.csv): every size, the spreads, and the calls of GMP and MPFR
- [forms.csv](results/forms.csv): the forms of each operation (by value or reference, in place, with a precision, a rounding
  mode, both or neither), at 128 bits, beside the time of the form that stands for the operation in the tables. The time of a
  form that takes an operand by value, or works in place, includes copying that operand first.
- [coverage.csv](results/coverage.csv): for each public function, the operation that times it, or why none does. The
  functions that macros define, mostly conversions and logic operations, are timed for `u64` and `i64` but not listed.

The other folders hold older benchmarks of single functions, mostly to compare algorithms or to set thresholds.

## How it is measured

- All programs draw the same random operands from the same generator. Each result is hashed, and the hashes of Turquoise, GMP
  and MPFR have to be equal (`generate/check.py`), for the operations whose results the GMP and MPFR program hashes. `BigExponentFloat.one` is the exception: its precision is 1.
- Operands of floats have the precision of the result, unless the operation says otherwise. The size of a number is that of
  each operand, and of numerator and denominator. There are 16 operands up to 1,024 bits, 4 up to 16,384, and 2 above.
- A processor can learn the branches of 16 operands. With `LIMBS=4096` in the environment, all programs take as many operands
  as make up that many limbs each, 2,048 at 64 bits. On 28 common operations the times then rise for both sides, by up to half for
  divisions and GCDs, and the ratios to GMP and MPFR are as good or slightly better: 2027-01-02, geometric means with few and
  with many operands 0.93 and 0.91 at 64 bits, 1.28 and 1.26 at 128, 1.12 and 1.10 at 256, 1.08 and 1.04 at 1,024, and 1.01 and 0.96 at 4,096.
- A time is per call, with the result made and freed. It is the best of three passes, in which the libraries take turns size by
  size; a pass takes the best of three samples of at least 1 ms. The spread is how much longer the median pass took.
- GMP and MPFR write into variables that are kept from call to call, as their users do. Turquoise returns a new value, so for
  the smallest operands an allocation is part of its time.
- MPFR caches constants. The caches are freed before each call for the constants themselves, but not for other functions.
- `~` marks an operation that GMP and MPFR don't have, and that is put together from their functions. It isn't always correctly
  rounded, as Turquoise's is.

Machine: Intel Xeon Platinum 8481C at 2.70 GHz, one core of a virtual machine, Ubuntu 24.04. GMP 6.3.0 and MPFR 4.2.1 are
Ubuntu's packages. That GMP has assembly for any x86-64 processor, and none for this one in particular: it uses no `mulx` or `adcx`. A
build of the same version that picks its code at run time (conda-forge's) was slower here (2027-01-02): products of 1,024 to 65,536 bits
took 1.17 to 1.19 times as long, modular powers 1.31, sines 1.16 to 1.21, and divisions of 1,024 and 4,096 bits the same. A GMP configured
and compiled for this processor is faster, and is compared below. Turquoise is built with `-O3`. Its transform
and its products use AVX2, `mulx` and carry chains written in assembly, and integer sums and differences from 4 limbs up use the carry chains.

## Against a GMP built for this processor

The tables are against Ubuntu's GMP. GMP 6.3.0 compiled on this machine (its `configure` chose `alderlake`, with `mulx` and `adcx`; all its
own tests passed), under the same MPFR package, was measured on 2027-01-02 for the same 3,359 pairs of operation and size. Time of Turquoise
over that of GMP or MPFR, geometric means, and the share of the pairs in which Turquoise is faster:

| | Ubuntu's GMP | GMP for this processor |
|---|---|---|
| all | 0.70, 72% | 0.74, 65% |
| `Float`, 1,024 bits | 0.67, 79% | 0.70, 75% |
| `Float`, 4,096 bits | 0.65, 82% | 0.73, 73% |
| `Float`, 65,536 bits | 0.72, 77% | 0.85, 58% |
| `Natural`, 1,024 bits | 1.00, 48% | 1.03, 43% |
| `Natural`, 4,096 bits | 0.82, 67% | 0.99, 36% |
| `Natural`, 65,536 bits | 0.68, 57% | 0.88, 45% |
| `Natural`, 2^20 bits | 0.77, 75% | 0.94, 49% |

Ratios above 1 mean that Turquoise is slower. MPFR itself was not recompiled, and a build of it for this processor is not measured.

## Running it

```sh
python3 benches/generate/gen.py                                       # writes benches/suite
bazel build //benches/suite/...
(cd benches/suite/peers && cargo build --release)
python3 benches/generate/run.py main.json 53 64 128 256 1024 4096 16384 65536
python3 benches/generate/run.py naturals.json 1048576 --programs naturals --only Natural.
python3 benches/generate/run.py integers.json 1048576 --programs integers --only Integer.,Rational.
python3 benches/generate/run.py forms.json 128 --programs forms       # all other forms
python3 benches/generate/results.py forms.json main.json naturals.json integers.json
```

A program can be run alone: `bazel-bin/benches/suite/naturals/naturals 1000000 5 Natural.mul 64 1024`. The arguments are the
length of a sample in nanoseconds, the number of samples, what the names start with (`-` for all), and the sizes. With `0 0` it
only hashes.

A new public function needs an entry in `generate/table.py` if `gen.py` can't tell its operands or its counterpart.
