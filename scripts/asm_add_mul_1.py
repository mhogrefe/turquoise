# Copyright 2026 Mikhail Hogrefe
# SPDX-License-Identifier: Apache-2.0
"""Writes limbs/asm/proofs/AddMul1.antt and SubMul1.antt, the proofs that the machine code of `add_mul_1`
and `sub_mul_1` meets its contract. The two differ in chain B and in the arithmetic of a limb: the
second is the first with the replacements of `SUB`.

Each limb of a block keeps its words in its own registers, so a lemma for limb `k` that left `k`
a variable would get stuck on which register is meant. The lemmas are written out for each `k`
instead, from the templates here, and every register in them is known.

Run from the repository's root: python3 scripts/asm_add_mul_1.py
"""

TEMP = ["r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15"]


def high(k):
    return "rax" if k % 2 == 0 else "rbx"


def prev_high(k):
    return "rbx" if k == 0 else high(k - 1)


def at(base, k):
    """The index `base + k`, written as the proofs write it."""
    return base if k == 0 else f"{base} + {k}"


HEADER = r'''-- Copyright 2026 Mikhail Hogrefe
-- SPDX-License-Identifier: Apache-2.0

-- `add_mul_1`'s code meets its contract. Written by scripts/asm_add_mul_1.py: edit that, not this.

from Prim.Native.Nat use bit_and, suc, zero, ℕ, ◌%◌, ◌*◌, ◌+◌, ◌-◌, ◌/◌, ◌<◌, ◌^◌, ◌≤◌
from RattleAssembly.Body use Argument, Implements, by_value, passed, shared_slice, unique_slice, unsigned
from RattleAssembly.Calls use Entry, Passed, registers_at, saved, word
from RattleAssembly.Machine use Instruction
from RattleAssembly.Proofs.Filling use IsFilled, get_or-tabulated, length-tabulated, tabulated
from RattleAssembly.Proofs.Lanes use lane-first
from RattleAssembly.Proofs.Running use Block, Contents, From, Job, begin, job, run, stored, with_area, within
from RattleAssembly.Scalar use flags_of
from RattleAssembly.State use
    Register, Registers, lane, r10, r11, r12, r13, r14, r15, r8, r9, rax, rbp, rbx, rcx, rdi, rdx, rsi,
    rsp, set_flags, set_general, size64
from Rattle.limbs_asm.crate.proofs.Machine use
    Fit, cond-le, div-unique, eqb-zero, fills-to, limbs-of-get_or, neg-bit, not-eqb, only-above,
    sum-step, with_flag
from Rattle.limbs_asm.specs.AddMul1 use
    a_from, a_limb, after_eight, after_four, after_one, after_two, b_from, b_limb, b_part, block,
    blocks, body, code, finish, fold, one, save, tail, two
from Rattle.limbs_value.specs.Lemmas.Value use value-take-suc, weight-suc
from Rattle.limbs_value.specs.Value use value
from native.Bits use bit_and-one, bit_and-two-pow, bit_and_self, test_bit, test_bit_def
from native.Bool use eqb, leb, ltb
from native.List use get_or, get_or-eq_default, length, take, take_of_length-le
from native.Nat use add-mul, mod-add-div, mul-add, mul-le-mul, mul_assoc, mul_comm, pow-add
from std.Bool use Bool, cond, false, true
from std.List use List, [], ◌∷◌
from std.Logic use inl, inr, ◌⊎◌
from std.Option use none, some
from std.Path use ap, refl, subst, sym, ◌∙◌, ◌≡◌

-- ## The row, limb by limb

-- The carry into limb `at + i` of `acc + 2 ^ (64 * at) * xs * y`.
pub carry_at : List ℕ → ℕ → List ℕ → ℕ → ℕ → ℕ
carry_at acc at xs y zero = 0
carry_at acc at xs y (suc i) =
    (get_or acc (at + i) 0 + y * get_or xs i 0 + carry_at acc at xs y i) / 2 ^ 64

pub carry_at-zero : (acc : List ℕ) (at : ℕ) (xs : List ℕ) (y : ℕ) → carry_at acc at xs y 0 ≡ 0
unfolding carry_at
carry_at-zero acc at xs y = refl

pub carry_at-next : (acc : List ℕ) (at : ℕ) (xs : List ℕ) (y i : ℕ)
    → carry_at acc at xs y (i + 1)
      ≡ (get_or acc (at + i) 0 + y * get_or xs i 0 + carry_at acc at xs y i) / 2 ^ 64
unfolding carry_at
carry_at-next acc at xs y i = let e : i + 1 ≡ suc i = omega in ap (carry_at acc at xs y) e

abbrev pub sum_limb : List ℕ → ℕ → List ℕ → ℕ → ℕ → ℕ
sum_limb acc at xs y i = (get_or acc (at + i) 0 + y * get_or xs i 0 + carry_at acc at xs y i) % 2 ^ 64

-- What `acc` holds afterward: the row's limbs from `at` to `at + length xs`, and else as before.
pub wanted : List ℕ → ℕ → List ℕ → ℕ → ℕ → ℕ
wanted acc at xs y j =
    cond (ltb j at) (get_or acc j 0)
      (cond (ltb j (at + length xs)) (sum_limb acc at xs y (j - at)) (get_or acc j 0))

pub wanted-below : (acc : List ℕ) (at : ℕ) (xs : List ℕ) (y j : ℕ) → j < at
    → wanted acc at xs y j ≡ get_or acc j 0
unfolding wanted
wanted-below acc at xs y j is_below = grind

pub wanted-in : (acc : List ℕ) (at : ℕ) (xs : List ℕ) (y k : ℕ) → k < length xs
    → wanted acc at xs y (at + k) ≡ sum_limb acc at xs y k
unfolding wanted
wanted-in acc at xs y k is_in =
    let back : at + k - at ≡ k = omega in
    let step : wanted acc at xs y (at + k) ≡ sum_limb acc at xs y (at + k - at) = grind in
    step ∙ ap (sum_limb acc at xs y) back

pub wanted-above : (acc : List ℕ) (at : ℕ) (xs : List ℕ) (y j : ℕ) → at + length xs ≤ j
    → wanted acc at xs y j ≡ get_or acc j 0
unfolding wanted
wanted-above acc at xs y j is_above = grind

pub carry_at-lt : (acc : List ℕ) (at : ℕ) (xs : List ℕ) (y : ℕ) → Fit acc → Fit xs → y < 2 ^ 64
    → (i : ℕ) → carry_at acc at xs y i < 2 ^ 64
carry_at-lt acc at xs y af xf yf zero = omega (carry_at-zero acc at xs y)
carry_at-lt acc at xs y af xf yf (suc i) =
    let step = carry_at-next acc at xs y i in
    let below = carry_at-lt acc at xs y af xf yf i in
    let p : y * get_or xs i 0 ≤ (2 ^ 64 - 1) * (2 ^ 64 - 1) =
        mul-le-mul {n₂ = 2 ^ 64 - 1} {m₂ = 2 ^ 64 - 1} (omega yf) (omega (xf i)) in
    let e : i + 1 ≡ suc i = omega in
    rw (← (ap (carry_at acc at xs y) e)) (omega (step, below, p, af (at + i)))

mod _ (acc : List ℕ) (at : ℕ) (xs : List ℕ) (y : ℕ) (fits : at + length xs ≤ length acc) where
  abbrev T : List ℕ
  T = tabulated (length acc) (wanted acc at xs y)

  -- Below `at`, the limbs are as they were.
  pre : (k : ℕ) → k ≤ at → value (take k T) ≡ value (take k acc)
  pre zero _ = omega
  pre (suc k) is_in =
      let same : get_or T k 0 ≡ get_or acc k 0 =
          get_or-tabulated (length acc) (wanted acc at xs y) k omega ∙ wanted-below acc at xs y k omega in
      rw (value-take-suc k T, value-take-suc k acc, same) (omega (pre k omega))

  -- Through limb `at + i`, the row and its carry.
  mid : (i : ℕ) → i ≤ length xs
      → value (take (at + i) T) + 2 ^ (64 * (at + i)) * carry_at acc at xs y i
        ≡ value (take (at + i) acc) + 2 ^ (64 * at) * (value (take i xs) * y)
  mid zero _ =
      let e : at + 0 ≡ at = omega in
      rw (e, carry_at-zero acc at xs y) (omega (pre at omega))
  mid (suc i) is_in =
      let k = at + i in
      let Wat = 2 ^ (64 * at) in
      let Wi = 2 ^ (64 * i) in
      let W = 2 ^ (64 * k) in
      let a = get_or acc k 0 in
      let x = get_or xs i 0 in
      let c = carry_at acc at xs y i in
      let V = value (take i xs) in
      let s = a + y * x + c in
      let before = mid i omega in
      let limb : get_or T k 0 ≡ s % 2 ^ 64 =
          get_or-tabulated (length acc) (wanted acc at xs y) k omega ∙ wanted-in acc at xs y i omega in
      let n1 : suc i ≡ i + 1 = omega in
      let carry : carry_at acc at xs y (suc i) ≡ s / 2 ^ 64 =
          ap (carry_at acc at xs y) n1 ∙ carry_at-next acc at xs y i in
      let split : s % 2 ^ 64 + 2 ^ 64 * (s / 2 ^ 64) ≡ s = mod-add-div s (2 ^ 64) in
      let e1 : W * (s % 2 ^ 64) + W * (2 ^ 64 * (s / 2 ^ 64)) ≡ W * s =
          sym (mul-add W (s % 2 ^ 64) (2 ^ 64 * (s / 2 ^ 64))) ∙ ap (λ t. W * t) split in
      let e2 : W * s ≡ W * a + W * (y * x) + W * c =
          mul-add W (a + y * x) c ∙ ap (λ t. t + W * c) (mul-add W a (y * x)) in
      let e3 : 2 ^ 64 * W * (s / 2 ^ 64) ≡ W * (2 ^ 64 * (s / 2 ^ 64)) =
          ap (λ t. t * (s / 2 ^ 64)) (mul_comm (2 ^ 64) W) ∙ mul_assoc W (2 ^ 64) (s / 2 ^ 64) in
      let weight : W ≡ Wat * Wi = ap (λ e. 2 ^ e) (omega) ∙ pow-add 2 (64 * at) (64 * i) in
      let f1 : (V + Wi * x) * y ≡ V * y + Wi * (y * x) =
          add-mul V (Wi * x) y ∙ ap (λ t. V * y + t) (mul_assoc Wi x y ∙ ap (λ t. Wi * t) (mul_comm x y)) in
      let f2 : Wat * (V * y + Wi * (y * x)) ≡ Wat * (V * y) + W * (y * x) =
          mul-add Wat (V * y) (Wi * (y * x))
          ∙ ap (λ t. Wat * (V * y) + t) (sym (mul_assoc Wat Wi (y * x)) ∙ ap (λ t. t * (y * x)) (sym weight)) in
      let e4 : Wat * ((V + Wi * x) * y) ≡ Wat * (V * y) + W * (y * x) = ap (λ t. Wat * t) f1 ∙ f2 in
      let e : at + suc i ≡ suc k = omega in
      rw (e, value-take-suc k T, value-take-suc k acc, value-take-suc i xs, limb, carry, weight-suc k)
        (omega (before, e1, e2, e3, e4))

  -- Above the row, the limbs are as they were.
  post : (j : ℕ) → at + length xs + j ≤ length acc
      → value (take (at + length xs + j) T) + 2 ^ (64 * (at + length xs)) * carry_at acc at xs y (length xs)
        ≡ value (take (at + length xs + j) acc) + 2 ^ (64 * at) * (value xs * y)
  post zero _ =
      let e : at + length xs + 0 ≡ at + length xs = omega in
      let whole_xs = take_of_length-le xs {i = length xs} omega in
      rw e (rw whole_xs at (mid (length xs) omega))
  post (suc j) is_in =
      let k = at + length xs + j in
      let same : get_or T k 0 ≡ get_or acc k 0 =
          get_or-tabulated (length acc) (wanted acc at xs y) k omega ∙ wanted-above acc at xs y k omega in
      let e : at + length xs + suc j ≡ suc k = omega in
      rw (e, value-take-suc k T, value-take-suc k acc, same) (omega (post j omega))

  pub whole : value T + 2 ^ (64 * (at + length xs)) * carry_at acc at xs y (length xs)
      ≡ value acc + 2 ^ (64 * at) * (value xs * y)
  whole =
      let j = length acc - (at + length xs) in
      let all = post j omega in
      let e : at + length xs + j ≡ length acc = omega in
      rw (e, take_of_length-le T (omega (length-tabulated (length acc) (wanted acc at xs y))),
          take_of_length-le acc omega) at all

-- One limb of B: the word from A, the limb of `acc` and the carry make the row's limb, and the
-- two chains' carries out make the row's next carry.
b-step : (t v e e' P C a : ℕ) (g : Bool)
    → t + 2 ^ 64 * e' ≡ P + e
    → e + cond g 1 0 ≡ C
    → v ≡ a
    → (t + (v + cond g 1 0)) % 2 ^ 64 + 2 ^ 64 * cond (leb (2 ^ 64) (t + (v + cond g 1 0))) 1 0
      ≡ t + (v + cond g 1 0)
    → ((t + (v + cond g 1 0)) % 2 ^ 64 ≡ (a + P + C) % 2 ^ 64)
      × (e' + cond (leb (2 ^ 64) (t + (v + cond g 1 0))) 1 0 ≡ (a + P + C) / 2 ^ 64)
b-step t v e e' P C a g rel inv v_is step = (omega, omega)

-- What the registers become.
abbrev give_to : Register → ℕ → Bool → Registers → Registers
give_to r v f s = set_flags (flags_of size64 v (some f)) (set_general r v s)

abbrev with_sum : Register → ℕ → Registers → Registers
with_sum r n s = give_to r (n % 2 ^ 64) (leb (2 ^ 64) n) s

-- After `test_imm`.
abbrev tested : ℕ → ℕ → Registers → Registers
tested a n s = set_flags (flags_of size64 (bit_and a n) (some false)) s

abbrev product_to : (high low : Register) (lo hi : ℕ) → Registers → Registers
product_to h l lo hi s = set_general h hi (set_general l lo s)

seven : {a0 a1 a2 a3 a4 a5 a6 b0 b1 b2 b3 b4 b5 b6 : ℕ}
    → a0 ≡ b0 → a1 ≡ b1 → a2 ≡ b2 → a3 ≡ b3 → a4 ≡ b4 → a5 ≡ b5 → a6 ≡ b6
    → [ a0, a1, a2, a3, a4, a5, a6 ] ≡ [ b0, b1, b2, b3, b4, b5, b6 ]
seven e0 e1 e2 e3 e4 e5 e6 = rw (e0, e1, e2, e3, e4, e5, e6) refl

-- The low bits of `n`, as `test_imm` and `je` read them.
bit-four : (a n : ℕ) (b : Bool) → a ≡ n → eqb (bit_and a 4) 0 ≡ b
    → cond b (n / 4 % 2 ≡ 0) (n / 4 % 2 ≡ 1)
bit-four a n true an is =
    let e1 : bit_and n 4 ≡ cond (test_bit n 2) 4 0 = bit_and-two-pow 2 n in
    let e2 : test_bit n 2 ≡ eqb (n / 4 % 2) 1 = test_bit_def n 2 in
    grind (e1, e2, rw an at is)
bit-four a n false an is =
    let e1 : bit_and n 4 ≡ cond (test_bit n 2) 4 0 = bit_and-two-pow 2 n in
    let e2 : test_bit n 2 ≡ eqb (n / 4 % 2) 1 = test_bit_def n 2 in
    grind (e1, e2, rw an at is)

bit-two : (a n : ℕ) (b : Bool) → a ≡ n → eqb (bit_and a 2) 0 ≡ b
    → cond b (n / 2 % 2 ≡ 0) (n / 2 % 2 ≡ 1)
bit-two a n true an is =
    let e1 : bit_and n 2 ≡ cond (test_bit n 1) 2 0 = bit_and-two-pow 1 n in
    let e2 : test_bit n 1 ≡ eqb (n / 2 % 2) 1 = test_bit_def n 1 in
    grind (e1, e2, rw an at is)
bit-two a n false an is =
    let e1 : bit_and n 2 ≡ cond (test_bit n 1) 2 0 = bit_and-two-pow 1 n in
    let e2 : test_bit n 1 ≡ eqb (n / 2 % 2) 1 = test_bit_def n 1 in
    grind (e1, e2, rw an at is)

bit-one : (a n : ℕ) (b : Bool) → a ≡ n → eqb (bit_and a 1) 0 ≡ b → cond b (n % 2 ≡ 0) (n % 2 ≡ 1)
bit-one a n true an is =
    let e1 : bit_and n 1 ≡ cond (test_bit n 0) 1 0 = bit_and-one n in
    let e2 : test_bit n 0 ≡ eqb (n / 1 % 2) 1 = test_bit_def n 0 in
    grind (e1, e2, rw an at is)
bit-one a n false an is =
    let e1 : bit_and n 1 ≡ cond (test_bit n 0) 1 0 = bit_and-one n in
    let e2 : test_bit n 0 ≡ eqb (n / 1 % 2) 1 = test_bit_def n 0 in
    grind (e1, e2, rw an at is)

-- ## The code

mod _ (acc : List ℕ) (at : ℕ) (xs : List ℕ) (y : ℕ) where
  abbrev pub arguments : List Argument
  arguments = [ unique_slice (unsigned size64) acc, by_value (unsigned size64) at,
      shared_slice (unsigned size64) xs, by_value (unsigned size64) y ]

  abbrev pub sums : List ℕ
  sums = tabulated (length acc) (wanted acc at xs y)

  abbrev call : List Passed
  call = passed arguments (sums, tt)

  -- Between blocks: limbs below `at + base` are done, and rbx + rbp is the carry into the next.
  record Mid (entry : Entry) (base : ℕ) (s : Registers) (c : Contents) : Type 0 where
    rsp_is : s.general rsp ≡ entry.general rsp
    v0 : s.vector 0 ≡ entry.general rbx
    v1 : s.vector 1 ≡ entry.general rbp
    v2 : s.vector 2 ≡ entry.general r12
    v3 : s.vector 3 ≡ entry.general r13
    v4 : s.vector 4 ≡ entry.general r14
    v5 : s.vector 5 ≡ entry.general r15
    v6 : s.vector 6 ≡ length xs
    rdi_is : s.general rdi ≡ entry.general rdi + 8 * (at + base)
    rsi_is : s.general rsi ≡ entry.general rcx + 8 * base
    rdx_is : s.general rdx ≡ y
    within_n : base ≤ length xs
    b_bit : s.general rbp ≤ 1
    carried : s.general rbx + s.general rbp ≡ carry_at acc at xs y base
    has_source : (j : ℕ) → c 1 j ≡ get_or xs j 0
    filled : IsFilled (at + base) (λ j. get_or acc j 0) (wanted acc at xs y) (c 0)

  mod _ (entry : Entry)
      (bounds : (at + length xs ≤ length acc)
        × entry.general rdi + 8 * length acc < 2 ^ 64
        × entry.general rcx + 8 * length xs < 2 ^ 64
        × 8 * length acc < 2 ^ 63)
      (words : (r : Register) → entry.general r < 2 ^ 64)
      (af : Fit acc) (xf : Fit xs) (yf : y < 2 ^ 64) where
    abbrev this : Job
    this = job code call (some (word size64 (carry_at acc at xs y (length xs)))) entry
'''


def a_lemma(k):
    T, H, Hp = TEMP[k], high(k), prev_high(k)
    idx = at("base", k)
    flag_in = "" if k == 0 else " (f : Bool)"
    has = "" if k == 0 else "\n        → s.flags.carry ≡ some f"
    has_arg = "" if k == 0 else " f has"
    e_in = f"s.general {Hp}" if k == 0 else f"(s.general {Hp} + cond f 1 0)"
    N = f"lo + s.general {Hp}" if k == 0 else f"lo + (s.general {Hp} + cond f 1 0)"
    small = f"omega (hp, cond-le f)" if k else "omega hp"
    body = f"""(within 1 ({idx}) omega
            (next lo hi (N % 2 ^ 64) (leb (2 ^ 64) N) omega hi_lt
              (omega (split, step, p_is))))"""
    if k:
        body = f"""with_flag s f has (λ q. Block this (a_limb {k} rest) q c)
          {body}"""
    return f"""
    -- Chain A, limb {k}: {T} takes the low word of the product plus the high word in {Hp}, and
    -- {H} the high word.
    a{k} : (rest : List Instruction) (base : ℕ) (s : Registers) (c : Contents){flag_in}{has}
        → s.general rsi ≡ entry.general rcx + 8 * base
        → s.general rdx ≡ y
        → ((j : ℕ) → c 1 j ≡ get_or xs j 0)
        → {idx} < length xs
        → s.general {Hp} < 2 ^ 64
        → ((lo hi t : ℕ) (f' : Bool) → t < 2 ^ 64 → hi < 2 ^ 64
            → t + 2 ^ 64 * (hi + cond f' 1 0) ≡ y * get_or xs ({idx}) 0 + {e_in}
            → Block this rest (give_to {T} t f' (product_to {H} {T} lo hi s)) c)
        → Block this (a_limb {k} rest) s c
    a{k} rest base s c{has_arg} rsi_is rdx_is src fits hp next =
        let P = s.general rdx * c 1 ({idx}) in
        let p_is : P ≡ y * get_or xs ({idx}) 0 = rw (rdx_is, src ({idx})) in
        let p_le : y * get_or xs ({idx}) 0 ≤ (2 ^ 64 - 1) * (2 ^ 64 - 1) =
            mul-le-mul {{n₂ = 2 ^ 64 - 1}} {{m₂ = 2 ^ 64 - 1}} (omega yf) (omega (xf ({idx}))) in
        let lo = P % 2 ^ 64 in
        let hi = P / 2 ^ 64 in
        let hi_lt : hi < 2 ^ 64 = omega (p_is, p_le) in
        let split : lo + 2 ^ 64 * hi ≡ P = mod-add-div P (2 ^ 64) in
        let N = {N} in
        let step = sum-step N ({small}) in
        {body}
"""


def b_lemma_sub(k):
    T = TEMP[k]
    idx = at("base", k)
    nxt = at("base", k + 1)
    return f"""
    -- Chain B, limb {k}: {T} is taken from `acc` at `idx`, and the row's limb is stored there.
    b{k} : (rest : List Instruction) (base idx idx' e e' : ℕ) (s : Registers) (c : Contents) (g : Bool)
        → s.flags.carry ≡ some g
        → s.general rdi ≡ entry.general rdi + 8 * (at + base)
        → idx ≡ at + base + {k}
        → idx + 1 ≡ idx'
        → {idx} < length xs
        → s.general {T} < 2 ^ 64
        → s.general {T} + 2 ^ 64 * e' ≡ y * get_or xs ({idx}) 0 + e
        → e + cond g 1 0 ≡ carry_at acc at xs y ({idx})
        → IsFilled idx (λ j. get_or acc j 0) (wanted acc at xs y) (c 0)
        → ((r : ℕ) (g' : Bool) → e' + cond g' 1 0 ≡ carry_at acc at xs y ({nxt})
            → IsFilled idx' (λ j. get_or acc j 0) (wanted acc at xs y) (stored size64 idx 1 r (c 0))
            → Block this rest (give_to rax r g' (set_general rax (c 0 idx) s)) (with_area 0 (stored size64 idx 1 r (c 0)) c))
        → Block this (b_limb {k} rest) s c
    b{k} rest base idx idx' e e' s c g has rdi_is idx_is is_next fits tf rel inv filled next =
        let v = c 0 idx in
        let idx_at : idx ≡ at + ({idx}) = omega idx_is in
        let v_is : v ≡ get_or acc (at + ({idx})) 0 =
            filled.above idx omega ∙ ap (λ j. get_or acc j 0) idx_at in
        let v_lt : v < 2 ^ 64 = omega (v_is, af (at + ({idx}))) in
        let N = s.general {T} + cond g 1 0 in
        let both = b-step (s.general {T}) v e e' (y * get_or xs ({idx}) 0) (carry_at acc at xs y ({idx}))
            (get_or acc (at + ({idx})) 0) g rel inv v_is tf v_lt in
        let next_is : {nxt} ≡ {idx} + 1 = omega in
        let carry_next = ap (carry_at acc at xs y) next_is ∙ carry_at-next acc at xs y ({idx}) in
        let in_row = wanted-in acc at xs y ({idx}) fits in
        with_flag s g has (λ q. Block this (b_limb {k} rest) q c)
          (within 0 idx omega (within 0 idx omega
            (next ((v + 2 ^ 64 - N) % 2 ^ 64) (ltb v N) (both.1 ∙ sym carry_next)
              (fills-to filled
                (λ i is_in.
                    let first : idx + i ≡ at + ({idx}) = omega (idx_is, is_in) in
                    rw (lane-first size64 i _ is_in, ap (wanted acc at xs y) first, in_row)
                      (omega both.0))
                is_next))))
"""


def b_lemma(k):
    if SUBTRACT:
        return b_lemma_sub(k)
    T = TEMP[k]
    idx = at("base", k)
    nxt = at("base", k + 1)
    return f"""
    -- Chain B, limb {k}: {T} is added into `acc` at `idx`, and the row's limb is stored there.
    b{k} : (rest : List Instruction) (base idx idx' e e' : ℕ) (s : Registers) (c : Contents) (g : Bool)
        → s.flags.carry ≡ some g
        → s.general rdi ≡ entry.general rdi + 8 * (at + base)
        → idx ≡ at + base + {k}
        → idx + 1 ≡ idx'
        → {idx} < length xs
        → s.general {T} < 2 ^ 64
        → s.general {T} + 2 ^ 64 * e' ≡ y * get_or xs ({idx}) 0 + e
        → e + cond g 1 0 ≡ carry_at acc at xs y ({idx})
        → IsFilled idx (λ j. get_or acc j 0) (wanted acc at xs y) (c 0)
        → ((r : ℕ) (g' : Bool) → e' + cond g' 1 0 ≡ carry_at acc at xs y ({nxt})
            → IsFilled idx' (λ j. get_or acc j 0) (wanted acc at xs y) (stored size64 idx 1 r (c 0))
            → Block this rest (give_to {T} r g' s) (with_area 0 (stored size64 idx 1 r (c 0)) c))
        → Block this (b_limb {k} rest) s c
    b{k} rest base idx idx' e e' s c g has rdi_is idx_is is_next fits tf rel inv filled next =
        let v = c 0 idx in
        let idx_at : idx ≡ at + ({idx}) = omega idx_is in
        let v_is : v ≡ get_or acc (at + ({idx})) 0 =
            filled.above idx omega ∙ ap (λ j. get_or acc j 0) idx_at in
        let v_lt : v < 2 ^ 64 = omega (v_is, af (at + ({idx}))) in
        let N = s.general {T} + (v + cond g 1 0) in
        let step = sum-step N (omega (tf, v_lt, cond-le g)) in
        let both = b-step (s.general {T}) v e e' (y * get_or xs ({idx}) 0) (carry_at acc at xs y ({idx}))
            (get_or acc (at + ({idx})) 0) g rel inv v_is step in
        let next_is : {nxt} ≡ {idx} + 1 = omega in
        let carry_next : carry_at acc at xs y ({nxt})
            ≡ (get_or acc (at + ({idx})) 0 + y * get_or xs ({idx}) 0 + carry_at acc at xs y ({idx})) / 2 ^ 64 =
            ap (carry_at acc at xs y) next_is ∙ carry_at-next acc at xs y ({idx}) in
        let in_row = wanted-in acc at xs y ({idx}) fits in
        with_flag s g has (λ q. Block this (b_limb {k} rest) q c)
          (within 0 idx omega (within 0 idx omega
            (next (N % 2 ^ 64) (leb (2 ^ 64) N) (omega (both.1, carry_next))
              (fills-to filled
                (λ i is_in.
                    let first : idx + i ≡ at + ({idx}) = omega (idx_is, is_in) in
                    rw (lane-first size64 i _ is_in, ap (wanted acc at xs y) first, in_row)
                      (omega both.0))
                is_next))))
"""


def mid_copy(m, indent, base_expr, rdi=None, rsi=None, rbx=None, carried=None, b_bit=None, filled=None,
             within_n=None):
    f = dict(
        rsp_is=f"{m}.rsp_is", v0=f"{m}.v0", v1=f"{m}.v1", v2=f"{m}.v2", v3=f"{m}.v3", v4=f"{m}.v4",
        v5=f"{m}.v5", v6=f"{m}.v6", rdi_is=rdi or f"{m}.rdi_is", rsi_is=rsi or f"{m}.rsi_is",
        rdx_is=f"{m}.rdx_is", within_n=within_n or f"{m}.within_n", b_bit=b_bit or f"{m}.b_bit",
        carried=carried or f"{m}.carried", has_source=f"{m}.has_source", filled=filled or f"{m}.filled")
    pad = " " * indent
    return "record {\n" + "".join(f"{pad}  {k} = {v};\n" for k, v in f.items()) + pad + "}"


def block_lemma(b):
    # The tails after each part of the block, as the spec builds them.
    def a_tail(k):  # the code after chain A's limb k
        return f"a_from {k + 1} {b - k - 1} (fold {b} (b_part {b} rest))"

    def b_tail(k):
        return f"b_from {k + 1} {b - k - 1} (save {b} rest)"

    lines = []
    lines.append(f"""
    -- A block of {b}: chain A through all {b} limbs, then chain B.
    block{b} : (rest : List Instruction) (base : ℕ) (s : Registers) (c : Contents)
        → base + {b} ≤ length xs
        → Mid entry base s c
        → ((s' : Registers) (c' : Contents) → Mid entry (base + {b}) s' c'
            → s'.general rcx ≡ s.general rcx → Block this rest s' c')
        → Block this (block {b} rest) s c
    block{b} rest base s c fits now next =
        let h_lt : s.general rbx < 2 ^ 64 =
            omega (now.carried, carry_at-lt acc at xs y af xf yf base) in""")
    state = "s"
    for k in range(b):
        T, H = TEMP[k], high(k)
        if k == 0:
            call = f"a0 ({a_tail(0)}) base s c now.rsi_is now.rdx_is now.has_source (omega) h_lt"
        else:
            call = (f"a{k} ({a_tail(k)}) base s{k} c f{k} refl now.rsi_is now.rdx_is now.has_source "
                    f"(omega) hi{k - 1}_lt")
        lines.append(f"""        {call}
          λ lo{k} hi{k} t{k} f{k + 1} t{k}_lt hi{k}_lt rel{k}.
        let s{k + 1} = give_to {T} t{k} f{k + 1} (product_to {H} {T} lo{k} hi{k} {state}) in""")
        state = f"s{k + 1}"
    last = b - 1
    e_last = f"hi{last} + (0 + cond f{b} 1 0)"
    if b == 1:
        lines.append(f"""        let sA0 = with_sum rax ({e_last}) s1 in
        let sA = set_general rbx (({e_last}) % 2 ^ 64) sA0 in""")
    else:
        lines.append(f"""        let sA = with_sum rbx ({e_last}) s{b} in""")
    lines.append("""        let b_in = s.general rbp in
        let sF = give_to rbp ((0 + 2 ^ 64 - b_in) % 2 ^ 64) (ltb 0 b_in) sA in
        let g0_is : s.general rbx + cond (ltb 0 b_in) 1 0 ≡ carry_at acc at xs y base =
            omega (now.carried, neg-bit b_in now.b_bit) in""")
    st, cont = "sF", "c"
    for k in range(b):
        e = "(s.general rbx)" if k == 0 else f"(hi{k - 1} + cond f{k} 1 0)"
        e2 = f"(hi{k} + cond f{k + 1} 1 0)"
        idx = "(at + base)" if k == 0 else f"(at + base + {k})"
        idx2 = f"(at + (base + {b}))" if k == b - 1 else f"(at + base + {k + 1})"
        g = "(ltb 0 b_in)" if k == 0 else f"g{k}"
        inv = "g0_is" if k == 0 else f"carry{k}"
        filled = "now.filled" if k == 0 else f"filled{k}"
        given = (f"give_to rax r{k} g{k + 1} (set_general rax ({cont} 0 {idx}) {st})" if SUBTRACT
                 else f"give_to {TEMP[k]} r{k} g{k + 1} {st}")
        lines.append(f"""        b{k} ({b_tail(k)}) base {idx} {idx2} {e} {e2} {st} {cont} {g} refl now.rdi_is
          (omega) (omega) (omega) t{k}_lt rel{k} {inv} {filled}
          λ r{k} g{k + 1} carry{k + 1} filled{k + 1}.
        let c{k + 1} = with_area 0 (stored size64 {idx} 1 r{k} ({cont} 0)) {cont} in
        let sB{k + 1} = {given} in""")
        st, cont = f"sB{k + 1}", f"c{k + 1}"
    rec = mid_copy("now", 10, f"base + {b}",
                   rdi="omega (now.rdi_is, bounds.1, fits, bounds.0)",
                   rsi="omega (now.rsi_is, bounds.2, fits)",
                   b_bit=f"omega (cond-le g{b})",
                   carried=(f"omega (carry{b}, cond-le f{b}, cond-le g{b}, "
                            f"carry_at-lt acc at xs y af xf yf (base + {b}))"),
                   filled=f"filled{b}", within_n="fits")
    lines.append(f"""        next _ _ ({rec})
          refl
""")
    return "\n".join(lines)


def loops():
    def rec(m, indent, **kw):
        return mid_copy(m, indent, None, **kw)

    return f"""
    by_finish : (base : ℕ) (s : Registers) (c : Contents) → base ≡ length xs → Mid entry base s c
        → From this finish s c
    by_finish base s c at_end now =
        let n = length xs in
        let lt = carry_at-lt acc at xs y af xf yf base in
        let ends = ap (carry_at acc at xs y) at_end in
        let back : (v : ℕ) (r : Register) → v ≡ entry.general r → lane size64 0 v ≡ entry.general r =
            λ v r is. lane-first size64 0 v omega ∙ omega (is, words r) in
        run (seven now.rsp_is (back _ rbx now.v0) (back _ rbp now.v1) (back _ r12 now.v2)
            (back _ r13 now.v3) (back _ r14 now.v4) (back _ r15 now.v5),
          omega (now.carried, lt, ends),
          (λ j is_in.
              let cases : (j < at + n) ⊎ (at + n ≤ j) = omega in
              let mine : c 0 j ≡ wanted acc at xs y j = elim cases [
                  | inl low ↦ now.filled.below j (omega (at_end, low))
                  | inr high ↦
                      now.filled.above j (omega (at_end, high)) ∙ sym (wanted-above acc at xs y j high)
                ] in
              mine ∙ sym (get_or-tabulated (length acc) (wanted acc at xs y) j is_in),
            tt))

    by_one : (base : ℕ) (s : Registers) (c : Contents)
        → s.general rcx ≡ length xs
        → base + length xs % 2 ≡ length xs
        → Mid entry base s c
        → From this one s c
    by_one base s c rcx_is total now =
        let n = length xs in
        run
          ( λ unset.
              let bit = bit-one (s.general rcx) n true rcx_is unset in
              by_finish base _ _ (omega (total, bit)) ({rec("now", 14)})
          , λ isset.
              let bit = bit-one (s.general rcx) n false rcx_is isset in
              block1 after_one base (tested (s.general rcx) 1 s) c (omega (total, bit)) ({rec("now", 14)})
                λ s1 c1 m1 same1.
                  by_finish (base + 1) s1 c1 (omega (total, bit)) m1
          )

    by_two : (base : ℕ) (s : Registers) (c : Contents)
        → s.general rcx ≡ length xs
        → base + length xs % 4 ≡ length xs
        → Mid entry base s c
        → From this two s c
    by_two base s c rcx_is total now =
        let n = length xs in
        run
          ( λ unset.
              let bit = bit-two (s.general rcx) n true rcx_is unset in
              by_one base _ _ rcx_is (omega (total, bit)) ({rec("now", 14)})
          , λ isset.
              let bit = bit-two (s.general rcx) n false rcx_is isset in
              block2 after_two base (tested (s.general rcx) 2 s) c (omega (total, bit)) ({rec("now", 14)})
                λ s2 c2 m2 same2.
                  by_one (base + 2) s2 c2 (same2 ∙ rcx_is) (omega (total, bit)) m2
          )

    by_tail : (base : ℕ) (s : Registers) (c : Contents)
        → base + length xs % 8 ≡ length xs
        → Mid entry base s c
        → From this tail s c
    by_tail base s c total now =
        let n = length xs in
        let L = lane size64 0 (s.vector 6) in
        let back : L ≡ n = lane-first size64 0 _ omega ∙ omega (now.v6, bounds.2) in
        run
          ( λ unset.
              let bit = bit-four (lane size64 0 (s.vector 6)) n true back unset in
              by_two base _ _ back (omega (total, bit)) ({rec("now", 14)})
          , λ isset.
              let bit = bit-four (lane size64 0 (s.vector 6)) n false back isset in
              block4 after_four base (tested L 4 (set_general rcx L s)) c (omega (total, bit)) ({rec("now", 14)})
                λ s4 c4 m4 same4.
                  by_two (base + 4) s4 c4 (same4 ∙ back) (omega (total, bit)) m4
          )

    by_blocks : (left base : ℕ) (s : Registers) (c : Contents)
        → s.general rcx ≤ left
        → 1 ≤ s.general rcx
        → base + 8 * s.general rcx + length xs % 8 ≡ length xs
        → Mid entry base s c
        → From this blocks s c
    by_blocks zero base s c fuel pos total now = absurd (omega)
    by_blocks (suc left) base s c fuel pos total now =
        run (block8 after_eight base s c (omega) now λ s8 c8 m8 same8.
          let after = (s8.general rcx + 2 ^ 64 - 1) % 2 ^ 64 in
          let lower : after ≡ s.general rcx - 1 = omega (same8, pos, total) in
          ( λ again.
              let is_more : 1 ≤ after = not-eqb after true again in
              by_blocks left (base + 8) _ _ omega omega omega ({rec("m8", 14)})
          , λ ended.
              let is_last : after ≡ 0 = not-eqb after false ended in
              by_tail (base + 8) _ _ omega ({rec("m8", 14)})
          ))
"""


IMPLEMENTS = r'''
  abbrev Above : List ℕ → Type 0
  Above l = (k : ℕ) → at + length xs ≤ k → get_or l k 0 ≡ get_or acc k 0

  sums-above : at + length xs ≤ length acc → Above sums
  sums-above fits k high =
      let cases : (k < length acc) ⊎ (length acc ≤ k) = omega in
      elim cases [
        | inl is_in ↦
            get_or-tabulated (length acc) (wanted acc at xs y) k is_in ∙ wanted-above acc at xs y k high
        | inr past ↦
            get_or-eq_default sums 0 {n = k} (omega (length-tabulated (length acc) (wanted acc at xs y), past))
            ∙ sym (get_or-eq_default acc 0 {n = k} past)
      ]

  sums-fit : Fit acc → Fit xs → y < 2 ^ 64 → (i : ℕ) → i < length sums → get_or sums i 0 < 2 ^ 64
  sums-fit af xf yf i is_in =
      let L = length acc in
      let n = length xs in
      let at_i = get_or-tabulated L (wanted acc at xs y) i (omega (length-tabulated L (wanted acc at xs y))) in
      let cases : (i < at) ⊎ ((at ≤ i × i < at + n) ⊎ (at + n ≤ i)) = omega in
      let w_fit : wanted acc at xs y i < 2 ^ 64 = elim cases [
          | inl low ↦ omega (wanted-below acc at xs y i low, af i)
          | inr (inl inside) ↦
              let e : at + (i - at) ≡ i = omega in
              omega (rw e at (wanted-in acc at xs y (i - at) (omega inside)))
          | inr (inr high) ↦ omega (wanted-above acc at xs y i high, af i)
        ] in
      omega (at_i, w_fit)

  -- The contract, as a pair.
  abbrev pub Allowed : ℕ → List ℕ × Unit {0} → Type 0
  Allowed r left =
      (value left.0 + 2 ^ (64 * (at + length xs)) * r ≡ value acc + 2 ^ (64 * at) * (value xs * y))
      × Above left.0

  -- `Allows` is the contract in whatever form the caller states it.
  pub implements : (Allows : ℕ → List ℕ × Unit {0} → Type 0)
      → ((r : ℕ) (left : List ℕ × Unit {0}) → Allowed r left → Allows r left)
      → ((r : ℕ) (left : List ℕ × Unit {0}) → Allows r left → Allowed r left)
      → at + length xs ≤ length acc → Fit acc → Fit xs → y < 2 ^ 64
      → Implements body arguments (some (unsigned size64)) Allows
  implements Allows into from fits af xf yf = record {
    result = carry_at acc at xs y (length xs);
    left = (sums, tt);
    is_valid =
        (carry_at-lt acc at xs y af xf yf (length xs),
          ((length-tabulated _ _,
              λ i is_in. sums-fit af xf yf i (omega (is_in, length-tabulated (length acc) (wanted acc at xs y)))),
            tt));
    is_allowed = into _ _ (whole acc at xs y fits, sums-above fits);
    is_only = λ other others valid given.
        let allows = from other others given in
        let L = length acc in
        let lm = length-tabulated L (wanted acc at xs y) in
        let fo = limbs-of-get_or others.0 (λ i is_in. valid.1.0.1 i (omega valid.1.0.0)) in
        let fm = limbs-of-get_or sums (sums-fit af xf yf) in
        let both = only-above acc (at + length xs) others.0 sums (carry_at acc at xs y (length xs)) other
            valid.1.0.0 lm fo fm allows.1 (sums-above fits) (allows.0 ∙ sym (whole acc at xs y fits)) fits in
        (both.0, λ i. (both.1 i, tt));
    computes = begin omega λ entry known.
        let passes = known.passes in
        let n = length xs in
        let at_is : entry.general rdx ≡ at = omega in
        let r8_is : entry.general r8 ≡ n = omega in
        let y_is : entry.general r9 ≡ y = omega in
        let q = entry.general r8 / 8 in
        let bounds : (at + length xs ≤ length acc)
            × entry.general rdi + 8 * length acc < 2 ^ 64
            × entry.general rcx + 8 * length xs < 2 ^ 64
            × 8 * length acc < 2 ^ 63 = (fits, omega, omega, omega) in
        ( λ no_blocks.
            let raw : bit_and q q ≡ 0 = eqb-zero _ true no_blocks in
            let none : q ≡ 0 = sym (bit_and_self q) ∙ raw in
            by_tail entry bounds known.are_words af xf yf 0 _ _ (omega (none, r8_is)) (record {
                rsp_is = refl;
                v0 = refl;
                v1 = refl;
                v2 = refl;
                v3 = refl;
                v4 = refl;
                v5 = refl;
                v6 = r8_is;
                rdi_is = omega (at_is, bounds.1);
                rsi_is = omega;
                rdx_is = y_is;
                within_n = omega;
                b_bit = omega;
                carried = omega (carry_at-zero acc at xs y);
                has_source = λ _. refl;
                filled = record {
                  below = λ j is_below. sym (wanted-below acc at xs y j (omega is_below));
                  above = λ _ _. refl;
                };
              })
        , λ has_blocks.
            let raw : 1 ≤ bit_and q q = eqb-zero _ false has_blocks in
            let some_blocks : 1 ≤ q = rw (bit_and_self q) at raw in
            by_blocks entry bounds known.are_words af xf yf n 0 _ _ (omega r8_is) some_blocks
              (omega r8_is) (record {
                rsp_is = refl;
                v0 = refl;
                v1 = refl;
                v2 = refl;
                v3 = refl;
                v4 = refl;
                v5 = refl;
                v6 = r8_is;
                rdi_is = omega (at_is, bounds.1);
                rsi_is = omega;
                rdx_is = y_is;
                within_n = omega;
                b_bit = omega;
                carried = omega (carry_at-zero acc at xs y);
                has_source = λ _. refl;
                filled = record {
                  below = λ j is_below. sym (wanted-below acc at xs y j (omega is_below));
                  above = λ _ _. refl;
                };
              })
        );
  }
'''


# What `sub_mul_1`'s proof has instead, in `HEADER` and `IMPLEMENTS`: each text occurs there once.
SUB = [
    ("-- `add_mul_1`'s code meets", "-- `sub_mul_1`'s code meets"),
    ("specs.AddMul1 use\n    a_from, a_limb, after_eight, after_four, after_one, after_two, b_from, b_limb, b_part, block,\n"
     "    blocks, body, code, finish, fold, one, save, tail, two\n",
     "specs.AddMul1 use a_from, a_limb, after_one, blocks, finish, fold, one, save, tail, two\n"
     "from Rattle.limbs_asm.specs.SubMul1 use after_eight, after_four, after_two, b_from, b_limb, b_part, block, body, code\n"
     "from Rattle.limbs_asm.crate.proofs.SubFrom use diff-split\n"),
    ("-- The carry into limb `at + i` of `acc + 2", "-- What is owed at limb `at + i` of `acc - 2"),
    ("""    (get_or acc (at + i) 0 + y * get_or xs i 0 + carry_at acc at xs y i) / 2 ^ 64

pub carry_at-zero""", """    (y * get_or xs i 0 + carry_at acc at xs y i + (2 ^ 64 - 1 - get_or acc (at + i) 0)) / 2 ^ 64

pub carry_at-zero"""),
    ("""      ≡ (get_or acc (at + i) 0 + y * get_or xs i 0 + carry_at acc at xs y i) / 2 ^ 64
""", """      ≡ (y * get_or xs i 0 + carry_at acc at xs y i + (2 ^ 64 - 1 - get_or acc (at + i) 0)) / 2 ^ 64
"""),
    ("sum_limb acc at xs y i = (get_or acc (at + i) 0 + y * get_or xs i 0 + carry_at acc at xs y i) % 2 ^ 64\n",
     """sum_limb acc at xs y i = row_limb (get_or acc (at + i) 0) (y * get_or xs i 0 + carry_at acc at xs y i)

-- A limb of the row, and what it owes above.
limb-split : (a S : ℕ) → a < 2 ^ 64 → row_limb a S + S ≡ a + 2 ^ 64 * ((S + (2 ^ 64 - 1 - a)) / 2 ^ 64)
limb-split a S small =
    let u = (S + (2 ^ 64 - 1 - a)) / 2 ^ 64 in
    let split = mod-add-div (S + (2 ^ 64 - 1 - a)) (2 ^ 64) in
    let low : S ≤ a + 2 ^ 64 * u = omega (split, small) in
    let high : a + 2 ^ 64 * u - S < 2 ^ 64 = omega (split, small) in
    omega (mod-eq_of_lt high, low)
"""),
    ("abbrev pub sum_limb :", """-- `a - S` with what it borrows, a multiple of `2 ^ 64`.
abbrev pub row_limb : ℕ → ℕ → ℕ
row_limb a S = (a + 2 ^ 64 * ((S + (2 ^ 64 - 1 - a)) / 2 ^ 64) - S) % 2 ^ 64

abbrev pub sum_limb :"""),
    ("from native.Nat use add-mul, mod-add-div,", "from native.Nat use add-mul, mod-add-div, mod-eq_of_lt,"),
    ("omega (step, below, p, af (at + i))", "omega (step, below, p)"),
    ("(fits : at + length xs ≤ length acc) where", "(fits : at + length xs ≤ length acc) (af : Fit acc) where"),
    ("""      → value (take (at + i) T) + 2 ^ (64 * (at + i)) * carry_at acc at xs y i
        ≡ value (take (at + i) acc) + 2 ^ (64 * at) * (value (take i xs) * y)
""", """      → value (take (at + i) T) + 2 ^ (64 * at) * (value (take i xs) * y)
        ≡ value (take (at + i) acc) + 2 ^ (64 * (at + i)) * carry_at acc at xs y i
"""),
    ("""      let s = a + y * x + c in
""", """      let S = y * x + c in
      let u = (S + (2 ^ 64 - 1 - a)) / 2 ^ 64 in
      let r = row_limb a S in
"""),
    ("get_or T k 0 ≡ s % 2 ^ 64 =", "get_or T k 0 ≡ r ="),
    ("carry_at acc at xs y (suc i) ≡ s / 2 ^ 64 =", "carry_at acc at xs y (suc i) ≡ u ="),
    ("""      let split : s % 2 ^ 64 + 2 ^ 64 * (s / 2 ^ 64) ≡ s = mod-add-div s (2 ^ 64) in
      let e1 : W * (s % 2 ^ 64) + W * (2 ^ 64 * (s / 2 ^ 64)) ≡ W * s =
          sym (mul-add W (s % 2 ^ 64) (2 ^ 64 * (s / 2 ^ 64))) ∙ ap (λ t. W * t) split in
      let e2 : W * s ≡ W * a + W * (y * x) + W * c =
          mul-add W (a + y * x) c ∙ ap (λ t. t + W * c) (mul-add W a (y * x)) in
      let e3 : 2 ^ 64 * W * (s / 2 ^ 64) ≡ W * (2 ^ 64 * (s / 2 ^ 64)) =
          ap (λ t. t * (s / 2 ^ 64)) (mul_comm (2 ^ 64) W) ∙ mul_assoc W (2 ^ 64) (s / 2 ^ 64) in
""", """      let e1 : W * r + W * S ≡ W * a + W * (2 ^ 64 * u) =
          sym (mul-add W r S) ∙ ap (λ t. W * t) (limb-split a S (af k)) ∙ mul-add W a (2 ^ 64 * u) in
      let e2 : W * S ≡ W * (y * x) + W * c = mul-add W (y * x) c in
      let e3 : 2 ^ 64 * W * u ≡ W * (2 ^ 64 * u) =
          ap (λ t. t * u) (mul_comm (2 ^ 64) W) ∙ mul_assoc W (2 ^ 64) u in
"""),
    ("""      → value (take (at + length xs + j) T) + 2 ^ (64 * (at + length xs)) * carry_at acc at xs y (length xs)
        ≡ value (take (at + length xs + j) acc) + 2 ^ (64 * at) * (value xs * y)
""", """      → value (take (at + length xs + j) T) + 2 ^ (64 * at) * (value xs * y)
        ≡ value (take (at + length xs + j) acc) + 2 ^ (64 * (at + length xs)) * carry_at acc at xs y (length xs)
"""),
    ("""  pub whole : value T + 2 ^ (64 * (at + length xs)) * carry_at acc at xs y (length xs)
      ≡ value acc + 2 ^ (64 * at) * (value xs * y)
""", """  pub whole : value T + 2 ^ (64 * at) * (value xs * y)
      ≡ value acc + 2 ^ (64 * (at + length xs)) * carry_at acc at xs y (length xs)
"""),
    ("-- One limb of B: the word from A, the limb of `acc` and the carry make the row's limb, and the\n"
     "-- two chains' carries out make the row's next carry.\n",
     "-- One limb of B: the limb of `acc` less the word from A and the borrow is the row's limb, and A's\n"
     "-- carry and B's borrow make what is owed next.\n"),
    ("""    → (t + (v + cond g 1 0)) % 2 ^ 64 + 2 ^ 64 * cond (leb (2 ^ 64) (t + (v + cond g 1 0))) 1 0
      ≡ t + (v + cond g 1 0)
    → ((t + (v + cond g 1 0)) % 2 ^ 64 ≡ (a + P + C) % 2 ^ 64)
      × (e' + cond (leb (2 ^ 64) (t + (v + cond g 1 0))) 1 0 ≡ (a + P + C) / 2 ^ 64)
b-step t v e e' P C a g rel inv v_is step = (omega, omega)
""", """    → t < 2 ^ 64 → v < 2 ^ 64
    → ((v + 2 ^ 64 - (t + cond g 1 0)) % 2 ^ 64 ≡ row_limb a (P + C))
      × (e' + cond (ltb v (t + cond g 1 0)) 1 0 ≡ (P + C + (2 ^ 64 - 1 - a)) / 2 ^ 64)
b-step t v e e' P C a g rel inv v_is ht hv =
    let b = cond g 1 0 in
    let b' = cond (ltb v (t + b)) 1 0 in
    let r = (v + 2 ^ 64 - (t + b)) % 2 ^ 64 in
    let r_lt : r < 2 ^ 64 = omega in
    let step : r + (t + b) ≡ v + 2 ^ 64 * b' = diff-split v t b hv ht (cond-le g) in
    let u = (P + C + (2 ^ 64 - 1 - a)) / 2 ^ 64 in
    let same : P + C + (2 ^ 64 - 1 - a) ≡ 2 ^ 64 * (e' + b') + (2 ^ 64 - 1 - r) = omega (rel, inv, v_is, hv, step, r_lt) in
    let u_is : e' + b' ≡ u = omega (same, r_lt) in
    let row = limb-split a (P + C) (omega (v_is, hv)) in
    (omega (row, rel, inv, v_is, step, ap (λ t. 2 ^ 64 * t) u_is), u_is)
"""),
    ("""      (value left.0 + 2 ^ (64 * (at + length xs)) * r ≡ value acc + 2 ^ (64 * at) * (value xs * y))
""", """      (value left.0 + 2 ^ (64 * at) * (value xs * y) ≡ value acc + 2 ^ (64 * (at + length xs)) * r)
"""),
    ("is_allowed = into _ _ (whole acc at xs y fits, sums-above fits);", "is_allowed = into _ _ (whole acc at xs y fits af, sums-above fits);"),
    ("""        let both = only-above acc (at + length xs) others.0 sums (carry_at acc at xs y (length xs)) other
            valid.1.0.0 lm fo fm allows.1 (sums-above fits) (allows.0 ∙ sym (whole acc at xs y fits)) fits in
        (both.0, λ i. (both.1 i, tt));
""", """        let Wp = 2 ^ (64 * (at + length xs)) in
        let c = carry_at acc at xs y (length xs) in
        let same : value others.0 + Wp * c ≡ value sums + Wp * other = omega (allows.0, whole acc at xs y fits af) in
        let both = only-above acc (at + length xs) others.0 sums other (carry_at acc at xs y (length xs))
            valid.1.0.0 lm fo fm allows.1 (sums-above fits) same fits in
        (sym both.0, λ i. (both.1 i, tt));
"""),
]


def main(sub):
    global SUBTRACT
    SUBTRACT = sub
    header, implements = HEADER, IMPLEMENTS
    if sub:
        for old, new in SUB:
            assert header.count(old) + implements.count(old) == 1, old
            header, implements = header.replace(old, new), implements.replace(old, new)
        header = header.replace("sum_limb", "diff_limb")
    out = [header]
    for k in range(8):
        out.append(a_lemma(k))
    for k in range(8):
        out.append(b_lemma(k))
    for b in (1, 2, 4, 8):
        out.append(block_lemma(b))
    out.append(loops())
    out.append(implements)
    with open(f"limbs/asm/proofs/{'Sub' if sub else 'Add'}Mul1.antt", "w") as f:
        f.write("".join(out))


if __name__ == "__main__":
    main(False)
    main(True)
