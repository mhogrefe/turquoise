# Provenance rules

Turquoise is licensed under Apache-2.0. Every line in this repository must be something we are
entitled to release under it. These rules are binding on every contributor, human or AI.

## Sources, by status

| Source | License | Status |
|---|---|---|
| Published papers and textbooks (Knuth, Brent–Zimmermann, Karatsuba, Toom, Burnikel–Ziegler, Möller–Granlund, …) | n/a | **Allowed.** Implement from the published description and cite it in [ALGORITHMS.md](ALGORITHMS.md). |
| [Azurite](https://github.com/mhogrefe/azurite) | Apache-2.0, by the Turquoise author | **Allowed** as a reference for designs, algorithms, specifications, lemma structure and test vectors, and as the preferred test oracle. |
| [Malachite](https://github.com/mhogrefe/malachite) | LGPL-3.0 | **Forbidden by default.** See below. |
| GMP, MPFR, FLINT, and anything else copyleft | LGPL/GPL | **Forbidden.** Do not read their source while working on Turquoise, and do not reproduce it from memory. |
| Rattle and AnTT (`anthropics/rattle`) | Apache-2.0 | Depend on it freely. Text copied out of it keeps its Anthropic copyright notice; the two skills under `.claude/skills/` are verbatim copies, with Rattle's notice in `.claude/skills/NOTICE`. `solver/lemmas/` is a copy of 19 files of AnTT's `solver` library (`antt/lib/solver/src`, as of 2026-12-29), which a Rattle crate cannot mount; only the module names on their `from` and `use` lines were changed, from `solver.` to `Rattle.solver.specs.Lemmas.`. Delete the crate if Rattle comes to offer that library. |

## Malachite

Much of Malachite is derived from GMP, MPFR and FLINT, so Malachite source may not be read,
ported, paraphrased or used to shape Turquoise code — **unless the author has stated that a
specific piece was written entirely by the author and is not derived from another LGPL project.** Each
such statement is recorded in the table below before the code is consulted. If it is not in the
table, it is off limits; ask. Being Malachite's author does not by itself clear anything: the
question for each piece is whether it derives from GMP, MPFR, FLINT or another LGPL project.

What is always fine:

- Malachite's *public behaviour* as a statement of what Turquoise should do: which operations
  exist, their names, their mathematical meaning. Take these from the published API
  documentation or from the author, not from implementation files.
- Things Azurite already took from the author's own Malachite work (listed in Azurite's
  `docs/bibliography.md`), by way of Azurite.

- Running Malachite as a black-box test oracle (allowed by the author, 2026-12-20): its
  binaries may be executed and their outputs compared; its source is still not read. Azurite is
  the preferred oracle.
- Timing GMP as a black box (asked for by the author, 2026-12-21): the system's `libgmp.so` is
  called through its documented public functions (`mpz_init`, `mpz_import`, `mpz_gcd`, declared
  by hand since the header is not installed); its source is not read.
- Timing MPFR and malachite-float as black boxes (asked for by the author, 2026-12-25): the
  system's `libmpfr.so` through `mpfr_init2` and `mpfr_set_z`, and malachite-float 0.14 through
  `Float::from_natural_prec_round`, from a harness outside the repository; neither's source is
  read. On 2026-12-26 the author asked for MPFR's arithmetic too: `mpfr_add`, `mpfr_mul`,
  `mpfr_sqr`, `mpfr_div`, with `mpfr_clear`, `mpfr_neg` and `mpfr_mul_2si`, called the same way; and
  for each later operation its own function: `mpfr_ui_div`, `mpfr_sqrt` and `mpfr_rec_sqrt`.
- Building Malachite from its repository (asked for by the author, 2026-12-30): a checkout outside
  this repository, on which the harnesses depend by path, so that comparisons are with the
  current version. It is compiled and run, and its source is still not read.

### Cleared Malachite material

| Date | Item (crate / module / function) | Author's statement | Used in |
|---|---|---|---|
| 2026-12-21 | `malachite-nz`: the doc comment of `Natural::to_string_base` (the digit alphabet for bases 2 through 62, the panic outside that range, its examples) | Pasted by the author, who wrote it; not derived from any LGPL source | `base/src/strings.rt` (`ToStringBase`'s doc comment), `base/specs/Strings.antt` (`digit_char`) |

## Working practice

- Every algorithm names its published source in a doc comment and in [ALGORITHMS.md](ALGORITHMS.md).
- Constants, thresholds and dispatch bands are measured on Turquoise, never copied.
- Interpolation sequences, evaluation points and similar details come from the cited paper or
  are derived here, with the derivation kept in the repository.
- Tests are generated from the mathematical specification or an independent oracle (for example
  Python's integers), or taken from Azurite — not copied from Malachite, GMP, MPFR or FLINT.
- If you recognise that something you are about to write is a recollection of GMP or Malachite
  code rather than a derivation from a paper, stop and derive it instead.

## Machine code

Kernels in `limbs_asm` are written from the processor manuals' descriptions of each instruction,
and from timings of probe loops on our own machine. Don't reproduce another library's assembly,
from its source or from memory; GMP's and FLINT's assembly falls under the rule above.
