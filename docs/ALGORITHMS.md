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
| `limbs_shift::divisible_by_power_of_two` | Test the whole limbs below bit `k` for zero, then mask the low `k % 64` bits of the next | O(min(n, k/64)) | 0 | — |
| `limbs_logic::and` | Limb by limb over the shorter operand | O(m) | 1 | — |
| `limbs_logic::or`, `limbs_logic::xor` | Limb by limb over the longer operand, missing limbs read as 0 | O(n) | 1 | A branch per limb on `i < len` for both inputs; two loops (common part, then copy the rest) would not. |
| `limbs_mul::mul_limb` | Schoolbook with one-limb multiplier (`carrying_mul` per limb) | O(n) | 1 | — |
| `limbs_div::div_mod_limb` | `div_mod_limb_hardware` below `DIV_MOD_LIMB_THRESHOLD` (5) limbs, else `div_mod_limb_reciprocal` | O(n) | 1 | On Sapphire Rapids (`benches/div_limb`, ns/limb): 1 limb 14.0, 4 limbs 7.8, 16 limbs 5.2, 1024 limbs 5.7; the hardware division alone was 13.4, 7.6, 5.8, 7.5. Short dividends lose 2–6% to the extra call. The threshold was measured on one machine only. |
| `limbs_div::div_mod_limb_hardware` | One 128-by-64-bit hardware division per limb, from the top limb down | O(n) | 1 | Latency-bound on `div` (about 20 cycles a limb here; much more on older x86). Zero-fills the output before writing it. |
| `limbs_div::div_mod_limb_reciprocal` | Möller–Granlund Algorithm 7: normalize `d` by its leading zeros, shift each dividend limb as it is read (`split_shift`), then `div_2_by_1` from the top limb down; shift the remainder back | O(n) | 1 | Computing the reciprocal costs about two hardware divisions per call (Algorithm 2 would be cheaper). Zero-fills the output before writing it. |
| `limbs_div::split_shift` | `x · 2^k` as two words, by one 128-bit shift | O(1) | 0 | — |
| `limbs_div::reciprocal` | `⌊(2^128 − 1) / d⌋ − 2^64` by one 128-bit division | O(1), two hardware `div` | 0 | 5.8 ns latency on Sapphire Rapids, faster there than `reciprocal_by_table`. On machines with a slow divider the table version should win: choose per machine once there are others to measure. |
| `limbs_div::reciprocal_by_table` | Möller–Granlund Algorithm 2: an 11-bit estimate from a 256-entry table, refined to 21, 34 and 64 bits by multiplications, then corrected by one | O(1), no division | 0 | 7.2 ns latency on Sapphire Rapids (`benches/div_limb`): slower than the division there. Unused for now. |
| `limbs_div::div_2_by_1` | Möller–Granlund Algorithm 4: estimate `qhi · 2^64 + qlo` from the reciprocal in 128 bits; the remainder's low word only, wrapping at 64 bits; correct down without a branch when it is above `qlo` (Theorem 2, sharper bounds after Azurite's `div2By1_rtilde_bounds`), then up with a branch (rare) | O(1), 1 widening and 1 low multiplication | 0 | The chain from one limb's remainder to the next is a widening multiply, an add with carry, a low multiply, a subtraction and a masked correction. The earlier exact-128-bit form was 8.4 ns/limb against 5.7 now. |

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
| `ShrRound`: `(&a).shr_round(k, rm)`, `a.shr_round(k, rm)` (k: `u8`…`u64`, `usize`) | Azurite's `shiftRightRound`: `a >> k`; then exact if the low `k` bits are zero (`divisible_by_power_of_two`); else Down/Floor keep it, Up/Ceiling add one, Nearest reads bit `k − 1`, then whether the bits below it are zero, then the quotient's parity on a tie; Exact panics | O(n) | 1 or 2 | Adding one allocates a second number, where an in-place increment would do. Scans the low limbs twice for Nearest (`k` and `k − 1`); one scan could find the lowest set bit and answer both. `ShrRoundAssign` and shifts by signed amounts (Malachite has both) are not yet written. |
| `Natural::divisible_by_power_of_two` (internal) | `Small`: mask; `Large`: `limbs_shift::divisible_by_power_of_two` | O(min(n, k/64)) | 0 | — |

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
