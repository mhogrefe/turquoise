# Turquoise — instructions for AI agents

Turquoise is a Rattle library for arbitrary-precision arithmetic and computer algebra, with the
functionality of Malachite (Rust) and Azurite (Lean 4). It is licensed under Apache-2.0.

Read before any work:

- [docs/PROVENANCE.md](docs/PROVENANCE.md) — **licensing rules. Malachite, GMP, MPFR and FLINT
  source is off limits** unless a specific item is in the "cleared" table there. [Azurite](https://github.com/mhogrefe/azurite)
  (checked out beside this repository, at `../azurite`) may be referenced. This is the most important rule in the project.
- `../turquoise-notes/PLAN.md`, the maintainer's notes, kept outside the repository and not
  published: roadmap, crate layout, per-function workflow, decisions and open questions. Without
  it, the docs below say where each part stands.
- [docs/ALGORITHMS.md](docs/ALGORITHMS.md) — every function's algorithm, cost and known
  inefficiencies. Turquoise is meant to be as fast as Malachite: update the table in the same
  change as any function, and note what a faster version would do.
- [docs/PROOF_NOTES.md](docs/PROOF_NOTES.md) — what building and proving here has taught us.
  Read it before writing proofs, and add to it when something costs time or surprises you.

Writing code:

- Rattle is not Rust and AnTT is not Lean or Agda. Use the `rattle` skill for `.rt`, `specs/` and
  `proofs/`, and the `antt` skill for `.antt` files (both in `.claude/skills/`). Paths inside the
  skills are relative to a checkout of `anthropics/rattle`, expected beside this repository at
  `../rattle` (see `MODULE.bazel`).
- Never get a build to pass by weakening a contract, strengthening a `requires`, or adding
  `proved = False`, `unproved` or `axioms`, unless asked. Report the open goal instead.
- Rattle code is unchecked until `bazel build` has exited 0 on an x86-64 Linux machine. Say so
  plainly when handing over code that has not been built.
