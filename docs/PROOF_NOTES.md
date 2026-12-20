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
- **Read bazel's own exit code.** `bazel build … | tail` reports `tail`'s status. Use
  `${PIPESTATUS[0]}` or look for "Build completed successfully".

## Tactics

- **The default tactic `auto` splits on an `if` by itself.** `hello::larger`
  (`if x < y { y } else { x }` against `cond (ltb x y) y x`) needed no answer in `proofs/`,
  although Rattle's example `tests/programs/separate/a` splits on `known.if-x-y.branch` by hand.
- **A false goal comes with a counterexample.** With the branches of `larger` swapped, the build
  failed in 2 seconds and printed the values (`x = 0`, `y = 1`, result `0`, spec `1`). Read them
  before trying to prove anything: real values mean a bug or a weak invariant.

## Practice

- After a crate proves, plant a bug in each function and check that the build refuses it. A
  contract that still proves is too weak.
