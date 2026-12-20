# Algorithms

Every public or internal function: the algorithm it uses, its cost, and what is known to be
slower than it needs to be. This is where to look for what to speed up. Update it in the same
change as the function.

Notation: `n` is the limb count of the larger operand, `m` of the smaller. Times are worst-case
word operations. "Alloc" counts heap allocations. A function that is fast enough has `—` under
"Known costs".

## `limbs/*`: limb slices

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `limbs_cmp::cmp_same_length` | Compare from the top limb down | O(n) | 0 | — |
| `limbs_add::add` | Schoolbook with carry (Knuth §4.3.1 A); takes either operand as the longer | O(n) | 1 | Branches on `i < len` for both inputs every limb, where two loops (common part, then carry through the rest) would not. No in-place form (`xs += ys`), which `AddAssign` needs. |
| `limbs_sub::sub` | Schoolbook with borrow (Knuth §4.3.1 S); requires `ys ≤ xs` | O(n) | 1 | As `add`: a branch per limb on `i < ys.len()`, no in-place form. Doesn't stop early once `ys` is used up and no borrow remains, so subtracting a small number from a large one still costs O(n) work plus the copy. |
| `limbs_shift::shl` | Zero limbs for the whole-limb part (`vec!`), then each limb through a 128-bit word: low half out, high half carried | O(n + k/64) | 1 | When `k % 64 == 0` it still does the 128-bit shift per limb, where a plain copy would do. |
| `limbs_shift::shr` | From the top down through a 128-bit word, remainder below `2 ^ (k % 64)` carried down; zero-filled output written by index | O(n − k/64) | 1 | Zero-fills the output before writing every limb. Same `k % 64 == 0` case as `shl`. |
| `limbs_logic::and` | Limb by limb over the shorter operand | O(m) | 1 | — |
| `limbs_logic::or`, `limbs_logic::xor` | Limb by limb over the longer operand, missing limbs read as 0 | O(n) | 1 | A branch per limb on `i < len` for both inputs; two loops (common part, then copy the rest) would not. |
| `limbs_mul::mul_limb` | Schoolbook with one-limb multiplier (`carrying_mul` per limb) | O(n) | 1 | — |
| `limbs_div::div_mod_limb` | Möller–Granlund Algorithm 7: normalize `d` by its leading zeros, shift each dividend limb as it is read (`split_shift`), then `div_2_by_1` from the top limb down; shift the remainder back | O(n) | 1 | **Slower than the hardware division on this machine** (Sapphire Rapids, 8.4 vs 7.5 ns/limb long, 15.5 vs 13.4 at one limb; `benches/div_limb`) because of `div_2_by_1`'s exact 128-bit form, below. Short dividends would be faster by the hardware division directly (C experiment: it wins below about 4 limbs). Zero-fills the output before writing it. |
| `limbs_div::split_shift` | `x · 2^k` as two words, by one 128-bit shift | O(1) | 0 | — |
| `limbs_div::reciprocal` | `⌊(2^128 − 1) / d⌋ − 2^64` by one 128-bit division | O(1), one `u128` division | 0 | Möller–Granlund Algorithm 2 (table lookup and four refinements, no division) is faster; Azurite proves it (`Azurite/UInt64/Reciprocal.lean`). Matters for short dividends. |
| `limbs_div::div_2_by_1` | Möller–Granlund Algorithm 4, with the words kept exact in 128 bits: estimate `q` from the reciprocal, correct down once without a branch (taken about half the time), then up once with a branch (rare) (Theorem 2) | O(1), 2 widening multiplications | 0 | The dependency chain from one limb's remainder to the next is about 24 cycles: the 128-bit product `q·d`, compares and subtractions. The paper's 64-bit form, which needs only the low word of `q·d` and compares with the low word of the estimate, is about 14 (C experiment on this machine: 9.7 → 5.6 ns/limb). Azurite proves it (`div2By1_rtilde_bounds`). |

## `natural`: construction and inspection

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `from_owned_limbs_asc` | Pop trailing zeros; demote to `Small` if one limb is left | O(1 + trailing zeros) | 0 | Reuses the vector. |
| `to_limbs_asc` | Copy | O(n) | 1 | Callers that only read should use a borrowed view, which doesn't exist yet. |
| `limb_count`, `significant_bits` | From the length and the top limb's `leading_zeros` | O(1) | 0 | — |
| `from_u128` (internal) | Split into two limbs, trim | O(1) | 0 or 1 | — |
| `low_u128` (internal) | Read the two low limbs | O(1) | 0 | — |
| `From<unsigned>`, `CheckedFrom`/`SaturatingFrom`/`ConvertibleFrom<signed>` | Through `from_u128` | O(1) | 0 or 1 | — |
| Five conversions `&Natural` → each primitive | Through `low_u128` and `limb_count` | O(1) | 0 | — |
| `Clone` | Copy the limbs | O(n) | 0 or 1 | — |
| `PartialEq` | Compare representations (canonical, so equal numbers have equal limbs) | O(n) | 0 | — |
| `Ord`, `PartialOrd` | `Small` vs `Large` by variant; `Large` by length, then `cmp_same_length` | O(n) | 0 | — |

## `natural`: arithmetic

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `&a + &b` | `limbs_add::add`, then trim; two `Small`s through `u128` | O(n) | 1 | See `limbs_add::add`. |
| `a + b`, `a + &b`, `&a + b` | Through `&a + &b` | O(n) | 1 | Don't reuse the buffer of an operand they own; Malachite adds in place into the larger. |
| `a += b`, `a += &b` | `*a = &*a + &b` | O(n) | 1 | Allocates a new vector instead of adding in place: O(n) even when `b` is small, where in-place is O(m) plus the carry. Matters most in loops. |
| `sub_ref` (internal) | `limbs_sub::sub`, then trim; requires `b ≤ a` | O(n) | 1 | See `limbs_sub::sub`. |
| `&a - &b` and the other forms, `-=` | Compare (`<`), panic if `a < b`, then `sub_ref` | O(n) | 1 | The comparison is a second O(n) pass. A subtraction that reports a final borrow could do without it. By-value forms and `-=` don't reuse buffers, as for `+`. |
| `CheckedSub`, `SaturatingSub` | Compare, then `sub_ref` | O(n) | 1 | As `-`. |

## `natural`: shifts

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `&a << k`, `a << k`, `a <<= k` (k: `u8`…`u64`, `usize`) | `limbs_shift::shl`, then trim; zero stays zero | O(n + k/64) | 1 | A `Small` value with a small `k` goes through a vector where a `u128` would do. By-value and assign forms don't reuse the buffer, where in place is possible. Shifts by `u128` and by signed amounts (Malachite has both) are not yet written. |
| `&a >> k`, `a >> k`, `a >>= k` | `Small`: the primitive shift, or 0 for `k ≥ 64`; `Large`: `limbs_shift::shr`, then trim | O(n) | 0 or 1 | As `<<`: no reuse of the buffer. |

## `natural`: logic and bits

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `&`, `\|`, `^` and their assign forms | `limbs_logic`, then trim; a `Small` operand as a one-limb slice | O(m) for `&`, O(n) otherwise | 1 | Two `Small`s go through vectors where one machine instruction would do. No in-place forms; by-value forms don't reuse buffers. |
| `BitAccess::get_bit` | Read limb `i / 64`, shift and mask | O(1) | 0 | — |
| `set_bit`, `flip_bit` | `\|` or `^` with `2 ^ i`, built by a shift | O(n + i/64) | 2 | Builds `2 ^ i` and a new vector; in place is O(1) unless the number must grow. |
| `clear_bit` | `get_bit`, then subtract `2 ^ i` | O(n) | 2 | As `set_bit`; in place is O(1) plus a trim. |
| `assign_bit` | `set_bit` or `clear_bit` | as those | 2 | As those. |

## `natural`: by one limb (internal)

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `mul_limb` | `Small`: one `u128` product; else `limbs_mul::mul_limb`, then trim | O(n) | 0 or 1 | — |
| `div_mod_limb` | `Small`: primitive `/` and `%`; else `limbs_div::div_mod_limb`, then trim | O(n) | 0 or 1 | See `limbs_div::div_mod_limb`. |
