# Proof notes

What building and proving Turquoise has taught us, so that no session rediscovers it. Add an
entry when something cost time or surprised you: a tactic that stalls, an invariant shape that
worked, a missing library lemma, a build quirk. Keep each entry short and say how it was
observed. Delete an entry when a Rattle upgrade makes it untrue.

The `rattle` and `antt` skills cover the language in general; this file is only for what was
found here.

## Building

- **The Bazel module is `~/rattle/rattle`,** not `~/rattle`. `MODULE.bazel` overrides to
  `../rattle/rattle`. Paths in the skills that begin `rattle/…` or `antt/…` start at `~/rattle`.
- **An outside module needs no extra flags.** Rattle's own `.bazelrc` sets
  `--@rules_rust//rust/toolchain/channel=nightly`; Turquoise's does not, and `bazel build //hello`
  passes without it (2026-12-20).
- **A crate with no `deps` builds against `core` only.** `hello` names no dependency and the
  build proved `@rattle//library/core` and nothing else. Add `@rattle//library/std` for `Vec`.
- **Timings on the 8-vCPU VM with `--jobs=4`:** the first build, which checks Rattle's logic and
  proves `core`, took 3.5 minutes (the `core` theorem alone about 2). Rebuilding `hello` after an
  edit took 2 seconds. Expect a similar one-time cost for `std` the first time a crate uses it.
- **Name a crate's target in full.** `limbs/value` holds the crate `limbs_value`, so build it as
  `//limbs/value:limbs_value`; `//limbs/value` looks for a target called `value`.
- **`lemmas/` is checked by `bazel build`,** in the contracts step, even in a crate with no code.
  Confirmed by planting a false lemma in `limbs/value` (2026-12-20).
- **Read bazel's own exit code.** `bazel build … | tail` reports `tail`'s status. Use
  `${PIPESTATUS[0]}` or look for "Build completed successfully".

## Tactics

- **The default tactic `auto` splits on an `if` by itself.** `hello::larger`
  (`if x < y { y } else { x }` against `cond (ltb x y) y x`) needed no answer in `proofs/`,
  although Rattle's example `tests/programs/separate/a` splits on `known.if-x-y.branch` by hand.
- **A false goal comes with a counterexample.** With the branches of `larger` swapped, the build
  failed in 2 seconds and printed the values (`x = 0`, `y = 1`, result `0`, spec `1`). Read them
  before trying to prove anything: real values mean a bug or a weak invariant.

## Writing specs and lemmas

- **The one-element type is `Unit {0}`, with element `tt`.** Both are built in: no import. `⊤`
  is in the Rattle prelude for clauses, but not in scope in a file of `specs/` unless imported.
- **Exported lemmas:** `specs/Lib.antt` says `pub mod Lemmas`, `specs/Lemmas.antt` says
  `pub mod NAME` for each file `lemmas/NAME.antt`, and other crates import
  `Rattle.CRATE.specs.Lemmas.NAME`. Keep definitions in their own file (`specs/Value.antt`)
  rather than `specs/Lib.antt`, so that the lemmas can import them.
- **Induction on limb lists goes through with `grind` and two facts:** the recursive call and
  the weight step `2 ^ (64 * suc n) ≡ 2 ^ 64 * 2 ^ (64 * n)` (from `pow-add`, in
  `limbs/value/lemmas/Value.antt` as `weight-suc`). With those, every lemma of `limbs/value` was
  a one-line `grind`. `omega` handles `2 ^ 64` as a numeral, so splitting `x + 2 ^ 64 * a` into
  limb and rest is plain `omega`.

- **`≢` and `get_or` need imports in `.antt` files**: `from std.Logic use ◌≢◌`,
  `from native.List use get_or`. In a `.rt` clause, `get_or` needs
  `ghost { from native.List use get_or };`.
- **A native index like `suc (suc n) - 1` does not compute.** To move a fact about
  `get_or xs (length xs - 1)` from `x ∷ y ∷ rest` to `y ∷ rest`, prove the two index equations by
  `omega` and chain them with `ap (λ k. get_or … k 0)`; see `value-ge-top` in
  `limbs/value/lemmas/Value.antt`.

## Types with invariants

- **A match arm learns a variant's ghost invariant only if it binds a field.**
  `Natural::Large { .. } => None` gave the goal no invariant; `Natural::Large { limbs: _limbs, .. }`
  brought in `invariant_of-self` with fields `long` and `trimmed`.
- **Ghost fields on a struct-like enum variant work** (`Natural::Large { limbs, ghost long,
  ghost trimmed }`), and the model's `λ` names only the real fields: `λ limbs. …`.
- **The `u64` bound on a `Vec<u64>`'s elements** reaches goals as
  `vec-Vec-facts … (λ item. item < 2 ^ 64) …`, and on a slice from `deref` as
  `EachItem ℕ (λ item. item < 2 ^ 64) xs`. It is not yet bridged to `AreLimbs`; that is needed
  for upper bounds such as `limb_count` and for comparing `Large` values.
- **`from_limbs` needed no answers at all:** with `with_elements`, `lengths`, `elements`,
  `take-length` and `value-take-zero` in the rule set, the tactic proved the loop, the value and
  the `Large` invariant. The loop invariant was `n ≤ length limbs`, `limbs` unchanged, and
  `value (take n limbs) ≡ value limbs`.

- **Prove a hard match arm as a lemma over plain lists and numbers,** then connect the code's
  facts to it. `significant_bits`'s `Large` arm is `large-bits` in `natural/proofs/Lib.antt`;
  the answer itself only proves `get_or limbs (length limbs - 1) 0 ≡ top` (by `cc`, from
  `get_elem?-eq-get_or`, the element fact, `deref`'s `has_elements` and `len`'s result) and
  that `top` is nonzero (from the `trimmed` invariant).
- **A `Vec`'s length is bounded only by `2 * length < 2 ^ 64`.** Nothing says that a `Vec<u64>`
  fits in memory, so `64 * length` can overflow a `u64` as far as proofs know.
- **`leading_zeros` is specified through `log2`** (`LeadingZeros` in
  `Rattle.core.specs.Numbers.Bits`, fields `of_zero` and `above_one`). With `log2_self-le` and
  `lt-log2_self` from `native.Bits` it gives the bit length of a limb.

## Practice

- After a crate proves, plant a bug in each function and check that the build refuses it. A
  contract that still proves is too weak.
- **Check that a planted bug really is one.** In `from_limbs`, stopping the trim loop at one limb
  instead of zero still built, and rightly: it returns `Small(limbs[0])`, which is correct.
  Stopping at two limbs is a real bug (a `Large` with a zero top limb), and the build refused it
  on the invariant.
- **`natural`'s first full build took 2.5 minutes,** most of it proving `std` once.
