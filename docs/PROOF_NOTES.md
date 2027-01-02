# Proof notes

What building and proving Turquoise has taught us, so that no session rediscovers it. Add an
entry when something cost time or surprised you: a tactic that stalls, an invariant shape that
worked, a missing library lemma, a build quirk. Keep each entry short and say how it was
observed. Delete an entry when a Rattle upgrade makes it untrue.

The `rattle` and `antt` skills cover the language in general; this file is only for what was
found here.

## Building

- **The Bazel module is the `rattle/` folder of a Rattle checkout,** not the checkout itself.
  `MODULE.bazel` overrides to `../rattle/rattle`, for a checkout beside this one. Paths in the
  skills that begin `rattle/…` or `antt/…` start at the checkout.
- **An outside module needs no extra flags.** Rattle's own `.bazelrc` sets
  `--@rules_rust//rust/toolchain/channel=nightly`; Turquoise's does not, and its first crate
  (`hello`, one function, removed 2026-12-26) built without it (2026-12-20).
- **A crate with no `deps` builds against `core` only.** `hello` names no dependency and the
  build proved `@rattle//library/core` and nothing else. Add `@rattle//library/std` for `Vec`.
- **Timings on the 8-vCPU VM with `--jobs=4`:** the first build, which checks Rattle's logic and
  proves `core`, took 3.5 minutes (the `core` theorem alone about 2). Rebuilding that crate after an
  edit took 2 seconds. Expect a similar one-time cost for `std` the first time a crate uses it.
- **Name a crate's target in full.** `limbs/value` holds the crate `limbs_value`, so build it as
  `//limbs/value:limbs_value`; `//limbs/value` looks for a target called `value`.
- **`lemmas/` is checked by `bazel build`,** in the contracts step, even in a crate with no code.
  Confirmed by planting a false lemma in `limbs/value` (2026-12-20).
- **Read bazel's own exit code.** `bazel build … | tail` reports `tail`'s status. Use
  `${PIPESTATUS[0]}` or look for "Build completed successfully".

## Tactics

- **The default tactic `auto` splits on an `if` by itself.** `hello::larger`, the first crate's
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

## Macros, traits and targets

- **A macro argument used inside a clause must be a number, `true`, `false` or a path.** To
  pass `usize_bits`, pass a width function instead, as `core` does: `specs::Conversions::of_word`
  and write `($width usize_bits)` in the clause (`base/specs/Conversions.antt`).
- **Inside a clause, write names with dots** (`specs.Conversions.unsigned_fits`); `::` paths work
  only when they arrive as macro arguments.
- **A clause can reach a crate's own spec module only if `specs/Lib.antt` re-exports it**:
  `pub mod Conversions` and also `pub use Rattle.natural.specs.Conversions as Conversions`. A
  `pub from … use` of another crate's names is not enough for a path; define `abbrev`s.
- **`#[total]` goes on each impl's method, not on the trait's** (unless the method is `final`).
  Without it, callers in total code get `-ends` and `-allowed` goals they can't close.
- **`usize_bits` is only known through facts that come with `usize` arithmetic.** A function
  without such code knows nothing about it. Put `usize_bits_cases` (from
  `RattleStatements.ThisTarget`: `usize_bits` is 32 or 64) in the default tactic.
- **`core::intrinsics` is private to `core`.** Outside it, the only lossy casts are the
  same-width `cast_unsigned`/`cast_signed`; `as` must be proved lossless. Truncate with a mask
  (`(x & (T::MAX as u128)) as T`): `bit_and-two-pow-sub-one`, `bit_laws` and `digit_laws` prove it.
- **A spec names an enum's variants bare**: `from Rattle.base.types use Down, Up, …` (a type in
  module `rounding` is `rounding-RoundingMode`, but its variants are not `rounding-Down`).
  Clauses match on them like constructors.
- **`#[total]` and `panics_only_if` don't go together**: a method that may panic leaves out
  `#[total]`.
- **Prove a macro's body once.** Five impls of `ShrRound` each left the same goal; moving the
  body into one private method with the contract, which each impl calls, leaves one goal, and
  the impls are proved by the default tactic.
- **Generated impls can be cheap to prove.** `base` has 720 conversion impls (12 × 12 types × 5
  traits), each a composition of per-type helpers with exact contracts; the default tactic
  proves every one, and the crate builds in about 10 seconds.
- **Proved examples catch contracts that callers can't use.** `tests/conversions` pins concrete
  answers (`u8::wrapping_from(300u16)` is 44); it found the missing `#[total]`.

- **Prove that a new precondition can be met, before proving anything with it.** `allows_exact` first
  spoke of every rounding `r` of the value, valid or not. Each caller inside the library had such an
  `r` at hand, so everything proved; but one with a significand that isn't aligned can have any
  exponent, so for a nonzero value nobody could meet it. Writing the lemma that a client
  would use (`exact-of-float`) showed that `Valid r.0` was missing.
- **The same `∃ r` in an `ensures` is a hole, not an error.** `FitsVal` had the same omission, where it
  made the contract weaker and so no proof failed. A uniqueness lemma for each contract
  (`fits_val-unique`) is the check: without `Valid` it isn't true.
- **State a precondition positively.** "The value is a float" does not follow constructively from "not
  not a float", so a panic clause of `value is no float` can't be turned into it. A proof that a
  panic is allowed (from "the part is no float" to "the whole is no float") becomes its
  contrapositive (from "the whole is a float" to "the part is a float"), mostly by the same
  transport in the other direction.
- **A `.rs` file can't have a contract**, so a harness that has to promise something (that `mode` never
  returns `Exact`) is a `.rt` file with `#![dialect(Rust)]`; nothing else in it changes.
- **An impl's method can be marked `#[total]`** even if its trait gives no `panics_only_if`, as
  `Display`, `FromStr` and `PartialOrd` don't. The mark is all that a caller has to go by.

## Constructive rounding

- **State a rounding as a relation, and each case as an implication.** Over constructive reals no
  function decides `x < 0` or a tie, so Azurite's `round` can't be ported without axioms. With
  Down as `member s × (0 ≤ x → IsFloor x s) × (x < 0 → IsCeiling x s)`, rather than a `⊎` of the
  two, every part is an equation or an order and so ¬¬-stable: uniqueness and negation
  (`rounds-neg`) need no decision at all, and only existence is double-negated.
- **Tie rules are propositions** (`Target.high : R → R → Type 0`), and the tie choice a relation
  (`TieOf`): `high a b → s ≡ b` and `¬ high a b → s ≡ a`. A `Bool` rule would have to decide
  whether `a` is an even integer.
- **Claims at level 0.** A target's membership is `Type 0`, but equality on the Dedekind reals is
  `Type 1`. "`a` is the natural `k`" is written `a ≤ whole k × whole k ≤ a` (`IsWhole`).
- **The field solver** (`reals.Field.Solve`): an identity or a fact with no hypotheses is
  `over (algebra R) N _ λ ρ. simp (reify, fold-rat ρ) (decide unfold follows in tt)`, for `N` the
  number of variables; from hypotheses, `λ e1 e2. to_≡ (lin (of_≡ e1 & of_≡ e2) unfold follows in tt)`.
  The midpoint is strictly between by `<_of_part_of_gap 2`.
- Some `reals` lemmas take the type explicitly: `zero-lt-one R`, `whole_mono R`,
  `whole-suc-pos R`. A field `*` clashes with ℕ's: import ℕ's `as ◌*ℕ◌`.
- A signature that names a record in a `mod _ {R} ⦃𝓕⦄` needs `RoundingTarget {R = R} numbers`
  when the target alone doesn't fix `R`.

## In place

- **Work on owned values through `mem::replace`.** `*self` can't be moved out of a `&mut`, and
  editing a `Large`'s limbs through the reference would have to re-prove its invariant. Every
  assign operator is `let this = core::mem::replace(self, Natural::Small(0)); *self =
  this.op_owned(..)`, where `op_owned(self, ..)` matches `Natural::Large { mut limbs, .. }`,
  works on `limbs` in place and ends in `from_owned_limbs_asc`. These usually prove by the
  default tactic alone.
- **A new `impl Natural` block renumbers the later ones** in its module (`impl-Natural-2-…`),
  which breaks the names of their answers. Add a method to an existing block instead.
- **An in-place loop's invariant names the input, not the buffer at the loop's start:** "limbs
  from `i` up are as on entry" as `(j : ℕ) → i ≤ j → get_or cur j 0 ≡ get_or args.xs.old j 0`,
  which also holds after padding with zeros. `get_or-set-ne` keeps it, `take-set_of_le` and
  `get_or-set_same` give the new prefix, and lists that agree at every index have one value
  (`value-of-get_or` in `limbs/logic`), whatever their lengths.
- **Facts through `deref`/`deref_mut` of a `Vec`** are `has_elements` relations; turn them into
  list equations with `grind_qf (known.deref_mut.ensures.before, ….after, known.end-value)`.
  After an `if` joins, the branch record and its result share a name (`known.if-i-len.xs` with
  `.branch`); an arm's own `way.if-i-len` has only `is`.
- **Moving whole limbs:** `rotate_right` and `rotate_left` on slices have plain contracts
  (`drop k xs ++ take k xs`), easier to use than `copy_within`'s range bounds, though slower.
- **Split a decision from the arithmetic.** `ShrRound` was one function computing the floor and
  then testing bits of the input; for an in-place form the tests must come first. As
  `shr_round_up(&self) -> (exact, up)`, whose contract is `round_div … ≡ n / 2 ^ k + cond up 1
  0`, the by-reference, by-value and assign forms all prove by the default tactic.
- **Bits of a 128-bit word.** For a right shift in place, limb `i` becomes
  `((h · 2^64 + x) >> b) mod 2^64` for `x` the limb and `h` the one above, and
  `2^b · that + x mod 2^b ≡ x + 2^64 · (h mod 2^b)` (`shr-word`). With `x` and `h` split by
  `div-add-mod` and `2^64 ≡ 2^b · 2^(64-b)`, each step is `mul-add`, `mul_assoc` or
  `mul_left_comm` given to `omega` as an equation; `omega` alone can't multiply out products of
  unknowns.

## Signed amounts

- **ℤ in contracts is a quotient, with no constructors to match on.** State a signed amount's
  meaning with `cond (is_below k (pos 0)) … …` and `magnitude k` (from
  `Rattle.core.specs.Numbers.Int`), and test it in code with `k.is_negative()` and
  `k.unsigned_abs()`, whose contracts give exactly those terms. Written so, every signed shift
  and rounding shift proved by the default tactic.
- **A `_` arm hides what a match knows.** Matching `Natural::Small(0)` and then `_` left the
  `Large` case without its invariant, so "the number isn't zero" didn't follow. An explicit
  `Natural::Large { limbs: _limbs, .. }` arm brings `invariant_of-self` into scope.

## Ring identities

- **State a multiplication step as a pure lemma over variables**, with each fact from the code
  as a hypothesis (`square-row`, `square-diagonal` in `limbs/mul`), and keep the answer to
  plumbing that turns facts into exactly those shapes.
- **`grind (…, mul-add, add-mul, mul_assoc, mul_comm, mul_left_comm)` proves many ring
  identities over ℕ**, products of unknowns included (`square-row`, with six factors). When it
  gives up, distribute by hand: write each product of a sum as one equation by `mul-add` and
  `mul_assoc`, with every product spelled the same way in all of them (`Q * B * g`, never
  `Q * (B * g)` in one and `Q * B * g` in another), and let `omega` combine them as atoms.
  The AnTT `solver` library (`ring`) isn't mounted for Rattle crates.
- **`rw (e) t` rewrites the goal, then checks `t` against it.** To turn a lemma's
  `2 ^ (64 * (2 * k))` into the goal's `Q`, write `rw (← q0) …`, with `q0 : 2 ^ (64 * (2 * k)) ≡ Q`.
- **`omega` as an argument of `ap` or `∙` can't see its goal**: give it a typed `let`.

## Comparisons and clone

- **A written `PartialEq`/`Ord` states its functions in `specs/Impls.antt` and proves its laws in
  `proofs/Impls.antt`,** under the names the build asks for (`impl-Ord-for-Natural-cmp`,
  `impl-Ord-for-Natural-total`, …). No `pub mod` line is needed. Copy
  `rattle/tests/dialect/earliest`. For a type whose model is ℕ, the functions take ℕ, `cmp` is
  `nat_cmp`, and every law comes from `laws.nat_total` (`natural/proofs/Impls.antt`).
- **`Clone` with `ghost is_clone = { λ original copy. copy ≡ original }`** proved with no answer,
  including `Vec::clone` of the limbs.
- **`Vec`'s `==` is `list_eq` of the element `eq`**, which for `u64` is
  `λ x y. is_eq (nat_cmp x y)`. `same_if_list_eq` and `list_eq_itself`
  (`Rattle.core.specs.Lemmas.Traits.CmpLists`) turn it into list equality.
- **Equality of a canonical representation needs injectivity both ways:** equal lists give
  equal values by `ap`, and for unequal lists the values differ by `value-injective` (same
  length) or by `value-lt-longer` (different lengths). See `large-eq` in `natural/proofs/Lib.antt`.
- **A loop from the top down** (`limbs/cmp`) needs only the invariant
  `drop i xs ≡ drop i ys`, with `drop_next` in the rule set; the early return is one answer that
  applies `value-lt-at`.
- **Build a value through the general constructor when that is cheap to prove.** `from_u128`
  pushes two limbs and calls `from_limbs`, which trims and demotes, so it never proves the
  `Large` invariant itself; the default tactic proved it with the bit rules alone.
- **Editing imports with a search-and-replace can hit a signature** that contains the same name
  followed by `-goal`. Check the result.

## Carry loops

- **Invariant for a carry loop:** `value out + cond carry (2 ^ (64 * i)) 0 ≡ value (take i xs) +
  value (take i ys)`, with `length out ≡ i` (`limbs/add`). Subtraction moves the borrow to the
  other side. The step needs `value-take-suc`, `value-append`, `weight-suc`, and the small lemma
  `cond b (w * a) 0 ≡ w * cond b a 0`; then `omega` closes it, multiplying out by the weight.
- **Write the step as typed `let`s** (`pushed`, `weight`, `xs-next`, the carrying fact scaled by
  the weight) and finish with one `omega`. `grind` with everything at once did not.
- **An element read under `if i < len { xs[i] } else { 0 }`** is `get_or xs i 0` in both
  branches: `get_elem?-eq-get_or` in one, `get_or-eq_default` in the other.
- **A borrow at the end of a subtraction is ruled out** by `value-lt` of the output: with it,
  `value out + value ys ≡ value xs + 2 ^ (64 * n)` contradicts `value ys ≤ value xs`.
- **A panicking operator is written like the primitive one:** `gives` includes the condition,
  and the method has `panics_only_if`. Callers in total code then prove the condition. No answer
  was needed for any of `Sub`'s forms.

- **Top-down loops** (`shr`, `div_mod_limb`) write a zero-filled `vec![0; n]` by index, with the
  invariant `value (drop i xs) ≡ d * value (drop i out) + rest`. The step is `value-drop-suc` on
  the input, `value-drop-set` on the output, and `div-add-mod` on the 128-bit word.
- **Through a 128-bit word,** `(x as u128) << b` and `(r as u128) << 64` come with `% 2 ^ 128`;
  remove it with `mod-eq_of_lt` and a bound such as `x * 2 ^ b < 2 ^ 127` (from
  `two-pow-le-two-pow` and `mul-le-mul_left`).
- **`omega` treats a product of atoms as one atom.** Before the final `omega`, rewrite every
  weight into one form (`2 ^ (64 * (L + i))` into `A * C`) with `ap (λ W. W * h) …`, both in the
  goal's terms and in the facts.
- **Bitwise identities** come from `eq_of_test_bit-eq _ _ λ i. simp digit_laws grind_qf`, as in
  `native.Bits`. One lemma per operation, `op (t + 2 ^ k * x) (u + 2 ^ k * y) ≡ op t u + 2 ^ k *
  op x y` for `t, u < 2 ^ k`, gives each limb loop (`limbs/logic/proofs/Bits.antt`). Write the
  step once, taking the operation and its lemma as arguments.
- **`&&` and `||` in code make nested branch facts.** An `if`/`else` that compiles the same is
  far easier to answer (`get_bit`).
- **A macro's operation in a clause must be a path:** name `bit_and` etc. in a spec module
  (`natural/specs/Logic.antt`).
- **A Rust-dialect crate still has goals:** the preconditions of what it calls. It needs a
  `proofs/Lib.antt` with `pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic`.

- **Ghost code costs nothing at run time.** `log2`, `test_bit` and the like appear only in
  clauses and proofs, which are erased; and AnTT's `log2` is a primitive of the checker, so it
  doesn't divide repeatedly even there. Run-time code must use the instructions:
  `leading_zeros`, `trailing_zeros`, `count_ones`. Check this for every new function, since a
  spec function that compiles slowly would be an easy mistake to make in executable code.
- **A bound from a paper becomes linear arithmetic** once every product of two variables gets a
  fact of its own (`mul-le-mul_left` / `_right` on each inequality, `ap (λ t. t * D)` on each
  equation). `omega` then proves Möller–Granlund's Theorem 2 in one call
  (`limbs/div/proofs/Estimate.antt`). Azurite's Lean proof is the guide to which products matter.
- **Keeping words exact in `u128`** instead of wrapping at 64 bits trades a multiplication for a
  much shorter proof: no modular case analysis, only bounds.
- **Quotient and remainder by uniqueness:** `q * D + r ≡ N → r < D → N / D ≡ q × N % D ≡ r`
  (`div-mod-unique`) settles every division contract here.

- **`bool as u128`** appears as `(converted exactly booleans (int_sort u128) (ltb a b)).result`.
  Split on `a < b`, get `ltb a b ≡ true` by `grind`, and `rw t at known.under.is` computes it to
  `1`. `omega` still reads `under * d` as one unknown after that: give it
  `ap (λ v. v * d) u`.

- **`omega` does modular case analysis** once each `x % 2 ^ 64` is opened by `div-add-mod x
  (2 ^ 64)` and `mod-lt`: it finds the quotient itself. The wrap-around of Möller–Granlund's
  64-bit remainder took one `omega` per case, after splitting by hand only on what `omega` can't
  see (a `bool` turned into a number, and which side of a `max` applies).
- **Cutting answers out of `proofs/Lib.antt` by text ranges** once removed answers that lay in
  between, and a build then failed for a function that hadn't changed. Delete by exact name, and
  rerun the full build before planting bugs; include an unchanged build as a control.

- **A constant table is proved by computation.** A static's value is `NAME-value` in
  `Rattle.CRATE.crate.contracts` (it takes the level: `(NAME-value {𝓁})`). A function that checks
  every entry against its formula, applied to the table and proved `≡ true` by `refl`, plus one
  induction lemma, gives every entry; 256 divisions check in about a second.
- **Error analyses port well.** Möller–Granlund's Algorithm 2 (about 1,400 lines of Lean in
  Azurite) took about 300 here: for each step, state its error as an identity, give `omega` each
  product in it as a fact (by `ap (λ t. x * t)` on a defining equation), and bound the squares by
  `mul-le-mul_left`. Give each quantity a variable and a defining equation rather than an
  expression with `-` inside a product, which `omega` can't open; split a difference that may be
  negative into its two signs. When `omega` reads a product of a sum as one unknown, `add-mul`
  opens it.
- **`omega` doesn't substitute into a product.** Knowing `b ≡ 1`, it still reads `2 ^ j * b` as
  an unknown of its own: hand it `ap (λ t. 2 ^ j * t) b-is`. It also can't use a hypothesis of
  function type such as `n % m ≡ 0 → ⊥`; split on the case and apply it yourself.

## Division

Möller–Granlund's 3-by-2 step and Knuth's Algorithm D (`limbs/div`, `proofs/ThreeByTwo.antt`,
`proofs/Schoolbook.antt`) went in with no surprises in the code, and these lessons in the proofs:

- **`omega` multiplies out a product of sums, but treats each product of unknowns as one atom,
  and a substitution does not reach inside one.** From `v ≡ v0` it can't get `v * D ≡ v0 * D`:
  hand it `ap (λ x. x * D) e`. It multiplies one level only: `P * ((y + 1) * S)` stayed an atom,
  and `grind` with the same facts closed it.
- **A quantity subtracted with truncation inside a product is opaque** (`(2 ^ 128 - t) * D`).
  Make it a lemma parameter, with an equation that pins it, as `K` and `A` are in
  `three-by-two-core`.
- **Make every power of `2 ^ 64` a variable** in a step lemma (`Pj`, `Pk`, `Pn`) with its
  relations as hypotheses (`Pk ≡ Pj * P2`), and prove those relations once (`weight-add`,
  `weight-one`). Each step of Algorithm D is then a short lemma that `omega` closes from
  `ap`-scaled facts (`step-max`, `step-3by2`, `step-back`, `step-done`), and the answers are
  only plumbing.
- **Put the facts every iteration needs in the outer invariant,** proved once at entry: the
  divisor's top bit, its length, its top two limbs as `d1` and `d0`, and its value as the shifted
  `ys` (`div_mod`'s `loop-i`). Facts from before the loop stay known inside it; facts from an
  outer loop's body stay known inside an inner loop.
- **An `as` cast to a narrower type is a goal, not a truncation.** Mask to truncate:
  `(x & (u64::MAX as u128)) as u64`, then `bit_and-two-pow-sub-one 64 x`.
- **A Vec read through `deref` or `deref_mut`:** `grind_qf (known.deref-x.ensures.value)` gives
  `vec ≡ slice`; carry the element fact over with `subst`, then turn `get_elem? l i ≡ some x` into
  `get_or l i 0 ≡ x` with a small lemma (`read` in `Schoolbook.antt`). `v[..k]` gives
  `picks`, which is `slice ≡ take k vec`.
- **Several unnamed `requires` are `known.requires.unnamed-1`, `-2`, …,** and a callee's
  `requires` goal is a record with those fields, not a tuple.
- **A planted change that proves wrong may not be a bug.** Taking the estimate `2 ^ 64 - 1`
  whenever `u2 == d1` (ignoring `u1`) was refused, but only because the answers name the other
  branch's facts: it is still correct, just slower.

## Exact division

- **Work modulo a power of 2 through equations with a slack multiple, not through `%`.** The
  rows' invariant is `Q · Y + R ≡ X_low + 2 ^ (64 m) · E` with `E` existential, and each step
  adds to `E` whatever its truncated subtraction dropped. `omega` then does the bookkeeping, and
  `%` comes in only at the end, through one lemma (`exact-quotient-mod`).
- **Uniqueness modulo `2 ^ k` needs only `2 ^ k ∣ d · a → 2 ^ k ∣ a` for odd `d`**, which is a
  short induction on `k` (`odd-cancel`); no gcd theory.
- **The Newton step for the inverse went through as pure equations**: write `u x = 1 + K A` and
  `y + K A = M P + 1`, multiply out, and reduce once with `mul-add-mod_self_left`.
- **A trait's `requires` over a ghost member works** (`ghost allows`), and a caller with a
  literal mode gets `allows_round Down … = Unit` for free. `==` on `Ordering` has no contract;
  `if let Ordering::Equal = order` gives the fact.
- **A flat `A × (F : ℕ) × B F` is a triple**; `A × ((F : ℕ) × B F)` is a pair, and the tuple
  must nest to match.

## Square roots

- **Zimmermann's step needs only `β² ≤ 4 N'`, not four digits.** Split a number at bits as
  `N' β² + a₁ β + a₀` with any `N'` large enough that its root is at least `β / 2` (here `β`
  itself, since the split is at `⌊(L − 2) / 4⌋`), and the identity
  `s² + (u β + a₀) = N + q²` with `u β + a₀ < 2 s' β` and `q² ≤ s' β` shows at once that the
  candidate is the root or one too large (`limbs/sqrt/lemmas/Step.antt`: `sqrt-step`, `sqrt-finish`).
- **Join a long chain of code facts in one lemma that takes them in the code's own shape**
  (`sqrt-chain`: `mid ≡ N / 2 ^ b`, `a1 ≡ mid - top * 2 ^ b`, …) and `rw` them into the
  algebra lemma's variables. The answers then only pass `known` fields, and the same `let`
  serves every goal of the function.
- **A recursive `&self` method's measure** is `abbrev pub f-size : RefValue ℕ → ℕ` (for a
  type whose model is `ℕ`), with `RefValue` from `RattleOwnership.References`.
- **A three-way `match` that joins into a `bool`** gives the branch as
  `inl Less | inr (inl Equal | inr (nested match on the rest))`, and the arms' fields are
  `in-Some`, `in-Less`, … without the suffix that a two-way match adds.

## GCD

- **`native.Gcd` gives `gcd` by three properties** (divides both; every common divisor divides
  it). Every identity the binary GCD needs follows from them through one lemma, `gcd-unique`
  (`natural/proofs/Gcd.antt`); the odd-number steps use Gauss's lemma, `dvd_of_Coprime`.
- **A `#[total]` function can't call one that may panic**, even where its condition is proved
  false: the goal is `Unit → ⊥`. Call the total internal function with a `requires` instead
  (`sub_owned`, not `-=`).
- **A shift by a `u128` count may be unprovable even when the result is small.** `Shl<u128>`
  panics from `2 ^ 64` bits, and a `Vec`'s length bounds a count only by about `2 ^ 69`. Shift
  by whole limbs as a `usize` and bits below 64 (`shl_parts`), with `limb_count` to bound the
  limb count.
- **There is still no `(e : T)`.** It cost two runs here; use a typed `let`.
- **Check the output, not the search.** The word round's remainder sequence runs on wrapping
  words and is not proved at all; the round checks the matrix it gets (parts below `2 ^ 62`,
  determinant `±2 ^ (2j)`) and proves, for any matrix that passes, that odd common divisors are
  kept. That avoided the whole theory of the binary remainder sequence.
- **Signed algebra in ℕ: split each entry into parts and work modulo the divisor.** A row is
  `P − N` with `P = a p₁ + b p₂` and `N = a n₁ + b n₂`, and `D ∣ |P − N|` is `P ≡ N (mod D)`.
  Eliminating `b` from two rows is then a polynomial identity in the parts that `omega`
  multiplies out by itself (`elim-b`, `elim-a`). No ℤ lemmas were needed.
- **`omega` does not distribute a variable over a sum it was given as one equation.** State
  `W · owed ≡ W · cn + W · c` by `ap` and `mul-add` first, and keep the arithmetic of a loop's
  ending in a lemma over plain variables (`pos-top`, `neg-top` in `limbs/mul/proofs/Lib.antt`).
- **Write `if b { 1 } else { 0 }` rather than `b as u128`.** The cast reaches the facts as a
  conversion term that can't be written in AnTT; the `if` gives two plain branches.
- **A tuple-valued `if` is one branch in the facts** (`value-field-0-is`, `value-field-1-is`), so
  one lemma over a disjunction serves every loop that uses the same select (`select-step`).
- **The half-GCD needed no proof of its recursion, only of what it keeps.** `hgcd` (MCA Algorithm
  1.22) is unproved: the matrices it returns are applied with `combine`, exact shifts are checked
  (`shr_exact` returns `None` when the trailing zeros are too few), and `half_round`'s loop keeps
  one invariant: every odd common divisor of the inputs divides the pair. At the end it checks that
  the GCD `g` of the pair divides both inputs (two remainders); then `gcd a b ∣ g` by the invariant
  and `g ∣ gcd a b` by the check, and `dvd_antisymm` gives equality (`final-gcd` in
  `natural/proofs/Half.antt`). The check costs two divisions per GCD, nothing next to the rounds.
- **A threshold behind a function keeps the answers stable.** A constant in a loop's condition names
  the facts (`if-limb_count-gt64`), so retuning renames them and breaks every answer that cites
  them. `is_long(x)`, a `#[total]` function with no contract, puts the constant out of the names:
  tuning `HALF_GCD_LIMBS` from 64 to 640 changed nothing in `proofs/`.
- **To change an unproved function's shape, keep its name as a wrapper.** `hgcd` began to return
  its reduced pair (`Half`); the recursion became `hgcd_rec`, and `hgcd` stayed as a wrapper with
  the old type, so `half_round`'s facts (`hgcd-j`) and their answers were untouched. A recursive
  function's size, `hgcd-hgcd_rec-size`, takes every argument, the new `want` included.
- **Profile before splitting hairs over word sizes.** Moving `word_sequence`'s steps from `u128`
  to `u64` runs changed nothing measurable on its own; the cost was a coin-toss branch (the
  quotient's sign) and a Newton loop whose trip count varied step to step. `perf annotate` of
  the caller showed both. Unproved fast paths with no contract can be rewritten freely, but a
  hand answer for an overflow goal keeps them in shape: keep the expression the answer names
  (`2 * half - 1`), or drop the answer and its import with the goal.
- **An offset loop proves as the plain one over a suffix.** `shr_bits_in_place_from` (limb `i`
  from limbs `s + i` and `s + i + 1`) took `shr_bits_in_place`'s invariant with the entry limbs
  replaced by `D = drop s E`, plus "limbs from `i` up are as on entry" for the reads ahead of the
  writes; `get_or-drop` turns a read at `s + i` into `get_or D i`, and the old answers carried
  over with that one change.
- **Montgomery's reduction proved from four facts per row.** The invariant of `limbs_redc::redc`
  is: the low `i` limbs are zero, and `value t + 2^(128n) · top = t₀ + m U` for some `U < 2^(64i)`
  (a Σ in the invariant). Each row's two calls give one equation, and `row-all` turns it into the
  next invariant and `top ≤ 1`; the arithmetic lives in `limbs/redc/proofs/Redc.antt`, on plain
  numbers. `omega` treats products such as `W · top` and `N · N · top` as unrelated atoms: pass the
  link (`ap (λ v. v * top) w`). Cancelling `R` mod an odd `m` needed `Coprime (2 ^ j) m`, by
  induction with `dvd_of_Coprime 2`, and a divisibility form of congruence (`dvd-of-cong`,
  `cong-of-dvd`), since ℕ has no negatives.
- **Facts about `Vec`s behind slices.** `deref` and `deref_mut` facts are `has_elements`, which for
  a `Vec` is equality: `grind_qf (known.deref.ensures.value)` gives `result.now ≡ v`. A subslice
  `&t[n..]` gives `index.result.now ≡ drop n t` the same way. `to_vec` gives `AreClones`, and
  `equal_clones` turns it into equality; `extend_from_slice` gives `Appends`, and `equal_appends`.
  A `Vec`'s limbs are below `2^64` by `limbs-of-items v known.ranges….v-facts.1`.
- **Moving a `Vec` function onto a slice kept its proof.** `square` became `square_into(out: &mut
  [u64], ..)`, and `redc` became `redc_into`; the invariants needed only `now.out` → `now.out.old`,
  and the answers got shorter: a slice is written directly, with no `deref_mut` steps or
  `has_elements` facts to join. The `Vec` versions, now a `resize` and a call, proved with no
  answer. In the caller (`pow_odd`) the reverse holds: each call on a `Vec` adds a `deref_mut`
  whose `before`/`after` give `result.old ≡ v` and `borrow….new ≡ result.new` (`grind_qf`), and
  lengths come from `range-last_length`. A buffer kept across a loop needs its length in the
  invariant.
- **`>>=` and `>>` give differently named facts.** `k >>= 1` gives `known.shr_assign.ensures.value
  : borrow-shr_assign.new ≡ k / 2` (no `2 ^ 1` to simplify), where `k = &k >> 1` gave `shr-k`.
- **Word arithmetic: `grind` reads `$at usize_bits` facts.** `carrying_mul_add`, `overflowing_add`
  and `wrapping_mul` give `ensures.value` as `$at usize_bits λ bits. …`; `grind
  known.STEP.ensures.value` turns each into the plain equation with `2 ^ 64`, and
  `wrapping_sub`'s `low_bits` is already plain, for `omega` with `% 2 ^ 64`. A proof over one-word
  numbers reused the multi-limb lemmas (`mont-init`, `mont-step`, `mont-final`) unchanged, with
  `R = 2 ^ 64`: keeping that arithmetic on plain numbers paid off. A crate's `proofs/` modules
  can't be imported from another crate; a small lemma is copied instead (`lt-cancel`).
- **A benchmark runs machine code only if it is proved.** With `proved = False`, every `asm fn`
  runs its Rattle reference, and the numbers mislead. A proved build has the code whether or not it
  names `processor = "x86-64-v3"` (checked 2026-12-25 with `nm`, which lists `…::asm-code`).
  `benches/mod_pow` was unproved until 2026-12-25 (16 limbs 0.91 ms, against 0.69 ms with the
  code); the other benchmarks, except the prototype `mul_proto` (since removed), were proved all along. To prove a
  harness, give its calls their preconditions through contracts: `Modulus::reduce` for "below
  `m`", and a test on a word (`m.limb_count() == 0`, whose `needed` clause gives `0 < m`). `==` on
  `Natural` gave no fact in an unconfined `main`.
- **State a bit-reading loop in terms of `e / 2^i`.** The sliding window keeps `r ≡ a^(e / 2^i) R`
  with `i` bits left, and the window `d` read so far as `e / 2^(i − p) = 2^p (e / 2^i) + d`; a
  bit becomes `e / 2^k = 2 (e / 2^(k+1)) + bit` from `test_bit_def` and `div-add-mod`, and every
  step is linear once `2^p · P` is named. No digit lists or `bits` specs were needed. Variables a
  loop does not change (the table, `w`, `count`) keep the facts of their last loop's exit, so the
  table's invariant was written once, in the loop that fills it. A table of `n`-limb slots in one
  `Vec` is easiest as `take n (drop (x n) T)`; the slice `T[x n .. x n + n]` gives
  `drop (x n) (take (x n + n) T)`, and `drop-take` joins them.
- **Keep a deferred quantity in the invariant as a plain sum.** `redc`'s carries kept in the
  cleared limbs made the invariant `value t + N · C ≡ T₀ + m U + C`, with `C = value (take i t)`,
  rather than splitting `t` at `i`: a row then needs only `value-set` and `value-take-suc`, and the
  fact that limb `i` is cleared and the limbs below it unchanged follows from the row's equation
  modulo `2^(64(i+1))` (`low-eq`, twice). `grind` did the ring steps with `mul-add`, `mul_assoc`,
  `mul_comm` and `mul_left_comm` listed.
- **`A ⊎ B × C` is `A ⊎ (B × C)`.** Parenthesise a sum inside a product type.
- **A callee's congruence restated once.** A contract written with `value m.now` and
  `length m.now` reaches the caller with those terms; one small lemma (`cong-at`) restates it with
  the caller's `M` and `n`, instead of rewriting inside `%` at each use.
- **A faster word loop needed one lemma about the spec, not a new proof.** Counting the trailing
  zeros of the wrapping `a − b` instead of `|a − b|` changed one fact; `tz-wrapping` turns a
  `TrailingZeros W` of the one into the other (for `a < b`, `2 ^ W − d = 2 ^ t (2 ^ (W − t) − o)`
  with an odd cofactor), and the loop's old step lemma (`select-step`) took it unchanged.
  `wrapping_sub`'s `value` clause, `(a + 2 ^ W − b) % 2 ^ W`, is what to `subst` along.
- **A new `break` renumbers the goals after it.** Adding an exit to `half_round` turned
  `loop-fuel-preserved` into `-preserved-2`, and the answers had to move with it. Prefer
  `continue` with a state that ends the loop (here `x = y`) when the exit's state is already
  in the invariant's form: the answer is then one more `-preserved` goal, written like the others,
  and the after-loop facts stay the loop's own state.

## Digits

- **A recursive function of several arguments** needs its size in `Invariants.antt` as
  `abbrev pub NAME-size {𝓁} : given.NAME-size-type {𝓁}` with
  `use Rattle.natural.crate.given as given`, then a clause naming every argument
  (`NAME-size out n k table b e p = k`).
- **`b ^ 0` does not compute to 1** for a variable `b`: append `∙ pow-zero b`.
- **Reading the newest entry of a growing `Vec`** (`&table[table.len() - 1]`) costs a `deref`, a
  `has_elements` fact and a `get_elem?` lemma per use. Keeping the newest entry in its own
  variable (`t`), pushed one step late, gives the invariant `t ≡ b ^ (e · 2 ^ length table)` and
  no reads at all; it is also one fewer bounds check.
- **Table entries by formula** are best kept as `(i : ℕ) → i < length xs → get_or xs i 0 ≡ f i`,
  with one lemma for a push (`entries-push`) and one for a read through `get_elem?`
  (`entry`): every table and count array here reuses them.
- **`base` needs `deps = ["@rattle//library/std"]`** for a trait method that returns a `Vec`.
- **A trait's ghost predicates** (`to_digits_gives` and so on) let the contracts sit on the trait
  while each impl says what they mean; an impl can't add clauses.
- **Rewriting the dividend's value at the end of a long `let` chain:** `rw (a, b) t` applies the
  list in order, and the order matters when one rewrite's result is the next one's input;
  `rw (dg, iv)` worked where `rw (iv, dg)` didn't.

## Text

- **`Display` and `FromStr` have ghost contracts on the trait** (`shows`, `from_str_gives`).
  Giving `shows = λ n. Some (exactly (of_natural n))`, as `u64` does, makes the proof one call:
  `writes_some {text = exactly (of_natural n)} bytes pad_integral.ensures.value fits`.
- **A generic method's answer** (`fmt_to<W>`) takes the generics first (`NAME _ known = …`), and
  may also have to take a hidden instance that the error names
  (`⦃the-string-String-read : string-String-read-Hidden {𝓁}⦄`).
- **`rw L t` rewrites the goal, `rw L at t` rewrites `t`.** Several "no occurrence" errors here
  came from writing the first for the second.
- **`String::from_utf8`'s `Err` arm is dead for ASCII bytes:** `utf8_of_ascii` (core's
  `Lemmas.Text.Characters`) turns `all_below 128` into `IsUtf8`, and the arm ends in `absurd`.
- **Rattle's decimal spec has `last_digit`** (`of_natural n` is `of_natural (n / 10)` plus the
  last digit), which made the proof that our base-10 text equals `of_natural` a short induction on
  the digits.

## Testing

- **A test harness can be written in Rattle's Rust dialect** (`#![dialect(Rust)]`). It reads
  stdin, parses and prints like Rust, calls the proved crates, and is itself proved, so it needs
  no `proved = False`. Its goals are the preconditions of what it calls: since `Exact` became a
  precondition, the harness passes `Exact` only behind a check that the Down result's order is
  `Equal`, and each mode as a literal, through small helpers that carry the precondition. Such
  code must be a `.rt` file (`tests/differential/src/main.rt`); a `.rs` file can't have a
  contract.
- **Check the checker:** break the oracle on purpose (`check.py` with saturation off by one gave
  4,037 disagreements) to see that the test can fail. Proved code can't be broken that way,
  since a planted bug doesn't build.

## Machine code

`limbs_asm` holds `asm fn`s proved against their reference bodies (`proofs/AddInto.antt`,
`proofs/Mul1.antt`, shared parts in `proofs/Machine.antt`).

- **Where it runs.** The machine code runs only in a proved binary that sets
  `processor = "x86-64-v3"`. An unproved build runs the reference, so time kernels from a proved
  binary. A harness keeps its proof small by checking lengths at run time before each call. (Later
  found: a proved binary has the machine code whether or not it names the processor.)
- **One lemma a limb.** State `one`: from any state that meets the loop's record, the code
  `limb off rest` runs, given a continuation for `rest` from any state that meets the record one
  limb on. A block of four is then four calls, and the code after the block is a pair of branches.
  - Name the code's tails in the spec (`after_block`, `after_single`) and pass them explicitly. A
    `_` for `rest` is solved only after the continuation has been checked, which is too late.
- **The carry flag at a label.** At a label, `s.flags.carry` is a variable, and `adc`'s
  `if_known` is stuck on it. Keep `s.flags.carry ≡ some flag` in the loop's record, and transport
  along it with `with_flag`. That lemma rebuilds the state with `carry = some flag`; records have
  eta, so `subst` over `ap (λ o. record s { flags = record s.flags { carry = o } })` lands on `s`.
- **Elaboration order.** `omega` can't be postponed, so a field whose type mentions an unsolved
  state fails. A `_` inside a `subst` motive is not solved from the result. Give the count and an
  equation (`by_finish k … (k ≡ length ys)`), or a `fills-to` with the target count, instead of
  `subst (λ j. Mid j _ _)`.
- **Native `+` in counts.** Native `+` is not `suc`. `fills` gives `index + 1`, and the next
  limb wants `base + (off + 1)`. Keep counts as variables with equations (`k + 1 ≡ k'`).
- **Uniqueness.** `Implements` asks that the answer be the only one the contract allows.
  - With an offset, the value equation alone does not fix it: a carry trades against the limbs
    above. Use the `above` clause, split each value with `value-take-drop`, and apply
    `div-unique` to the low parts.
  - Several `ensures` clauses reach `Implements` as a record with a field per clause. Prove
    `implements` for any `Allows`, with maps to and from your own pair.
- **Registers that differ by limb.** A lemma for limb `k` with `k` a variable gets stuck: which
  register `temp k` is, and so every lookup after a write to it. `scripts/asm_add_mul_1.py` writes
  one lemma for each `k` instead, from a template, and every register in them is a constant.
- **Values, not states, in a continuation.** A limb lemma gives its continuation the new values
  as variables (`lo hi t f'`), and the state as an expression over them (`give_to r8 t f' (…)`).
  The terms then stay small down a block.
  - The caller writes the next state itself, with the same small abbreviations
    (`give_to`, `with_sum`, `product_to`, `tested`).
  - A `_` for a state is solved only where the expected type is a `From` or `Finishes`. Where it
    is a `Block` of code that still has to unfold, the state has to be written.
- **`with_flag` and written states.** After `with_flag`, the code runs on
  `record s { flags = … }`, while the continuation names `s`. They agree once `set_flags` replaces
  the flags, by record eta, so the continuation can still be stated over `s`.
- **Saved registers without a stack.** The model has no stack, so a kernel that needs rbx, rbp
  and r12–r15 keeps them in vector registers with `vmovq`. Vector registers aren't in `saved`.
  The proof needs `known.are_words` to show that `lane size64 0` of the copy is the register
  again.
- **Bits of a count.** `test_imm` with `je` tests `eqb (bit_and n 4) 0`. Combine
  `bit_and-two-pow` with `test_bit_def` as typed `let`s, then use `grind`. `n / 2 ^ 0` doesn't
  reduce, so state it as `n / 1`.
- **Arithmetic.** `omega` handles the `% 2 ^ 64` of `wrap` and `effective` given the address
  bounds from `Passes`. When a bound computes to a literal, give `mul-le-mul`'s implicit
  arguments. `grind` proves one limb's carry step (`limb-step`, `mul-step`) by cases on the flag.

## Karatsuba

`limbs/product` went in with Karatsuba, its squaring form and the piece loop proved in about 900
lines, most of it list plumbing. What helped:

- **Form a signed middle term modulo a power of two.** `a₀b₀ + a₁b₁ ∓ t` was made in `t`'s own
  `2k + 1` limbs: negate `t` if it is to be subtracted, then add the two products, throwing the
  carries away. The proof needs no signs and no comparison: `low-eq` says two numbers below `L`
  that agree modulo `L` are equal (`add-mul-mod_self_left`, `mod-eq_of_lt`), and the four sign
  cases are one lemma by clauses on the two `Bool`s.
- **Name the differences `p` and `q`.** With `A₁ ≡ A₀ + p`, the identity `A₀B₀ + A₁B₁ = M + pq`
  is a ring identity that `grind (mul-add, add-mul, mul_comm, mul_left_comm, mul_assoc)` proves.
  With `A₁ - A₀` left inside the products, it fails.
- **`rw (e) at h` rewrites a lemma's instance; `rw (e) t` rewrites the goal.** For "this lemma,
  with `A₀ + (A₁ - A₀)` read as `A₁`", use the first.
- **A carry that must be zero:** `drop-carry` (`v + B·c ≡ R`, `R < B` gives `v ≡ R`) closed every
  "the add-in doesn't overflow" step, with `R` the true product and `B` the output's weight.
- **A `Vec` fact bounds its length:** `2 * length < address_space`. So `3n` limbs of scratch fit
  when the output has `2n`; `10n` could not be shown not to overflow.
- **Fact names carry constants and counters.** `n < KARATSUBA_THRESHOLD` gives `if-n-lt40`, so a
  new threshold renames a fact. A call moved into an `if` renumbers the later ones
  (`resize_with_copies-3` became `-2`).
- **A swap of the operands is recursion on the same input.** Make the size
  `2 (n + m) + cond (ltb n m) 1 0`; then the swap and the call on the last piece both decrease it.

## Toom-3

`toom3_step` has about 90 generated goals; the default tactic proved all but 9, and the answers are
about 500 lines, with the arithmetic in `proofs/Toom3.antt`. What helped:

- **Choose the algorithm's form for the proof.** The first version wrapped (negate `v(−1)`, then
  add and subtract modulo `2^(64(2k+2))`). Branching on the sign instead makes every step exact:
  a subtraction that can't borrow is `exact-difference` (`v + y ≡ x + W·cond r 1 0`, `v < W`,
  `y ≤ x` give `v + y ≡ x`), with `y ≤ x` from the algebra. A reversed subtraction (`xs = ys −
  xs`) kept the branch to two calls a side.
- **Checkpoints with `prove!`.** A function with 40 calls gives each later goal hundreds of facts,
  and `omega` reads them all. Claims after each stage (the evaluations' values, the out layout,
  the values after the branch, after the interpolation) cut the final answers to a few chained
  facts. The tactic proved most claims itself. A claim can join facts with `×`, and its answer
  is a tuple.
- **Claims are numbered in order**, so adding one renumbers those after it, and their answers
  (`toom3_step-prove-10`) must be renamed.
- **A loop inside a large function needs an invariant naming every fact later code uses**, or
  nothing after it is tried. A small `zero_fill` with its own contract avoided that.
- **State the arithmetic on plain numbers.** `branch-values` and `interpolate` take the values and
  the contracts' equations as hypotheses; the answer only names which fact is which. Each such
  lemma checked on its first or second try, where the same reasoning inline would have hit
  `omega`'s atom limits.
- **`omega` sees `2 ^ (64 * (2 * k)) * c` and `K * K * c` as different atoms**, even given
  `2 ^ (64 * (2 * k)) ≡ K * K`. Hand it `ap (λ w. w * c) w2`.
- **Two functions that call each other need sizes that decrease across both:** `2n + 1` for
  `karatsuba`, `2n` for `toom3_step`, whose calls are on `⌈n/3⌉ + 1` limbs.
- AnTT has no `(e : T)` ascription in a term: `let e : T = omega in`.

## Toom-4

`toom4_step` and its helpers took about 35 answers, most of them a few lines. What helped, beyond
the Toom-3 notes:

- **A shut spec for the coefficients.** `specs.t4 j xs ys k` names coefficient `j` in terms of
  `piece xs k i = value (take k (drop (i * k) xs))`. `interpolate4`'s contract is stated in the
  seven `t4 j` alone. Its 25 steps were then proved by the default tactic with no answer: a
  linear system in seven atoms is what `omega` is best at. `t4` is `unfoldable pub`, and only
  `t4-values` opens it.
- **One claim per requirement.** In place of answering `interpolate4`'s eleven `requires` at
  once, the caller states each one in a `prove!` just before the call, in the callee's words. The
  tactic then matches them to the `requires`, and each claim's answer is two or three facts
  chained. The tactic proved the length claims itself.
- **Match the contract's grouping.** A clause written `({Ea} + {Oa})` with `Ea = a₀ + a₂`
  expands to `a₀ + a₂ + a₁ + a₃`, which parses as `((a₀ + a₂) + a₁) + a₃`. Inside a product,
  `omega` treats that as a different atom from `(a₀ + a₂) + (a₁ + a₃)`. State the lemma the way
  the contract prints.
- **Small helpers with exact contracts** (`add_exact`, `sub_exact`, `rsub_exact`,
  `sub_mul_exact`, `shl_exact`, `add_at_exact`): each says `new ≡ old ± y` under a `requires` that
  rules out the carry. Callers never see a carry or borrow. The no-carry proof is one `omega` once
  `(A·W)·c ≥ A·W` for `c > 0` is supplied (`le-mul_of_pos_right`), since `omega` does not
  multiply.
- `grind` proved the degree-6 identity for the product of two four-piece numbers in two seconds,
  given the powers as names (`K2 ≡ K * K`, …, `K6 ≡ K5 * K`) and rewritten away first.
- A planted bug (`c₃` added at limb `4k`) was refused.
- **Moving a stage into a helper renames the caller's facts.** Toom-3's evaluations moved into
  `values3_*` helpers, and the old answers then named facts that no longer existed
  (`borrow-product-8`, `borrow-split_at_mut-10`, `ranges-returned-v2-6`, …). To get the new names, delete
  one answer: its goal reopens and the full fact list is printed. Then rename with a script, all
  in one pass, since the old and new names overlap (`borrow-product-8` became `borrow-product-2`,
  which had been `v1`'s). Branching inside the caller instead would have renamed even more, into
  `if-square.v1` and the like. The helper's own branch was proved by the tactic, and one hand
  answer in the caller (`v(−1)`'s product) became unnecessary.
- A `let (a, b) = f(..)` names its call's facts after the first binder only: `values3_minus-a_neg`.

## Subtraction kernels

- **A machine-code kernel ports by substitution.** `sub_from` is `add_into`'s spec with `sbb`, and
  its proof is `AddInto.antt` with `borrow_at` for `carry_at`, the value equation turned around
  (`new + 2^(64·at)·ys ≡ old + 2^(64·(at+n))·borrow`), and the per-limb step stated over
  `ltb x (y + b)` and `(x + 2^64 − (y + b)) % 2^64`. Only `diff-split` (one limb: low word plus
  `y + b` is `x` plus `2^64` times the borrow) needed thought. `sub_n` then reuses `SubFrom`'s
  `whole` at `at = 0`, so its proof is `Mul1.antt`'s loops with two source slices.
- **A `bool` result from a word.** `sub_to` returns `sub_carry(...) != 0`, which needs the borrow
  word to be at most 1. The kernel gained `ensures small { result ≤ 1 }`, and the rest follows from
  the value equation: with `value xs.new < W`, `W·r < 2W`.
- **`a && f(b)` makes a join.** The short circuit becomes an `if` whose value is a fact of its own
  (`after-if-…`), with the call's facts only in one branch. A separate function (`less_than`) with a
  plain contract kept `abs_diff`'s proof to two arithmetic lemmas, one for each branch.
- **Reusing a lemma across a changed algorithm.** When Karatsuba's middle sum changed from
  "negate `t`, then add `a₀b₀`" to "`t = a₀b₀ − t`", the `middle` lemma still applied: it takes some
  `T` with `T + P ∈ {0, L}` and a carry count `C`, and the new branch supplies `T = L − P`
  (`P < L`) and `C = cond r c (c + 1)`. Two four-line lemmas (`mid-sub`, `mid-add`) turn each
  branch's facts into that shape, packed as a tuple from the `elim` on the branch.
- **`split_at` and `split_at_mut` facts** are `ensures.front`, `ensures.rest` and, for the mutable
  one, `ensures.writes_back` (the whole after, as the parts' `new` joined), with `end-PART` facts in
  each branch tying the parts' `new` to the last call that wrote them.

## The doubling-and-diagonal kernel

- A kernel whose loop steps pointers (`lea rdi, [rdi + 16]`) instead of an index proves as easily:
  the `Mid` record says `rdi ≡ entry.rdi + 16 k`, and `within` and the next record's fields are
  `omega` from that, the bounds and `k < n`. Keep those facts as `let`s in scope, since `omega`
  reads the hypotheses it can see.
- A shift by a register (`shrx` by rax = 63) leaves `o / 2 ^ (s.general rax % 64)` in the state,
  which `omega` takes as an atom of its own: hand it `ap (λ t. o / t) sh`, with
  `sh : 2 ^ (s.general rax % 64) ≡ 2 ^ 63`.
- Name the values the state computes (`let d0 = wrap size64 (…)`, `let v0 = …`), copied from the
  printed goal. Then `fills-to` can be given its type, and a later load's
  `stored … (2k + 1)` becomes a `filled.above` fact.
- A result list that is two functions, one for even limbs and one for odd, is one `cond` on
  `j % 2` with `res-even` and `res-odd` lemmas (`rw` of `(2k) % 2 ≡ 0` and `(2k) / 2 ≡ k`, then
  `refl`). The prefix lemma then steps by pairs.
- `rw e t` rewrites the goal and proves it with `t`; to rewrite a fact, `rw e at t`.

## Floats: the modular kernel

- `RattleFloats.Proofs` has what an error-free float proof needs: `product_exact` (a product and
  its `fma` error), `mul_add_good`/`sub_good`/`add_good` (finite, and `fl` of the exact value),
  `fl_error_in_binade` (error at most half a step, so ½ at step 1074), `Multiple_above` (a value
  from `2^52` up is whole), `fl_of_Multiple` (a whole number below `2^53` is exact),
  `fl_error_units`, `fl_error_normal`. A whole number is `Multiple binary64 1074 x`; step 1074
  is 1, and `//_same` proves it.
- Develop such proofs in a scratch AnTT project that mounts `RattleFloats`, `RattleIeee`,
  `RattleIntegers`, `RattleSep`, `RattleTriples`, `native`, `reals` and `std`: a check takes
  seconds, against a minute through Bazel.
- `lin (f & g & f ✕ g) (reify atom) unfold follows in tt` does most of the arithmetic, and
  `Ord.mul_sizes` bounds a product of two bounded terms. `lin` reads no `step binary64 k` (rewrite it
  to `𝟙` first) and cannot substitute inside a product: `rw` the equation, then `ring`.
- `rw e t` rewrites the goal, not `t`: to move `t`'s type, use `rw (← e) t` or `subst`.
- In a file that imports `reals.Rational.Rat`'s `+` and `*`, natural sums must be written
  `N.◌+◌ a b`.
- A double's integer is `to_signed 63 x`, and `whole_value` reads it from `Int (val x)`.
  `int : ℤ → ℚ` (`RattleFloats.Proofs.Whole`) is an injective ring map: `int-add`, `int-mul`,
  `int-neg`, `int-inj`, by way of `eq_of_parts` and the part formulas of `RattleIntegers`.
- Two predicates are both called `NotNan`. A plain operation's goal is `RattleSep`'s
  (`T (not (is_nan x))`, proved by `tt` for a finite value), while `mul_add`'s `ensures number`
  asks for `is_nan x ≡ false` (`refl`).
- `mul_add` gives its result only through `ensures number`, which needs the operation to be no NaN:
  prove that from `Good` first, then rewrite.

## The transform

- Do a transform's algebra in native ℕ modulo `n`, with `−b` as `(n − 1)·b` and every fact a
  congruence `x % n ≡ y % n`. `add-mod`, `mul-mod`, `mod-mod`, `add-mul-mod_self_left` and a
  `pow-mod` proved by induction carry it. No ring solver is needed, and Rattle crates cannot mount
  antt's `solver` library anyway.
- Define bit reversal by halves (`br (k+1) r` is `2 br k r` below `2^k` and `2 br k (r − 2^k) + 1`
  above). Then one level of the decimation-in-frequency network is two lemmas, `level_even` and
  `level_odd`: split the sum at `2^k` (`sum-split`), and use `w^(2^k)` to the even power `≡ 1` and
  the odd power `≡ −1`.
- Make the root a ghost of the recursive function, and pass `w * w` to the halves in
  `Invariants.antt` (`forward-ghosts = λ _. record { w = ghosts.w * ghosts.w }`). Each answer then
  takes `ghosts known`.
- A recursive function's `abbrev pub f-size {𝓁} : f-size-type {𝓁}` can just return its depth
  argument.
- A slice `&t[s..e]` is `drop s (take e t)` (`picks`, `specs.slice.between`).
  `get_or-map_of_lt` reads a mapped list.
- Writing into two halves from `split_at_mut`: an invariant over `now.lo.old`, `now.hi.old` and
  `now.args.a.old`, with one predicate per finished place. After the loop, `end-a`, the split's
  `writes_back`, `end-lo` and `end-hi` give `a.new ≡ lo ++ hi`. A `prove!` of the two inputs'
  bounds right after the reads closes the kernels' preconditions in one place.
- `rw` cannot be the value of an untyped `let`, or stand where the goal holds a `_`. Use `subst`
  with an explicit motive, or a typed `let`.
- For the inverse, prove that one level splits the sum exactly, in ℕ:
  `idft (k+1) v z j = idft k v² z_lo j + v^j · idft k v² z_hi j`. Then prove periodicity at `v²`
  separately. Exact identities in ℕ are much easier than congruences; leave `% n` to the end.
- Orthogonality: `Σ_r u^(br_k r)` is `S_k u · (1 + u^(2^k))` at `k + 1`. By induction on `k` with
  `w` squared at each step, `S_k(w^m) ≡ 2^k [2^k | m]` needs only `w^(2^(k−1)) ≡ −1`. Splitting `m`
  by parity (`div-add-mod m 2`) avoids every divisibility lemma but `(2q + c) % 2X = 2(q % X) + c`.
- Fubini for finite sums (`sum-swap`), `sum-prod` and `sum-mul` are short inductions, and with them
  the convolution theorem is one chain of five steps.
- Float comparisons: an `if d > p` gives `float_lt p d ≡ true` or `≡ false`. `lt_iff`
  (`RattleFloats.Proofs.Compare`) turns `T (F.lt x y)` into `val x < val y` for finite operands. On ℚ,
  `x < y` is `¬ (y ≤ x)`, so a failed test gives `≤` by `QL.stable`. Compare whole numbers
  (`x + x` against `p`, not `x` against `p/2`) so that every value stays exact.
- The literal `1.0` is `float_of_bits binary64 4607182418800017408`, which computes to
  `fin false 1 (pos 0)`. Its `val` is `nat 1` by `unfolding val` and `refl`.
- Goals with no step between them share one fact record, named after the first, such as
  `known.at-mulmod-x-requires-clause-unnamed-1`. A helper over that record type serves all of them.
- A `while j < out.len()` loop's test is `j < len.result`; `omega` needs `len.ensures.value` too.
- Facts about constant doubles go by computation:
  - `Good c` is `(tt, tt)` under `unfolding F.fits`, and `val c ≡ int (value c)` is `refl` under
    `unfolding val int`.
  - A bound such as `abs (val c) ≤ 1 // 2 * val p` is `tt` under
    `unfolding val abs Q.◌≤◌ Q.◌*◌ Q.leb Q.max Q.neg ◌//◌`.
  - `val pinv ≡ fl binary64 (1 // n)` doesn't compute, since `fl` goes through a quotient. Instead
    prove `round_rat binary64 (1 // n) ≡ pinv` by `refl` under `unfolding round_rat ◌//◌`, then
    use `val-round_rat`.
- Never let the checker compare a power with a large closed exponent, such as `a ^ (2 ^ 19) % n`
  with `a` and `n` closed: it would compute it. State the lemma over variables (`roots-of` in
  `proofs/Primes.antt`), and feed it small facts proved by `refl`, such as the result of 19
  squarings modulo `n` (`sq`, which is `unfoldable pub` so that another module can compute it).
- A `pub` lemma in any file under `proofs/` whose name is a function's counts as that function's
  answer: the Dft lemma `square` broke when a function `square` was added. It is now `pow-two`.
- A tuple result's type `TupleOf [A, B, C, D]` is `A × B × C × D`. Write that in a `λ` for `subst`.
- `omega` treats a product of two variables as an atom. For a polynomial identity, split by clauses
  into `suc d` and `suc u`, expand each product with `suc-mul`, `mul-suc` and `add-mul` as named
  steps, then give them all to `omega`.
- Casts in Rattle are exact unless written otherwise: `x as u32` on a `u64` has the goal
  `x < 2^32`, so write `x % 4294967296` for the low half. `f64 as u64` needs
  `T (whole binary64 x)` and the range, and `whole` excludes `−0`, which a residue may be: test
  `x > 0.0` and `x < 0.0` and give zero a branch of its own. `cast_positive` in
  `proofs/Kernel.antt` proves `whole` for a positive whole double, after `whole_value`.
- `u64 as f64` is `of_int binary64 (pos k)`, and `of_int_exact` gives its value for `k ≤ 2^53`.
- Goals with no step between them share a record named after the first of them, which may be one
  the tactic proved: `at-mulmod-requires-clause-unnamed-1`, `at-not_nan_add-result`. An unknown
  field's error lists the names to use.
- A variable named after a constructor (`pos`) is read as a pattern, and a local named like a
  module alias (`C`) hides the alias. Both give confusing errors.
- On ℚ, `lin` can't step from `a < b` to `a + 1 ≤ b` for whole numbers. For naturals, get
  `¬ (n ≤ K)` from `nat_mono` and let `omega` finish.
- A callee's ghost may depend only on the caller's plain parameters, not on values computed in
  the body. `residues` passes `forward` the residue of a root it computes; the spec names that
  residue as a function of the parameters (`root_of i k`), and `roots` ensures that its result's
  residue equals it.
- A `Vec` mutated through several calls goes through one `deref_mut` per call. Each says
  `result.old ≡ self.old` (`before`) and `result.new ≡ self.new` (`after`), and each step's `old`
  is the previous borrow's `new`, so a fact moves along the chain by `subst`. Lengths along the
  chain are easier: a `prove! { length a ≡ n }` after the calls is proved by the tactic and cited
  as `known.prove-2`.
- Arithmetic with literal moduli is linear: `crt` (Garner's method with three 50-bit primes, in
  `u128`) proved with no answers. A planted wrong inverse was refused.
- `fin` is a constructor (of `Float`), so it can't name a variable. `^` associates to the right:
  write `(x ^ E) ^ e`.
- A loop that works on four places at a time takes `split_at_mut(j)` of each half and a call on
  the rest. The result is `take j lo ++ X`; `splice-front`, `splice-mid` and `splice-keep` in
  `proofs/Level.antt` move a lane across it, and the callee's `drop 4 x.new ≡ drop 4 x.old` gives
  the places past the four. The lane loop and the scalar loop after it share one invariant, so the
  scalar loop's init is the lane loop's invariant itself.
- A `Simd` value is the list of its lanes: `from_slice` gives `take 4 slice`, `copy_to_slice`
  gives `self ++ drop 4 slice`, and `at1`, `at2`, `at3`, `at_splat` (`proofs/Lanes.antt`) give one
  lane of an operation's result.
- A planted bug that changes which steps a function has (an operation removed, or its operands
  swapped) is refused by the answers' names before any arithmetic is checked. That only shows
  the answers are tied to the code; plant bugs that keep every step and change a value.
- A base case of a recursion that skips calls can reuse the step lemma at size zero: `forward-two`
  is `forward-step` with `k = 0`, its two halves given by `dft-zero`. No new transform algebra.
- Look for data-dependent branches in hot loops before anything subtler: `to_residue`'s test of
  the sign of a random residue cost 10% of a product. The branch-free form (`x + p`, then one
  conditional subtraction) was proved by one Kernel lemma, `shifted_cast`.
- **A new call can steal an old answer's name.** Adding a branch that calls `level` before the
  general case renames the general case's facts and goals with `-2` (`level-2`, `index-2`), and
  the old answer `forward-level-requires-clause-twiddles` then answers the *new* branch's goal.
  Here it failed to check; if its type had fitted it would have passed silently. After adding a
  call, rename the old answers and their `known.` facts together, and read the goal list again.
- `Simd::shuffle` reaches the proofs as `on_lanes 4 (lanes_shuffle 4 [..] ty) (a, (b, {}))`, not as
  the library's `Picks` contract. It is all `abbrev`: a lemma whose hypothesis is
  `r ≡ map (λ j. get_or (a ++ b) j D) [i0, i1, i2, i3]`, with `_` for `D`, takes `known.x.is`
  directly (`pick`, `pick8` in `proofs/Tail.antt`). `get_or` of a literal list at a literal index,
  and `length` of a `map` over one, compute by `refl`.
- Prove lane facts once, at a symbolic lane, from per-vector hypotheses (`sum-in`, `lanes-fwd`,
  `lanes-back`, `mul-out` in `Tail.antt`), then give the shuffles' concrete indices only where the
  algebra needs them. The residue algebra itself goes in a lemma over plain naturals
  (`tail-four`), whose 24 hypotheses the answer fills one lane at a time.
- `rw e t` rewrites the goal, not `t`: to move a fact `t` along `e`, write `subst (λ K. …) e t`,
  or `rw (← e) t` under a typed `let`.
- A function with a ghost that no loop needs still needs a `given` record in `Invariants.antt`
  when it calls one with a ghost: `table` has none of its own, but supplies `evens-ghosts`. The
  record takes the ghosts as an argument: `abbrev pub evens {𝓁} : (g : _) → evens-given {𝓁, _} g`.
- Search-and-replace of a fact name across `Lib.antt` hits other functions' answers with the same
  field name (`requires.twiddle` in both `to_residue` and `powers`): replace inside one function's
  answers only.
- A code path in lanes with a list-based proof moves into registers cheaply when the stored lists
  become virtual ones: the proof of `back8` uses `c ++ d`, the two vectors it no longer stores,
  where `tail8_back` used the array, and every lemma about the array applies unchanged. Writing the
  answers from staged preludes (each goal takes the lets up to its own step) gave ten goals that
  passed on the first run.
- Look at the stores a lane function compiles to before trusting a profile: LLVM may split a
  shuffle and store into 16-byte halves, and a 32-byte load of them right after can't be forwarded.
  `perf annotate` puts the cost on the loads' consumers, not on the stores.
- Where a fast loop reads one array just after storing to another, check how the allocator places
  them: Rattle's heap gives same-sized large blocks the same offset in a 4 KiB page. Shifting a
  slice by `&v[4..]` costs only an overflow goal on the larger length; the tactic carries the
  facts through the sub-slice.
- `f64 as i64` needs `T (whole x) × FitsIn i64 (to_signed 64 x)` and gives `to_signed 64 x`; a
  following `as u64` needs `FitsUnsigned`, which is the sign and size half of what `f64 as u64`
  needs. A lemma that proves the `u64` cast proves both if it also returns `to_signed 64 x ≡ pos K`.
- A special case is cheapest to add as an early `return` into a copy of the function: `residues`
  returns `residues_square(…)` when `square` is set, and every later fact and goal of `residues`
  keeps its name. The copy's answers come from the original's by renaming, with the fact names
  that shift (`deref_mut-k`, `deref-k`) read from the first error.
- `rw (← e) fact`, where `e` rewrites a lane of a splat to a constant such as
  `of_bits binary64 4751297606875873280`, can fail: the checker computes the constant inside the
  fact, and the rewrite no longer matches. Move the fact along `e` with
  `subst (λ c. MulmodOut p h c t) e …` instead; give `O` a type for the same reason.
- Rattle's lane casts are `map`s of the scalar casts (`u64` to `u32` is `x mod 2^32`, `u32` to
  `f64` is `of_int binary64 (pos x)`), so the scalar lemmas apply lane by lane. `grind` does not look
  into `zip_with` against a `replicate` (a splat); a three-clause induction does it
  (`Load.zip-replicate`).
- `bazel run //…:NAME.dev -- --only zzz`, a filter that names no function, stops before the
  proofs are checked and says nothing about them. Name a real function.
- Changing an argument from `&mut tw[4..]` to `&tw[4..]` turns a `deref_mut` step into a `deref`,
  and every later `deref-N` of the caller moves up by one.
- Rattle's lane casts go a lane at a time, and LLVM vectorises them unevenly: four `i32` lanes to
  doubles become one `vcvtdq2pd`, but four `u32` lanes become two magic-number conversions and two
  scalar `vcvtsi2sd`. Check the assembly of a small Rust model before relying on a cast.
- Long equational chains over nested sums (`sum-ext`, `sum-mul`, `sum-swap`, `sum-blocks`) check
  on the first run more often than not, but the checker can't infer the summand `_` of
  `sum-mul c _ n` or `sum-ext _ _ n` under two or more binders: write the functions out. Name the
  summands once with a `let F = λ (i l t s : ℕ). …` and use `F i l t s` everywhere.
- When a new proof file passes on the first run, plant a well-typed false lemma
  (`bad : (x : ℕ) → x ≡ x + 1`, `bad x = refl`) to check that the file is checked at all. A
  numeral-only statement such as `1 ≡ 2` fails to parse, which proves less.
- **An edit that didn't apply checks nothing.** A scripted insertion before an anchor that had
  been renamed left out a lemma, and `.dev` passed, since nothing used it yet. Check with
  `grep -c` that new text is there, and plant a false lemma (`1 ≡ 2` by `refl`) in a new file
  to see that it is checked at all.
- **A binder named `N` hides the module alias `N.`**: in a spec with a parameter `N`,
  `N.◌+◌` reads as a field of that number ("`.◌+◌` projects from a record"). Name the length `K`.
- AnTT has no type ascription `(e : T)`: write `let x : T = e in …`.
- **State a loop invariant over the loop's own `now.n`**, not `length now.zt.now`, with
  `now.n ≡ length now.zt.now` as one more conjunct. The goal of each step is then in `n`, as the
  code's indices are, with no conversion between the two; the tactic did the conversion at the
  return by itself (`split3`, `join3`).
- A helper typed by `f-at-STEP` can be called only from goals at or after that step: the goal of
  `mulmod`'s requires can't reach `at-mulmod-requires-clause-whole` of its own call. Write such a
  fact as a lemma over plain values (`twiddle-get`, `small-get`) and pass it the fields.
- **Chain a long pipeline in one pure lemma** over residue functions `ℕ → ℕ` and lists
  (`pipeline3` in `proofs/Pipe3.antt`), with each step's fact as a hypothesis in the shape the
  code's contract gives. The answer in `lib.rt`'s proofs then only maps facts to hypotheses. Two
  abbreviations (`Folded`, `Joined`) that unfold to the same text as the specs (`Split3`,
  `Join3`) made the conversion the identity, after `subst`s for the list equalities.
- A lambda that returns a tuple needs a written type: `let f : (i : ℕ) → … × … = λ i. (a, b)`.
  So do helpers passed to a lemma that takes a function returning a tuple.
- `Vec` steps: each call on `&mut v` is a fresh `deref_mut-N` whose `before` and `after` say the
  slice's old and new lists are the vector's; `&v[4..]` is `drop 4` of a `deref`. The default
  tactic follows one such chain but not always two in one clause: split a clause like
  `Twiddles p w tw × Twiddles p v tv` into two `requires`, and answer a chain it misses with
  `LendsFrom`'s two equations and `drop_left`.
- `cconv k` and `cconvn (2 ^ k)` are equal by definition; a `∙` between them needs no lemma.
- **A scripted edit that fails part way may have written some files already.** A Python script
  that changed `Invariants.antt` and then stopped on a missing anchor left the invariant new and
  the answer old. Keep each long insertion in a file of its own and apply it in a second step.
- **Generalize a lemma's length before copying a proof.** `Conv.antt`'s lemmas were stated for
  `cconv k` and `2 ^ k` but never used that the length is a power of two; restating them for
  `cconvn K` (with `0 < K` where `2 ^ k` gave it free) took minutes, and one loop (`recompose`,
  with a ghost `len`) then served both `2^k` and `3·2^k`. A caller fills the ghost in
  `Invariants.antt` (`recompose-ghosts = λ now. record { len = 2 ^ now.k }`).
- A slice read `r0[j]` gives facts named after the slice (`known.element-r0`); the same read
  through a `Vec` went through a `deref` and was named `element-value`. Moving a loop from
  `Vec`s to slices renames its facts.
- A bound that a tactic proves in one place may hide a constant: the CRT needs
  `L (2^64 − 1)^2 < p0p1p2`, true at `L = 3·2^19` and false at `3·2^20`. A planted `k ≤ 20` was
  refused.
- **Shoup's bound by hand.** Name the two remainders (`w·B = wp·p + e`, `a·wp = q·B + f`),
  multiply each equation by the other factor with `add-mul`/`mul-add`, line the monomials up with
  `mul_assoc`/`mul_comm` into one equation `q·p·B + f·p + a·e ≡ a·w·B`, bound `f·p` and `a·e` by
  `mul-le-mul_right` and `mul-lt-mul_of_pos_right`, and `omega` does the rest, treating `q·p`
  and `a·w` as unknowns times the literal `B`. A literal `let B = 2^64-as-digits` needs a type
  (`let B : ℕ = …`).
- A function whose clause names a constant literal (`crt`, with every modulus and Shoup constant
  written out) can be proved by the tactic alone, even through a callee: the callee's `requires`
  (`wp ≡ w * 2 ^ 64 / p`) is closed arithmetic, decided by computation. A wrong digit is refused.
- **Read the assembly of a proved kernel.** Rattle's `-x` on floats (and on `Simd` lanes) became
  an integer operation on the bits, which LLVM did not fold into the FMA beside it. Moving the
  negation onto a loop-invariant operand (`q.mul_add(-p, x)`) saved an operation per call, and
  the proof change was only the order of the FMA's operands (`Good-neg p` for `Good-neg q`).
- **`lin` reads `nat (2 ^ 50)` as an unknown.** After `ProductFits` changed from
  `nat (2 ^ 50) * val p` to a numeral times `val p`, proofs that had matched the old text needed
  the link between the two: `let wide : nat (2 ^ 50) ≤ nat 2251799813685246 = QL.nat_mono _ _ omega`,
  multiplied by `val p ≥ 0` (`wide ✕ ppos`) in the `lin` list. In a spec, `-` on numerals is not
  in scope at all: write the numeral (`nat 2251799813685246`, `1 // 4503599627370495`).

- **A `bool` argument that picks a branch is cheap to prove.** Lazy sums in `backward` went
  through a flag, not a second copy of three functions. Each step inside `if lazy { … } else { … }`
  gets the suffix `-then-lazy` or `-else-lazy` when a name repeats, and after the join the facts
  are under `known.if-lazy.branch` (`elim … [ inl way ↦ … | inr way ↦ … ]`, `way.lo-is`). A
  clause that holds in one case only is written `lazy ≡ false → …`, and its answer takes the
  path as an extra argument. A per-place lemma that is the same in both branches can be stated
  once, over the stored values `r1 r2`, then used under `rw (way.lo-is, way.hi-is)`.
- **A helper typed by `f-at-returns-clause-X` takes the `known` of any later clause**, but no
  answer can reach `known.at-returns-clause-Y` for a clause Y below it. When two clauses share a
  long proof, type the helper by the earliest of them (`level_back-out`), or repeat it.

- **Inserting a step renumbers the steps after it.** Adding a `reduce` to `forward`'s one-point
  case renamed the two-point case's `reduce-a` to `reduce-a-then-k-eq1` and its `prove` to
  `prove-then-k-eq1`, and its old answers then failed on names. Read the new names in the `.dev`
  output before fixing the answers.
- **A planted bug that only renames steps is a weak check.** Storing an unreduced sum by deleting
  a `vreduce` was refused, but because an answer named the deleted step. To test the bounds,
  plant in the spec instead: `Wide` at `5p` instead of `2p` was refused by `lin` in the kernel.
- **A lemma in the rule set can save a dozen answers.** After `forward` required `AllWide`, its
  callers, which only knew `AllSmall`, each had a new goal; `all-small-wide` in
  `default_tactic` closed them all.

- **Lanes can lose to scalar code on a recurrence.** `powers` in lanes with `u^j = u^(j−8) u^8`
  was slower than the scalar loop: two vectors in flight against eight scalar chains, and a
  `mulmod` is a long chain of FMAs. A longer stride (32) keeps eight vectors in flight. Measure
  each step: `pointwise` in lanes measured no faster at all.
- **Branch-free choices in lanes:** `use core::simd::cmp::SimdPartialOrd;` and
  `use core::simd::Select;`, then `d.simd_gt(p)` and `mask.select(a, b)`. In a proof, the mask's
  lane is `get_or (bools m) i false` (`bools` from `Rattle.core.specs.Numbers.Simd`), which
  `get_or-zip_with` turns into `F.lt` of the lanes, and `get_or-select_lanes` (both from
  `RattleTypes.Slice.Masks`) turns a selected lane into `cond`. A lemma by clauses on the two
  booleans (`center-pick`) then reuses the scalar proof.

- **A float cast needs `C.whole`, which excludes −0.** `x as i64` is defined only for a whole
  double other than −0, and a lift `x < 0 ? x + p : x` leaves −0 alone, so a digit in `[0, p)`
  could not be cast without a proof that it is no −0. Garner's digits are kept as `p + d`
  instead (`Stored`): strictly positive, cast by `cast_positive`, and `− p` in integers takes no
  test. Look for such an offset before proving facts about signed zeros.
- **Garner's digits must be the true digits, not centred residues.** A first version kept `t1`
  in `(−p1, p1)` and reduced `t1 · q0` modulo `q2`; `t1 − p1` and `t1` differ modulo `q2`, and the
  prototype's assertion failed. The prototype, plain Rust beside `Simd`, caught it in a minute.
- **`rw (a, b) h` rewrites the goal, not `h`.** To bring a hypothesis to a stated type, write
  `let h' : T = rw (← a, ← b) h`: the goal `T` is rewritten back into `h`'s type.
- **A parameter can hide a module alias.** A parameter named `F` made `F.sub binary64 b y` a
  projection of it ("the components of a `×` type are projected with `.0`"). Likewise a spec
  named `Held` clashed with `RattleFloats.Proofs.Held` in `Kernel.antt`; the spec is `Flight`.
- **In `proofs/Lib.antt`, `value` is the value of limbs.** Lemmas about `value`, `modulo` and
  `<` of floats and rationals go in `Kernel.antt`, which imports those.
- **Delete a section by its own name, not by the next heading.** Cutting from `-- ---- to_residue`
  to `-- ---- limb` also took `crt_digits`' answers, which had been put just above `limb`. The
  trials by `--only` had passed; the full build found the goals open. Run the full trial after
  deleting.
- **Two passes can be as fast as one.** Garner's step in lanes over three whole arrays, then the
  scalar limbs and carries, ran as fast as blocks of 64 and much faster than fusing per vector
  of four: three dependent `vmulmod`s are about 100 cycles, and per four coefficients they did not
  overlap the carry chain. Prototype the shapes before proving one.

- **A bench is proved code too.** A closure passed to a timing function had open goals (the
  callee's `requires`), as did `product(&xs, &ys)` after `n + n ≤ 2^20` on the length a `Vec`
  was built with: `deref` gives a slice that the prover does not tie to that number. Pass an index
  instead of a closure, and test `xs.len() + ys.len()` itself.

- **Taking a call out renumbers the steps after it.** With `load` gone from `residues`, every
  `deref_mut-N` after it moved down two, and the answers named the wrong steps. A map from old to
  new numbers, applied by a script to that function's section only, fixed them at once; the
  refusals list the fields that do exist.
- **A `Vec` can be passed by value and rebound:** `let mut a = a;`, then `&mut a`. In clauses
  the argument is `a` itself (`known.args.a` in answers), a `List Float`.
- **`rw (← e) h` fails where an abbreviation has already computed.** Bringing `MulmodOut a h c t`
  to `MulmodOut p h T t` by `rw (← ea, ← ec)` found no `T` to rewrite: `residue p T` had computed
  to `2^32 % …`. `subst₂ (λ A C. MulmodOut A h C t) ea ec R` works.
- **A harness without `#![targets("x86_64-linux")]` must hold for any word size,** so it cannot
  show `1 << k ≡ 2^k`. With the line, `grind` did it from `known.wide_words`; `omega` did not read
  through the call's `ensures` to the shift.
- **Adding an `if` renames the steps around it.** A new `if k < 5 { … return; }` gave the steps
  inside names such as `level-then-k-lt5` and `forward-then-k-lt5`, while the first call of the
  same function after it took the plain name; the next ones took `-2`, `-3`. A branch put first
  renumbered every later step. Putting the new code *after* a shared step (the 16-point case
  inside the radix-4 path, after its `level4`) kept the existing names. Renaming answers with a
  script over one function's section is quick; the refusals list the fields that exist.
- **A known record has its own type at each goal,** with no subtyping between them, so a helper
  that takes `known` serves one goal only. Helpers that take plain lists and equations, or the
  generated `f-at-GOAL` type (with `ghosts` first where the function has them), serve many.
- **A `pub` lemma named like a crate function is taken as that function's answer.** A list
  builder called `table` clashed with `limbs_ntt::table`; it is `listed` now.
- **Two levels at once are three uses of the one-level lemma.** `forward-step2` builds the two
  middle lists with `listed f m` (`listed-at` reads them back), and `backward-step2` writes the
  middle level as `halves m f g`, a function that branches at `m`; neither needed new algebra.
- **A square path is the product's proof with the operand passed twice.** `residues3_square`'s
  loop answer is `residues3`'s with `xs xs`, `loadA loadA`, `foldA foldA` and each third's facts
  repeated; a script made it from the product's text, and only step numbers needed fixing by
  hand (one `split3` fewer shifts every later `deref` and `deref_mut`).
- **A clause the tactic had proved can stop being proved when a `requires` changes shape.**
  Making `residues3`'s `size` a pair (`2 ≤ k × k ≤ 20`) left `cyclic3`'s `twiddles` clause
  open; it needed the same hand answer as `inverses`.
- **Before vectorising a loop, look at its machine code.** The scalar `split3` was already
  near memory speed, so lanes gained 1–2%; the profile's real lead was a missing case (squares
  never took `3·2^k`).
- **A recursive function is never inlined,** so a base case reached by recursion costs a call.
  `eight` is the 8-point base as its own function, which LLVM inlines into `forward`.
- **A truncated transform's inverse keeps a ghost list, not a polynomial.** `tinv`'s ghost `x`
  is the list whose transform the first `n` places hold; the two branches recurse with
  `sums-of` (the halves added, for `n < h`) and `diffs-of` (the halves subtracted and twisted,
  for `n ≥ h`), both `listed` over `2^(k−1)` places, and the lemmas about one place (`fix-lo`,
  `fix-hi`, `fly-lo`, `fly-hi`, `half-sum`) are plain ℕ modulo `q`. 31 answers for `tinv`
  alone; a script wrote them from five blocks of text, as for the radix-4 steps.
- **A fact needed in the tail of a list can be stated past its end.** `zero_from` first ensured
  `lane x r ≡ 0` for `t ≤ r < length x`, which made the caller's tail goal need the length of a
  list built in both arms of an `if`. Without the upper bound (past the end, `lane` is
  `zero_float` anyway) the goal needed no split on the branch.
- **An `if` whose arms both write a vector costs a split in every later goal that reads it.**
  `residues_t`'s `square` arms are joined by one helper, `arm-out`, that takes plain lists and
  equations; each goal that reads the joined vector does `elim known.if-square.branch` and calls
  it twice. Goals before the join (`pointwise-requires…`) see one arm's facts directly.
- **Read the column of a refusal in a tuple of tactic calls.** `product`'s points answer was four
  `omega`s; the refusal at column 37 was the fourth (`1 ≤ t`), not the third, and its
  counterexample was a real bug: at `total = 0` the rounded length `t` is 0, so `product` now
  takes 16 points there.
- **A new branch early in a function renames the steps after it.** A `k == 5` case at the top of
  `backward`'s radix-4 path took the names `len-2`, `overflow_sub-q`, `level_back4` for its own
  steps, and the old ones moved to `-3` and `-2`, breaking every answer below. Two ways out:
  put the case where it adds steps only after the existing ones (`forward`'s `if k == 5` sits
  after `level4` and the splits, so its calls became `eight-then-k-eq5…` and nothing moved), or
  make it a function of its own with the special value as a `requires` (`back32`, `k ≡ 5`),
  whose answers are the old ones with the names shifted by a script.

## Short products

- **A low half is proved modulo `β^n` from the start.** `mul_low`'s invariant is `value out ≡
  value xs · value (take j ys) mod β^n`; each row's dropped carry is absorbed by one lemma
  (`low-row`: `o' + W c ≡ o + β^j (xs[..n−j] y)` and `o' < W` give the new residue), with
  `xs = xs[..n−j] + β^(n−j) R` so the dropped part times `β^j` is a multiple of `W`.
- **A big arithmetic join as one lemma of plain numbers.** `square_low`'s answer is a chain of
  `let`s that name each value (`x₀`, `x₀a`, the copy, the two sums) with one equation each, then
  `square-low-join` (twenty numbers, twelve equations) closes it. The lemma is `grind` over the
  ring laws after the right substitutions; the answer then only reads facts.
- **`take m (take h xs)`** is `take-take` (`take (min m h) xs`), then `ap (λ k. take k xs)` with
  `omega` for `min m h ≡ m`.
- **A `split_at_mut` after a copy writes back through `end-value-field-0`.** In `square_low`,
  `out` was copied into, split at `h`, and only the top half changed: `out-is`, `writes_back`,
  `end-value-field-0 ∙ front` and `end-top` give `out ≡ take h copy ++ top₂`.
- **A bench with guards needs `proofs/Lib.antt` too.** Without it, no tactic runs, and every
  precondition is reported as unanswered, even those the length checks give.
- **A flag that picks the operand is no square.** `product_low(.., square)` squares `xs` whatever
  `ys` is; its small-square branch must call `mul_low(out, xs, xs)`, and the planted
  `mul_low(out, xs, ys)` was refused.

## Modulus: one and two words

- **A `<<` on a fixed width wraps; its goal is only the shift's size.** `(x << z)` on a `u128`
  asks `z < 128` and gives `x 2^z % 2^128`; the proof drops the `%` by `mod-eq_of_lt` from
  `x 2^z < m 2^z = d < 2^128`.
- **`u128::carrying_mul` gives the four words of a 128-bit product** (`lo + hi 2^128 ≡ x y`), so
  a two-word modular product needs no hand-written 2×2 schoolbook.
- **A helper cannot take `known`**: each goal's record is its own type. State the shared step
  over plain numbers (`two-shifted` takes the list, the limb, `z`, `w`, `d` and their facts) and
  call it from each answer.
- **The step's `IsItem` turns into `get_or` by `cc`** with `get_elem?-eq-get_or L 0 {n = i}`.
- **A misleading refusal: `LeadingZeros 64` against `(natural 64)`.** A planted bug that read
  the wrong limb was refused with this message; the real difference, two lines on, was
  `element-limbs` against `element-limbs-2`. Read the whole expected and found types.
- **The default tactic closed the call preconditions** in `Modulus::mul` and `square`
  (`word`'s bound, `mul_word_even`'s and `mul_two`'s normal, shifted and reciprocal clauses) from
  the struct's invariants, and `div_3_by_2`'s inside `mul_two`; only `normalized` and `mul_two`'s
  arithmetic needed answers.

- **Montgomery's lemmas over a base `B` carry to any width.** `word-low`, `word-high` and
  `word-final` were stated for a general `B`, so `redc_two`'s answers are `redc_word`'s with
  `2 ^ 64` replaced by `2 ^ 128`, and `pow_two`'s are `pow_word`'s with the step names changed.
- **Newton's step for `−m⁻¹` without subtraction.** `n₁ = n₀ (2 + m n₀)` gives
  `m n₁ + 1 = (m n₀ + 1)²` in ℕ; the wrapped operations become three `div-add-mod` equations,
  and `newton` adds them up as `T = (m n₁ + 1) + 2^128 K`.
- **A call back into the type's own method is recursion.** `pow_odd_any` calling
  `Modulus::pow` made `pow → pow_crt → pow_odd_any → pow` a cycle that needs a size. The odd
  branch moved into a private method `pow_odd_modulus`, called by both.
- **A branch that cannot run still needs code; an invariant makes it provable.** The method
  requires `m` odd but dispatches on the stored `odd` flag, so the `false` case returns 0, and
  a new invariant `even_is : odd ≡ false → m % 2 ≡ 0` let the default tactic close it.

## The modular inverse

- **A contract without gcd.** `Some x → x < m × a x ≡ 1` and `None → ∀ x, a x ≢ 1` need no gcd
  theory: the invariant keeps only that common divisors of the two remainders divide `a` and
  `m`, and a last remainder `g ≥ 2` gives `g ∣ 1` (`no-inverse`).
- **Natural cofactors make Euclid subtraction-free.** With `tpos a ≡ pos` and
  `tneg a + neg ≡ 0`, a half-step adds `q` times the other cofactor; the step lemmas
  (`step-neg`, `step-pos`) are chains of `add-mod-mod` and `mul-mod-mod`, plus one additive
  cancellation (`add-cancel-mod`, by adding `m c − c`).
- **The continuant identity bounds fixed-width cofactors.** `tpos neg + tneg pos = m` holds
  exactly through every half-step (`cont-neg`, `cont-pos`), so a cofactor whose partner
  remainder is positive is at most `m` (`cont-bound`): no overflow argument beyond that.
- **The measure is just `neg`.** A full turn makes the new `neg` smaller than the old `pos`,
  which is below the old `neg` (`pos < neg` is in the invariant); the tactic closed the measure
  goals.
- **`Natural` equality is an `abbrev` chain** (`is_eq (nat_cmp x y)`, `by_tests` on `ltb`), so
  `grind_qf (known.eq.ensures.value, known.if-eq.is)` turns a `==` test into `x ≡ 1` or `x ≢ 0`.
- **`Some y ≡ Some x` gives `y ≡ x` by `cc`.**
- **Lehmer's step without proving Jebelean's condition.** The matrix's only contract is
  `AD − BC = 1`; the step is kept only if `pos′ < neg′ < neg`, and `Natural` subtraction's
  contract already gives `B neg ≤ A pos`. Then three ring lemmas carry the invariant
  (`mat-pos`, `mat-neg`, and `mat-back`: `D pos′ + B neg′ = pos`, `C pos′ + A neg′ = neg`), and
  the stopping rule matters only for speed. The default tactic proved `lehmer_matrix` itself,
  determinant included, and the panic-freedom of `top_words`, which has no contract.
- **Correct and slow look alike when the result is checked.** Lehmer's first stopping rule
  could stop after half a turn, which leaves `pos′ > neg′`; the check refused those matrices
  and the code fell back to a full `Natural` division, so the proof was fine and half the steps
  were wasted. A Python model of the loop that counted refusals found it in minutes: count how
  often a checked fallback runs.
- **A helper with a contract changes the facts, not just the speed.** Moving the word loops
  from `/` and `%` to `div_small` turned `known.q.is` and `known.neg.is` into one
  `q P + r ≡ N` fact, which the step lemmas wanted anyway; divisibility then goes by
  `dvd-add` and `dvd-mul_left_of_dvd` instead of `dvd-mod_iff`. A new goal appeared,
  `q tpos < 2^64`, answered like the sum's.
- **A function that now returns a tuple from an `if` keeps its branch facts.** Making
  `mul_sub_mul` return its sign as well needed only, in each branch, a transport along
  `way.out-is` and `sym way.value-is` into `cond result.1 … …`; the old wrapper, `.0` of it,
  proved by the tactic.
- **A phase with the loop invariant as its `ensures` hands over cleanly.** `lehmer_limbs`
  ends with the state of `inverse_euclid`'s loop as its contract, and the loop then starts from
  its result: the tactic proved the hand-over, and the limb loop's invariant is the same one on
  `value`s, so its step answer is the `Natural` one plus a `deref` equation per slice
  (`grind_qf (known.deref-K.ensures.value)`) and one per `swap`.
- **`∣` can't appear in a clause in `src`.** It reads as the start of `∣ … ∣₁`, and importing
  it clashes with that; `specs.divides`, an `abbrev` for `d ∣ x`, stands in.
- **An `_into` kernel is its allocating twin with `out.truncate(0)` first.** The loop answers
  carried over unchanged (`now.out` became `now.out.old` in the invariant); the return answers
  needed the parameter's final value, `known.args.out.new`, where the last `push` lands.
- **`carrying_mul` makes an overflow test and a product one step.** `lehmer_matrix` with `u64`
  entries proves from `lo + hi · 2^64 ≡ q a + c` and `hi ≡ 0`; the determinant needed one ring
  lemma for a whole turn (`det-turn`).
- **Planting a bug can rename a fact.** Changing `v[k - 1] == 0` to `== 1` renamed
  `if-deref-eq0`, so the refusal said nothing about the bug; `truncate(k / 2)` kept the names
  and was refused at the contract.
- **A helper whose contract is all the proof needs lets the strategy change freely.**
  `step_matrix` promises only `AD − BC = 1`; which simulation it runs, and from which limb
  count, changed a dozen times during tuning with no proof edits beyond its own.
- **Adding a branch renumbers the `deref` steps after it.** Each slice read is `deref-K` in
  order; a branch that reads slices shifts every later `K`, so an answer that names them needs
  the same shift (a regular-expression rename did it).
- **Inlined code that never runs can still slow a loop.** With the two-word matrix inlined into
  `lehmer_limbs`, the one-word loop at 16 and 32 limbs was 8% slower even when the two-word
  branch was never taken; `#[inline(never)]` on the rarely used path restored it. Compare against
  the previous commit with the same benchmark before trusting a tuning run.
- **Time what you change, not its setup.** Timing 16 inverses in a batch with a `reduce` before
  each call read 25–50% high; the per-base best time (each call timed alone, the clock's own
  cost subtracted, the setup outside) matched the single-base figures. And a single operand can
  mislead by 10%: average several.
- **`Natural` comparisons through references lose their contract.** In the bench, `x < &mm` and
  `x.cmp(&mm)` on an iterator's `&Natural` gave results without `ensures`; restructuring so that
  the precondition came from `reduce` itself was simpler than proving the guard.
- **A ring identity goes through `omega` once its products are given as facts.** The
  determinant of a product of two matrices (`compose-det`) is a degree-4 identity; `omega`
  multiplies out and treats monomials as unknowns, so it proves it from the hypotheses
  multiplied by the right factors (`ap (λ t. t * (a1 * d1)) h2` and two others), with no ring
  solver. In the function, each entry is first shown equal to its sum of products from the
  `carrying_mul` and `carrying_add` facts and their `if` guards (`grind` per entry), then `rw`
  turns the lemma into the goal.
- **A contract of only what the caller's checks need makes approximation free.** The composed
  step computes its second matrix from an approximation of the new remainders; since
  `step_matrix` promises only the determinant and `lehmer_limbs` checks the result, no proof
  about the approximation was needed.
- **A benchmark that repeats its input trains the branch predictor.** Timing one base many
  times let the predictor learn that base's sequence of Euclid quotients, so a chain of
  subtraction tests looked three times cheaper than a division; on new bases, each inverted once,
  the chain was a third slower. Time fresh inputs whenever the code branches on the data, and
  re-check earlier tuning that used repeated inputs (the chain to 6 below was such a mistake).
- **Measure the cost model before choosing it.** A division seemed cheaper than the branches
  of a subtraction chain on this CPU; measured, plain division was twice as slow at one limb,
  and the best chain went to quotient 6, not 2. The contract `q p + r ≡ n`, `r < p` covers
  every variant, so each experiment cost one build.
- **Two loops fused prove as two invariants side by side.** `matrix_sub_into` and
  `matrix_add_into` (removed 2026-12-26) ran two rows of `mul_sub_mul` or `mul_add_mul` in one loop; the invariant is
  the two rows' invariants as a product, and the step's answer is the single-row answer written
  twice with renamed facts (a short script generated it). Pass `omega only (…)` each row's facts,
  so that it does not search the other row's. Two `ensures` clauses are two goals, answered by
  `f-returns` and `f-returns-clause-unnamed-2`.
- **Writing by index proves as easily as pushing, and runs faster.** With exact-length outputs
  (`length o ≡ n + 1` required), the invariant is on `value (take i o)`, and the step is one
  lemma: `take (suc i) (set o i v)` is `take i o` plus `v` at weight `i` (`take-set-suc-mul`, from
  `take-set_of_le` and `get_or-set_same`). At the end `take_of_length-le` drops the `take`. The
  caller sizes a `Vec` with `resize_with_copies`, whose length the tactic works out alone; the
  call then goes through `deref_mut`, so the callee's `o.new` is `deref_mut.result.new`, tied
  back by `deref_mut.ensures.after`. An exact length beats `≥`: with `≥` the final `take` no
  longer drops.
- **A caller can guess its callee's fact names.** A `&mut` argument's new value is
  `borrow-CALL.new`, then `borrow-CALL-2.new` for the second; a guarded result is
  `known.CALL.ensures.value (known.if-not-CALL.is)`. Writing them before the field list was
  readable (it was cut off at 40 names) worked on the first try.
- **A `continue` renames the loop step that follows it.** The plain turn's
  `loop-pos-preserved` became `loop-pos-preserved-2`, its `mul` steps `mul-2` and `mul-3`; the
  answer moved over by renaming.
- **A `<` between `Natural`s arrives as a match on `partial_cmp`.** Its `inl` arm has
  `in-Some-…` and `in-Less-…`; `grind_qf` with those and the `partial_cmp` ensures gives the
  inequality, and the other arm contradicts the `if`.
- **Change only spare vectors before the last `break`.** Padding `p` to `n`'s length just before
  the kernel call, with `break`s after it, left the tactic unable to prove `returns`: at those
  exits the loop's `p` was the padded one, and nothing said its value was unchanged. Keeping each
  pair at one length as part of the invariant, evened up (`even_up`) only on the new vectors
  before they are swapped in, moved the work to the one place where no `break` follows, and
  `init` and `returns` went back to the tactic.
- **A bound in a `requires` can make a carry one word.** With `a + b < 2 ^ 64`, a limb's
  `x a + y b` plus the carry stays below `2 ^ 128`; the tactic proved the overflow goal of
  `h1 + h2 + c` from that `requires` alone, nonlinear as it is. Dropping the `requires` reopens
  it, so the bound is really used. A complemented word enters as `(2 ^ 64 - 1) - y`;
  `complement-mul` (`(2 ^ 64 - 1 - y) b + y b + b = 2 ^ 64 b`) is the one fact the subtracting
  row adds to the adding one.
- **Answer by the four value equations, not by the code's shape.** When the kernels changed,
  the step answer of `lehmer_limbs` changed only where it derives `P′ + B N = A P` and the three
  others from the calls' facts; `mat-pos`, `mat-neg` and `mat-back` took them unchanged. A
  `rw … at` on an `ensures` needs a typed `let` first, since the fact as given is a shut
  `…-ensures-as-written` term.

## Integer

- **Sign and magnitude, with zero never negative, needs almost no proof.** With the invariant as
  a ghost field (`ghost zero_sign: { abs ≡ 0 → sign ≡ true }`) and the model
  `cond sign (pos abs) (negative abs)`, the default tactic proved addition, subtraction,
  multiplication, truncating and rounded division, shifts, the conversions and `Display` with no
  lemma. Only `pow` (a lemma by induction on the exponent, `proofs/Pow.antt`) and `FromStr` (the
  cases of a leading `-`) were answered by hand.
- **Rounding a signed quotient is rounding its magnitude in a swapped mode.** `specs.Rounding`
  defines `round_div_ℤ` by sign and magnitude, with Floor and Ceiling swapped for a negative
  quotient, so `base`'s `round_div` and `Natural`'s `div_round` and `shr_round` do the work.
- **The remainder identity came free.** `floor_remainder a b = a -ℤ b *ℤ floor_quotient a b`,
  computed from `Natural`'s truncated `div_rem` with a correction, proved by the default tactic
  with no lemma; planted bugs in the correction were refused.
- **Define unbounded two's complement by cases, then prove it bit by bit.** Rattle's signed
  bitwise spec is for a fixed width, so `specs.Logic` defines `int_and` and the rest on the four
  sign cases by De Morgan's laws, with `a & !b` as `bit_xor a (bit_and a b)` (whose bits follow
  from `test_bit-bit_xor` and `test_bit-bit_and`; `a - bit_and a b` has no such lemma).
  `proofs/Logic.antt` proves each acts on every bit as named; a wrong case is refused there.
  The code then proved with one lemma, `negative m ≡ negsuc (m - 1)` for `m ≢ 0`.
- **A macro's path cannot hold `ℤ`.** `specs::Logic::and_ℤ` as a macro argument is a syntax
  error; name such specs in ASCII (`int_and`).
- **No mixed comparison traits.** Rattle's `PartialEq` and `PartialOrd` compare a type only with
  itself, so `Integer` against `Natural` is `eq_natural` and `cmp_natural`, with contracts in
  `int_cmp`. A ghost block can bring in a module alias: `ghost { use Rattle.core.specs.Traits.Cmp as cmp };`.
- **A spec named `Impls.antt` is found by its name.** Declaring `pub mod Impls` in `specs/Lib.antt`
  fails with "there is no such module"; leave it out, as `natural` does.
- **A crate's proofs cannot be imported by another crate, so give the other crate a contract.**
  `Integer`'s text needed `natural`'s lemmas on decimal digits; `Natural::decimal_string` and
  `Natural::from_numeral` state their results in Rattle's own `decimal` spec (`of_natural`,
  `IsNumeral`), and `integer` needs no lemma of `natural`'s.
- **A wrapper does not learn that its callee did not panic.** `Div` for `Integer` gives
  `b ≢ pos 0`, which no fact said after a call to a helper; an `ensures nonzero { other.now ≢ pos 0 }`
  on the helper, true because `Natural`'s `div_rem` gives `0 < b`, closed it.
- **A literal equation needs its type.** `let k : 45 ≡ 43 = cc …` cannot tell what type the
  numerals have; write `◌≡◌ {A = ℕ} 45 43`.

## Rational

- **Rattle's ℚ is built on another ℤ.** `native.Rat` uses `native.Int` (a quotient type), while
  `Integer` is modelled on `RattleIntegers`' `pos`/`negsuc`. `specs.Value.to_int` carries one to
  the other; `neg_succ m ≡ neg_of_nat (suc m)` is `omega linear`, with `linear` from `native.Int`
  (`native.Int.Parts` is private).
- **A struct's value is linked to its fields by `known.fields_of-self.is`.** Without it, a goal
  about `self.now` does not see the model of the fields.
- **`#[total]` also promises no panic.** On a function with `panics_only_if` it is refused ("says
  twice when it ends, or when it may panic"); write `total_if { ⊤ }` beside it. `natural` and
  `integer` had left their panicking wrappers (division by zero) partial, so no total function could
  call them; they now say `total_if { ⊤ }`.
- **The invariants of lowest terms came from lemmas in the rule set.** With `gcd-pos`,
  `gcd-mod-left`, `reduced-gcd` and `den-pos` there, the tactic proved `reduce`'s three invariants;
  only its value (`fraction-eq_iff` on cross products) was answered by hand.
- **A crate's proofs can't name one another across `Impls`.** `proofs/Impls.antt` could not import
  `crate.proofs.Order` ("no such module"), so ℚ's total order (`rat_total`) lives in
  `specs/Order.antt`, a spec module both may import. `core`'s `by_less` is not public: restated
  there, three `grind only` lines.
- **ℚ's order is `T (leb x y)`; Rattle's comparisons are `ltb`.** Four steps join them, under
  `unfolding ◌≤◌`: `le-true`, `true-le`, `ltb-lt`, `lt-ltb` (`specs/Order.antt`). With those, the
  order of signed fractions is `fraction-<_iff` plus `of_nat-mul`/`neg-mul` and `omega linear`.
- **Equality by fields needed uniqueness of lowest terms.** `canonical` (`proofs/Order.antt`): `den`
  and `num` of a reduced `signed_fraction` give back its parts (`den-signed`, `num-signed`), and the
  sign follows from the numerator's integer unless it is zero.
- **The comparison screens are ℕ lemmas with a case split for `grind`.** `screen-one` and
  `screen-parts` hand `grind` four monotonicity facts (`le-lt` instances) and `mul_comm`, and it
  does the case analysis on `nat_cmp`; the tactic then proved those returns unaided. The bit-length
  screen needed `significant_bits` to promise `result ≤ 2 ^ 70`, so sums of bit counts don't
  overflow a `u128`.
- **Arithmetic proved almost entirely from the rule set.** With the ℚ facts stated at the shape
  the code produces (`mul-signed`, `cross-value`, `cross-reduced`, `add-value-gcd`,
  `add-reduced-gcd`, `inv-signed`, `abs-signed`, …) in `default_tactic`, every `Mul`, `Div`, `Add`,
  `Sub`, `Neg`, `abs` and `reciprocal` goal closed without a hand answer. State such lemmas over
  `gcd b d`, `b / gcd b d` as the code computes them, not over fresh variables, and keep a variable
  form (`add-value`) underneath.
- **`simp ring_laws` proves ring identities in `native.Int`.** The sum's value came down to
  `(A·(G·D) + C·(G·B))·(B·E) = T·((G·B)·(G·D))` given `g₂·T = A·D + C·B` and `G·D = g₂·E`; three
  `simp ring_laws` steps and two `ap`s (`ring-step`, `proofs/Sum.antt`). `omega linear` does not
  read products of two variables, and `sign` must be rewritten (`sign_of_pos`) before it reads it.
- **Coprimality from its definition is short.** `Coprime m n` is `(k) → k ∣ m → k ∣ n → k ≡ 1`, so
  symmetry, divisors and products are one-liners with `dvd_trans` and `dvd_of_Coprime`. Knuth's
  lowest-terms argument for sums needed the three ways a signed sum's magnitude stands to the two
  terms (`Rel`, `three-way`, by `omega linear` per sign case).
- **`omega` takes a list.** `omega linear (k)` is refused; write `omega (linear, k)` under a typed
  `let`.

## Binary floats

- **A model can be a data type of the crate's specs.** `BigExponentFloat`'s model is
  `specs.Value.BigFloat`, a `pub data` with one constructor per variant, and `impl Model` maps each
  variant to one (`ghost Finite = { λ sign exponent precision significand. … }`). Contracts are then
  equalities of models (`result ≡ specs.Value.of_nat n`), and the invariants (`Aligned`) stay ghost
  fields of the variant, out of the model.
- **Rattle's reals use `native.Rat`'s ℚ.** `reals.Rational.Rat` passes `native.Rat` on, and
  `ℚ_field` makes it an `OrderedField`, so a float's value, a rational computed in `native.Rat`,
  goes into any ordered field by `rat`, and into base's rounding targets (`Ext`, `Rounds`) with no
  bridge between two ℚs.
- **`coe` is a reserved word** in AnTT; a constructor can't take the name.
- **`eqb n 0` in a spec shows as `is_eq (compare n 0)`.** To take the branch, state
  `let ez : eqb n 0 ≡ false = grind` and `rw (ez, …) refl`: the rewrite finds the computed form.
- **`≤ℤ` is a record**, `by_parts` on the positive and negative parts: an `i64` range fact is
  `record { by_parts = omega }`, given the bound on the natural number.
- **A `u128` to `u64` conversion is simplest as a test and a cast.** `try_into().unwrap()` brings
  `TryFrom`'s spec (a width function and an overflow record); `if bits >= 1u128 << 64 { panic!(..) }`
  followed by `bits as u64` leaves only `panic!abort-allowed`, by `omega`.
- **A count by fuel, and one lemma tying it to the code.** The least precision of a natural number
  needs its trailing zeros in the spec; `tz_fuel n n` counts them by structural recursion on the
  fuel. `tz-odd` (`tz_fuel f (2^t · o) ≡ t` for odd `o`, by induction on `t`) turns
  `Natural::trailing_zeros`'s two facts into the count, and `tz-split` (the count splits any nonzero
  `n ≤ f`) serves the value lemma, where no code gives the count.
- **Integer powers of 2 through the parts of the exponent.** `pow2 z` is
  `2^(positive_part z) // 2^(negative_part z)` by `refl` on each constructor, so `pow2-add` and
  `pow2-le` reduce to cross-multiplied identities of natural powers (`frac-eq`, `frac-le`, from
  `native.Rat`'s `fraction-eq_iff` and `fraction-≤_iff` with `of_nat-mul`). The one fact about
  integers, that the parts of `a + b` balance, is `grind` on each pair of constructors; `≤ℤ` is
  already stated by parts (`by_parts`), so `pow2-le` needs no case split.
- **Lemmas that another crate needs go in `lemmas/`.** `bits-log2`, `aligned-shift` and
  `nonzero-facts` (`float_core/lemmas/Significand.antt`) take only numbers, no `known`
  record, so `float` answers its `from_natural` with the same three lemmas.
- **The binade is a hypothesis, and rounding in it reduces to the naturals.** A real has no
  `⌊log₂ x⌋` constructively, so `rounds-binade` (`lemmas/Binade.antt`) takes
  `x ≡ y · 2^k` and `2^(p−1) ≤ y < 2^p` as arguments and gets every mode from base's
  `naturals-or-bot`. A float value `m · 2^j` below `x` is either on the scale `2^k` (`j ≥ k`:
  `on-scale` writes it as `N · 2^k`) or at most `2^(p−1) · 2^k` (`j < k`: `below-scale`); both are
  ℚ facts proved by cross-multiplying, and only the cancelling of `2^k` happens in the field.
- **Comparing reals is not deciding them.** The Nearest case can't ask which of `x − F` and `C − x`
  is smaller. Each case of `NearestOf` is an implication, so each is carried over separately:
  scale the distances by `2^k` and cancel (`lt_of_mul-lt-mul`, `eq-cancel`). Which natural `r` is
  the result is decidable, since `r`, `f` and `c` are natural numbers: `omega` splits `r ≡ f`,
  `r ≡ c` or neither, and base's `nearest-floor-or-ceiling` refutes the third.
- **A tie's coordinate is unique.** On `f · 2^k` and `(f + 1) · 2^k`, `float-high` may name other
  coordinates `g` and `j`; `tie-coord` shows `g = f` by cross-multiplying both equations: the
  difference gives `2^k`'s two forms equal, and cancelling gives `f = g`.
- **A symmetric target is more than the negatives need.** Base's `rounds-neg` takes `RoundingTarget`
  and `Symmetric`; `high_neg` would mean classifying every neighbouring pair of floats. In a binade
  the floor and the ceiling are known, so the mirrored tie is proved directly
  (`tie-binade-neg`), and the floors and ceilings go through `floor-neg-of` and `ceiling-neg-of`,
  which need only closure under negation.
- **`neg` on ℚ comes in two spellings.** `native.Rat`'s `Q.neg` and `neg ⦃ℚ_field⦄` are the same
  only after `unfolding Q.neg neg reals.Field.RatField.ℚ_field`. A lemma stated with `Q.neg`
  (`rat-negQ`, `negQ-neg`) under that line lets the rest use `rat-neg` and `neg-neg` at ℚ.
- **No cumulativity: a relation's cases must share one level.** `RoundsVal` is a `Σ` over `Ext R`
  (level `ℓ`) for a number but a path between floats (level 0) for NaN, so the exact cases end in
  `× Unit {ℓ}`. `Compares Equal` is stated as two `≤ₑ` rather than a path in `Ext R`, which keeps
  `Compares` in `Type 0` beside the `<ₑ` cases.
- **Constructor clashes by a tag.** For the 25 cases of `to_val-unique`, a local
  `abbrev tag : Option (Ext R) → ℕ` (NaN 0, `-∞` 1, a number 2, `+∞` 3) refutes every pair of
  kinds by `absurd (omega (ap tag ev))`; only zero against finite, and finite against finite, need
  an argument.
- **Uniqueness of a dyadic representation in ℕ.** After `nat-pow2` and `frac-eq-inv`, two values
  `m · 2^y` and `n · 2^z` become `m · 2^A = n · 2^B` in ℕ (`A`, `B` sums of the exponents' parts).
  With `m, n ∈ [2^(w−1), 2^w)`, `A < B` would make the right side at least `2^w · 2^A`
  (`scaled-unique`), and `eq_of_parts` turns `A = B` back into equal exponents.
- **A bound in ℕ can come out of a double negation.** Base gives only
  `¬¬ (IsFloor … ⊎ IsCeiling …)` for a rounding, but `2^(p−1) ≤ r ≤ 2^p` is decidable, so
  `le-stable` (split by `omega`, refute the wrong side) takes the bound out (`rounded-bounds`).
- **Integer identities by parts.** `shift-exp` (`(w − p) + ((k + p) − w) = k`) and `carry-exp`
  are `eq_of_parts` of `omega` over `positive_part-add`, `negative_part-add` and `…-neg` of each
  sum: eight facts, one call.
- **A computed float's shape, once.** `of_rounded-value` returns the exponent, significand, the
  equation to `finite …`, validity and value together, so each caller rewrites once
  (`ap to_val v.2`, `subst … (sym v.2)`) instead of splitting on `eqb` again.
- **Check that `bazel build` checks the new file.** A build that ends in seconds after `.dev` runs
  may be all cache hits. Planting a bug and building again showed the check covers the new lemmas.
- **A backup must be taken before the first edit.** A planted-bug script that ran `sed` on the
  backup path restored the bug; compare the restored file with the intended text, not only with the
  backup.
- **`rw` doesn't see through `scaled`.** `rw (scaled-is a k) b` fails when `b` mentions
  `scaled`'s unfolded form; `subst (λ w. … ≤ w) (scaled-is a k) b` names the spot.
- **A contract over ℝ needs a level.** `ℝ` lives in `Type 1`, so a clause that names it is refused
  ("in a universe above the logic's level") until the function binds `<level l>` with
  `where l >= 1, logic l`; its callers and lemmas then pass `{R = ℝ}`.
- **A callee's `requires` is no fact for the caller.** `div_round`'s `allows_round` had to be
  proved at the call (`allows-mirror`, by cases on the mode and sign), not read from
  `at-div_round-r-requires`, which only records where the call is.
- **A branch join lists both arms' facts, so prove each arm and rewrite by `value-is`.** For a
  tuple result, `subst (λ t. P t.0 t.1) (sym w.value-is)` carries the arm's `ensures` to the join.
- **Bounds on `round_div` in ℕ, not through `Rounds`.** `round_div m N D` is `N / D` or one more
  (`round_div-near`, `omega` or `grind` per mode); with `div-add-mod'` this puts it in
  `[2^(p−1), 2^p]` for `N/D` in the binade (`round_div-binade`), which the significand's
  `Aligned` needs. Redoing the real-number derivation for it would have been far longer.
- **A planted bug can be refused for the wrong reason.** Removing `o.reverse()` or the call to
  `mirror` changed which facts exist (no `if-sign-2`), so the refusal said nothing of the proof.
  Plant bugs that keep the code's shape: reverse on the wrong side, mirror on the wrong side.

- **Shape a new step to fit an old lemma.** `set_prec_round`'s rounded shift has `shr_round`'s
  contract `round_div rm m (2^b)`, the same shape as `div_round`'s, so `rounds-div`, the
  `code-carry` and `code-plain` equalities and the alignment lemmas served unchanged; only the
  value identity (`value-shr`) and the binade of a significand (`aligned-binade`) were new, and all
  six answers were accepted at the first run.
- **A method on `&mut self` by `mem::replace`.** `core::mem::replace` has `result ≡ place.old` and
  `place.new ≡ value`, so `set_prec_round` moves the float out, calls the owned function and
  stores the result back, and its tactic proved it with no answer by hand.

- **Two integer types.** An `Integer`'s model is RattleIntegers' `ℤ`, not native.Int's, so
  native.Rat's `of_int` does not take it. A contract states an integer's rational as
  `signed (leb_ℤ (pos 0) z) (nat (magnitude z))` (`int_value`), which matches what the code
  computes, and the tactic proved `from_integer_prec_round` with no answer by hand.
- **An early `return` renames the join's facts.** With the widening arm returning early, the other
  arms of `match x` lost the `-x` suffix (`in_default-x` became `in_default`). After changing
  control flow, read the facts again before reusing an answer.

- **Code that mirrors a `cond` spec proves itself.** `fit_range`'s spec is a chain of `cond`s on
  `ltb_ℤ` and mode tests, and the code tests the same things in the same order (the exponent as
  sign and magnitude); the default tactic proved it, and the callers' existential contracts
  (`FitsVal`, witnessed by the big result), with no answer by hand. Planted
  bugs in each branch were refused, which is the check that matters when nothing was written.
- **A callee with no `panics_only_if` may panic, as far as callers know.** `fit_range` first had
  none, and every caller had a `fit_range-allowed` goal it could not meet.
- **`Natural`'s `-` has a precondition**, so its `ensures` comes as a pair, `(1 ≤ a) × (r ≡ a - b)`:
  use `.1`.


## Practice

- After a crate proves, plant a bug in each function and check that the build refuses it. A
  contract that still proves is too weak.
- **Check that a planted bug really is one.** In `from_limbs`, stopping the trim loop at one limb
  instead of zero still built, and rightly: it returns `Small(limbs[0])`, which is correct.
  Stopping at two limbs is a real bug (a `Large` with a zero top limb), and the build refused it
  on the invariant.
- **Bind a shuffle to a `let` to name it.** `a.shuffle(b, [..]).copy_to_slice(out)` leaves the
  shuffle as an unnamed `simd_shuffle` inside `copy_to_slice`'s fact. With `let e = a.shuffle(..)`
  there is `known.e.is`, and `pick8` (`proofs/Tail.antt`) gives each lane.
- **A value chosen by an `if` joins as one record.** `let mut j = if h >= 4 { evens4(..); h } else
  { 0 }` gives the loop's `init` `known.if-h-ge4.j`, `.top` and `.branch`, whose arms carry
  `j-is` and `top-is`. The condition is in the step's name, so a planted bug that changes it is
  refused for the name alone: check the logic by hand.
- **`extend_from_within(0..h)` gives a `Picks` Σ.** Its fact `F` has `F.0` and `F.1` the bounds,
  `F.2 : first ≡ Included 0`, `F.3 : last ≡ Excluded h`, and `F.6 : Appends is_clone old
  (between old ..) new`, whose `.0` is the clones, `.1` `AreClones` and `.2 : new ≡ old ++ clones`.
  For `f64`, `equal_clones _ _ F.6.1` gives `clones ≡ between ..`; `equal_copies` did not fit.
- **`Vec::deref_mut`'s facts run result ≡ self:** `ensures.before : result.old ≡ self.old` and
  `after : result.new ≡ self.new`. When a callee takes the `Vec` itself (`&mut a` to a function
  over `Vec`), the `deref_mut` steps go away and its facts are about `borrow-CALLEE.new` directly.
- **Name a padded list in the spec.** A half-length operand read as `2^k` places is
  `specs.padded k a = a ++ replicate (2^k − length a) zero_float`. With it as an `abbrev pub`, a
  ghost or a `let` in `Invariants.antt` can say `residues-mod q (padded k a)`, and one lemma
  (`pad-loaded`) turns the relaxed `requires loaded` into the old one about the padded lists, so
  the old answers needed only their names changed.
- **A `bool` local loses what it tested.** `let fits = a && b; if fits && pays {..}` left only
  `after-if-..fits ≡ true` in the arm. Write the tests in the `if` itself, nested where one part
  is an `||`: each conjunct then comes as its own `if-..` fact.
- **Size the vector for what will be appended.** A `Vec` built by `Vec::new()` and a resize has
  capacity exactly its length, so `extend_from_within` reallocated and copied; the half load was
  up to 9% slower until `loaded` took `Vec::with_capacity(room)`, whose contract is the same as
  `new`'s (`result ≡ []`), so only the step's name changed in the proofs.
- **A sweep finds what a fixed list of sizes hides.** The bench's sizes made the half load look
  mixed; a sweep over the fill of `2^k` at each `k` showed it a gain at even `k` and nothing at
  odd `k`. Count the passes before naming a cause: the base case it first pointed at measured
  no slower, once proved and swept.
- **A `||` in a test splits the branch.** `if k < 4 || (k >= 6 && ..)` renamed the existing arm's
  steps and goals. A separate `if` for the new case leaves the old names, and its goals then
  mirror the old ones with a suffix (`-then-k-eq0`, `-then-k-eq0-2`), so the old answers copy
  over by renaming facts. Its facts weren't printed with the goals: `known.zzz` listed them.
- **A kernel against zero can reuse a general one.** `quad4z` gets `x0 ta` from
  `butterfly4(a, z, va, true)` with `z` a zero splat: lazy, so no reduction; its unused sum is
  dropped by the optimiser. The `Fly` fact for it is `Radix4`'s twiddle term with `y2` the residue
  of `zero_float`, so the proof only needs `(y0 + 0) % n ≡ y0` (`zero-sums`, from `mod-eq_of_lt`)
  for the sums. `zero_spec` gives `Small zero_float` and its residue 0.
- **Copy a function's answers by renaming, then fix only what differs.** `level4z` and `tfwd4z`
  took `level4`'s and `tfwd4`'s answers with `level4` → `level4z`, `quad4` → `quad4z` and the
  `borrow-` facts renamed (a regex: `borrow-quad4(-N)` too). Copied blocks bring their private
  helpers (`quarters`, `min-cases`), which clash: delete the copies. A replace aimed at the copy
  must be unique in the file, or it hits the original first.
- **`resize_with_copies` pads with `of_bits binary64 0`.** Its fact is
  `new ≡ take len old ++ replicate (len − length old) (of_bits binary64 0)`; `take_of_length-le`
  and `zero-bits` turn it into `old ++ replicate (len − length old) zero_float`. A lane past the
  end of a run of zeros is zero too (`get_or`'s default): `zeros-lane` splits on the two cases.
- **Check the object code of a lane kernel.** `deinterleave` and a two-source `shuffle` of
  `f64x4` both came out as four scalar loads and four scalar stores (`perf annotate`).
- **A loop in lanes, then a scalar tail, keeps the old proof.** `pointwise` now calls `muls` on
  the first `len / 4 · 4` places and then runs its old scalar loop from there. The loop's
  invariant did not change: only its `init` goal is new, proved from `muls`'s `ensures` through
  `lane-append-lo` and `lane-append-hi` on the vector it writes back. Give the lane function's
  per-place result a spec (`MulAt`, `ScaleAt`) that holds everything the callers need (below `p`,
  small, the residue), so that no caller goes back into floats.
- **Removing a loop changes the `given` type.** With `residues_t`'s output loop gone, its
  `residues_t-given` took one level argument, not two: `{𝓁}`, not `{𝓁, _}`.
- **A lemma about every output can give one about each place.** `forward-step2` concludes
  `out r ≡ dft y r` for all `r` from facts about four quarter transforms. `quarter-dft` applies it
  with `out` defined as those quarter transforms read off one function (`cond (ltb i 2^k) …`), so
  its hypotheses hold by `ltb-eq-true_iff` and `ltb-eq-false_iff`. The conclusion then says that
  each quarter's transform equals the whole one at its places, which a truncated transform needs
  for only the places below `n`.
- **Two total functions may call each other** if their sizes fall around the cycle: `tfwd`
  (size `2k + 1`) calls `tfwd4` at the same `k` (size `2k`), which calls `tfwd` at `k − 2`.
- **A planted bug may sit on a path that can't be reached.** Letting `tfwd` take the radix-4
  path from `k = 5` built, rightly. There, `n > 16` and `n % 16 ≡ 0` leave only `n = 32`, the
  whole length, which an earlier test takes.
- Inside `if k == 5`, passing `5` for `k` is no bug; that plant built, rightly. Change the test
  (`k == 7`) or a flag instead.
- **`natural`'s first full build took 2.5 minutes,** most of it proving `std` once.
- **A benchmark must not repeat its input.** Dividing the same dividend over and over let the
  branch predictor learn a data-dependent branch, and made a slower loop look 12% faster than the
  hardware division. `benches/div_limb` cycles through 2 ^ 18 limbs of distinct dividends.
- **Measure codegen questions with a proved binary.** An unproved `rattle_binary` ignores
  `processor`, and its `Simd<f64, 4>` code came out as 16-byte halves where the proved build used
  32-byte registers. A scratch bench whose functions have no contracts (plain `Simd` arithmetic,
  slices guarded by `if a.len() < 32 { return; }`) proves with no answers and builds in seconds.
  `objdump -d` and a count of `ymm` per function then show what O3 made of it.
- **perf** needs `kernel.perf_event_paranoid` at 1 or below (the author can set it with sudo; it
  resets on reboot). It then sees user code only; `perf stat` gives system time and page faults.
  This VM has no branch-miss counters.
- **A planted bug can be refused for a name.** Raising `product`'s `if t <= 1048576` to `2097152`
  was refused only because the fact `if-t-le1048576` had changed its name. Plant the bug where the
  names stay: calling `mul_ntt_t` in the four-prime branch left the real goal `k ≤ 20` open.
- **Widening a bound shared by several callers: wrap the narrow ones.** When `roots` and its
  lemmas went from `k ≤ 20` to `k ≤ 42`, the callers that still knew only `k ≤ 20` passed
  `known.requires.size` where the lemma now wanted `k ≤ 42`; replacing each by
  `(omega known.requires.size)` with a `sed` fixed them all. Keep a function whose own proof needs
  the old bound (here `mul_ntt_t`, whose three-prime CRT is exact only to `3·2^19`) at the old bound.
- **Garner's theorem for four primes reduces to three by `omega`.** With `c' = c % (q0q1q2)` and
  `m = c / (q0q1q2) < q3`, the three-prime `garner` on `c'` gives its digits, and `omega` alone
  shows `t3 ≡ m` from the residue modulo `q3` (`garner-four`, `proofs/Garner.antt`, five lines).
- **A lane kernel's answers share one prefix.** `top4`'s six answers each need the same twenty
  lane equalities and unstored digits. A Python script wrote the prefix once and pasted it into
  each answer; all six proved on the first run.
- **A constant in a test names the fact after its value** (so `div_dc`'s tests are now functions,
  `uses_schoolbook` and `uses_newton`, whose contracts say what a proof needs). `if m < DC_DIV_THRESHOLD` gives the
  fact `if-m-lt60`, so tuning the threshold breaks the answers that cite it. To tune, rewrite the
  name in `proofs/` with the constant (`sed s/lt60/lt45/`), and expect a planted bug there to be
  refused for the name alone.
- **A shared prefix, then one lemma, closes a loop's three goals.** Each of `div_dc`'s add-back
  loops (`-preserved`, `-smaller`, the `decrement` requires) used the same fifteen `let`s and then
  `loop-step`, which states the step in plain numbers: from `V + qB ≡ X + E` and the add's carry,
  the new deficit, the new quotient and the measure's fall. Proving the numbers apart from the
  lists kept each answer short and every `omega` small.
- **Correctness first, normalization for speed.** Burnikel–Ziegler's proof needs only the bound
  `X < B(q + 1)` carried through each add-back loop and a measure on the deficit, not the
  "at most two corrections" that normalization gives; so `div_dc`'s contract requires only the top
  bit (for the result's `≤ 1`), and the recursion's own invariants never mention it.
- **One crate's proofs can't be imported from another.** `Rattle.limbs_div.crate.proofs.*` isn't
  visible from `limbs_quotient`; only `specs` and lemma libraries are. Small lemmas (here
  `normalize`, `read`) were restated; a lemma several crates need belongs in `limbs/value/lemmas`.
- **A bench with preconditions is an `.rt` file.** A `.rs` file can't carry `requires` or
  `prove!`. Facts about a `Vec`'s contents are lost through timing loops, so check the operands in
  a function on slices, `prove!` the fact once after the check, and pass it to a helper whose
  `requires` carries it into the loop.
- **What correctness doesn't need, leave unproved, but test.** Newton–Barrett division is proved
  correct for any reciprocal, so `reciprocal` promises only its length. That hid a bug the build
  could not see: its correction loop was capped at two steps, which is too few at 193 limbs, and
  the inaccurate reciprocal then sent Barrett's up loop through about `2^64` steps (the 3072-limb
  bench never finished). A Python model of the code, limb for limb, found it in a minute. Model
  any unproved approximation, and time sizes off the powers of 2 (3072, 5001, 7777, 12345).
- **A copied branch proves as copied.** `div_barrett`'s long-quotient branch is `div_dc`'s code with
  another call; its three answers were `div_dc`'s with the fact names renamed by a script
  (`div_dc-top` to `div_barrett-top`, and so on), and they proved on the first run. The same
  worked for `div_mod`'s answers from `div_mod_classic`'s (`deref` steps renumbered).
- **Barrett's reduction needs one inequality.** As for `div_dc`, correctness needs only that the
  estimate is not too large, `q₃ m ≤ t`, from `β^(n+1) q₃ ≤ q₁ μ`, `μ m ≤ β^(2n)` and
  `β^(n−1) q₁ ≤ t` by multiplying out and cancelling `β^(n+1)` (`barrett-upper`, ten lines). The
  correction loop then ends by the measure `value d`; "at most two corrections" is never stated.
- **`grind_qf` has no type inside `ap`.** `ap value (grind_qf (way.X.ensures.after))` is refused
  for an implicit `{y}`. State each buffer's `before` and `after` as a typed `let` first. For
  `pow_even`'s loop, with six buffers through two branches, a Python script wrote those `let`s and
  the length chains; the answer proved on the first run after that.
- **Planted bugs meet the typed `let`s first.** With answers written as typed steps, a wrong value
  is refused at the step that restates it (`expected … ≡ 1 % m, found … ≡ m % m`). That is a real
  refusal, but to see the gap the bug opens, also rename what the bug renamed: changing a loop's
  condition from `!less_than(d, mw)` to `less_than(mw, d)` renames the loop `loop-mw`, and with
  the proof renamed to match, the refusal is the exit's `d < m`, which the loop no longer gives.
- **`git stash` leaves new files behind.** To time the old code, `git stash` kept the untracked
  `proofs/Barrett.antt` on disk, and the build refused a file that no `mod` line names; the bench
  then ran the stale new binary, which looked like no change. Move new files aside too, and check
  the build's exit status before reading a timing.
- **The Chinese remainder theorem without coprimality.** For `m = 2^k m′`, `crt-join` recovers
  `q = ⌊y / 2^k⌋` as `((r₁ − r₂) inv) mod m′` from `2^k inv ≡ 1` and `q < m′`, by `mod-add-mod`,
  `add-mul-mod_self_left` and `mod-mul-mod`; no gcd or divisibility of a product is needed. The
  inverse of `2^k` modulo an odd `m′` is `((m′ + 1)/2)^k`, a power the odd path already computes,
  so neither code nor proof needs an extended Euclid.
- **`address_space` is `2^64`, and a slice says only `2 · length < 2^64`.** A buffer of `4j + 4`
  limbs, `j` computed rather than a length, can't be shown to fit. `product` needs a scratch of
  just `4j`, which the earlier `vec!` of `2j` bounds; size buffers to what the callee requires.
- **`omega` takes a product with a quotient as one unknown.** Given `O ≡ M / P`, it does not see
  `P * O` as `P * (M / P)`; pass `ap (λ v. P * v) ov`. The same held for `2^k * q` with `q ≡ 0`.
- **Cut a rounding into steps with their own contracts.** `limbs_float::round` first had one body
  of shift, mask, truncate, increment and carry, and left a dozen goals mixing `deref_mut`
  chains with arithmetic. Split into `floor_shifted`, `clear_low_bits` and `set_top`, each with a
  two-line contract, the answers became short, and `round` itself needed only the arithmetic
  (`round-bounds`, `round-step`). One lemma, `take-fits`, serves every truncation: a number in
  `[2^(64l − 1), 2^(64l))` has at least `l` limbs, and `take l` keeps it, so a callee that
  promises no length (`limbs_shift::shr`) needs none.
- **`(p + 63) / 64` overflows a `u64` `p`.** The goal `p + 63 < 2^64` is real: compute it in
  `u128`.
- **Planted bugs must keep the branch structure.** Negating a condition (`bit_at(..)` to
  `!bit_at(..)`) renames its facts (`if-not-bit_at`), and making two arms equal renamed the join;
  both refusals named a missing field, which says nothing about the contract. Plant a wrong bit
  index or a wrong constant instead.
- **A copied proof transfers with the receiver renamed.** `Natural::shr_round_up`'s answer proved
  `limbs_float::round_up` once `known.args.self.now` was replaced by `value known.args.xs.now`.
- **Shape a helper's contract to the lemmas its caller already uses.** `round_significand` ensures
  the significand as `cond carry (r / 2^1 · 2^pad) (r · 2^pad)`, the forms `code-carry` and
  `code-plain` were written for `shr_round`'s code, so `round_shifted`'s three answers kept their
  structure; only the facts feeding them changed (`b = p + shift` by one `prove!`).
- **Back up files under distinct names.** Saving `float_core/proofs/Lib.antt` and
  `limbs/float/proofs/Lib.antt` into one folder kept only the second; the "restore" then checked
  with `cmp` against the same overwritten copy and passed. Name backups by path, and compare a
  restore with `git diff` as well.
- **Exactness comes with the comparison.** Once a rounding returns `o ≡ nat_cmp (r · D) N`, Exact
  needs no divisibility test: `Equal` gives `r · D ≡ N`, so `N % D ≡ 0` (`cmp-equal-mod`), and a
  float value forces `Equal` by `round-exact` and `exact-order` (`exact-cmp`). `Less ≡ Equal` is
  refuted by `grind_qf`, not `cc`, and `nat-less` needs its level written, `nat-less {0}`.
- **Read the callee before calling a cost a cost.** Two "known costs" listed for the floats were
  not: `from_owned_limbs_asc` stops at the first nonzero limb from the top, which an aligned
  significand's top limb is, and `Natural`'s owned `<<` shifts in its own buffer, so the core's
  allocating `widen` would have been slower.
- **An early `return` renames the facts after it.** Adding `if prec <= 64 { … return … }` at the
  top of `round_significand` renamed the later match `match-m` to `match-m-2`, and inside it
  `in-Small` to `in-Small-m`, `in-Large` to `in-Large-m` and `deref` to `deref-in-Large`; the
  steps named after a call's result (`round-limbs`) kept their names. A field error lists the
  new names (`grep -oE "[a-zA-Z0-9_-]+ : record \{"` on its first line).
- **A word read from two limbs.** `word-key` proves `⌊N / 2^(64i + s)⌋ = ⌊(x_i + x_{i+1} 2^64) / 2^s⌋`
  whenever the left side fits in a word: `value-take-drop` puts the limbs below `i` under the
  divisor (`div-eq_of_lt`, `add-mul-div_left`), two `value-drop-suc` steps expose `x_i` and
  `x_{i+1}`, and the rest `R` must be 0, since `2^(128 − s) R ≥ 2^65 R` would put the quotient
  past `2^64`.

- **Profile per size before blaming the algorithm.** The right shift's new formula ran slower
  than the old loop below 64 limbs. A profile over all sizes showed only the large sizes' zero
  fill. A profile at 16 limbs alone showed the cause: the allocator's zeroing, inlined into
  `allocate_zeroed` in this binary, cleared blocks under 128 bytes one byte at a time. Pushing
  onto `Vec::with_capacity` skips the zeroing and beat the zeroed version at every size, even
  though the zeroed version's loop was vectorized and the pushing one is not.
- **A pushing loop's invariant states the low part exactly.** For a right shift by `0 < b < 64`
  that pushes limbs upward, the invariant keeps the result's value exact rather than as a
  quotient: `2^b · out + (y_0 % 2^b) ≡ value (take i ys) + 2^(64i) · (y_i % 2^b)`. Each step adds
  `2^(64i) · o` with `2^b · o + y_i % 2^b ≡ y_i + 2^64 · (y_(i+1) % 2^b)` (`shr-limb`, which also
  shows that `o` fits in a word). The last push of `y_top >> b` completes `value ys`, and the
  division comes once, at the end. The loop's initial case needed no answer.
- **`to_vec` of a sub-slice.** `xs[s..]` gives `index.ensures.value : index.result.now ≡ drop s xs`,
  and `to_vec` gives `AreClones` over the clone relation, which for `u64` is equality:
  `equal_clones` (`Rattle.core.specs.Lemmas.Traits.Clone`) turns it into `result ≡ index.result.now`.
- **A contract for every exponent instead of a ghost argument.** To share one rounding between
  `BigExponentFloat` (an `Integer` exponent) and `Float` (an `i64`), `round_parts` and
  `prec_round_parts` return only the significand, a carry flag and the ordering, with
  `ensures rounds { (e : ℤ) → RoundsNum … (finite sign (cond carry (e +ℤ pos 1) e) prec m) o }`.
  A ghost argument would not do: a caller's `Invariants.antt` may give it only as a function of
  the caller's parameters, not of a local like a bit length. The quantified clause cost nothing
  to prove: the old answers were already generic in the exponent, so they became `λ e. …` with
  `exp-back e p` and `exp-back-carry e p`. The panic clause is quantified the same way, so each
  caller instantiates it at its own exponent. Where the exponent is a local word (a natural's bit
  length), `magnitude_parts` returns it, and `of_parts` (`specs/Value.antt`) builds the float.
- **`fit` on an in-range exponent.** `fit-in-range` (`float/proofs`) needs only
  `grind (rg.1)` and `grind (rg.0)` for the two `ltb_ℤ` tests, since `ltb_ℤ` is an `abbrev` over
  naturals; after that, `Float::Finite`'s invariants for the new paths went through the tactic.
- **A timing that moves between builds.** One cell (big float to big float, one limb) read 10 ns
  in one build and 17–18 in others with the same source. Before calling a change a regression,
  rebuild and rerun; compare columns timed in the same binary.
- **Writing one field of an enum through `&mut`.** `match self { Float::Finite { exponent, .. } =>
  { *exponent = e; … } }` on a `&mut Float` is accepted, and the tactic proved both the variant's
  invariant for the new exponent (`invariant_of-self`, from the range test just above) and
  `self.new` against a spec stated on `self.old`. So an in-place fast path needs no `mem::replace`
  of the whole value. Moving a `Float` out and back cost 4 ns of a 4.5 ns shift.
- **Shifts for `Float` went through the tactic whole**, signed amounts included
  (`amount up m`, with `up = bits >= 0` and `m = bits.unsigned_abs()`). Planting bugs was
  needed to believe it. Some plants are not bugs: the zero sign passed to `fit_range` on a finite
  input is never read, so flipping it was correctly accepted; a fast-path bound of `2^40` instead
  of `2^31` is still sound for `i64`, and was accepted too. `2^63` is refused (`cast-m`).
- **Numbers of a billion bits in a spec.** `clamp` (`float/specs/Clamp.antt`) names `2^(2^30 - 1)`
  and `2^(-2^30)`. They are `unfoldable pub` constants defined through `pow2`, opened only in the
  one-line lemmas `ob-eq`, `mp-eq` and `half-eq`; every comparison goes through `pow2-le` on the
  exponents, which are small integers that `omega` and `grind` handle. Nothing evaluated them while
  the proof was right. With a planted bug (`min_positive_value` one binade off), the checker
  compared the two sides by computing them and stopped at the step limit instead of reporting a
  mismatch. So a step-limit refusal near such a constant may mean a false equation.
- **Azurite's `clampReal` without classical tests.** Lean's `clampReal` branches on real
  comparisons. Here the value of every finite result is a rational, so `clamp` branches on
  `Q.leb` and `Q.ltb`, and each row's proof is `cond-t`/`cond-f` on a test whose value comes from
  an order fact (`leb-true`, `leb-false`: `≤` on `ℚ` is `T (leb x y)`). `rw` can't see a
  `Q.leb` under the `abbrev` `Q.ltb`, so a test such as `ltb 0 x ≡ true` is written
  `ap not (leb-false x 0 h)`, whose type is that by computation. `Q.neg`'s order law (`neg-≤`)
  isn't public in `native.Rat`, so `float/lemmas/Clamp.antt` proves it from `Frac`, as `Floor.antt`
  does privately.
- **Splitting on the exponent tests.** The three branches of `fit` came from one helper
  `go (ltb_ℤ … e) refl (ltb_ℤ e …) refl` with clauses on the two Booleans, then `rw` of the
  equation into the goal, which searches what the goal computes to and so finds the test inside
  the `abbrev` `fit`. Facts like `pos max ≤ℤ e -ℤ pos 1` need clauses on `e` (`pos n`,
  `negsuc n`), since `-ℤ` doesn't reduce on a variable; then `record { by_parts = grind (h) }`.
- **Strict comparisons by contradiction need a located value.** `fit-compares` (the `Ordering`
  of `fit`) claims `c < x` for a boundary `c`, such as the largest finite value when a rounding
  up overflowed. Rounding's monotonicity refutes `x ≤ c`, and in `OrderedField`, `x ≤ c` is
  `¬ (c < x)`, so the refutation is `¬ ¬ (c < x)`: Markov's principle away from `c < x`, which
  constructive reals lack. Azurite, classical, doesn't notice. The theorem takes `Located x`
  (`x` comparable with every rational, both ways), which `located-rat` proves for `rat q` from
  `Q.≤_dec`, `rat-lt` and `rat_mono`. Relating the two orders: `rat_mono R` and
  `rat_reflects R` (explicit `R`) for `≤`, `rat-lt R` for `<`.
- **Monotonicity of a relational rounding.** `round-le` and `le-round` (`float/lemmas/Clamp.antt`)
  go through `rounds-floor-or-ceiling`, which gives the floor or the ceiling only under double
  negation; the conclusion `s ≤ₑ c` is stable (`le-stable`), so that is enough.
- **Planting a bug where the proof mirrors the spec.** The case lemmas of `fit-compares` state
  `fit`'s tags in their own types, so a wrong tag planted in `fit` was refused at the call, by
  the mismatch with the lemma's type, not by the lemma's proof. To test the proof, plant the same
  change in both. Each was then refused inside the case, with the comparison pointing the wrong
  way.
- **Parts with an `i128` exponent need no quantifier.** `round_in_binade`, `round_scaled` and
  `rational_parts` compute the exponent in an `i128` (`k + p`, plus 1 on a carry), which a
  clause sees as a `ℤ`, so their contracts name the float directly
  (`finite sign result.0 prec result.1`, or `of_word_parts` with the significand 0 for zero);
  `magnitude_parts` and `prec_round_parts` needed the "for every exponent" form only because
  their callers' exponents differ. The old answers carried over with the projections moved
  (`ap (λ t. finite s t.0 p t.1) w.value-is`), and the `Finite` invariant goals of
  `round_in_binade` became its `ensures aligned`, one goal split on the carry.
- **A planted bug can fail for the wrong reason.** Replacing `Integer::from(e)` by an expression
  with an extra call renamed the step that the answers cite (`from-exponent`), so the build
  refused it for a missing field, not for the bug. Plant changes that keep the steps' shape
  (`Integer::from(e - 1)`), and read the refusal.
- **Measure before proving.** A new algorithm can be timed, and compared case by case with the
  old one, before any proof: put `proved = False` on a throwaway benchmark binary outside the
  repository's targets (it skips the proofs of everything below it), with a temporary `pub` copy of
  the old function to compare against. The rational conversion's truncated division was checked
  on 400,000 random cases this way, then proved without changing the code.
- **Rare paths need forced tests.** The rational conversion falls back to a full division about
  once in `2^62` random inputs, so random tests never reach it. Shrinking the guard to 2 bits in
  a throwaway build made it run on 30% of the cases. The proof covers it either way; the test
  checks the code against the old one there too.
- **Rounding equalities through what rounding reads.** To show that two quotients round alike
  in every mode, prove a record of the four things `round_div` reads (the floor, whether the
  remainder is zero, and its two comparisons with half the divisor) and rewrite by them in one
  clause per mode (`Reads` and `reads-round` in `lemmas/Guard.antt`). A comparison `nat_cmp` is
  `by_tests` of two `ltb`s, so two of them are equal by `ap` on those; `rw` cannot reach them
  when one side is an `abbrev` that computes, such as `guard_bits c true`.
- **A quantified `ensures` carries a ghost argument.** `round_guarded` rounds from `⌊2x⌋` without
  knowing `x`'s numerator and denominator, which are never computed; its clause says "for every
  `N` and `D` that `c` brackets, the result rounds `N / D`", and the caller instantiates it with
  the spec values `n·2^(-k)` and `d·2^k`.
- **A comparison's laws come from the order of what it compares.** `PartialOrd` and `PartialEq`
  each owe a `laws` record (`IsPartialOrder`, `IsPartialEquivalence`), answered in
  `proofs/Impls.antt` under the names the error gives (`cmp-impl-PartialOrd-for-Float-laws`); the
  generated `impls` module does not export the ghost members, so state the laws over the spec
  functions themselves. Define the comparison as one on a value (`value_cmp x y = option_cmp
  (value x) (value y)`), prove the laws there once, and carry them over with
  `PartialCmp.order_on value` and `of_order`. ℚ's order is total and antisymmetric, so a tie is
  equality and `congr` is a rewrite.
- **Name variables away from constructors in scope.** In a file that imports `Ext`'s `top`, a
  pattern variable `top` is refused ("`top` is a constructor"). A `let top` was accepted, but
  rename both.
- **Lengths of a `Natural`'s limbs follow from the value.** A trimmed limb list (top limb nonzero)
  has `value-ge-top` and `value-lt`, so a value in `[2^(64k−1), 2^(64k))` has exactly `k` limbs
  (`limbs-count` in `float/proofs/Compare.antt`); a `Small` one has `k = 1`. That turns a limb
  routine's contract, written in `length`, into one in a precision.
- **A `prove!` is a fact only for the goals below it.** In `add_magnitudes` the far case needs the
  bracket (`FarCase`) to show that the sum is no float, and so that the mode is not `Exact`. Put
  the claim first.
- **A `Σ` in a `prove!` comes back flat.** `FarCase`'s `(r s1 s2) × Far … × … × …` is read with
  `F.0` to `F.5`; a typed `let F : FarCase … = known.prove in` makes the fields reachable.
- **Before you make a limit a panic clause, see whether two steps avoid it.** `add_magnitudes`
  shifts by a gap plus a width, which can pass the `2^64` that one shift takes, and its public
  functions at first panicked for a precision of `2^62` or more. `shl_wide` shifts twice when it
  has to, and 49 panic clauses became `⊥`.
- **Carry a rounding between two descriptions of one value with `subst` on the value.** A zero
  operand gives `round_finite`'s `FitsVal` at `some (fin v)`, and the goal wants it at
  `sum x y = some (fin (rat 0 + v))`: `subst (λ t. FitsVal p rm zs t result) e`, with `e` from
  FieldLaws' `zero-add` or `add-zero`. Write the family's other arguments in full; `_` there was
  refused as not inferable.
- **A gap in `ℤ` needs a split before `omega` meets `positive_part`.** `add_words` tests
  `eb - ec < 64` on `i64`s, a fact in `<ℤ`, while the widths are naturals through
  `positive_part (eb -ℤ ec)`; `omega` relates neither. A small lemma split on `pos n` and
  `negsuc n` (`lt-64`, `ge-66` in `float/proofs/Add.antt`) turns it into a fact about `d`.
- **State a bit length once with `prove!`.** `integer_parts_word` reads `b = 128 − leading_zeros`;
  `prove! { (s < 2 ^ b) × (2 ^ (b - 1) ≤ s) × (1 ≤ b) × (b ≤ 128) };` right after it gives every
  later goal the four facts, where each would otherwise rebuild them from `LeadingZeros`.
- **Abstract a lemma over what differs between two callers.** `round_word`'s facts mention its
  argument `value [lo, hi]`, `round_parts`'s a `Natural`: a lemma that takes the number `m` and an
  equation `value xs ≡ m` (`word-rounds`) serves both, and only the equation is proved per caller.
- **A new branch renames the steps after it.** Adding the far fast path to `add_magnitudes` gave the
  old `prove!` the name `prove-then-d-t`, the old `if` `if-wb-p-then-d-t-2` and the old panic
  `panic!abort-in-Exact-allowed`; the new code took the plain names. Rename the old answers by the
  names the errors suggest, and move a long answer's body into a lemma (`far-notf`) so that both
  panics call it.
- **A clause that needs no hypothesis can still borrow one by choosing a witness.** `round_above`'s
  `aligned` clause follows from the same core lemma as `rounds`, which wants some `N` and `D` that
  `c` brackets; `N = 2c + 1`, `D = 4` always do (`(4c + 2 < 4(c + 1)) × (4c < 4c + 2)`, by `omega`).
- **A rounding with a fixed increment is `round` with the decision taken out.** `round_fixed` is
  `round`'s body without `round_up`, so its answers are `round`'s with `round_div rm N 2^t`
  replaced by `N / 2^t + cond up 1 0`, copied by a script; the caller proves that its increment
  is the rounding's (`above-round`, one clause per mode, by `omega` and `grind`).
- **An owned twin of a function can borrow its proofs wholesale.** `round_owned`,
  `floor_shifted_owned`, `round_significand_owned` and `round_parts_owned` have the contracts of
  the borrowing versions with `xs.now` read as `xs`; a script copied the answers, renaming the
  goals and steps and dropping `.now`. What differed: a `&xs` passed on goes through `deref`, so its
  facts name `deref.result.now` and need `grind_qf (known.deref.ensures.value)` to reach `xs`;
  `match &m` keeps the old step names, `match m` loses the `deref`; and non-`pub` helpers between
  copied answers must not be copied twice.
- **Taking the last step out of a loop keeps the invariant.** `shr_bits_in_place_from` now runs to
  `m − 1` without a branch and writes the top limb after it; the invariant changed only from
  `i ≤ m` to `i < m`, the preserved answer lost its branch on the high limb, and the returns
  answer does the last step by hand (`P' = P + W·⌊x/B⌋`, so `B·P' + r₀ = value D` by
  `div-add-mod'`).
- **An `else if` is a nested join.** `if a {..} else if b {..} else {..}` gives the outer `if` a
  branch whose record holds the inner `if`'s own `value-field-*` and `branch`; reach the arms as
  `v2.if-…-else-….branch` and compose the outer and inner `value-field-*-is`.
- **A sticky bit is easiest to prove as its own lowest bit.** Rather than a rounding core that
  takes a separate flag, `gap_sum` sets bit 0 of the top part when the dropped limbs are nonzero,
  and `integer_parts_sticky` rounds that number with the existing `round_significand_owned`. The
  one new fact is that `n·2^j + lo` over `2^(j+t)` and `n` with bit 0 set over `2^t` read alike
  when `t ≥ 2`; both bracket the same `2c + i` over 4, so `Guard.antt`'s `guard-reads` and
  `guard-cmp` give the rounding and the comparison with no case on the mode (`sticky-brackets`:
  one helper `brackets-of` from `a = c·b + R`, `R < b`, and `R`'s products written out for `omega`).
- **`prove!` checkpoints shrink the answers.** In `gap_sum` and in `add_magnitudes`'s gap branch, a
  `prove!` after each phase (`value hi = value ys / 2^(64q)`; the buffer's value and length; the
  sticky flag; the sum after adding; the `Natural` made from it) let the tactic prove the
  preconditions on its own and left each answer one small step. A clause states the result in
  terms of the arguments (`mb.now`, `mc.now`), so the four arms of a `match` on two `Natural`s are
  answered once.
- **A `u128` read of two limbs is a shifted word with one lemma per case.** `add_shifted_in_place`
  reads `ys[i] + 2^64·ys[i+1]` through a `u128` and masks it before `as u64` (the cast is a goal,
  not a truncation). The invariant states `value xs + carry·2^(64i) = X₀ + (Y / 2^s) % 2^(64i)`,
  and each step needs `(Y / 2^s) % 2^(64(i+1)) = (Y / 2^s) % 2^(64i) + 2^(64i)·word_i`, with
  `word_i` read from limbs `i` and `i + 1` (`read-shifted`), from limb `i` alone at the top
  (`read-top`), or as the limb itself when `s = 0` (`read-aligned`): three lemmas in
  `limbs/float/proofs/Gap.antt`, and one step lemma for adding and one for subtracting.
- **A trait's claim over ℝ goes down to ℚ by one generic lemma.** `Add::gives` must be in
  `Type 0`; `FitsVal {R = ℝ}` is in `Type 1`, but `FitsVal {R = ℚ}` is in `Type 0`, since the
  rounding relation is generic over the ordered field. `rat : ℚ → R` keeps `+`, `−`, `neg` and both
  orders (`reals.Field.RatField`: `rat-le R p q`, `rat-lt`, `rat-sub`, `rat-neg`, `rat-rat`, with
  `R` explicit), and `≤_antisymm` turns the targets' `Same` into `≡`, so a member of a target over
  `R` is exactly `mapE s` for a member `s` over ℚ. With that as a record (`Corr`: members to, from
  and onto, ties to and from), `Rounds TR mode (rat x) (mapE s) → Rounds TQ mode x s` is a few
  lines per mode; only `Nearest` needs the floor and ceiling over `R` pulled back first
  (`floor-onto`). All three files were accepted nearly as first written. What cost a run each:
  `rat-le` takes `R` explicitly and `≤_of_≡` implicitly; `cc` proves constructors apart
  (`absurd (cc e)` for `bot ≡ fin r`) and injective; a `where` helper with the equation
  (`go (to_val X) refl …`) splits on a computed value.
- **An impl that calls a method with a level binds the logic's level itself.** A trait's method
  can't bind a level, so the impl does: `impl<level l> Add<Float> for Float where l >= 1, logic l`
  (with lifetimes first: `impl<'a, level l> …`). The impl may add `panics_only_if` and `total_if`.
- **Two specs that agree only by cases don't unify.** `sub_round`'s contract has
  `max_prec x y` and `SubGives x y = AddGives x (negate y)` has `max_prec x (negate y)`; `negate`
  is stuck on a variable, so the answer was refused until `sub-gives` took the contract's form and
  rewrote by `max_prec-negate` (four `refl` clauses). The refusal first showed as `_` arguments
  "given their values" wrongly: write the arguments out before reading such an error.
- **Check that a lemma file is checked.** `.dev -- --only f` still checks `lemmas/`: a line
  `pub bogus : ⊥` at the end of the new file was refused. Worth the minute when a long file passes
  at the first run.
- **A product of floats needed three small lemmas.** With the significands as naturals on a
  scale, `±m_x·2^a · ±m_y·2^b = ±(m_x·m_y)·2^(a+b)` is `signed-mul` (four cases, `mul-neg` by
  `neg-unique`), `scale-mul` (associativity and commutativity by hand, `Q.nat-mul`, `pow2-add`)
  and one integer identity for the scale (`exp-sum`, by `eq_of_parts` and `omega` over the parts
  of each sum: list `positive_part-add` and `negative_part-add` for every `+ℤ` on both sides, with
  `neg_ℤ (pos w)` left as an atom). `integer_parts` then does all the rounding, and the tactic
  proved every overflow goal, the `u128` product's and the `i128` exponents' included. Writing the
  code's exponent as the lemma has it (`ex + ey - 64 - 64`, not `- 128`) saved a second identity.
- **A spec by cases on the model, where a value can't decide.** `∞ · x` has the sign of `x`, and
  `x < 0` is not decidable in an ordered field (ℝ), so `spec_mul` on `Ext R` can't be written as
  `spec_add` is. `product` is by cases on the two `FloatModel`s instead, which also makes the
  special cases of the proof `refl` after `rw` by the arm's `is`.
- **Read generated names from a wrong field.** The arms of nested `match`es are named by rules
  that are hard to guess (`in-Zero-self`, then `in-Zero` for a `Zero(_)` arm of the inner match,
  `in-Zero-other`, `in-Zero-other-2`). `known.match-self.zzz` prints the record; "did you mean"
  gives most of the rest.
- **A harness is checked too.** `prec / 2` as a precision left `1 ≤ prec` open in the bench's
  `main`; a helper that panics on 0 before the call closes it, as `from_natural_round` does.
- **A `proved = False` binary runs the modelled kernels: don't time multiplication with it.**
  The scratch profiling target showed a 32-limb product at 1040 ns where the proved bench shows
  625: `perf` had `limbs_asm::add_mul_1` in one and `limbs_asm::add_mul_1::asm-code` in the other.
  A threshold was first set from the slow numbers. Tune inside a proved target (a temporary
  `main` in the bench, with literal test cases so that its own goals stay easy).
- **`omega` proves polynomial identities and combines products as atoms.** The short product's
  bracket (`short-bracket`) is `(x_l + A·x_h)(y_l + B·y_h) = …` with eight variables: `omega`
  multiplied out both sides, given `(A·x_h)·(B·y_h) ≡ A·B·(x_h·y_h)` (itself by `omega`) and the
  hypothesis multiplied through by `ap (λ t. M * t)`. Inequalities between products come from
  `mul-le-mul_left`/`_right` one factor at a time, and `omega` adds them up. All three lemmas
  passed as first written.
- **State a limb function's result as the caller will use it.** `short_product_split` promises
  `x·y = n·2^J + lo` with `0 < lo < 2^J` and the sticky form of its output, the shape of
  `integer_parts_sticky`'s hypothesis, and a size bound under "both top bits are set". The float
  side then has no arithmetic beyond `2^(prec + 1) ≤ 2^(64(k − 1) − 2)`. The top-bit hypothesis
  comes from `Aligned` and the `Natural`'s `trimmed` invariant (`known.invariant_of-mx.trimmed`,
  `value-ge-top`), with `width p % 64 ≡ 0` by `omega (width-is p)`.
- **A fast path gated by a threshold may never run in the tests.** The bench's mixed floats have
  at most 5 limbs, below the short product's threshold, so its hash said nothing about it; a
  second hash over wide floats was added. Check which branch the inputs reach.
- **Generated names follow the code's text.** `if d * k >= 24` named a later step
  `deref-then-d-ge24`, and adding `&& 8 * d >= k` renamed it `deref-then-d-k`; a planted bug in a
  condition is then refused for a missing field, not for its arithmetic. To check such a plant,
  rename the field in the proof and read the real refusal.
- **A tactic's goal can't be given in braces.** `omega {a ≡ b}` and `grind {…}` are not syntax;
  use `let e : a ≡ b = omega in`.
- **A variant of a proved function: a flag and a `requires`, not a copy.** Squaring's short
  path needed `short_product_split` with `limbs_product::square`. A `square: bool` parameter with
  `requires same { square ≡ true → xs.now ≡ ys.now }` and
  `let t = if square { square(xh) } else { mul(xh, yh) };` changed one step of the proof: the two
  facts about `t` (value and length) come from `elim known.if-square.branch`, and the rest of the
  80 lines stands. The caller passes the same slice twice and the `same` goal closes by itself.
- **A proof of the same code at equal arguments is a text substitution.** `square_finite` is
  `mul_finite` with `y := x` and the sign `true`; its ten answers are `mul_finite`'s with
  `a.sy → true`, `known.sign.is → refl`, `a.my → a.mx` and so on, over the same (now `pub`)
  lemmas, and all passed on the second run. The one thing a substitution breaks: `rw (e, e) t`
  fails, since the first use leaves nothing for the second; and a term `f dx dy` no longer fits a
  goal that `rw` has turned into `f dx dx`. Chain `ap`s instead.
- **Keep a sign out of a helper when the spec can absorb it.** `square_finite` takes no sign and
  promises `finite_product true … true …`; the caller turns `finite_product s … s …` into that
  by `square-sign` (cases on `s`; `rat-product-value` at `false false` and at `true true` meet at
  `signed (beq s s) …`, which computes).
- **How a word is built decides whether the carry stays in the flag.** With one limb a step, the
  `or` that joins `y_i >> s` and `y_{i+1} << (64 − s)` sits between two `adc`s and clobbers the
  flag, so the carry went through a register every limb. Building two words first and then doing
  the two `adc`s kept it in the flag (219 to 181 ns). The `u128` form of the word,
  `((y_i + y_{i+1}·2^64) >> s) as u64`, was slower even so (196), because the compiler doesn't know
  that `s ≠ 0` and emits `shl $1` before the second shift. `+` in place of `|` costs the same and
  is plain arithmetic to prove: `pair-word` (in `Gap.antt`) shows the parts don't overlap, so
  the sum is below `2^64` and equals the `u128` form. The two-limb loop's invariant is the
  one-limb loop's plus `1 ≤ s` and `r + s = 64`, and the tactic proved the entry into the one-limb
  loop after it. Its answer is two `add-word-step`s, with `get_or-set-ne` to read limb `i + 1`
  after limb `i` was written.
- **A number held as limbs above a guard word needs two lemmas.** `round_up_pair` reads
  `N = x·2^64 + g` without forming it: `N % 2^(64+t) = (x % 2^t)·2^64 + g` (`pair-mod`) gives
  every exactness test, and `N / 2^64 = x` (`pair-high`, then `test_bit-div-two-pow`) every bit
  test above the guard. `round_pair`'s answers are `round_owned`'s, copied by a script, with
  `N / 2^t = x / 2^(t−64)` (`pair-div`) between `floor_shifted_owned`'s clauses and the goal.
- **A join that both arms reach by different calls is best summed up by a `prove!`.**
  `integer_parts_sticky` now rounds by `round_significand_pair` or `round_significand_owned`;
  one `prove!` after the join, stating the bounds and the three `ensures` on `top·2^64 + guard`,
  left the old answers unchanged but for the names they read (`known.prove.k`). The pair arm
  needed a second test, `tb < 2^69`, to keep `b = tb + 64` within the `2^70` that `bits`
  promises: always true, since a `Vec` has fewer than `2^62` limbs, but not provable from
  `significant_bits`'s contract alone.
- **A submodule can't see its parent's private lemmas.** The `round_pair` answers use
  `round-bounds` and others private to `Lib.antt`, so they live there and import `pair-div` from
  `Gap`; the reverse import would need those lemmas made `pub`.
- **A loop split in two needs the second loop's entry answered.** `while i < m {..} while carry
  && i < n {..}` gives `loop-carry-init` (or `loop-borrow-init`), which the default tactic may
  leave: from the first loop's exit (`m ≤ i`) and invariant (`i ≤ m`), `take i ys = ys`.
- **A callee that only promises a value can stop a later index.** `zs[0]` after
  `add_in_place(&mut zs, ..)` needs `0 < length zs`, which `add_in_place`'s contract did not say;
  an `ensures length { length xs.old ≤ length xs.new }`, carried as `length args.xs.old ≤ n` in
  both invariants, fixed it.
- **A quotient in a spec is easiest as ℚ's.** An ordered field's `inv` takes a proof that its
  argument is apart from 0, so `finite_quotient` is `rat (x / y)` with ℚ's total `/`
  (`x * inv y`), and the transfer to ℚ is `rat-rat`. `x / y ≡ z` then comes from `z * y ≡ x` and
  `y ≢ 0` (`div-unique`: `mul_assoc`, `Q.mul-inv`, `mul-one`), with no order facts.
- **A new clause on an old function costs its callers nothing if `panics_only_if` stays a flat
  product.** `integer_parts_sticky` and `integer_parts_word` gained a `ratio` clause and a third
  component of `panics_only_if`; the callers' `h.0` and `h.1` still name what they did.
- **A premise that makes a clause true belongs in the clause, not in `requires`.**
  `integer_parts_word`'s `ratio` clause holds only for `2^(p+1) ≤ s`; as a premise of the clause
  it leaves the function's other callers alone, and the early `b ≤ p` return answers it by
  contradiction.
- **An answer that needs the parent's private lemmas can move to the parent.** The
  `integer_parts_word` panic answer needed `ratio-facts` from `Lib.antt`, which `Add.antt` (a
  submodule) cannot see; the answer moved to `Lib.antt`, which imports `two-words` and
  `word-sig` from `Add`.
- **`omega` does not substitute into a product.** With `Q ≡ q1` known, `Q * d` and `q1 * d`
  are two atoms: hand it `ap (λ v. v * d) e`. The same for `(r + q * d) * A ≡ n * A`, which it
  then multiplies out.
- **An early `return` renumbers what follows.** Adding the one-word path to `div_finite` turned
  the general path's `if-carry` and `from_rounded_parts` into `if-carry-2` and
  `from_rounded_parts-2`, and gave the old names to the new path, so the old answers failed on
  missing fields rather than on a wrong goal.
- **`Vec::remove(0)` splits off a first limb without a copy**: `rest` gives
  `take 0 q ++ drop (0 + 1) q`, and `take 0 q ≡ []` is `refl`.
- **A fast path that returns the slow path's exact value costs its callers no proof.**
  `quotient_split` got a truncated division with its contract unchanged, because the test
  (`q < r`) decides the exact quotient and not only a bracket: nothing in `float` changed.
- **A second call site can stop the inlining of the first.** Splitting `quotient_split` into
  helpers, with `limbs_quotient::div_mod` called from two of them, cost 10 ns at 2 to 8 limbs.
  `#[inline]` did nothing; `#[inline(always)]` on the common helpers and `#[inline(never)]` on
  the rare one recovered it.
- **`requires` clauses without names are a record with `unnamed-1`, `unnamed-2`..**, and
  `known.at-STEP-requires` is the state before the step, not the fact: a requirement proved for a
  call has to be proved again for a later goal, so state it as a lemma.
- **Prove a loop's step as a function on a window.** Long division in place is `div_step` on
  `n + 1` limbs, called on a `split_at_mut` of the dividend. Its lemmas lost the weight
  `2^(64j)`, the quotient so far and the shift, and the loop around it needs one arithmetic lemma
  (`window-step`) and one about lists (`window-split`). `div_mod` became a wrapper, and its own
  400 lines of loop proof went.
- **Count allocations before cutting them.** The binaries are static, so `LD_PRELOAD` sees
  nothing. `perf stat -e mem:ADDRESS:x:u` counts calls: an execute breakpoint on the
  allocator's symbol (`nm`), at the base address in `/proc/PID/maps` of a process stopped just
  after it starts. Three of the four suspected operations already allocated once.
- **A buffer can hold both results.** Returning the buffer and an index, with contracts on
  `take n` and `drop n`, let the quotient's limbs stay above the remainder until one
  `shr_in_place` moves them down; its contract, `value xs / 2^bits`, needs only `from-limb`.
- **A special case can call the general helper with a literal.** The reciprocal is `div_finite` at
  1, and its proof is one equation of rationals, `2^63 // 1 · 1 // 2^63 ≡ 1`. `refl` does not
  prove that: ℚ's fractions are not reduced by computing. `frac-mul` and then `frac-eq` do.
- **Round a cell, not a real.** If `Q ≥ 2^p`, every number strictly between `Q·2^k` and
  `(Q + 1)·2^k` rounds to `p` bits alike, with the same `Ordering`. So a root is proved by two
  integer inequalities on `Q` and a sticky bit, and ℝ enters only in one lemma (`root-rounds`).
- **A trait whose ghost claim is in `Type 1`** (one that names ℝ) is
  `trait Sqrt<level l> where l >= 1, logic l`; its impl is `impl<level l> Sqrt<l> for Float where
  l >= 1`, with no `logic`. The other float traits avoid it by a claim over ℚ, which a root lacks.
- **Claim nothing of a float estimate.** `half_root` takes the hardware's root as a guess and lets
  two integer loops make it right. Their bodies took no samples in the profile, and the proof has no floats.
- **`x as f64` is a goal that the cast is exact.** `FloatCast::cast` into a `MaybeNan<f64>` rounds.
- **`carry as u64` is opaque to `omega`**; `if carry { 1 } else { 0 }` is not.
- **`64 + 64 * n` overflowed `u64`** for a precision near `2^64`, and the goal found it. The sum is
  in `u128` now.
- **A goal's facts are a type**, `FUNCTION-at-GOAL {𝓁}` from `needs`: one lemma over it can answer
  several clauses. In a goal at level `1 ⊔ 𝓁`, call it as `helper {1 ⊔ 𝓁} known`.
- **An `abbrev` that is a product isn't flattened** inside `A × B × C`: its parts are `.0.1`, not
  `.1`.
- **Prove an iteration from its last residual.** A Newton step has formed `1 − x y²` anyway, and that
  number bounds the new error whatever `y` was. So each step of `reciprocal_root_split` returns its own
  bracket, the recursion has no accuracy in its invariant, and a bad first estimate makes the result
  "undecided" and not wrong. The caller settles that case in integers, where the proof is easy.
- **Model a derived bound in Python before proving it.** A few thousand random cases found a slip of
  sign in the first derivation of the bracket (for operands that are cut), and that the first
  limit on the residual failed 9% of the time, before any AnTT was written.
- **Build an unproved copy and compare its hashes with the other library's before the proof.** The
  `+∞` case returned `+∞` for `+0`. The proof would have refused it too, but only at the end.
- **State a one-step lemma at plain numbers and hand the code's values to it.** `refined` has 21
  variables and 18 hypotheses, one for each fact of the code; the proof of `refine` only
  matches them, and it checked almost at once.
- **A shift count is a `u128`, but the shift needs it below `2^64`**: for a precision near `2^64`,
  `64 n` is not. Four shifts by `32 n` are.
- **`1 / √v` is `√(1 / v)`** (`inv-root`), with `1 / v` a rational: all of the square root's cell
  lemmas then apply unchanged to the reciprocal root.

## Short products (2026-12-27)

- **A proved bound can replace a computation.** The whole product `x y²` was formed partly to see that
  its high limbs were those of 1. The bracket of the step before proves that already, so the next
  step computes modulo a power of `β`, and `residual-whole` shows that only one multiple fits.
- **State a cut product with its two leftovers.** `mul_from` ensures `x y ≡ low + β^s (out + β^m q)` for
  some `low` below a bound and some `q`. A high product then shows `q ≡ 0` from the size of the
  whole, a middle one uses it, and one contract serves both.
- **One lemma for every row.** A row that is cut below, cut above, or skipped is the same step
  (`from-row`) with other values: a skipped row has `Xr ≡ 0`. The loop's proof only names them.
- **Count the terms before the time.** The count said 2.2× for the last step's schoolbook work, and
  the clock 1.28× at 64 limbs: the whole products were by Karatsuba, and short rows pay for their
  calls. Timing each product by itself showed it, and gave the threshold.
- **Try a lower threshold before keeping it.** Turning the short products off below 10 limbs looked
  right from the table of single products and made 16 to 64 limbs slower.

## Hexadecimal text (2026-12-27)

- **Specify a reader by a relation, and prove the round trip as a lemma.** `ReadsHex text x` says
  what a text means without saying how it is parsed, and the reader's contract is `result ≡ Some x`
  exactly when it holds. The writer's contract is an equation with a function, `hex_text`. That every
  float is read from its own text is then a lemma about the two specs, with no code in it.
- **`(x) → (result ≡ Some x) ↔ P x` covers `None` too**, and shows that `P` holds of at most one `x`.
- **A parser's completeness is about where the text can be cut.** Each search promises its answer
  for *every* way to write the text as `a ++ c ∷ b` with no `c` in `a` (`position`), or with only
  digits in `b` (`numeral_start`). The caller hands it the parts that the spec names.
- **Loop over a number's digits with the text of a quotient.** The invariant `out ≡ text_in 16 (x / 2^s)`
  has no list of digits in it, and `text-step` adds one. `push_limb`'s contract is the same fact for 16
  digits, for every `v` that the text before it may stand for.
- **Write a function on lists in the order in which the code lists the bytes.** `lower_digits 16 x`
  computes to the 16 bytes of `push_limb`'s array, so `cc` with the 16 calls' facts proves it.
- **A table of 256 bytes is checked by computing.** `table_from 0 256` unfolds to the table, and an
  induction says what its entries are.
- **Name a goal's constant by the list it equals.** `hex-DIGITS-value` could not be imported, but a
  lemma about `table_from 0 256`, used under `unfolding table_from`, applies to it.
- **A capacity is a goal**: `16 * limbs.len()` may be `2^64`, as far as `Vec`'s length is known. It is
  only a hint, so it saturates.
- **Two planted bugs were refused for the wrong reason**: they changed the shape of a branch, and so
  the names of its facts. Plant a changed constant, not a changed branch.

## `f64` and `f32` (2026-12-27)

- **Rattle's `Float` is `±m · 2^e` with an odd `m`**, and `of_bits`, `to_bits` and `odd` have lemmas in
  `rattle/logic/sep/src/Proofs/Ieee`: `Exact.odd_sign` gives a value, `Bits.of_bits-to_bits` and
  `of_bits-fits` the way back, `Digits.size_exact` the bit length. Say what a result is by `fits` and
  `HasValue`: together they leave one `Float`.
- **An argument's `fits` fact is `known.ranges.x.0`**: an `f64` that a program holds is one of the
  format's values.
- **Count units.** Every value of a format is a whole number `M` of units `2^-low`, so rounding to it is
  a rounding of naturals: `M = round_div(m, 2^t) · 2^j`. The bits are `j · 2^(prec-1) + round_div(m, 2^t)`
  with no case for a subnormal value, a leading one, or a carry into the exponent (`bits-value`).
- **Take the overflow out of the set.** `ieee_set` has no largest value; whether `M` is past the bound
  is a second question, with its own answer. One rounding lemma then covers both.
- **An `i64` can stand for an `Integer`** by a relation (`Clamps`), with a contract for every exponent that
  it stands for. A precondition in that form would have to hold for all of them; as a premise of the
  `ensures`, it is needed only for the one at hand.
- **State an integer hypothesis by its parts** (`K + negative_part x ≤ positive_part x`), and `omega`
  does the rest. `≤ℤ`'s field `by_parts` gives them.
- **A contract may quantify over what the function never sees.** `round_top` gets the top limb and
  whether the rest is nonzero, and its `ensures` holds for every `B` and `low < B` with that answer.
- **Don't branch on random bits.** Rounding to 53 bits by an `if` on each took 18 ns, and 9 where the
  result was exact, so that the branches were predictable. Comparing the rest of the top limb with a
  half takes 7 in either case.
- Give `two-pow-le-two-pow _ _ omega` its exponents, and `ap (λ t. 2 ^ t) omega` its equation by a typed
  `let`: a tactic never chooses them.

## Decimal input (2026-12-27)

- **Rattle's library already has the grammar.** `Rattle.core.specs.Numbers.FloatText.number` says which
  texts are numbers and gives the digits and the powers of ten, so the spec of the reader is short,
  and it is the one that Rattle's own `f64` parser is proved against.
- **State a bracket with its unit left open.** `Near u g a b` says that `a / b` is within a few units
  `2^g` of `u · 2^g`. The digits that were cut, the power's error and the division each add to it by a
  lemma of their own, and one lemma turns it and `Settled` into a rounding.
- **Prove a loop that widens by the width at which it can't fail.** The `ensures` for `None` says
  `w < 2^70`, so the measure is `2^71 - w`, and nothing has to be said of how likely a second pass is.
- **Two fractions bracket a logarithm only if they are on both sides of it.** The first pair chosen for
  `log₂ 10` were both above it: every test would have passed. Neighbouring convergents alternate;
  every second one doesn't. The checker compares `2^70777` with `10^21306` by `ltb … ≡ true` and
  `refl`, at once.
- **A lemma about `2 ^ 63` as a number may hit the step limit**, since the checker multiplies it out.
  State it at a variable.
- **A constructor in scope can't name a pattern's variable** (`top`, `yes`, `no`): it matches as the
  constructor.
- **`rw e` rewrites inside what it has just made**: with `U + 1 ≡ R + k` it can loop on `R`. Use
  `ap (λ t. …) r ∙ omega`.
- **`omega` doesn't multiply two unknowns.** Hand it each product as a fact (`mul-le-mul_right`,
  `mul-lt-mul_of_pos_right`), and it does the rest.
- `elim` needs a type to work towards: put it in a typed `let`. For an equation that depends on what is
  split, use `elim [ true ↦ λ e. … | … ]`, or `elim x as (λ x. …) [ … ]`.
- **An `ensures` with a name renames the goal**: `f-returns` becomes `f-returns-clause-NAME`.
- **A trait's claim is in `Type 0`**, so `FromStr`'s is over the rationals, like `Add`'s. The value is
  rational, and `rounds-num-down` carries the rounding over.
- **A float inside a tuple brings no invariant.** `from_decimal_string_prec_round` says that its result is
  `Valid`, which `fit_range`'s contract needs of the caller.
- **A new spec module needs two lines in `specs/Lib.antt`**, `pub mod Decimal` and `pub use … as Decimal`.
- **A planted bug that passes may be a loose constant.** `near_quotient` dropped 2 bits more than its bracket
  needs, and the proof said so: it went through with 0 in their place. They are gone.

## Unbalanced division (2026-12-27)

- **Look for one step in two halves.** Both halves of recursive division, and the case that was
  missing, are "divide by the top of `b`, then take off `q` times the rest". As a function
  (`finish_low`) with its own contract it is proved once: 500 lines of proof fewer, the code
  faster, and every goal passed on the first run.
- **State a middle step by the number it stands for.** `finish_low` cannot say "the dividend", which its
  caller has overwritten. `dividend a b top` computes it from what `finish_low` is given; that this is the
  caller's dividend is the caller's lemma (`short-parts`).
- **Put list facts in a lemma over plain lists**, with every step's `ensures` as a premise (`two-parts`). The
  three clauses of `div_dc` and of `div_barrett` were six proofs of a hundred lines; each is now one call.
- **One goal's answer can serve another**: `small` follows from `quotient`, called with the same `known`.
- **Time first, prove after**, in a scratch program in the Rust dialect with run-time checks in place of the
  preconditions. It showed that the base case, not the recursion, needed tuning.

## Shortest decimal output (2026-12-27)

- **State the definition over all decimals, and an integer form for the code.** `IsShortest` speaks of
  every `d · 10^g` that rounds to the float; `Chosen` only of the integers in one window. One lemma
  (`chosen-shortest`) joins them, and the code's proofs never see a rational.
- **Count in quarters of the last place**: the ends of the interval, the middle and the narrower side
  of a power of 2 are then all integers.
- **A window needs three facts**: which integers are inside (both ways), and `⌊2x⌋`. The nearest
  multiple, with its ties, follows from those by `omega`.
- **Share the layout, not the proof of it.** `push_digits` returns whether an exponent must follow, and
  the hexadecimal and the decimal text each prove their own exponent.
- **`++` associates to the left in a chain** in clauses and AnTT: `A ++ B ++ C` is `(A ++ B) ++ C`,
  except before `∷`. Write the claim so and use `append_assoc` once, at the end.
- **Another crate's `proofs` can't be cited**, only its contracts, specs and lemmas: a fact that a caller
  needs belongs in an `ensures` (`Natural::decimal_bytes`).
- **`prove!`'s claim is `known.prove`**, the next `known.prove-2`, and in an arm `known.prove-in-Some`. A
  `requires` of the function that was called isn't a fact for later goals: `prove!` it first.
- **Omega proves no equation of `ℤ`**, but `eq_of_parts` with the laws of the two parts turns one into two
  equations of `ℕ`.
- **`mul-le-mul_right` takes its implicits as `{m = } {n = }`**; for a `<`, give it `suc`'s form by
  `omega`.
- **A proved contract says nothing of time.** `Natural`'s decimal text was right, and quadratic at
  large sizes: each power was divided by once, so half the number could reach the base case.
  Timing 3 million bits showed it. Time a size ten times past the largest you care for.
- **Test what a doc comment says.** One said that a `Float` from an `f64` writes Rust's digits. It
  doesn't: `from_f64` keeps the bits that the value needs, so 2^-3 has one bit and writes `0.1`.

## Decimal output with a fixed number of digits (2026-12-27)

- **One floor serves two roundings.** `⌊2x⌋` and whether it is exact determine `x` rounded to the
  nearest, ties to even, and `⌊2x / 10⌋` with its own flag determines `x / 10` rounded: `floor-ten` and
  `half-nearest`. So a digit too many costs a division by 10, not another product, and nothing is
  rounded twice.
- **`10^(N-1) ≥ 2^p` is all that the round trip needs** (`digits-back`): half a unit of the last digit
  is then less than half a unit of the float's last place, or a quarter for a power of 2. The proof of
  reading takes `ReadsBack` alone, so it serves this text and the shortest.
- **Turn a branch's facts into one `prove!` before the next branch.** `rounded_digits` states what holds
  for `c ≢ 10^N` and for `c ≡ 10^N`; the two returns then take a line each.
- **Test where the fast path gives up.** The two fractions around `log₁₀ 2` differ first at 254,370 bits,
  which no random test of ordinary floats would reach.

## Comparing floats with other numbers (2026-12-27)

- **An integer is a float.** `n` of `B` bits is a float of exponent `B` whose significand is `n` shifted to
  the top of its limbs (`whole-aligned`, `whole-value`), so the lemmas on two floats (`exp-lt`, `same-exp`)
  prove its comparison, though the code builds no float.
- **Give the shared arms one lemma on values.** `some-apart`, `some-alike`, `some-zero` and `some-inf` take the
  float, `±v` and the arm's result; naturals and rationals differ only in `v`.
- **`rw p at h` needs `h`'s type in full.** Where it is still being inferred, use `subst` with a motive.
- **`unfolding` can't stand under a `where` helper.** It unfolds what its enclosing definition does.
- **Time the shapes that a random test misses.** The first bench used numbers that fill their top limb, which
  need no shift. A loop that always shifts wastes time there; 17 bits shorter, it is needed. Both now have their path.

## Rounding floats to integers (2026-12-27)

- **An integer of `p` bits near `x` is a float of `min(p, e)` bits.** With `2^(e−1) ≤ |x| < 2^e`, that turns
  one rounding to integers into a rounding that was already proved (`whole-of-rounds`).
- **State a limb function's result as one relation on numbers.** `Spread N b q l rm v c o` holds what
  `round_spread` ensures; `spread-of` moves it along equations, so each branch that calls it is one line.
- **Measure before calling it done.** The first proved version was several times slower than it had to be: it
  cloned, shifted into a second buffer and shifted back into a third. Its contract served the one-pass version.
- **`carry ≡ false` in Exact is a lemma to have** (`exact-no-carry`): it spares `fit_range` its Exact condition.
- **`{:#x}` of Malachite's `Float` leaves out the precision.** Compare by `ComparableFloatRef`, or every hash of
  results with precisions differs for no real reason.
- `ap (λ t. …) omega` needs both ends, `{x = …} {y = …}`. `omega` takes no braces inside parentheses: use a
  typed `let`. A `where` helper takes no `unfolding`.
- `fill(0)` ensures `AreClones`: `all_equal` (`Rattle.core.specs.Traits.Clone`) makes it `≡ replicate …`.

## Floats to `Integer` and `Natural` (2026-12-27)

- **One formula at every exponent.** With `m·2^k = above m k / under k`, rounding is
  `round_div rm (above m k) (under k)`, also below 1, so the proof has no case for small floats.
- **A general ordered field has no floor.** A rounding target for the integers can't be shown to exist over an
  ordered field that needn't be archimedean. Ties of negative numbers are proved from the quotient's parity
  (`tie-parity`, `tie-int-neg`) instead.
- **Only the left shift needs a bound.** `|k| < 2^64` is false for a tiny float whose precision is near `2^64`;
  `positive_part k < 2^64` is true, and enough.
- **Give users lemmas from tests to preconditions.** `finite-allows-int` and the others take `is_finite`,
  `is_sign_negative` or `is_integer` and give `AllowsInt` or `AllowsNat`. The bench is their first user, and it
  showed that one of them asked for a `Valid` that a caller has no way to name.
- **A carry stops the vectorizer.** Making each limb of `limbs_shift::shl` from two input limbs, with no carry
  from one to the next, was 1.6 times faster at 1024 limbs than a 64-bit carry, and 2.9 times faster than the
  128-bit word. The invariant names the carry as `get_or xs (i - 1) 0 / 2 ^ (64 - b)`, and starts at `i = 1`.
- **Plant several bugs at once.** Each function is checked against the others' contracts, not their bodies, so
  one trial can hold one bug in each function: 12 in 3 seconds. Say which error belongs to which function, from
  the theorem at the error's line.
- `no` is a constructor, so it can't be a variable. A tuple can't be given to an argument written `_`.

## Two roundings in one pass (2026-12-27)

- **Decide the bit, then reuse the one-rounding code.** Two roundings give the floor plus 0 or 1. Once that
  bit is known, the writing is a proved rounding in mode Down or Up, so nothing new had to be proved about it.
- **One test for zero, a half and a carry.** For `r` the low `d` bits and `up` the first rounding, `r + up` is
  0, a half or `2^d` just when the bits of `r` below its top one all equal `up` (`round_up_after`).
- **A helper's `requires` can say too much.** `carried` asked for no carry at all in Exact. Here 3.9 rounds up
  to 4 and carries, with an exact second rounding. What it needs is that the result isn't out of range; the
  older callers proved that from what they had.
- **Hash first, then time the shape that the algorithm fears.** All timings but one were good in
  the first version. The exception was a long run of ones between the roundings, 1792 ns at 1024
  limbs, because each step joined two limbs in a `u128`. After one word at `lo` whole limbs compare as they
  are: 187 ns.
- **Loops that share a fact should share its lemmas.** `extends` (a word as asked adds to the bits below) and
  `differs` (one that isn't settles it) answer all goals of both loops in `bits_alike`, at any `t`.
- **A plant that changes a branch's shape is refused for its shape.** Dropping `top == up` from a condition
  removes a field that the proof names. Planting `top != up` shows that the value matters too.

## Ties away from zero (2026-12-27)

- **A new rule for ties is a new target, not a new mode.** `integers-away` has the members of `integers` and
  the rule `0 ≤ a` on a tie between `a` and `b`. `Rounds integers-away Nearest` then says what is meant, and the
  lemmas about any target (`rounds-unique`, `rounds-of-mem`) hold for it unchanged.
- **Prove that an old mode serves, then call the old function.** `ServesAway first v` says that every rounding of
  `v` by `first` is one with ties away from zero. `away_mode` ensures it, and the public functions are calls.
- **The default tactic splits on a value by itself.** It got from `FitsThen` to `FitsAwayThen`, through the cases of
  `to_val`, without an answer. Run the trial before writing such lemmas. When it proves more than expected,
  plant a bug to see that the goals are there.
- **A step's name holds the literals of its test.** Planting `<= 0` for `< 0` renames `if-exponent-lt0`, and the
  refusal says nothing. Rename it in the proof as well, and the refusal is about the value.

## Ties away from zero, rounded once (2026-12-27)

- **Change a target's rule for ties, whatever the target.** `away T` has `T`'s members. `away-between` proves its
  rounding from a floor, a ceiling and the two distances, for both signs, and knows nothing of floats. At a
  precision only the distances are new, and those are the integers' ones times a power of 2.
- **Let the caller pass what the mode can't say.** `Up` or `Down` serves for the rounding, but an overflow has to go
  as in Nearest. Proving that `Down` never overflows would have needed a bound on the result. A separate mode for
  the overflow (`fit`) needed no new lemma, only `fit ≡ Exact → rm ≡ Exact`.
- **Several plants in one run**, if each is in its own function: the errors name the function.

## Fractional parts (2026-12-27)

- **State the part by the integer that it leaves out.** The contract gives a `z` that `x` rounds to toward zero, and
  then speaks of `x − z`. It has no cases, and the code's three (below 1, past the bits, between) are three
  short lemmas that end in one number: `x`, 0, or the low bits (`Leaves` in `float/proofs/Fraction.antt`).
- **Work with `N / D` in the field, not with the rationals.** `x · D = N` gives `(x − ⌊N/D⌋) · D = N mod D` by the ring
  solver, and `eq-cancel` drops the `D`. No rational was subtracted.
- **A contract that holds for every `w` saves the exponents.** `low_parts` rounds an integer times `2^w`, for all
  `w`. The caller picks `w = e − width` when it proves, and the code never computes it.
- **Read the word's case into one helper.** `low_word` answers the remainder if it is sure to fit in two words. Its
  own proof is short, and the function that uses it had no goal left for that branch.
- **In place isn't always faster.** The by-value form first cut and shifted the old limbs: 562 ns at 1024 limbs,
  against 230 for a new buffer of half the size and a free. Time both before proving the second one.
- **`some` in a pattern is `Option`'s constructor.** As the name of a hypothesis it is refused.

## Fused multiply and add (2026-12-28)

- **Widen the callee before writing a second one.** The product's exponent and width pass a float's, so `add_finite`
  took exponents up to `2^40` and `u128` precisions. The proofs needed small changes, and the times of plain addition
  didn't move (`benches/float_ops`, before and after).
- **An argument that a branch never reads can go into the `ensures`.** The far branch of addition uses only the smaller
  operand's sign and a bound on its exponent. `add_far` promises its rounding for every `c` far enough below, so
  the caller needs no product, only a `prove!` that one exists. 256 limbs went from 16.7 µs to 70 ns.
- **Moving a branch out renames the steps that stay.** `prove-then-g0-le64-2` became `prove-then-g0-le64`, and
  `if-add-then-wb-lc` became `if-add`. The answers moved by a script, from a copy of the file, in four runs.
- **A sum that loses bits can be made odd.** `sum_two_words` sets the low bit of the floor when anything was dropped, and
  every rounding to 64 bits or fewer comes out as from the exact sum. One lemma covers sum, difference and carry.
- **`omega` that broke off is no refusal.** One planted bug only made `omega` run out of steps. With `omega only` and the
  same two facts, it gave numbers that break the goal. Read the message before counting a plant as refused.
- A tuple of proofs needs a typed `let`. A list written twice in calls of `omega` is shorter than its type.

## Sums of two products (2026-12-28)

- **Four operands needed no case table.** A special product is itself a float, with the sign of its zero, so
  `x·y + z·w` with one special product is `add_mul`. What was left is that signs of zeros and sums commute.
- **Swap the operands, not the proof.** The product with the larger exponent goes first. The second arm's proof is the
  first's with the names swapped and `add_comm` at the end.
- **In `rw v.value-is (subst (λ v. …))` the `λ` hides the arm.** The refusal says that `ℝ` has no field.
- **An `if` whose value is a tuple** has `value-field-0` only when the code takes the tuple apart by `let`. Returned
  directly, it has `value`, and each arm's `value-is` is the whole tuple.

## Neighbours, powers of 2, and the larger of two (2026-12-28)

- **Prove what the formula means, not only that the code computes it.** `away` and `toward` are case tables. The `ensures`
  also says that no float of the precision lies between `x` and the result, and that proof found every case.
- **The mirror image needs one lemma.** `decrement` is `increment` between two negations. With `value_cmp (−x) (−y)`
  equal to `value_cmp y x`, "greatest below" follows from "least above".
- **Match on `&mut self` to work in place.** Taking the float out with `mem::replace` and putting it back cost more than the
  step itself: `increment` went from 13 to 5 ns. The invariant has to hold again where the borrow ends.
- **A carry that leaves zeros needs no new buffer.** Adding with a limb pushed for the carry, then building `2^(w − 1)`, cost
  two allocations. `add_in_width` sets the top bit of the zeros, and `sub_in_width` that of the borrowed number.
- **A field's bound is known only if the pattern binds the field.** `get_min_prec` needs `precision < 2^64`, so its pattern has
  `precision: _precision`, and the fact is `ranges-_precision._precision`.

## Binary splitting (2026-12-28)

- **One lemma for every series.** `range` adds one term at the end, `join` is associative, so any split of a range is right
  (`range-join`). `omega` proves the associativity by multiplying out. A new series needs only its terms.
- **Look for a better series before proving one.** The three `atanh` series were proved first. A paper of 2025 had a single
  series that is faster at every size, and the proofs were written again.
- **Don't let a bound on machine words become a bound on the precision.** With `(2n + 1) · q < 2^64` as a precondition the
  engine would have stopped at sums that some machine can hold. A second path that multiplies by each factor alone took it away.

## The series of `ln 2` (2026-12-28)

- **Give the antiderivative, not the integral.** The paper sums over two indices to infinity. Over the constructive reals each
  limit is a proof. A polynomial defined by recursion, its derivative (`Deriv`) and its value at 1 gave the same identity with
  only `ring`, and the rest of the series came with it.
- **Test the recursion on exact fractions first.** The coefficients come from comparing powers of `y` by hand. Twenty lines
  of Python checked them for seven `n`, and AnTT then accepted them the first time.
- **Compare logarithms by one monotone function.** `exp (− sum) · ((3 + y) / (3 − y))²` needs no derivative of `log`.
  For `1 / (3 − y)`, `inv_from` is total and `Deriv-inv` is its derivative.
- **Proofs over the reals go faster outside the build.** A small AnTT project that mounts `native`, `std` and `reals` checks
  a file in under a second. `Prim`-only specs can be copied in.
- **Name a quotient and give its equation.** `1 / (2n + 1)` and `1 / (3 − y)` are variables for the solver, with
  `multiple e (of_≡ equation)`, where `e` is what the equation has to be multiplied by.

## Why a retry loop ends (2026-12-28)

- **Prove the general theorem, not the constant.** `exp q` is apart from every rational for a rational `q ≠ 0`
  (`exp-rat_apart`), which gives `ln r` for `r ≠ 1` in ten lines and `ln 2` in one. A proof for `ln 2` alone would be no shorter.
- **A positive quantity replaces "not both 0".** The library's proof for the cosine has to show that two integers in a row aren't
  both 0. With `exp x − exp (− x)` every integral is positive, so its whole number is too, and that step falls away.
- **Being different isn't enough.** The loop needs a distance (`#`, not `≢`). `settles` turns apartness from the points of a
  grid into a `δ` within which every number is in the same cell.
- **`∥ (n : ℕ) × P n ∥₁` gives a number when `P` is a test.** The first `n` that passes is unique, so `∥∥₁_elim` applies
  (`least`). That number is the loop's measure.
- **`unfold … in e` needs all of `e`'s implicits.** Where they come from the goal, state the unfolded fact as a lemma.

## The retry loop of `ln 2` (2026-12-28)

- **Write the code's number as a function in the specs.** `ln_2_approx w` is the integer that the code computes, cut and all.
  The code is proved equal to it, the error bound is about it, and the loop's measure can speak of tries not yet made.
- **Compute the top bits, then round those.** All numbers in a cell of `p + 1` bits round alike, so the real number, the
  integer and the middle of the cell never have to be compared. `round_cell` needs only the cell.
- **Make guard bits few to test a retry.** With 63 guard bits a second try has a chance of about `2^−61`, so no test meets one.
  With 64 changed to 2 in the code, the spec and the proof, the first try never passes, the proofs still hold, and the
  hash is the same. That run is the only one that has exercised the retry.
- **A helper on `known` works for one goal's record.** Each goal has its own type of facts. State the lemma about plain
  numbers, and pass it the fields.
- **`return` early instead of `a && b`.** The facts of the second test are then in reach by name, without a split.

## The map behind Chudnovsky's series (2026-12-28)

- **Check a polynomial identity at many small numbers.** The kernel charges a product by the limbs of both factors. Lists of
  coefficients and one huge number both met the step limit at degree 489; 490 numbers of about 1,500 bits take 0.2 s.
  `zero_of_degree` turns the zeros into an identity.
- **Move the variable until all coefficients are positive.** With `x` counted from 1702, just below the curve's root, the
  polynomial and its derivatives are lists of ℕ, and that they are positive to the right needs no proof.
- **Find the constants numerically first.** The 82 coefficients came from 1,600 digits of a product over the points of order 163,
  rounded. The identity proves them, so how they were found doesn't matter.
- **Bound degrees by lemmas with the degrees as arguments.** `of_product 81 80 161 omega p q` leaves `f` and `g` to be read off the goal.
  A script wrote those terms from the formulas.

## Integrals up to infinity, without them (2026-12-28)

- **Fold the far half onto the near one.** `s ↦ h / s` maps `1/√(s⁴ + p s² + h²)` to itself, so the integral up to infinity is twice the
  one up to `√h`. For the second kind the fold leaves `√q / s`, and its divergence is an equation (`second-fold`), not a limit.
- **To show that two numbers are equal, bound `|c| s`.** `vanishes_far` takes `|c| s ≤ C` for all large `s`, and `vanishes_near` takes
  `|c| ≤ C s` for all small `s`. With them no limit is ever named.
- **Same derivative, so a constant difference**, on `[a, b]` with `a > 0` (`constant_on`). The value of the constant comes from
  `vanishes_near`, so nothing has to be differentiable at 0, where `√(φ − R)` isn't known to be.
- **State a change of variable without quotients.** `S · √(q′ S) = φ′ · s · √(q s)` follows from squares, as both sides are positive. Each `1/y`
  is a variable `j` with `y · j ≡ 𝟙`, and `lin` takes `multiple e (of_≡ …)`.
- **Asymptotics by lists of coefficients.** `|163 N − x N′| ≤ 10⁸ ψ²` for all `x ≥ 0` says that the leading terms cancel, and it is
  two comparisons of lists of ℕ (`below`), by `refl`. Products of lists of 82 and 163 numbers are well within the step limit.
- **A name for each constant.** `r`, `p`, `h` and the bounds are shut definitions, so terms stay small. A lemma opens only what it needs.
- **`_` for an argument that nothing uses is never solved.** Drop the binder.
- **To test a statement, plant the error everywhere.** An error in one definition often clashes only with text repeated in the
  proof. Changed consistently, it is refused by the arithmetic itself, or it isn't an error.

## Legendre's relation (2026-12-28)

- **A derivative under the integral sign is one inequality.** A `Deriv` record of the integrand's outer function has a bound of the
  remainder that serves all points. Integrated, it is the remainder of the integral (`K₀-deriv`), so no limits are exchanged.
- **One lemma for all integrals from 0 to 1.** `gauge` compares a combination of three integrals with a function whose derivative is known,
  up to an error `B`. With `B = 0` it is an equation (`balance`). It gives the recurrences, the bounds, and that equal integrands have equal integrals.
- **Multiply a differential equation out.** `2(1 − c²) a′ = c a + e` needs no quotient, and it holds at `c = 1` too.
- **Make a parameter total by `max`.** With `max (κ − 1) c` for `c`, the integrand is defined and positive for each `c`, so functions of `c`
  need no proof as an argument. That the result doesn't depend on `κ` is a lemma (`a-same`).
- **Bound a logarithm by a rational function.** `∫ s/(s + 1 − v)` is a logarithm. The integrand is at most `t + 4t²/(t + 1 − v)²` for `s = t²`, by two cases,
  and the integral of that is at most `5t`. A power of the small parameter (`2κ = t⁴`) keeps square roots out.
- **`∫₀¹ 2/(1 + v²) = π/2` by `v = sin θ / (1 + cos θ)`.** The denominator is at least 1 from 0 to `π/2`, and only the values at the ends are needed, so
  neither `π/4` nor `atan` comes in.

## The periods by Chudnovsky's series (2026-12-28)

- **Compare with the partial sum, not with the series.** A partial sum satisfies the differential equation up to one term, which is known. So a bound
  for solutions of the equation gives the identity and its remainder in one theorem, and no convergence, no derivative of a series and no
  exchange of limits comes in. The code needs that theorem and not the identity.
- **Products in place of a formula for squares.** `a`, `b = a + e` have a linear system, so `a²`, `ab`, `b²` have one too. What the first two equations make
  of the sum gives the other two combinations, and the third equation is the recursion of the coefficients. Clausen's formula isn't needed.
- **Choose the basis that is 0 at the singular point.** With `b = a + e` for `e`, the factor `1 − c` cancels, and each equation divided by `1 − c` is
  bounded. In the basis `a`, `e` it is not.
- **A short interval makes uniqueness easy.** If a bound `M` gives the bound `(2 M + W) τ` and `τ ≤ 1/100`, then `2 W τ` is a bound: halve
  `M` again and again (`contracted`). Any first bound will do, and a uniformly continuous function has one.
- **Equations that say nothing at an endpoint.** `(1 − t²) u′ = …` gives `u′` only for `t < 1`. `fall` bounds a function by its derivative on `t < 1`,
  with the derivative at 1 used only to get close to it.
- **Compute the multipliers, don't search for them.** With `i² g = 1` for a polynomial `g`, an identity holds if it does after each power of `i` is raised to
  the highest one by factors `i² g`. That also gives the multiplier of the equation as an exact polynomial. The three identities of `PeriodSeries.antt`
  were written by a script in this way, and the checker takes a fraction of a second for them.

## Chudnovsky's formula (2026-12-28)

- **Keep a sharp bound beside a tidy one.** `Ω-series` drops a factor `h ≈ 2554` to read well, and the last step needs it back, so it uses `first`,
  the same bound before that step.
- **Coefficients from a root of a cubic.** `163 p h² / K − (326 r + 790876)` is the rational `163 · 13591409 / 53360` because the difference is a multiple
  of the cubic that `r` satisfies. `lin` proves it with the quotient as multiplier. Find the constant numerically first.
- **`(6k)!` by six steps of the recursion.** `omega` proves `6 · suc k ≡ suc⁶ (6 · k)`, and `F-three` twice unfolds the factorial. The rest is one polynomial identity.

## The code for `π` (2026-12-28)

- **Take an alternating series in pairs.** The splitting's specs are about natural numbers. A pair of terms is one positive term, so the general
  `range` and `join` serve both series. Pairs that begin at the second term have no special case for index 0, in the code or in the proofs.
- **State a left-out factor in the contract, not in the spec.** The code leaves `2^33` a pair out of `Q`. Its contract is about `with_twos count result`,
  and the spec's series is the plain one.
- **Bound the quotient with the cut as a number.** `PiDigits.antt` has one lemma for each bound, with `e` for what a cut takes off in units of `2^c`: 0 if
  nothing was cut, else 1. So there is one case, and `lin` needs only the products `e w c` and `d c`, each compared once.
- **A finite check below an induction.** `(2n + 1)³ · 2^(94 n) ≤ 4096 · D^(2n)` has an induction step only from `n = 20` on. A `Bool` function tests the
  numbers below, `refl` evaluates it, and `one-below` reads one number off.
- **An integer root for a spec.** A spec can't name a program's `floor_sqrt`. `floor_root` counts up while the square fits, never runs, and `floor_root-unique` says
  that whatever satisfies the contract is that number.
- **If `lin` refuses, look for a missing sign.** `upper` failed for want of `0 ≤ c d`, which followed from `0 ≤ b`, a hypothesis that hadn't been passed.

## Taylor series in fixed point (2026-12-29)

- **Round everything down.** All terms are positive, so the integer is never above the truth, and only one side needs an error count.
- **Count the error in final units.** A block that leaves out `c` bits has large errors in its own units, but it is multiplied by `tᵇ` in the end, and
  `2^c tᵇ ≤ 1`. The invariant is about `a · 2^c · tᵇ` against `d · W · P`, so each step loses a constant (3, 1 and 10), whatever is left out.
- **Multiply the divisor out.** `a / d` never appears: both sides carry `d`, and a division step cancels it with `mul_cancel`.
- **Bound the state by itself too.** The product with `tᵐ` also needs `a · 2^c ≤ 3 d W`. That doesn't follow from the bound with `tᵇ`, since `t` may be 0.
- **Separate the three kinds of work.** First inequalities on real variables only (`term-low`, `descend-low`, …), each one call of `lin` with the products it
  needs; then the block numbers in ℕ; then the step, which passes one to the other. Hardly any call then needed a second try.
- **A series summed from the front.** `tail k j` is the `j` terms from `k` on, divided by what came before. Horner's rule goes by its definition, and `front` ties it
  to the library's `partial`, which adds at the back, by an induction with `k` left free.
- **A planted error has to be planted in the proof as well.** With only the spec changed, most were refused because the text of a lemma no longer matched.

## Tables of constants (2026-12-29)

- **Let the checker compute the table.** `agrees … table ≡ true` by `refl` runs the series' own specification once for each row and multiplies up from there. 6,912 words
  with 2,304-bit arithmetic take about a second, far from the step limit. A change of one bit in any row is refused, so where the digits came from doesn't matter.
- **Naming a constant's value.** A `static` array `NAME` of module `m` is `m-NAME-value` of `Rattle.CRATE.crate.contracts`, in proofs, not in specs, and it takes a level:
  `m-NAME-value {𝓁}`. So the contract speaks of what the entries should be (`ExpTable.entry`), and only the proof mentions the array. Lemmas about it need their
  `{𝓁}` written wherever they are used.
- **Relative errors go through products by themselves.** For powers, `a ≤ (W + 2i) Eⁱ` and `W Eⁱ ≤ a + K i Eⁱ` are kept by the induction; an error without the `Eⁱ` is not.
- **One lemma for a product of two numbers that are near** (`near-product`), with the errors as numerals: the checker then adds up the budget (7 and 15, 31 and 66, 127 and
  `14 n + …`) itself, and the last step only compares it with round numbers.
- **`lin` with nine variables needs its products listed**, and nothing else: write the chain of inequalities on paper, and each step names one product.
- **Measure before proving two of a thing.** The smaller table with larger digits looked better in the prototype and made no difference here, which halved the proof.

## Halvings, a root and squarings (2026-12-29)

- **Keep `sinh` and `cosh` doubled**, as `exp y − exp (− y)` and `exp y + exp (− y)`: no halves appear, and `exp y · exp (− y) = 1` is all that the root needs.
- **A root is compared by its squares** (`≤_of_squares`), with the error put inside the square: `2 c ≤ W K + 1` from `4 c² ≤ (W K + 1)²`. The upper bound uses
  `cosh ≥ sinh`, the lower one `⌊√(W² + h²)⌋ + 1 ≥ h`.
- **Guess the invariant of the squarings with its lower-order term.** `e ≤ (W + 2ⁱ⁺¹) P` is not kept, because of `α² / W`; `e ≤ (W + 2ⁱ⁺¹ − 1) P` is, since the 1 is
  doubled and pays for it. The same for the other side with `− 2`.
- **An inequality with subtraction is best stated by moving terms over** (`e + P ≤ (W + 2 M) P`), so that every variable stays nonnegative and `lin` needs fewer hints.
- **If `lin` refuses a chain that is right on paper**, a square is usually missing: here `P²` and `(M P)²`, to absorb what is left over.
- **A sum is Lipschitz in its variable** (`tail-slope`): rounding `y²` costs one unit, by an induction with the coefficient `k + 1 ≤ f(k)`. This avoids square roots of the
  rounded variable.
- **Counting terms with fuel.** The definition recurs on fuel, the loop's invariant names the fuel left (`goal + 1 − k`), and `goal ≤ bits + fuel` shows that it lasts.

## Bit-burst binary splitting (2026-12-29)

- **Say what a sum is before what is cut from it.** `T / Q` is a partial sum of `exp z − 1` exactly (`sum`), by induction on the number of terms. The cut numerator is then
  compared with `T` in whole numbers (`cut-near`), and only its last line is about reals.
- **A cut that does nothing needs its own lemma.** On the right, `c = d − h e` bits are left out, and the error shrinks by `a^h ≤ 2^(h e)` only while `c > 0`. For
  `c = 0` the bound isn't enough, but the numerator is exact (`exact`). The same split settles `2^(w − q n)`: one of the two shifts is always by 0.
- **A crude bound over a factorial is enough.** The cut costs up to `2 n` in the numerator, and the divisor holds `n!`, so it is worth 2 units.
- **Fuel in a definition by halves**: the code's calls give it `n − h`, the definition has `n − 1`. One lemma says that any fuel from `n` on gives the same (`same`).
- **The errors of the rounds are linear in their number**, 4 and 24 units each: the growth by `exp z ≤ 1 + 2^(-15)` is paid by the slack in those numbers, as long as
  the rounds are at most 56, the fuel.
- **Make the squarings' lemma take its starting error** (`squared-near`): both methods now share it. Its lower half needs no bound on the size, only `(e − W P)² ≥ 0`.
- **Facts of a definition that two proofs need belong beside it** in `specs/`: `float/lemmas` can't see `natural/proofs`.

## The reduction of `exp` (2026-12-29)

- **Choose `k` once, from `x` alone.** The retry loop needs tries that come close to *one* number. If `k` came from the working precision, `r` could differ between tries.
- **A relative error is the invariant for squarings of numbers above 1** (`Close y c w e`): `c` becomes `2 c + 1`, on both sides, whatever the size of `y`. The 1 is the
  shift, and `y ≥ 1` pays for it: that is why the bits of `k` are taken so that `x / 2ⁱ − ⌊k / 2ⁱ⌋ ln 2` is never negative. No bound from above is needed until the end.
- **A reciprocal keeps the same form**: `c` becomes `2 c + 1` again. It needs `2 c ≤ 2^w` and nothing about sizes.
- **Hide a large constant behind a variable.** `times-near` is about any `N` near `2^32832 · ln 2`, so that no step of it tries to compute the stored number.
- **A stored constant costs little if the spec's own function computes it.** `value LN_2 ≡ ln_2_approx 32832` is `refl`, and the whole file still checks in under 4 s; no second definition of `ln 2` is needed.
- **Some "requires" of code follow only from the reals**: that the reduced number is below 1, and that the divisor isn't 0. Prove the error bound first and derive them.
- **A small function that picks the method should promise the ranges** where each method works, not only its value: then the calls' `requires` close by themselves.

## The function `exp` (2026-12-29)

- **A result out of range still needs its rounding to exist.** `FitsVal` asks for the correct rounding with an unbounded exponent, which for `|x| ≥ 2^30` nobody can compute. But
  `exp x` is apart from every rational number, so its binade and its cell are found by an induction that only the proof runs (`binade`, `cell-of` in `lemmas/Cells.antt`), and
  the middle of the cell is a rational number that rounds alike (`cell-rounds`). The same lemmas will serve any function that overflows.
- **Keep the exponent a variable in such a proof.** `overflows` takes `k` with `max_exponent ≤ k` and `whole k ≤ x`; nothing then tries to write out `2^(2^30)`.
- **`2^k ≤ exp k` is just too weak for the underflow**, by a factor of 4 at `−2^30`. `2^(5 j) ≤ exp (4 j)`, from `(5/4)^16 > 32`, has room to spare.
- **An error bound that holds only up to some length** (`w ≤ 2^55`) doesn't fit `some_try`, which wants every length. Above it the proof uses an ideal approximation, again from
  `cell`, and the loop's invariant says that each try so far was below the bound (`Failed` in `lemmas/TriesNear.antt`; it was `ExpMissed` until 2026-12-30). So the loop ends for a reason in the numbers, not because of the limit on tries.
- **A measure may not see the function's `requires`.** The number of tries (`exp_tries`, `ln_tries`, `fall_tries`) decides them itself and is 0 where they fail; `tries-left` is stated under them.
- **`omega` proves `≤` and `<` between integers, but not `≡`, nor bounds under `+ℤ` unless given the parts.** `grind` does all of them, with the equation's ends written out (`{x = …} {y = …}`).

## The AGM and its series (2026-12-29)

- **A limit defined for every input.** `agm a b` is `lim` of the arithmetic means from `max a 0` and `max b 0`, whose Cauchy proof needs both nonnegative; the
  lemmas then rewrite `max a 0` away (`agm-limit`). Cauchy-ness came from the means staying between those of any earlier step (`inside`, by `pair-add`) and the gap
  halving (`gap-halves`), with `part` and `Converges-^ ½` for the `N`.
- **Recur on the first step, not the last.** `pair a b (suc n) = pair (½(a + b)) (√(a b)) n` makes "a step leaves the AGM unchanged" a shift of the sequence, and lets
  each induction generalise over the operands.
- **Monotone and homogeneous is all the error analysis needs** (`agm-relative`): operands below the exact ones by a relative `δ` give a mean below by `δ` at most.
- **A series' error without integrals.** For `G(t²) = agm (1 + t) (1 − t)` the step `t ↦ v = (1 − k)/(1 + k)`, `k = √(1 − t²)`, gives `(1 + v) G(t²) = G(v²)` from the
  AGM's step and homogeneity alone. The error of the truncated series then moves from `t` to `v ≈ t²/4`, plus a defect that is a rational function of `v`. Three steps
  take a crude bound (`|E| ≤ t²`) to `O(t^16)`. The standard route (Gauss's theorem, termwise integration of `K`) would have been several times longer.
- **Polynomial identities as lists the checker computes**: the defect times `2^22 (1 + v)^14` is `A − B` for lists of naturals, with `below B A` and
  `below A (B + v⁸ R)` by `refl`. Substituting `y (1 + v)² = 4v` into `Q(y)` is one lemma by Horner's rule (`real-hom`), so no identity in two variables is ever
  normalised. The lists from `ChudnovskyGrowth` had to become `unfoldable pub` to compute in another module.
- **A numeric bound on a polynomial without rationals**: Horner's rule rounding up, `hb (a ∷ r) = a + ⌈hb r / 64⌉`, bounds it on `[0, 1/64]` (`real-hb`), and the checker
  computes `hb R`.
- **`lin` took every power fact at once**: the last bound (`total`) is one call with five hypotheses of degree 8 and 16, which `^_mono` gave; the constants are
  rationals like `(1089/4096)^8` and cost nothing.
- **`½_nonneg`, `½-pos` and `max-eq_left` take the field explicitly** (`½_nonneg ℝ`), unlike most lemmas of `FieldLaws`.

## The AGM as a function (2026-12-29)

- **One unit spare in the test removes the need for apartness.** Asked for 16,385 units on each side when the error is 16,384,
  `cell` finds a cell only if the number is strictly inside it (`strict-inside`), so the cell's proof needs nothing about the AGM;
  apartness is needed only for the loop to end. `exp` asked for exactly its error and needed `exp-rat_apart` to rule out a number
  on a boundary.
- **Make the shift depend on the input only.** `agm_fixed`'s `q` comes from the far-apart steps, whose exponents follow `d` alone
  (`far-same`), so every try approximates the same number and the cell's exponent is the same in every try (`agm_fixed-shift`).
- **A measure can decide what it isn't told.** The measure is a function of the loop's state and gets no hypothesis such as apartness. The first version took the easy way out, `51 − tries` from the
  cap of 50 tries, which is a proof that the program gives up. Now `mean_tries` decides whether the operands are positive and different, and in that case calls the theorem itself. The goal
  `attempt-smaller` does get the hypothesis of `total_if`, which rules out the other cases (`lemmas/AgmTries.antt`, 2026-12-31).
- **A larger margin fails too.** `Failed` has one bound for both sides, the AGM's tests have 16,385 below and 16,385 or 16,449 above. A try that fails with those also fails with `2^34`, so the
  lemmas for `ln` served as they are.
- **Split a lemma at the test.** What a try has whether it settles or not (`agm-near`, `ratio-near`) used to be inside the proof for a try that settles. Both uses now start from it.
- **Split the finite case into its own function.** With the special values and the comparison of two finite operands in one
  body, the tactic left nine goals across nested matches; with `agm_finite` apart, it proved every call's precondition, and the
  special values came to one `elim` per match with `refl` lemmas such as `mean (infinity s) nan ≡ none` for the arms that don't fix
  a sign.
- **A known record is one type per goal.** A helper that takes the facts at `round_cell`'s precondition can't take those at the
  return, which has more; state the core with explicit arguments (`settles`) and give each goal a short wrapper.

## Schneider's theorem, and a large AnTT proof in a crate (2026-12-29)

- **A long proof can be written outside Bazel and moved in.** `float/lemmas/Schneider/` was written as a plain AnTT project
  (`antt-project.json` with `reals`, `native`, `std` mounted), where `antt check --allow-holes FILE` answers in a second, and
  copied into `lemmas/Schneider/` with `from PROJECT.X` rewritten to `from Rattle.float.specs.Lemmas.Schneider.X`. `lemmas/` may
  have folders: `lemmas/Schneider.antt` lists the children with `pub mod`, and `specs/Lemmas.antt` lists `Schneider`.
- **Check the mounts before relying on a library.** A Rattle crate sees `std`, `native`, `text`, `reals`, `reals_classical` and
  `collections` (`rattle/antt/BUILD.bazel`), not `solver`. The proof used `solver`'s `ring` and `ideal` in 116 places, some over
  the ring of sequences `ℕ → R`, which `reals.Solver` can't do, so the 19 files that it needs were copied into the code-less
  crate `//solver` (`docs/PROVENANCE.md`). The scratch project should have mounted only what a crate has.
- **`ideal` finds the cofactors.** `ideal (given R & h & k) (reify atoms) found tt` proves an equation from equations with no
  multipliers written; with `reals.Solver` each multiple has to be supplied (`multiple (var i) (of_≡ h)`). Keep the two solvers
  in different files: their names clash.
- **A build of 11,000 more lines of lemmas costs seconds.** `bazel build //float` took 28 s after the move with a warm cache,
  and a planted false lemma in `Schneider/Wit.antt` and a hole in `proofs/Agm.antt` each made it exit 1.
- **Don't guess how long a proof takes.** This one was first put at months; it took about five hours of agent time, the
  last nine files in 25 minutes. Most files were accepted on the first or second check.
- **A `total_if` hypothesis of a callee is a goal `-ends` at the call.** With `agm_finite` at `total_if { ⊤ }`, its two calls of
  `agm_rounded` ask for `Apart (positive_mean …)`, which `mean-apart` gives from the two `Aligned` facts and the comparison.

## Functions with a rational operand (2026-12-30)

- **One core with a free scale.** `add_scaled` rounds `(±m · 2^u ± n / d) · 2^v`. The sum of a float and a rational is its case
  `v = 0`, and `x ± y·q` and `x·y ± z·q` take the scale of the rational's product, so the fused functions needed only an
  equation of exact values (`lemmas/FusedRational.antt`) and no new error analysis. The proof of the unscaled sum carried over by
  one lemma (`scaled`) applied to its last equation.
- **Compare a fraction with a power of 2 in a helper.** `n >= &(d << k)` written in line puts `partial_cmp`'s whole match into the
  facts of every later goal; as a call of `at_least` it is one equation.
- **`x == Some(Ordering::Equal)`** has no short contract either: a `match` in a small total function (`is_equal`) does.
- **`signed_fraction s n d` is not `n // d`** by `refl`, for no value of `s`: use `sf-signed`, and `sf-zero` for a zero numerator.
- **Take a rational's leading bits once for each try, by one division.** The binades of the operands of the AGM are found before
  the loop, so the exponents' gap is the same in each try and `agm_fixed-shift` applies as for floats.
- **A proof by text substitution.** The 70 forms and 58 trait answers of the fused functions were written from those of `add_mul`
  and `mul_add_mul` by replacing one operand's type and the specs' names; all were accepted unread by the default tactic or by the
  same lemma name in the new module.

## The natural logarithm (2026-12-30)

- **State error bounds, not integer specs.** `ln_reduced` and `ln_by_exp` promise `Near (abs_ln …) (2^33) (2^33) v result` and nothing of
  how the number was made. Three ways of computing it (by `exp`, by the series alone, with `ln 2` apart) then meet in one contract, and
  the loop doesn't know which one ran. An integer spec would have had to repeat each branch.
- **A retry loop ends without knowing its result as a function.** The older `Tries.antt` takes the tries' numbers from a spec; the invariant of
  `ln_loop` says only that *for each earlier try there was some number* near the real value that didn't settle (`Failed` in
  `TriesNear.antt`). Since the value is apart from every rational, only so many can fail, whatever they were.
- **The sign of the result**: `cell-rounds-neg` (`float_core/lemmas/CellBelow.antt`) rounds `−x` from a cell of `x`, by
  duality of the modes; `round_signed_cell` in `ziv.rt` uses it. Work with `|ln x|` everywhere else.
- **`x` next to 1** needs `v = w + lift` bits, for `|ln x| ≈ 2^(−lift)`; far from 1, `v = w − drop`. One scale `2^(lift − drop)` puts `|ln x|`
  between 1/8 and 16, and one lemma (`rescaled`) moves the bound over.
- **Parameters used only in contracts**, such as `u` of `ln_loop`, are not in a loop's state: an invariant reads them as `now.args.u`.
- **In `lin`, `multiple` is for equations.** Inequalities go in as they are, or as products `h ✕ k`, and `lin` finds their factors.
- **A pattern named `some`** is the constructor of `Option` if that is imported, and the message speaks of the matched type. Name a
  hypothesis otherwise.
- **`integer_le` of a clause** is `leb_ℤ` of `RattleIntegers.Integer`. It doesn't compute on `pos k` for a variable `k`; prove `integer_le (pos 0) (pos k) ≡ true` by `grind` and
  rewrite with it.

## `ln (1 + x)` and `exp x − 1` (2026-12-30)

- **The end of a try is one function.** `settle` (`float/src/ziv.rt`) takes the approximation, its scale and the sign, and gives the rounded result or `None`. Its contract
  speaks of any real `L` with `Approached L t w x`: `L` is apart from the rationals, `2^t L` is from 1/8 to 16, and `x` is within `2^34` units. A new function has to prove
  those three facts and nothing about cells. `exp`'s own loop has moved to real error bounds too, and `Tries.antt`, which took the tries' numbers from an integer spec, is gone.
- **Results next to an operand are one function too**, `round_next_to`: from `NextTo below a y` (`y` is `a`, and off it by at most `2 a²` on a known side) and the lengths it finds
  the cell of `y`. `exp`, `ln`, and later `sin`, `tan` and their inverses meet that condition.
- **One function for `± n / 2^f` and `± n / d`.** `exp_less_one` takes a flag, and its contracts speak of `bottom dyadic f d`. Floats and rationals then share the loop, the sizes and the
  proof of its end; only the cut of the argument has two cases.
- **Cancellation needs no lemma of its own.** The try gets `lift` more bits and the bound is stated for `2^lift · (exp x − 1)`; `rescaled` moves it over. That the exponential's leading bits
  cancel shows up only in `fall-sizes`.
- **Saturating subtraction keeps an error bound** if the true value isn't negative (`less-near`), so the code needs no check and the proof no case for a try that comes out below 0.
- **Squaring numbers below 1/8 doesn't lose bits**: an error of `2^33` units stays one of `2^33` (`square-near`), so the invariant of a loop of squarings is the same bound throughout.
- **Leave a unit for strictness.** `exp(−q) ≤ 2^(−q)` is what the library gives, and a cell wants `<`. Asking for `q ≥ p + 2` where `p + 1` would do costs the code nothing.
- **Look before writing a file.** `lemmas/Beside.antt` was the name of an existing module; a new one written over it broke the sums of rationals until the old one was restored from git.
- **Facts from a branch go into helpers as data.** `known` of one step isn't `known` of another, so a helper takes the numbers and a sum type of what each branch knows (`bottom-bits`, `halved`).

## Logarithms and powers with bases 2 and 10 (2026-12-30)

- **Apartness carries over through the inverse function.** `b^q` for a `q` that isn't whole is apart from every rational `r > 0` because `q` is apart from `log_b r`: that is either whole
  (`power-log`), and two different rationals are apart, or apart from every rational (`log-apart`, from unique factorization). `exp` is strictly increasing, so the gap survives. No
  transcendence is used.
- **Find the exact cases before the loop, and prove that there are no others.** The loop of `log_b` runs only if `whole_log` found none, that of `b^x` only if `x` isn't whole. Its `requires` says
  so, and its measure decides it again (`tries-if`), since a measure doesn't see `requires`.
- **`Near` survives a try without apartness.** For whole exponents a number that settles is still strictly inside its cell, if the margins of `settled` are larger than the error bound
  (`inside-strictly`: error `2^31`, margins `2^32`). Apartness is needed only for the end of the loop. Use that rather than two versions of a try.
- **Rational results that are out of range** need no cell: `rounds-div` shows that the rounded float exists, for any exponent, and the overflow depends on its exponent only (`ratio-over`,
  `ratio-under`). In `Exact` they contradict what the caller promised (`ratio-not-exact`).
- **Look for a proved function before writing one.** Long whole powers of 10 needed truncated repeated squaring with an error bound. `round_natural`, which reads decimal numbers, has it:
  `10^q` is the number with the digit 1. That took one lemma (`ten-power`).
- **A trait's level goes before its types**: `PowerOf2<level l, P>`. A claim of `Type 0` in a trait whose claims are of `Type 1` is wrapped in `Lift {0, 1}` of `std.Logic`, and the default tactic
  still proves it.
- **`given (algebra ℝ) 0`** doesn't work: a closed inequality of reals takes one unused variable.
- **`yes` and `no` can't be variables** in a pattern, and `ap (λ s. cond s _ _)` doesn't find the branches: state `chosen` and `other` once, with the branches as arguments.

## Logarithms with any whole base, and `b^x − 1` (2026-12-30)

- **Look at the timings of whole and short operands, not only of random ones.** The first `10^x − 1` was correct and proved, and took one try with an exponential where `5^x` is longer than the
  precision: 120 µs at 4096 bits, where `10^x` takes 2. The table of whole exponents showed it. The better version has less code and fewer lemmas.
- **Two numbers in one cell are rounded alike** (`same-cell`, from `cell-rounds`): a result for one is a result for the other, in every mode, and the function that found it need not be opened.
  `10^t` and `10^t − 1` are both strictly between two multiples of `2^(t + 1)`, because `5^t` is odd. No bound on the length of the cell's number is needed, only `2^p ≤ c`, so any handy cell will
  do.
- **Take a base apart first.** With the base as `g^e`, `g` no power (`Based`), the logarithm is rational just if `x = g^k`, for all bases at once, and the one test serves 2, 10, 4, 36 and
  `2^64 − 1`. Testing powers of the base itself misses `log_4 8 = 3/2`.
- **An unknown exponent may be read off a short approximation** (`rounded-log`): if `x` is `g^k`, then `k` is the nearest whole number to a logarithm that is right within 1/4, and one power
  confirms it. If it doesn't, nothing has to be known about the approximation.
- **One module for the forms, one generator for the wrappers.** The eight public modules of the logarithms differ in names, a parameter and a claim. Their proofs are one-liners over `log_forms.rt`.
- **Make the private helpers of a neighbouring proof `pub`** rather than copying them: `ExpMinusOne`'s lemmas on lengths and lost bits served `b^x − 1` as they were.
- **What a contract offers can be a sum.** `power_less_one_under` promises its result to any caller with one of three reasons why the number is next to -1. That is cheaper than one strong
  condition that each caller must reach.
- **`q / 2 * 3` can overflow.** The goal said so where a test would not have: a precision and an exponent near `2^64`. Compute such sizes in `u128`.

## `x^y` (2026-12-30)

- **Decide the exact cases by a candidate and one power.** `x^(a / D)` with a dyadic `x = n 2^u` and an odd `n` is a dyadic number only if `D` divides `u` and `n = g^D` (`lemmas/PowExact.antt`). The code
  gets `g` from the approximation that it has anyway, rounds it, and compares `g^D` with `n`. Nothing need be known about the candidate if the comparison fails: if there were a root, the
  approximation would have rounded to it.
- **The order of the tests is a matter of speed, not of proof.** Most operands settle on the first try, so the exact test comes after it. In `Exact` the caller has promised that the power is a
  float, and then it comes first. A first try that settles is right for an exact power too (`Near` survives a try without apartness, as above).
- **One loop for whole and other exponents.** A flag chooses the approximation, and the invariant speaks of the scale of the first try only: the scales of two tries differ by 3 at most, so a
  shift brings the later ones to it.
- **Take the operands apart once.** Every function of the family is `power_parts` or `real_power_parts` of a `Base` and a `Power` (`src/pow.rt`), each made from a float, a rational or a word with
  a contract that says which operand it is (`specs/PowParts.antt`). The table of special cases is proved once instead of 11 times.
- **A trait whose claim is of `Type 0` can't promise a real number.** `Pow` stays as it is for whole numbers, and `RealPow` stands beside it.
- **The forms that assign should call each other.** `*self = f(..).0` leaves a goal about the pair of the new `self` and the ordering that no `_` fits. Through `…_round_assign` the default
  tactic proves it.
- **Test exact results at long precisions.** `x^3` was right at once, and took 8 µs at 65536 bits, because a division by 1 rounded it. `magnitude_parts`, which shifts, takes 0.4.

## The trigonometric functions (2026-12-30)

- **Bounds by real numbers, all the way down.** `sin_cos_fixed` promises `Near (sin (y / 2^w)) 32 32 w`, and so do three different methods under it. Adding the tables later changed no
  caller: one `if`, and one goal of three lines.
- **Quantify over the angle, not over the real.** Order on `ℝ` is a `Type 0` and equality on `ℝ` a `Type 1`, so a contract that says "for some real `x`" gets the wrong level. `(k t : ℕ) → Parts … k t`
  says it with the whole numbers that make the angle.
- **Choose the quarter turn once.** If each try of a loop chose its own `j`, two tries would approach different numbers, and no measure would come from apartness.
- **A static of 12,288 words has no value in `crate.contracts`**, and one of 6,144 has: split a table. The checker computes 512 sines and cosines to 768 bits again in seconds, by
  `refl`, with every function that takes part under `unfolding`.
- **Slices of arrays that are written and read again** came up some 40 times. One lemma answers it (`front`): what is read from `[..n]` is what was written to `[..n]`, given the four facts that a call
  prints. Prove such a lemma before the first use, not after the third.
- **The same `let`s for every goal of a function**: each goal has a `known` of its own type, so they can't be shared in AnTT. A small script that writes the block of `let`s in front of each goal keeps
  them alike.
- **`divides`-like facts for shortened terms.** Horner's rule with lower terms cut to fewer limbs needs that the low limbs are 0. The invariant says it as `V ≡ m · 2^(64 s)`, and one lemma takes the
  number apart at limb `s`.
- **Time angles with many zeros and short ones too.** Random operands hid that bit-burst pays from 16,500 bits on for small angles, where the common threshold is 60,000: a `cos` at 32,768 bits went from 2.27
  to 1.09 ms.
- **A comparison that can't fail proves nothing.** Two reruns of the hashes compared old files, because an argument with a space had swallowed the redirection, and one timing used an old binary, because
  `grep success` also finds "did NOT complete successfully". Delete the outputs first, and go by exit codes.

## Parts of a turn (2026-12-30)

- **State the value where the code finds it.** `turn-is` turns "sine of `2 π x / u`" into `placed_value`, a value by `j`, `above`, `r` and `D`, once and for all six functions. The code's
  contracts speak only of `placed_value`, and the public ones only of the spec.
- **"Up to whole turns" as a claim** (`Whole_turns n D T`: `T` is `n / D` and some multiple of 4) let `quarters_of` reduce a huge float modulo 4 in three different ways, with one contract.
- **A test for "regular" as a `Bool`** (`regular r D ≡ true`) is one hypothesis that every lemma takes, and that the loop's measure can compute with: in its other case the number of
  tries is 0.
- **Decide the exact cases first and only from the lengths.** `D ≥ 2^lift r` says that an angle with `lift ≥ 2` is neither 30 nor 45 degrees, so most angles need no comparison. The first version
  of `sin_cos` took every angle of `lift ≤ 1` for special and computed the two values apart: correct, proved, and half as fast. The timing with another exponent showed it.
- **Compare the special angles with the other library too.** Random operands never meet 18 degrees. There the loop took 0.62 µs, and at 65,536 bits 10 ms, where one square root is enough. The proof
  of `4 sin² 18° + 2 sin 18° = 1` took little: `cos 3η = sin 2η`, one cancellation, and `lin` for the rest.
- **Reuse a strict cell.** `√5 ± 1` lies in the cell of `⌊2^k √5⌋ ± 2^k`, because adding `2^k` to both ends keeps `<`. No second argument about irrationality is needed.
- **A public definition that a proof must see through** can't be `pub` alone from another module: `abbrev pub`.
- **`in-Cosine` becomes `in-Cosine-wave`** when a function matches the same value twice. Adding a `match` above another renames the facts of the one below.
- **Repeat timings before believing them.** For some minutes the machine took twice as long for everything from 8,192 bits on. Interleave the runs of the two programs and take the best of
  three.

## The inverse trigonometric functions (2026-12-30)

- **One normal form for 42 functions.** `± (h π/2 ± φ)` with `φ` from a table of three legs. All the analysis is about that form, once. What is left for each function is an
  equation between its spec and the form (`lemmas/ArcForms.antt`, `ArcPoints.antt`), with no bounds in it.
- **Let the code's choice be a function of the lemma's.** `sine_place` returns exactly `(side_half …, side_above …)`. With the same choice written as `if`s inside the caller, its goals
  had 8 nested cases; with the function, one equation.
- **A `requires` that has to hold for `−k` too should be symmetric.** `negsuc (2 ^ 62) < k < 2 ^ 62` is not: the call with `−k` needs a goal that is false for one `k`. The trial said so at once.
- **An operand that a caller has lost can come back as a witness.** `arc_direction` gets signs and a fraction, and its result is about the two rational numbers `y` and `x`. Its contract
  quantifies over all `y` and `x` with that quotient; the `requires` for `Exact` is a pair of them with the proof.
- **Local predicates need types**: `let G = λ (v : Option (Ext ℝ)) (x : FloatModel × Ordering). …`. And in a transport from one variant of a float to another, write both floats
  (`put {y = infinity s}`), or the checker takes the first constructor that it meets.
- **Write one generator for the forms.** 21 files with 5,300 lines come from one script with the ranges and special values as data, and passed their first trial.

## The hyperbolic functions (2026-12-30)

- **One proof can serve two functions that differ in signs.** The integrals behind the irrationality of `cos q` took a sign as an argument, and gave `cosh q` with no new analysis. `sinh`, `tanh` and
  the reciprocals follow by algebra: `cosh 2x = cosh² x + sinh² x` and `cosh² x − sinh² x = 1`.
- **Prove the numbers before the code.** All bounds on a try were lemmas about `ℕ` and `ℝ` before `hyperbolic.rt` had a contract, each with the expression that the code computes as its conclusion.
  The proofs of the code were then only equations between steps, and 900 lines of them passed after a few trials.
- **Dead code shows itself in the goals.** After `e > 64` a float can't be longer than its significand, and the branch for it had no open goal, because its facts contradict each other. It went.
- **Reuse the shape of a file.** The entry points have the same steps as the trigonometric ones, so their proofs came from `proofs/TrigEntry.antt` by renaming, and only infinity, the far case and
  the loop for two functions were new. This works only if the code keeps the names of its variables.
- **A tactic may have closed a goal that you prove by hand.** Then the module `needs` has no goal of that name, and the error is about scope. Delete the answer.

## The inverse hyperbolic functions (2026-12-30)

- **A function and its inverse share their irrationality.** If `asinh q` were a rational number `r ≠ 0`, then `sinh r = q` would be rational, which `lemmas/HyperbolicApart.antt` rules out. `acosh`
  is the same, and `atanh` is half the logarithm of a rational number. The whole proof of termination was the equations between `exp`, `ln` and the root (`lemmas/AreaTop.antt`).
- **Say where the operand lies in a predicate of its own.** `Placed` states what the search for the binade found, and every lemma about a try starts from it. The three functions, small and large,
  are clauses of one definition, so the loop has one invariant for all.
- **A bound can be true and still out of reach of the contract.** `ln_by_exp` wants a binade below `2^57`, which follows from the size of the operands, but `Placed` doesn't say it. It took a
  second predicate, `Fitting`, passed from the entry point down. Look at the `requires` of the last function called before writing those of the first.
- **Draft bounds are wrong at the ends.** The trial refused three of them: a try of `2^54` bits plus `k` was too long for `ln_by_exp`, `k + 1` could overflow, and so could `z + 1`.
- **Give a lemma the fact that it uses.** Three lemmas about the series asked for `v ≤ 8 k`, the cut-off in the code, but used only `k ≥ 9`. Once they said that, the cut-off could move to `32 k` without
  another proof, and small operands of `atanh` became faster. The test is now a function, `few_terms`, whose contract is just that fact.
- **`known` differs from goal to goal of one function.** An answer can't be reused for a later goal of the same function, whose `known` has more fields. Put the case analysis into a type of its own
  (`Before` in `proofs/AreaEntry.antt`), and prove the consequences from that.
- **The special values are lemmas about `elim`.** `area_cosine q` decides `1 ≤ q` inside. Each lemma of `lemmas/AreaValues.antt` states the decision as an argument and refutes the wrong branch.

## The benchmark suite (2026-12-31)

- **Write harnesses in the Rust dialect.** In a `.rs` file an index or an overflow stops the program instead of being a goal, and IO is allowed. In `.rt` the timing loop alone had dozens of goals.
- **Harnesses still have to be proved.** With `proved = False` the kernels in machine code don't run, and the times are those of other code. The preconditions of what is timed are goals, also in a
  `.rs` file.
- **A closure forgets.** What is known where a closure is made isn't known in its body, so a rounding mode or a period stands inside as a literal, and `let s = if s < 4 { 4 } else { s };` too. Where
  only a check of the operand gives the precondition, such as for an exact division, a loop for each operand is simpler than a closure.
- **A program can't have the name of a crate that it uses.** Bazel refuses `natural` with a dependency on `//natural` before it builds anything.
- **Generate the programs from the signatures.** `benches/generate` reads the public functions and picks the operands by type, so a function that nobody timed shows up in `coverage.csv`.

## Comparing with a rational (2026-12-31)

- **Look at the ties.** The product of two long numbers was needed only to find that they were equal, and a fraction equal to a float has a power of 2 as its denominator. The general case became
  rare once that had its own path.
- **State a cut-off number by two inequalities.** `Top n k r` says `r 2^k ≤ n 2^64 < (r + 1) 2^k`, which holds for long numbers cut to a word and for short ones shifted up to one. The lemmas about
  products needed no cases.
- **Compare powers of 2 by contradiction.** From `A 2^X < B 2^Y` and `X + u = Y + v` follows `A 2^v < B 2^u` (`cancel` in `lemmas/Numbers.antt`), also where the exponents go up on one side and down
  on the other. Multiplying the negation by `2^Y` avoids every subtraction.
- **Turn a new case into a function that is proved already.** `x` against `a / 2^j` is `x 2^j` against `a`, so `cmp_limbs` serves with another exponent, and its proof wasn't touched.

## Linear operations in one buffer (2026-12-31)

- **Copy, then use the kernel that is proved.** `a + b` as a copy of the longer number and a sum in place needs no new kernel and no zeroed output, and its proof is the one for the sum in place.
- **A kernel's contract has to bound its carry.** `add_into` returned a carry that was 0 or 1, but promised only the equation, from which the bound doesn't follow without the sizes of the limbs. The bound
  was provable inside with one lemma, and every caller needs it.
- **Two loops for a borrow.** The second operand less 1 differs from the operand only up to its first limb that isn't 0. With the borrow in a loop of its own the other loop is vectorized. The invariant says what
  the borrow still owes, and the lemmas on the bits split both numbers at the limb where it ends.
- **Cut both slices to one length first.** `let n = min(xs.len(), ys.len())` and slices of that length let the compiler drop the bounds checks.
- **A step gets a new name when another call comes before it.** After `deref_mut` was called once more in a function, the facts of the later one moved to `deref_mut-2`, and the answers that cited it broke.
- **Symmetric operations need their laws.** Which operand is copied depends on the lengths, so the proof for references is one line with `int_and_comm`, `int_or_comm` or `int_xor_comm`.
- **`omega` between two `∙` has no statement.** State the equation in a typed `let` first.

## Exact division by halves and from both ends (2026-12-31)

- **Turn the sign, and one buffer is enough.** Dividing `−x` instead of `x` makes every row an addition, for which there is a kernel, and it clears the limb in which the quotient limb is then kept. The
  copy of the dividend becomes the quotient.
- **One relation for all solvers.** `Cong M (X + U · Y) (B · R)`, with explicit multipliers of `M`, is the invariant of the rows, the halves and Newton's pieces. Each step moves `B` up, and the end is `B = M`.
- **The two ends meet in one limb.** The truncated long division is within one of the exact value (`estimate`), and the low end gives the limb that both share, so adding one and taking that limb away
  leaves the high part (`join`). Stated on numbers alone, both lemmas are linear arithmetic after three multiplications by a positive factor are cancelled.
- **A constant's value is part of the names of the goals.** `if n < HALVES_THRESHOLD` with 48 gives the fact `if-n-lt48`, so tuning a threshold renames what the answers cite. A failed build leaves
  the old program in `bazel-bin`, and timing that shows equal columns: check the build's exit before copying the program.
- **Tune with proved programs.** Without its proof a program runs the reference loops, whose rows are about twice as slow. The guess of 48 limbs for the change from rows to halves turned out to be 320.

## Floats of two limbs (2026-12-31)

- **One rounding for every operation.** The sum, the product and the quotient of two-limb significands all come down to three words whose lowest bit stands for what was lost, and one function rounds them.
  Its contract is about a quotient `N / D` (`ratio`): a sum with `j` bits lost is `N / 2^j`, so no second clause was needed.
- **A remainder by a power of 2 isn't always a mask.** `x % (1 << k)` with a variable `k` compiles to `divq`, which ate most of the first version's gain (49 to 43 ns; 34 with masks). Look at the machine
  code when a fast path isn't fast.
- **Put a fast path behind a function of its own.** A `prove!` or a call added early in a function renames the later steps of the same kind, and their answers break. A wrapper that returns an `Option` adds one step.
- **State a split by its remainder.** `Splits3` says that `c` is the kept words times `2^j` plus `r < 2^j`, with a flag for `r ≠ 0`. The three ranges of the gap prove it separately, and the sum's lemmas
  have no cases on the gap.
- **Long division composes by one lemma.** `three-digits` turns three equations `q_i D + r_i = r_(i+1) W` into one, and nothing else about the 3-by-2 step is used.
- **Keep the numbers whole and cut once.** The sum in four words has one lemma for its cut (`four-cut`): for a sum `m · 2^d + r` with `m = n · 2^(64 + u) + l`, the flag is `r ≠ 0 or l ≠ 0`. A carry, a
  difference and every gap only have to give `m` and `r` (`mid-add`, `mid-sub`), which was shorter than three words with a case for each.
- **Send the odd cases back.** The path for `x ± y · z` returns `None` when the terms cancel, and the general code takes over. So there is no zero to give a sign to, and the order is always strict.
- **`if c { 1 << k } else { 0 }` is a branch; `(c as u64) << k` isn't.** Values worked out before an `if` that only selects among them become conditional moves, `|` and `&` don't branch where `||` and `&&`
  do, and `guard | lost as u64` sets a sticky bit (`made-odd`). The proofs got shorter, with fewer ways to go through. The suite has 16 operands, which the processor learns by heart, so it hides most of
  what a badly predicted branch costs.
- **State a rounding's proof over numbers, not over `known`.** `rounded` (`limbs/float/proofs/DoubleWord.antt`) takes what each step computes as equations and gives all three clauses at once; each clause then
  only hands over its facts. It passed at the first trial, where the two-word version repeats a page three times.
- **Try the algorithm in a throwaway Rust program first.** Six versions of the two-word root were timed and checked against 2 million inputs, many near powers of 2 and squares, before one was proved. That chose the
  plainest one, and showed that the next bit isn't always 1 in the corner where the low quotient is `2^64`, which the proof would have found much later.
- **State a word path's lemmas without its width.** `lemmas/ThreeWords.antt` served the sum in five words unchanged but for one carry, now a parameter. In `round_four_words` one `prove!` states the rounded sum with its carry as
  a single number, `cond carry (2 ^ 256) 0 + (hi * 2 ^ 128 + lo) ≡ round_div … * 2 ^ (256 - p)`, and the carry and value clauses follow from it, where `round_two_words` proves everything once for each clause.
- **Split a wide shift into steps with one claim each.** `shift_eight_words` moves by halves, by a word and by bits, each with a `prove! { Words.Moved c d v lost }`: `v = ⌊c / 2^d⌋`, and `lost` says whether a bit set is gone. `both-lost`
  composes two of them, so no step needs to know the others, and the tactic closed the first by itself.
- **Prototype machine code before proving it.** For fixed sizes up to eight words the compiled Rust was as fast or faster (`docs/ALGORITHMS.md`, `add_mul`), and Rattle's `asm fn` adds a call and passes operands of more than a word through memory.
- **A lemma for two goals of one function takes values, not `known`.** A later goal's facts have another type than an earlier one's, so a lemma on `f-at-returns` can't serve a `requires` in the middle of `f`. Pass it the numbers and the equations
  (`four-rounds` in `proofs/Div.antt`, `formed` in `proofs/SqrtFourLimbs.antt`).
- **Doubling the word size of a proof can be a substitution.** The lemmas of `limbs/sqrt/proofs/FourWords.antt` for the step at 128 bits are those of `TwoWords.antt` with every power of 2 squared; `omega` took the larger numbers without a change.
- **Let the code pick the scale.** Rounding wants a quotient of at least 258 bits, whichever operand is larger. Returning the scale `k` with the parts, and stating the contract for that `k`, needs no lemma that moves a power of 2 between the quotient and the exponent.
- **An integer that `integer_parts_two_words` should round** is its own quotient by 1: `N = q = s`, `D = 1`, and nothing left over (`whole` in `float/proofs/SqrtTwoLimbs.antt`).
- **The benchmark generator reads every public function.** A new helper that is public only for another crate has to be in its list of helpers (`benches/generate/suite.py`), or the tables aren't written.
- **Return the parts of a result, and let the caller place it.** `sum_four_limbs` gives a sign, an exponent and two halves of a significand, with the claim about `Big.of_high_words prec hi lo`. One proof then serves a new float (`from_rounded_words`) and an old
  one (`set_rounded_words`), and the borrow of the operand has ended when its limbs are written over.
- **Pass a constant where a call knows more.** `round_four_words(…, normal)` has one proof, with `normal ≡ true → 2 ^ 127 ≤ high` as a requirement. Inlined with `true`, the shifts vanish. The sum does the same with `add`.
- **A write over each limb of a short list** goes through four `deref_mut` steps. Give each step's list a name in terms of the last (`set (set xs 0 a) 1 b`), then prove the value of the whole by cases on the list (`written` in `natural/proofs/FourWords.antt`).
- **Profile before blaming the allocator.** Taking and freeing a block was a tenth of a 256-bit sum's time. More went to 128-bit exponents, a mode mirrored and an ordering reversed for the sign, and results passed on as wide tuples.
- **O3 leaves `rbx`, `rbp` and `r12` to `r14` alone unless one value repays a save by itself.** The allocator (`passes/alloc/src/assign.rt` in Rattle's compiler) weighs each value alone, by how often it guesses the block runs, and each test on the way halves the guess. A path that ends in a call, as one
  that allocates, is guessed rarer still. So a function of a few hundred instructions may run with nine registers and spill the rest. Two such paths in one function can help or hurt each other: the sums of two and of four limbs were 1 ns faster and 4 ns slower for it. Count the uses of those registers in the
  disassembly, and time the shapes: one function, a function for each size, a core with no calls. The core with no calls lost here, by what the call costs.
- **One claim for a new result and one written over an operand.** `small_sum_two` promises that `fit (finite s e prec m) o prec rm true` is the answer, not only that the parts round the sum. Its three callers then prove themselves.
- **Leave the widths out, and one limb is a renaming.** `lemmas/ThreeWords.antt` speaks of `b · 2^64` and never says how wide `b` is, so it served the sum in a word and a guard word too. `proofs/AddOneLimb.antt` is `AddThreeWords.antt` with 128 for 192 and 64
  for 128, and `round_guarded` hands its shifted words to `rounded` of `DoubleWord.antt`. Everything but goal names and one shift's bound passed at the first trial.
- **A test that the types imply can go.** A `Natural::Small` significand that is `Aligned` has a precision of at most 64 (`one-limb`), so the code matches on it and doesn't compare precisions.
- **A function that only chooses should be inlined, or call and do nothing else.** With one path inline, `add_or_sub` saved registers and moved its arguments to memory before it called another path, which cost that one 3 to 4 ns.
- **Look for loads wider or longer than the store before them.** A `Float` moved by value is copied 16 bytes at a time, and its first word is read whole. Just after its fields, or only its sign byte, were stored, the processor waits some 12 cycles for that. It showed as one instruction with 30 to 40% of the
  samples (`perf annotate`), right after such a load. Inlining the choice of size into `add_prec_round_val_ref` made the copy appear and cost 13 ns, so the assigning forms call it.
- **One statement for three widths.** `as-ratio` and `exponent` in `proofs/SmallProduct.antt` take the width `W` of the raised operands and the number `T` of bits kept as arguments, so the products of one, two and four limbs differ only in how the words make up `N` and `q`. Close such goals as `width W ≡ W` by `refl` at the call, where `W` is a numeral.
- **When a fast path moves in front of a function, look for the branches it leaves unreachable.** Deleting them took 200 lines of proof away. The names of the steps after a deleted branch change (`from_rounded_parts-then-decided` became `from_rounded_parts`): the refusal lists the new ones.
- **State a kernel's contract on its operands' values, not on their significands.** While `fused_two_limbs` spoke of `nat (my * mz) *ℚ pow2 …`, each caller proved the same change of terms again. With `finite_value … *ᵣ finite_value …` in the contract of the exact product (`exact_two`), the default tactic composes the products with the sum, and the callers' proofs are three lines, the same at one, two and four limbs.
- **Generate forms that differ only in who owns what.** The 100 forms of the fused operations have one of four bodies. A script wrote them from their parameter lists, and the names of the proofs' steps from the names of the `impl`s; all passed at the first trial.
- **Fix the shape between two kernels first.** Sums of long significands go through three kernels in one buffer. What joins them is one statement (`Shape` in `float/proofs/LongSum.antt`): the limbs are `n` with a sticky bit, and the exact sum is `(n·2^j + lo)·2^v`. The shift down after a carry and the shift
  up each keep it (`shape-carry`, `shape-shift`), and the rounding asks for nothing else. A sticky bit survives a shift up only by at most one bit, which holds since anything below the guard limb means a gap of over a word (`sticky-high`).
- **Bind the word in an arm that can't be taken.** `Natural::Small(_)` leaves no fact about the word's range, and the proof that the arm is impossible needs it. `Natural::Small(w) => (*w as i128, …)` brings `ranges-w`.
- **A borrow inside a `match` on `&mut` may break an invariant until the next write.** Setting a limb to 1 before the number is replaced restores `Natural`'s invariant (no zero limb at the top), and a one in place of the significand restores `Float`'s, so neither needs `unsafe` or a new kind of type.
- **Take `None` as "not mine, and untouched".** `sum_long_into` promises that the operand is as it was when it declines, so its callers go on to the general path with no copy made beforehand.
- **A loop that carries a limb along can't be vectorized; one that reads both limbs can,** also in place, if it runs so that it reads what isn't written yet: upward for a right shift, downward for a left shift. The invariant going down is about the limbs above `i` (`shl_wide` in `limbs/shift/proofs/Invariants.antt`):
  `value (drop (i + 1) cur) + E · out ≡ value (drop (i + 1) orig) · 2^b + x_i / 2^(64 − b)`. A test of the length keeps short numbers on the scalar loop.
- **Time the long sizes too when the short ones are the aim.** The one-buffer sum won 14 ns at 257 bits and lost 10 at 4096, where a second pass over the limbs showed. The cause was a shift kernel that everything else used as well.
- **An unproved benchmark times other code.** `asm fn` runs as machine code only in a proved build. A temporary program with `proved = False` ran the compiled loop instead, and it showed strips of 8 limbs 25% ahead of the rows at every length, and Karatsuba's best threshold at 28. In a proved program the rows win from 9 limbs on, and the threshold is 34. A harness that only calls contracts proves with the default tactic (`benches/basecase`), so there is no reason to skip it.
- **A kernel for each length needs no code for each length.** `strip` is one loop over slices, `#[inline(always)]`. `strip_5` requires `length xs.now ≡ 5` and calls it with `&xs[..5]`; the constant reaches the loops and they are unrolled. One proof serves all five.
- **Let the caller own the zeros.** The rows require an `out` of zeros, stated on `get_or` at every index. A new `Vec` has that from `resize_with_copies`, and `mul_into` makes it. When `mul` called `mul_into`, it zeroed twice.
- **The same loop around the same machine code can differ by 5%.** One `rows_into` for `mul`, `mul_into` and Karatsuba's leaves would have been tidier. But in each place where it replaced a copy of the loop, `add_mul_1` itself took 8% longer from 24 limbs on, with the same bytes. Moving the code by an unrelated function, the stack and the buffers changed nothing; only the compiler's choice of registers in the loop around the call was left. So three copies stay, each with a proof of the same text. Compare the long sizes before merging kernels.
- **Write a float's value as an integer times `2^w`, for every `w`, until the last step.** In `src/long_fused.rt` the limbs' contracts speak of `N = A·2^d ± B` and an identity `N·2^(64 + z) = V·2^(64 + d) + lo` in ℕ. Exponents, widths and signs come in only where two scales meet (`terms-value`, `term-scales`). Its 26 goals took four trials, where `sum_limbs`, with exponents in every contract, took many.
- **Test at run time what would need a lemma on sizes.** That a product has one of its two top bits follows from its factors' top bits. But `sum_terms` tests it, returns `None` if not, and its proof then knows it for any numbers. The test costs less than a nanosecond, and the general way stands behind it.
- **How often a fast path declines depends on how the operands are spread.** In a simulation with exponents around 0, the fused operations declined in under 2% of cases; with all operands in `[1, 2)` in 14% of differences, and `sub_mul` at 1024 bits was 7% slower than before. The profile showed it, as the general way's functions were in it. Simulate numbers of like size, not only random exponents.
- **A generated proof makes the next kernel cheap.** `sub_mul_1` differs from `add_mul_1` in one chain and in the arithmetic of a limb. `scripts/asm_add_mul_1.py` now writes both proofs, the second by a list of replacements, each asserted to occur once, and it was accepted at the second try. What a limb owes is a ceiling, `(S + (2^64 − 1 − a)) / 2^64` for `a − S`, which `omega` handles where a borrow bit and a high word apart would not stay one number. `only-above` takes the carries on the sides of an addition, so for a subtraction they go in swapped.
- **A faster base case moves the thresholds above it.** With rows in machine code the best threshold of division went from 24 limbs to 48, and for short quotients from 8 to 48, worth 20% to 34% on short quotients: more than the kernel gave them by itself. Time square shapes too: the list of `benches/div shapes` had none.
- **Let a truncated division decide its own quotient.** `div_short_in_place` could have promised "within 1 of the quotient", and every caller would then reason about the error. Its contract instead is the exact quotient with a nonzero remainder, or nothing, for *any* low limbs of the dividend (`(l : ℕ) → l < 2^(64(n − 2)) → Within …`). So `quotient_split` kept its contract, and no proof about floats changed. Inside, the sum of what the rows left out is a number `S` in the invariant with a bound that grows by one unit a row; that keeps every equation in ℕ.
- **Share the reciprocal, not the function.** Calling `div_mod_in_place` for the whole rows would have found the divisor's reciprocal twice, at 7% of a 512-bit division. `div_rows` takes it as an argument, with the two inequalities that characterise it as `requires`.
- **Simulate the inequalities with small limbs before proving them.** The constants in `settle` (how many units apart the parts must be) came from a script with limbs of 8 and 10 bits and the remainder's estimate set to its worst allowed values. There the undecided cases are common, and a constant one too small shows in seconds. The proof then went through with no change to the code.
- **A comparison as its own function.** `settle` takes four numbers and returns three bits, and its contract is six implications. The default tactic proves it, and the caller's lemma (`settled-root`) goes by clauses on two of the bits, with one product by the unit in each case.
- **A fraction takes the float's route once its denominator fills its top limb.** `ratio_sticky` is `div_finite` with the widths replaced by bit lengths: shift `d` by the zeros above its top bit, and `quotient_split` and `integer_parts_sticky` apply as they stand. The only new mathematics is `value-scaled`, that `n 2^a / (d 2^b)` on the scale `2^(b − a)` is `n / d`. It was accepted at the fourth trial, and halved the time of every function that ends in `ratio_parts`. When one caller gets a faster core, look for what else still goes the old way.
- **`omega` needs the parts of each sum in ℤ.** Bounds on `(−s + t) + b` follow from `positive_part-add` and `negative_part-add` at each `+ℤ`, and the two lemmas for the negation; without them it takes the whole sum as an unknown.
- **A root of a quotient needs the quotient only to the root's length.** `sqrt_leading` bounds the root between `q` and `q + 2` units with integers alone (`near-root`: `q² E W ≤ N Z < (q + 2)² E W`), and passes to ℝ once, by `root-above` and `root-below`. Every condition on sizes was first asserted in a simulation with limbs of 8 bits.
- **Round in the buffer that holds the approximation.** `cell` and `round_cell` each make new numbers: the low bits, their sum with the margin, the shifted number. `round_inside` masks one word and gives `q`, with a guard limb of 1, to `integer_parts_sticky`. By `cell-rounds` any number in the cell will do, so the proof is `stand-in` and a dozen lines. It took 100 ns off every length. The other functions that end in `settle` could do the same.
- **State a fact by `prove!` where all its steps are in scope.** After a `match`, the facts of an arm are under that arm's name, and a lemma over `known` has to be written again for each place. One `prove!` before the `match` served three goals.
- **Follow a proof that has the same loop.** Division by two limbs (`pair.rt`) is `div_mod_limb_reciprocal` with the remainder in two words. With the quotient an existential in the invariant (`(q : ℕ) × … × (out is long → value … ≡ q)`), one loop serves the form that stores the quotient and the form that doesn't, and the arithmetic of a step is one `omega` over variables (`step`).
- **Show that a limb is 0 instead of carrying it.** `div_mod_in_place` returns a limb above the quotient. Pushing it cost a reallocation for every small division, 12 ns of 51 at 128 bits. `no-top` shows that it is 0 for a dividend shifted by less than a limb.
- **A `match` inside a `match` renames the facts after it.** When the first arm of `rem_ref` got a `match self` of its own, the second arm's `match-self` became `match-self-in-Large`, and its steps got a `-2`. Put the new branch in a function of its own if the proofs below it are long.
- **Work a small remainder out anew.** For a root in registers, `n − s²` takes one square and two subtractions with borrow, and its proof is one case split on two `Bool`s (`rest-of`). Shifting the shifted number's remainder back needs the product of the lost bits with the root.
- **Put chunks end to end with one lemma.** `shows-join` says what a text followed by another shows: `y + 10 ^ length c · x`. Reading from the front in place, reading from the back into digits, and joining two chunks in a `u128` are each an instance, with the length rewritten.
- **Thresholds are in the names of facts.** `if k <= 4` gives `known.…-else-k-le4`, so changing a constant breaks every proof that names the fact. Replace the suffix in the same edit.
- **Change the spec when it keeps the code out of registers.** Horner's sums in the AGM carried 22 bits more than their width, because the coefficients are integers over `2^22`. Dropping those bits as each coefficient enters costs one unit a step, and the error proof took it with new constants (500 units a step instead of `2^31` on the finer scale). The sums then fit two words, and the code in registers computes the same integers as the general one, so no error proof knows that there are two. It took 1158 ns at 53 bits to 663.
- **A fast path over the same integers needs no error analysis.** `near_words` promises `result ≡ Some x → x ≡ near a b w`, the spec of the general code. Every bound that would need the size of an iterate is a test at run time that returns `None`. So its proof is the general loop's with pairs of words in place of `Natural`s, and it took one trial. The whole iteration went from 663 ns to 317 at 53 bits.
- **One try as a function, and the retry loop around it.** `agm_attempt` takes the guard bits as an argument and promises the rounding if it returns something, and that the test failed if not. The loop's proof got shorter, and a first try with other guard bits is four lines of code with no proof at all. Look at what the error lemmas really need: they asked for 61 guard bits, but used only `w ≥ 64`.
- **Look at the lengths of the factors before tuning the loop.** `x^y` by squaring multiplied the full square by `x` and cut afterwards, a product of `2n` by `n` limbs. Cutting first took 30% off at 16384 bits, and the error account had room for it: `4j − 2` parts after a cut, `4j − 4` before.
- **State a loop's invariant apart from how the number is held.** `Squared`, `squared-on` and `multiplied-on` (`lemmas/PowNear.antt`) speak of `m / 2^s` with either `s ≡ 0` or enough bits left. Four loops use them: on `Natural`s, on words in a buffer, and on one or two `u128`s. The proof of the last was made from that of the one before by replacing names.
- **Check what the contract needs against what the code supplies.** `Near` allows `2^31` units, and the squarings were 30 bits better than that. Below a word's worth it is the difference between two words and three.
- **Slice only what fixes the length.** `rows_5` called `rows(&mut r[..5], &y[..5], …, &m[..5])`, and its goals about the two written slices stayed open from 5 limbs on. In a proved build nothing checks the indices, so only `m`, whose length drives the loops, needs to be sliced, and the goals close by themselves.
- **Two passes can be both faster and easier to prove than one.** With the product's row and the reduction's in one loop, four limbs spilled registers. As two helpers, the first is the row of `limbs_mul::strip` with its proof, and the second is a variant of it.
- **A second type over the same functions needs few proofs.** `BigExponentFloat` runs `Float`'s function and takes its result unless
  the exponent is at the end of the range. One lemma (`near-by`, `big_exponent_float/lemmas/Near.antt`) turns `Float`'s contract into
  the new one, for every function. The forms and their proofs are generated from `Float`'s source, so only what happens with
  exponents out of range is written by hand.
- **Give the far path terms, not floats.** `Term` is NaN, an infinity, 0 or `±m · 2^u`, with a model in `Option (Ext ℚ)`. Sums of
  floats, products and rational numbers in any combination are then one function with one proof, and the specs over ℝ come from
  those over ℚ by the lemmas that the operators already needed (`float/lemmas/Transfer.antt`).
- **`match` arms that `return` have goals of their own,** and the default tactic closes those of NaN and the infinities. A `match` used
  as a value leaves one goal with all the cases in it.
- **Flat goals can be proved by one generator.** With a `return` in each arm, rounding to an integer, its variant with ties away, the
  double rounding, the fraction and the conversions to integers gave 57 goals of a few shapes. Small helpers for each shape
  (`small-back`, `from-leaves`, `to-int`), and proofs written out by a script from the names that the trial printed, closed them in
  a few runs.
- **Lemmas over every exponent pay off later.** The core's lemmas on integers and fractions take the exponent as an integer of any size,
  or only ask that it is positive, so the second type needed only three facts of its own: an exponent over 64 bits long means an
  integer, all numbers below a quarter round alike, and a checked conversion tells which case holds.
- **`//` starts a comment in `prove! { .. }` too,** so a quotient of AnTT can't be written there (the message is "expected '}'" some lines
  on). Name it by an abbreviation of the crate's specs.
- **Three facts stated in the body paid for a whole function.** `far_try` and `exp_far` state by `prove!` what the remainder is, that a
  try is near the value, and that `k` leaves a reduced remainder. The other dozen goals are then one or two lines each.
- **Return the result before the range is applied.** `Float`'s special functions used to end in `Float`'s own rounding, so a second type
  could use them only where nothing overflows. Now a core returns a cell or a `CoreFloat`, with a contract that has no range in it, and the
  rounding is one call in the entry function. The proofs became shorter, since the two cases of `FitsVal` (in range or not) are met in
  one lemma and no longer in each function.
- **Ask for a bound instead of testing it again.** The two-valued cores tested for a huge operand inside. With that as a `requires`, `Float`
  tests and overflows, `BigExponentFloat` tests and takes another path, and one proof serves both.
- **Zero without a sign moves the poles.** `csc(πn)` in turns has an infinity whose sign is that of the zero it divides by. Without a
  sign there is no such value, so the model is `none` at a pole. One lemma (`at-pole`, `at-other`, `big_exponent_float/lemmas/Poles.antt`)
  splits on that, and `Float`'s proof covers the rest.
- **One cell for all far exponents.** `log_b (1 + x)` for `|x| < 2^(−2^52)` is `x / ln b` but for less than any try can see. Stated as "one
  cell holds `2^e · log_b (1 ± m · 2^(−e − w))` for every `e` from `2^52` on", the loop needs no exponent, and ends because `m / ln b` is
  apart from every rational number.
- **`_` in `RoundsVal` is not inferred.** It unfolds to a match on the value. A helper whose implicits come from two equations
  (`through p rm (v ≡ w) (x ≡ y)`) moves a result along both without writing the types.

- **Bounds from lengths: state them once for `a 2^x < c 2^y`.** `x^y` of a `BigExponentFloat` has to know on which side of 1 a number
  `(n / d) 2^e` is, and that `y ln x` is tiny, from counts of bits. Every such fact is one lemma, `a < 2^i`, `2^j ≤ c`, `i + x ≤ j + y → a 2^x < c 2^y`
  (`bits-less` in `big_exponent_float/lemmas/NumberPower.antt`), and `grind only` for the exponents. The logarithm's bound comes from that of its
  number by `exp-reflects`, without a series.
- **Take operands apart into one type, and prove the special cases on it.** The eleven functions behind `pow` and `powr` are one match on two
  `Operand`s, with a `return` in each arm. Each arm's goal is then an equation between two values of the specification, which is a chain of
  `ap₂` over the two patterns and one lemma; the rounding is one of four lemmas (`gives-one`, `gives-nan`, `gives-end`, `near-by`).
- **Make the number of steps a parameter of an error bound.** `agm_fixed`'s bound of 16,384 units was proved for the 64 steps that a
  distance below `2^63` can take. With the number of steps and the bound as variables of the lemma, the same proof gives 64 steps with
  16,384 units and `2^26` steps with `2^33 + 2^12`, so the second float type needed no second analysis.
- **An invariant of a type is known only in its own crate.** Matching on a `&Float` in `big_exponent_float` says nothing of the float's
  ghosts. `Float::sound`, an empty function whose `ensures` states the invariant, brings it over at no cost. In its body the match has
  to bind a field: `Float::Finite { .. }` alone brings no invariant either.
- **A file in `specs/` that no `mod` line names breaks a build,** while one in `src/` does no harm.
- **Ask what the missing part can do, not how large it is.** A product by its upper columns rounds as the exact one if the part that is
  left out is not 0 and stays below the guard limb. Both follow from one limb (`check` in `float/src/high_product.rt`) that is neither
  0 nor near its end. So the contract needs no bracket of two roundings, as the short product for low precisions does.
- **Time the loop around a kernel, too.** Rows cut to a triangle saved a third of the word products but only 6% of the time at 16 limbs: each
  row paid for a slice of two ends, a minimum, and a loop that adds the carry in. Starting rows early, at a multiple of 8, and storing the
  carry where nothing has been yet, made the loop as light as the full product's. Round lengths alone, in the old loop, made it slower.
- **Let a contract keep a "multiple of the top" that is really 0.** `mul_columns` states its columns modulo their length; one lemma
  (`no-more`, `limbs/product/proofs/High.antt`) then shows from the sizes of the operands that nothing is above. The loop needn't.
- **A sticky bit survives an exact sum, if the other number is even.** The floor of `n / d`, made odd if the division is inexact, can be added
  to an even number, or taken from one: the result is the floor of the exact sum, made odd if that is no integer
  (`floor-sum`, `floor-more`, `floor-less`, `float/lemmas/SumGrid.antt`). So a sum with a rational number needs one quotient and one rounding,
  with no common denominator and nothing to try again. The proof is three cases of parity, each closed by `omega`.
- **State a result of parts for every scale.** `grid_parts` says what it rounds "times `2^v`, for every `v`", so `Float` adds its exponent as an
  `i128` and `BigExponentFloat` as an `Integer`, from one proof.
- **A floor follows from a root with one more bit.** `root_split` gives `Q² ≤ 4M < (Q + 1)²` with `Q = 2q + g`, whatever `g` is, and that is enough for `q² ≤ M < (q + 1)²` (`limbs/sqrt/proofs/Floor.antt`, `from-split`). Write the exponents of all the shifts as one equation between sums (`z + 128 k = 2e + 64 l + z % 2`), prove it by `omega`, and cancel the common power once.
- **Digits from a fraction: bound the fraction, not its error.** `Holds k r f` (`natural/specs/Groups.antt`) says `r · W^(k+1) ≤ (f + 1) · P^k` and `f · P^k ≤ r · W^(k+1) + W · P^k`, for `P = 10^19` and `W = 2^64`. One step (`times-group`, `split-group`) keeps both sides and needs no quotient, only `P + 3 ≤ W`. State such steps over variables with each product named (`E`, `V`), and turn powers into them once, at the call. Running the recurrence in Python first, at the edges `0`, `P^k − 1`, `P^(k−1)`, found the constants in a minute.
- **A loop that takes digits off the top** is easiest with the rest existential in the invariant: `(R : ℕ) × (R < P^i) × (r ≡ R + P^i · digits above)`, rather than `r % P^i` and `r / P^i`, which would need uniqueness of division at each step.
- **A checked matrix makes the GCD's inner loop free to change.** `word_round` proves the GCD kept from the determinant alone, so replacing the whole remainder sequence by another algorithm touched only the exponent in `det-of` and three overflow goals. Prototype such a loop in Rust first: 2.4 times was clear in half an hour, before any Rattle was written.
- **Borrow parts of a slice by `split_at_mut` once, in a helper on slices.** `difference_over` (`limbs/mul/src/rows.rt`) takes its output as a slice that starts as a copy of `xs`; the two halves, three kernels and the join came to one lemma about products (`join-difference`), and the caller, which owns the `Vec` and its pushes, was left to the tactic.
- **Time loops with data-dependent branches on thousands of operands.** The processor learns the branches of 16 operands of 1,024 bits: the GCD's inner loop looked 1.4 times as fast with a branch as it was, and faster than the version with masks, which is 1.7 times as fast on new operands. A tuple of values picked by an `if` may become a branch; `0 - (less as u64)` and `&` don't.
- **Hide a change of representation behind a `Model`.** To use `5^m` and a shift for `10^m`, carrying the odd part, the twos and the equation between them through two recursions took new requirements in every contract. As a struct `Power` with the model `λ odd twos. odd * 2 ^ twos`, a table of them is still a `List ℕ` in contracts, and the recursions' proofs changed only in the names of steps. Inside its methods, `known.fields_of-self.is` says what the fields make.
- **Put a loop's step in a helper that says what it computes.** `pow_step` ensures `result ≡ p * p * x ^ (e / 2 ^ i % 2)`; then the first step, outside the loop, and the one inside have the same one-line proof.
- **Ask what is true instead of proving it.** `if o << z == p { .. } else { the slow way }` costs a nanosecond, and spares a proof about trailing zeros.
- **State each step of a long argument on plain numbers first.** `div_short` (`limbs/quotient/proofs/Short.antt`) is a dozen facts about limbs around four inequalities. `pass`, `start`, `whole` and `together` say these for any numbers, and passed on the first trials, since `omega only (…)` got the few products it needs by name; the long proof after them only finds the numbers in the code's facts.
- **Give a recursion the contract of its own base case.** `div_short` has the contract of `limbs_div::div_short_in_place`, so the base case is a `return`, and its three callers changed in one name each.
- **Loosen a helper's contract to what the loop needs.** `by_squaring` used that a cut product is `⌊m f / 2^k⌋`. All its error count needs is `Kept`: at most the product, and less by under two units. With that as the contract of `kept_product`, the upper columns could replace the full product, and the loop's proof got shorter.
- **A clause that quantifies over reals is a universe higher** ("this is in a universe above the logic's level"). Where the function only changes a representation, state that in numbers (`result.0 ≡ f * 2 ^ z`), and let the caller apply the lemma about reals.
