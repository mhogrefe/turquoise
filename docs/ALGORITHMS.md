# Algorithms

Every public or internal function: the algorithm it uses, its cost, and what is known to be
slower than it needs to be. This is where to look for what to speed up. Update it in the same
change as the function.

Notation: `n` is the limb count of the larger operand, `m` of the smaller. Times are worst-case
word operations. "Alloc" counts heap allocations. A function that is fast enough has `—` under
"Known costs".

Known costs come from our own analysis or from published sources (cited), never from what
another library's code does: Malachite's and GMP's internals are off limits under
[PROVENANCE.md](PROVENANCE.md), from memory too. Comparisons with Malachite are of its public
behaviour, such as measured speed.

## `limbs/*`: limb slices

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `limbs_cmp::cmp_same_length` | Compare from the top limb down | O(n) | 0 | — |
| `limbs_add::add` | Schoolbook with carry (Knuth §4.3.1 A); takes either operand as the longer | O(n) | 1 | Branches on `i < len` for both inputs every limb, where two loops (common part, then carry through the rest) would not. |
| `limbs_add::add_in_place` | `xs += ys` in place: grows `xs` with zeros if `ys` is longer, then adds with carry, stopping once `ys` is used up and no carry is left; pushes a final carry | O(m + carry run) | 0, or 1 if `xs` outgrows its capacity | A branch per limb on `i < m`; two loops (add, then propagate the carry) would not. |
| `limbs_sub::sub` | Schoolbook with borrow (Knuth §4.3.1 S); requires `ys ≤ xs` | O(n) | 1 | As `add`: a branch per limb on `i < ys.len()`. Doesn't stop early once `ys` is used up and no borrow remains, so subtracting a small number from a large one still costs O(n) work plus the copy. |
| `limbs_sub::sub_in_place` | `xs -= ys` in place, on a slice; stops once `ys` is used up and no borrow is left | O(m + borrow run) | 0 | As `add_in_place`. |
| `limbs_sub::sub_in_place_right` | `ys := xs - ys` in `ys`'s buffer: grow `ys` with zeros to `xs`'s length, then subtract with borrow over every limb | O(n) | 0, or 1 if `ys` outgrows its capacity | Can't stop early: the limbs of `xs` above `ys` are copied in. |
| `limbs_shift::shl` | Zero limbs for the whole-limb part (`vec!`), then each limb through a 128-bit word: low half out, high half carried | O(n + k/64) | 1 | When `k % 64 == 0` it still does the 128-bit shift per limb, where a plain copy would do. |
| `limbs_shift::shr` (k: `u128`) | From the top down through a 128-bit word, remainder below `2 ^ (k % 64)` carried down; zero-filled output written by index | O(n − k/64) | 1 | Zero-fills the output before writing every limb. Same `k % 64 == 0` case as `shl`. |
| `limbs_shift::shl_bits_in_place` | Shift by `b < 64` bits in place, bottom up, each limb through a 128-bit word; returns the carry out | O(n) | 0 | Does the 128-bit shift when `b == 0`, where nothing needs doing. |
| `limbs_shift::shr_bits_in_place` | Shift right by `b < 64` bits in place, bottom up: each limb takes the low bits of the one above before that one changes | O(n) | 0 | Reads each limb twice (as the high half, then the low half); keeping it in a register across iterations would halve the loads. |
| `limbs_shift::shl_in_place` | `shl_bits_in_place`, push the carry, then for the whole limbs grow by `k/64` zeros and `rotate_right` | O(n + k/64) | 0, or 1 if it outgrows its capacity | `rotate_right` reverses three times (about 2n moves) where a `copy_within` toward the top (n moves) would do. |
| `limbs_shift::shr_in_place` (k: `u128`) | For the whole limbs `rotate_left` and `truncate`, then `shr_bits_in_place` | O(n) | 0 | `rotate_left` moves the dropped low limbs to the top only to truncate them: a `copy_within` would do half the moves. |
| `limbs_shift::trailing_zeros` | Skip whole zero limbs from the bottom, then `trailing_zeros` of the first nonzero limb | O(zero limbs + 1) | 0 | — |
| `limbs_shift::divisible_by_power_of_two` (k: `u128`) | Test the whole limbs below bit `k` for zero, then mask the low `k % 64` bits of the next | O(min(n, k/64)) | 0 | — |
| `limbs_logic::and` | Limb by limb over the shorter operand | O(m) | 1 | — |
| `limbs_logic::or`, `limbs_logic::xor` | Limb by limb over the longer operand, missing limbs read as 0 | O(n) | 1 | A branch per limb on `i < len` for both inputs; two loops (common part, then copy the rest) would not. |
| `limbs_logic::and_in_place` | Truncate `xs` to the shorter length, then mask limb by limb | O(m) | 0 | — |
| `limbs_logic::or_in_place`, `limbs_logic::xor_in_place` | Grow `xs` with zeros to `ys`'s length if shorter, then combine the limbs `ys` has; the rest stay | O(m) | 0, or 1 if `xs` grows | — |
| `limbs_logic::set_bit_in_place`, `flip_bit_in_place` | Grow with zeros if bit `k` is past the end, then `\|` or `^` one limb | O(1), or O(k/64) to grow | 0, or 1 to grow | — |
| `limbs_logic::clear_bit_in_place` | If bit `k` is within the slice, clear it in its limb | O(1) | 0 | — |
| `limbs_asm::add_into` | Machine code for x86-64-v3, proved against its reference (`add_at`'s loop, carry as a word): `xs[at..at+n] += ys`. One `adc` chain through the whole call: four limbs a pass (`mov`, `adc` from memory, store), then single limbs; the loops count down with `dec`, which keeps CF | O(n) | 0 | About 1.03 cycles a limb from 128 limbs (compiled `add_at`: 1.5), which is one `adc`'s latency: one carry chain can't go faster. Below 4 limbs the singles loop makes it slower than the compiled loop (1 limb: 2.4 ns against 1.9); a jump into the unrolled block by `n mod 4` would not. |
| `limbs_asm::mul_1` | Machine code for x86-64-v3, proved: `out = xs * y`, the top limb returned. `mulx` (which leaves the flags alone) gives each limb's product; one `adc` chain adds the previous high word; four limbs a pass, then single limbs | O(n) | 0 | About 1 cycle a limb: one carry chain's latency again. |
| `limbs_asm::add_mul_1` | Machine code for x86-64-v3, proved: `acc[at..at+n] += xs * y`, the carry returned. Blocks of 8 limbs in a loop, then 4, 2 and 1 by the bits of `n`. In a block, chain A forms each `xs[i] * y` (`mulx`) plus the high word before into r8–r15, with one `adc` chain, and folds its carry into the last high word; then chain B adds those words into `acc` with a second `adc` chain, its carry kept in rbp as 0 or 1 between blocks (`neg` restores it, `adc rbp, 0` saves it). A's next block needs only the high word, so the chains overlap. rbx, rbp and r12–r15 are kept in vector registers for the call | O(n) | 0 | About 1.5 cycles a limb (two `adc` chains, interleaved by blocks), against 2 for `mul_1` then `add_into`. Saving and restoring six registers costs about 14 instructions a call, which shows on short rows. Keeping the products in vector registers instead, so that every limb runs the same code, measured 2.1 cycles. |
| `limbs_mul::mul_limb` | Schoolbook with one-limb multiplier (`carrying_mul` per limb) | O(n) | 1 | — |
| `limbs_add::add_at` | `xs[at..] += ys` with carry over `ys`'s limbs; returns the carry out (for long division's add-back) | O(m) | 0 | — |
| `limbs_mul::sub_mul_limb_at` | `acc[at..] -= xs * q`: `carrying_mul` and `borrowing_sub` per limb, the borrow folded into the next high word; returns the limb owed above (long division's multiply-and-subtract) | O(m) | 0 | Two carry chains per limb; fusing them into one is a kernel-tuning task (Milestone 9). |
| `limbs_mul::add_mul_limb_at` | One row of schoolbook multiplication: `acc[at..] += xs * y`, `carrying_mul_add` per limb; returns the carry out of the top | O(n) | 0 | — |
| `limbs_mul::mul_sub_mul` | `|xs·u − ys·v|` in one pass: per limb a `carrying_mul` of each product and a `borrowing_sub`, then a two's complement negation (`neg_in_place`) if the top is negative | O(n) | 1 | Allocates its output each call; the negation is a second pass half the time. |
| `limbs_mul::mul_add_mul` | `xs·u + ys·v` in one pass: per limb a `carrying_mul` of each product and a `carrying_add` | O(n) | 1 | Allocates its output each call; always two top limbs. |
| `limbs_mul::mul` | Schoolbook (Knuth §4.3.1 Algorithm M): zero `n + m` limbs, then one `add_mul_limb_at` row per limb of the shorter factor | O(n·m) | 1 | Zero-fills the output, where the first row could be written by `mul_limb` instead of added. No subquadratic method yet (Karatsuba, Toom–Cook, FFT: Milestone 5, thresholds to be measured here), so large products are far slower than Malachite's. One `carrying_mul_add` per limb pair; processing two rows per pass is a kernel-tuning task (Milestone 9). |
| `limbs_mul::mul_basecase` | Schoolbook as `mul`: zero `n + m` limbs, then one `limbs_asm::add_mul_1` row per limb of `ys`, its carry written to limb `j + n` | O(n·m) | 1 | Measured 2026-12-21 (`benches/basecase`), ns a limb product: 4×4 1.59, 8×8 0.90, 16×16 0.69, 24×24 0.59, 32×32 0.55, 64×64 0.505, 96×32 0.51, against compiled `mul`'s 1.66, 1.00, 0.93, 0.95, 0.94, 0.97, 1.03, and GMP's `mul_n` 0.60 at 8 to 24 limbs. Faster than GMP's schoolbook from 24 limbs. Below that the cost is per call and per row: the output's allocation and zeroing, and each row saves and restores six registers. One kernel for the whole product would save them once, and could write the first row with `mul_1` rather than zero it. Slower than compiled `mul` below 4 limbs. Not yet used by `mul`, `square` or `Natural`. |
| `limbs_mul::square` | Azurite's schoolbook squaring: each product of two different limbs once (rows `xs[i] * xs[i+1..]` at limb `2i + 1`), the sum doubled by `shl_bits_in_place`, then the limbs' squares added on the diagonal with a carry | O(n²/2) multiplications, plus O(n) for the doubling and diagonal | 1 | Two extra passes (doubling, diagonal) that could be fused into one. Not yet timed against `mul(xs, xs)`; for very short numbers the extra passes may cost more than they save. As for `mul`, no subquadratic method yet. |
| `limbs_div::div_mod_limb` | `div_mod_limb_hardware` below `DIV_MOD_LIMB_THRESHOLD` (5) limbs, else `div_mod_limb_reciprocal` | O(n) | 1 | On Sapphire Rapids (`benches/div_limb`, ns/limb): 1 limb 14.0, 4 limbs 7.8, 16 limbs 5.2, 1024 limbs 5.7; the hardware division alone was 13.4, 7.6, 5.8, 7.5. Short dividends lose 2–6% to the extra call. The threshold was measured on one machine only. |
| `limbs_div::div_mod_limb_hardware` | One 128-by-64-bit hardware division per limb, from the top limb down | O(n) | 1 | Latency-bound on `div` (about 20 cycles a limb here; much more on older x86). Zero-fills the output before writing it. |
| `limbs_div::div_mod_limb_reciprocal` | Möller–Granlund Algorithm 7: normalize `d` by its leading zeros, shift each dividend limb as it is read (`split_shift`), then `div_2_by_1` from the top limb down; shift the remainder back | O(n) | 1 | Computing the reciprocal costs about two hardware divisions per call (Algorithm 2 would be cheaper). Zero-fills the output before writing it. |
| `limbs_div::split_shift` | `x · 2^k` as two words, by one 128-bit shift | O(1) | 0 | — |
| `limbs_div::reciprocal` | `⌊(2^128 − 1) / d⌋ − 2^64` by one 128-bit division | O(1), two hardware `div` | 0 | 5.8 ns latency on Sapphire Rapids, faster there than `reciprocal_by_table`. On machines with a slow divider the table version should win: choose per machine once there are others to measure. |
| `limbs_div::reciprocal_by_table` | Möller–Granlund Algorithm 2: an 11-bit estimate from a 256-entry table, refined to 21, 34 and 64 bits by multiplications, then corrected by one | O(1), no division | 0 | 7.2 ns latency on Sapphire Rapids (`benches/div_limb`): slower than the division there. Unused for now. |
| `limbs_div::reciprocal_3_by_2` | Möller–Granlund Algorithm 6: `reciprocal(d1)`, then corrected down for `d0` by at most two steps each for the low word and for the product with `d0`, giving `⌊(2^192 − 1) / (d1·2^64 + d0)⌋ − 2^64`; proved after Azurite's `Reciprocal3By2` | O(1), one hardware `div` pair and two widening multiplications | 0 | Built on `reciprocal`, so it inherits its two hardware divisions. |
| `limbs_div::div_3_by_2` | Möller–Granlund Algorithm 5: estimate from `v · u2 + (u2, u1)`, the remainder in 128 bits wrapping, corrected down when its high word is at least the estimate's low word (Theorem 3), then up once (rare); proved after Azurite's `Div3By2` | O(1), 3 widening multiplications | 0 | The final correction is a branch; a branch-free form (Möller–Granlund) is a kernel-tuning task. |
| `limbs_div::div_mod` | Knuth's Algorithm D (§4.3.1) after Azurite's `schoolbookDivModLimbs`: shift both by the divisor's leading zeros (`shl`, then cut the divisor back), then for each quotient limb from the top down `div_3_by_2` on the remainder's top three limbs, which gives the remainder's top two limbs, so `sub_mul_limb_at` runs over the divisor's other `n − 2` limbs only; when the top two limbs equal the divisor's, estimate `2^64 − 1` and subtract the whole divisor; add back with `add_at` while negative (at most twice); shift the remainder back | O((m − n + 1) · n) | 3 (shifted divisor, shifted dividend, quotient) | Always computes `m − n + 1` quotient limbs, even when comparing the top `n` limbs first would show the top one to be zero. Copies the divisor into a shifted buffer even when the shift is 0. Truncates the remainder buffer each step, rather than working on a window. No divide-and-conquer (Burnikel–Ziegler) or Newton division yet (Milestone 5, thresholds to be measured here), so long divisions are far slower than Malachite's. |
| `limbs_div::div_2_by_1` | Möller–Granlund Algorithm 4: estimate `qhi · 2^64 + qlo` from the reciprocal in 128 bits; the remainder's low word only, wrapping at 64 bits; correct down without a branch when it is above `qlo` (Theorem 2, sharper bounds after Azurite's `div2By1_rtilde_bounds`), then up with a branch (rare) | O(1), 1 widening and 1 low multiplication | 0 | The chain from one limb's remainder to the next is a widening multiply, an add with carry, a low multiply, a subtraction and a masked correction. The earlier exact-128-bit form was 8.4 ns/limb against 5.7 now. |
| `limbs_div::limb_inverse` | `u⁻¹ mod 2 ^ 64` for odd `u` by six Newton steps `x ← x (2 − u x)` from 1, each doubling the correct low bits (Azurite's `limbInverse`) | O(1): 12 multiplications | 0 | Starting from `u` (right to 3 bits, since `u² ≡ 1 mod 8`) or from a 256-entry table would save one or two steps. |
| `limbs_div::div_exact_limb` | Jebelean's exact division by an odd limb from the low end (MCA Algorithm 1.10; Azurite's `divExactLimb`): `q_i = (x_i − c) · d⁻¹ mod 2 ^ 64`, the carry the high word of `q_i · d` plus the borrow | O(n), one multiplication and one high product per limb | 1 | No division in the loop, but the high word is a full 64×64 product: Azurite takes it from two 32-bit products when `d < 2 ^ 32` (1.9× faster than long division there). |
| `limbs_div::div_exact` | Jebelean's exact division by an odd divisor of ≥ 2 limbs, from the low end (Azurite's `divExactMulti`): the quotient's `m = |x| − |y| + 1` limbs as `x · y⁻¹ mod 2 ^ (64 m)`, on a copy of the low `m` limbs of `x`; row `i` takes `q = r_i · y_0⁻¹`, subtracts `q · y` at limb `i` modulo `2 ^ (64 m)` with `sub_mul_limb_at` over `min(|y|, m − i)` limbs and passes the borrow up with `sub_limb_at` | O(m · min(m, |y|)) | 2 | One row at a time: Azurite's `jebMulti2` does two rows per pass (`q₀ + q₁ β`), which halves the passes over the remainder; the ranges in which `Natural` uses this were measured there for that form. The copy of the low limbs could be avoided for an owned dividend. No divide-and-conquer form for large quotients (Azurite has one). |
| `limbs_div::sub_limb_at` (internal) | Subtracts one limb at limb `at` and passes the borrow up until it stops, modulo `2 ^ (64 · len)`; returns the borrow out of the top | O(1) amortized, O(n) worst | 0 | — |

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
| `a + b`, `a + &b`, `&a + b` | `add_owned`: `limbs_add::add_in_place` into the owned `Large` operand's limbs (for `a + b`, whichever is `Large`), then trim; a `Small` owned operand goes through `&a + &b` | O(m + carry run) when the owned operand is `Large` | 0, or 1 to grow | When both are owned and `Large`, adds into `a` even if `b` is longer; adding into the longer would avoid growing. |
| `a += b`, `a += &b` | Move `a` out (`mem::replace`), then `add_owned` | as `a + &b` | as `a + &b` | As `a + &b`. |
| `sub_ref` (internal) | `limbs_sub::sub`, then trim; requires `b ≤ a` | O(n) | 1 | See `limbs_sub::sub`. |
| `&a - &b` | Compare (`<`), panic if `a < b`, then `sub_ref` | O(n) | 1 | The comparison is a second O(n) pass. A subtraction that reports a final borrow could do without it. |
| `&a - b` | Compare, panic if `a < b`, then `sub_from_owned`: `limbs_sub::sub_in_place_right` into `b`'s limbs, then trim; a `Small` `b` goes through `sub_ref` | O(n), plus the O(n) comparison | 0, or 1 to grow | As `&a - &b`, the comparison is a second pass. |
| `a - b`, `a - &b`, `a -= b`, `a -= &b` | Compare, panic if `a < b`, then `sub_owned`: `limbs_sub::sub_in_place` into `a`'s limbs, then trim | O(m + borrow run), plus the O(n) comparison | 0 | The comparison is a second pass, as above; it dominates when `b` is small. |
| `CheckedSub`, `SaturatingSub` | Compare, then `sub_ref` | O(n) | 1 | As `-`. |

## `natural`: multiplication

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `&a * &b` | Two `Small`s: one `u128` product; a `Small` factor: `mul_limb`; else `limbs_mul::mul` with the longer factor inside the rows, then trim | O(n·m) | 1 | See `limbs_mul::mul`. |
| `a * b`, `a * &b`, `&a * b`, `a *= b`, `a *= &b` | Through `&a * &b` | as `&a * &b` | 1 | A product needs its own buffer, so nothing is lost by not reusing an operand's, except when one factor is a `Small`: `mul_limb` in place would save the allocation. |
| `Square`: `(&a).square()`, `a.square()`; `SquareAssign` | `Small`: one `u128` product; else `limbs_mul::square`, then trim | O(n²/2) | 1 | See `limbs_mul::square`. |

## `natural`: division

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `div_rem_ref` (internal) | A one-limb divisor: `div_mod_limb`; a `Small` dividend or one with fewer limbs than the divisor: quotient 0, the dividend is the remainder; else `limbs_div::div_mod`, then trim both | O((m − n + 1) · n) | 2, plus `div_mod`'s | A shorter `Large` dividend is cloned as the remainder. |
| `Div`, `Rem`, `DivRem` (each by reference and by value); `DivAssign`, `RemAssign`, `DivAssignRem` (by value and by reference) | Panic on a zero divisor, then through `div_rem_ref` | as `div_rem_ref` | as `div_rem_ref` | `/` and `%` each compute both quotient and remainder and drop one. The forms that take the dividend by value don't reuse its buffer for the remainder. |

## `natural`: exact and rounded division

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `div_exact_ref` (internal; requires `b ∣ a`, `b > 0`) | Azurite's `divExact`: a dividend under 16 limbs by a divisor of at most 2 goes to `div_rem_ref`; else the divisor's trailing zeros `t` are shifted out of both (`shr_ref`, when `t > 0`), then `div_exact_odd`: a one-limb odd divisor under a dividend of ≥ 16 limbs (`DIV_EXACT_LIMB_THRESHOLD`) goes to `limbs_div::div_exact_limb`; a divisor of ≥ 2 limbs to `limbs_div::div_exact` when Azurite's ranges say it pays (`div_exact_multi_pays`: 2 limbs with a quotient of ≤ 3; 3–64 limbs always; up to 1024 with a quotient of ≤ 2d + 1; up to 2048 with ≤ d + 1; a quotient of ≤ d/2 + 1 up to 4096 limbs, or ≤ 129 limbs); everything else to `div_rem_ref` | O(m · min(m, n)) in Jebelean's ranges, else as long division | shifted copies of both when `t > 0`, plus the quotient | The thresholds are Azurite's, measured in Lean for its two-row form, and not yet measured here. The shifts copy both numbers; Azurite shifts only what is needed, and an owned dividend could shift in place. Outside the ranges, long division computes a remainder it doesn't need. |
| `DivExact`, `DivExactAssign` (all forms; the caller proves `b ∣ a`) | Panic on a zero divisor, then `div_exact_ref`. The same as `div_round` in `Exact` | as `div_exact_ref` | as `div_exact_ref` | The by-value forms don't reuse the dividend's buffer. |
| `DivRound`, `DivRoundAssign` (all forms; in `Exact` the caller proves `b ∣ a`) | Panic on a zero divisor. `Exact`: `div_exact_ref`, order `Equal`, nothing checked. Otherwise `div_rem_ref`; a zero remainder gives the quotient and `Equal`; else Down/Floor keep it (`Less`), Up/Ceiling add one (`Greater`), and Nearest compares twice the remainder with the divisor, breaking a tie by the quotient's lowest bit | as long division | as `div_rem_ref`, plus 1 for Nearest (`r << 1`) and 1 if one is added | Nearest builds `2r` to compare; comparing `r` with `b − r`, or the top limbs first, would avoid the allocation. The by-value forms don't reuse buffers. |

## `natural`: powers and gcd

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `Pow<u64>`: `(&a).pow(e)`, `a.pow(e)`; `PowAssign` | Left-to-right binary exponentiation: for each bit of `e` from the top, square, then multiply by the base if the bit is set | O(M(n·e)) dominated by the last squaring; each multiplication is by the base | 2 per bit of `e` | No special cases yet: a power-of-2 base could be a shift, primitive arithmetic could serve while the power fits a word, and estimating the result's size would allocate once. Squarings of `Small`s go through `u128` products, but each step still allocates a fresh `Natural`. |
| `Gcd`, `GcdAssign` (all forms) | Remove each number's trailing zeros. While either odd number is above two limbs, **word rounds** (Brent–Zimmermann §1.6.3, Algorithm 1.21's binary remainder sequence, as Azurite's `halfBinaryGcdWord`): the sequence runs on the low 128 bits of `a` and of `a ± b` (whichever is 2 mod 4), at most 63 bits, with `inverse_odd` doing Newton steps only to the `j₀ + 1` bits a quotient needs; its `u64` two's complement matrix is split into parts below `2 ^ 62`, its determinant checked to be `±2 ^ (2j)`, and each row applied to `(a, b)` in one pass (`limbs_mul::mul_sub_mul` or `mul_add_mul`), then shifted to its odd part. The sequence is unproved and needs no proof: an odd number divides the new pair exactly when it divides the old (`natural/proofs/Gcd.antt`, `round-divisors`), so any matrix that passes the check keeps the gcd. Then Stein's binary GCD (Algorithm 1.18) on `u128` and `u64` words with a select for the step, or on `Natural`s if a round fails; restore the common power of 2 with `shl_parts` | O(n²): about 57 bits off each number per round, each round O(n) | 5 per round (two rows, two shifted rows, the next pair) | Measured 2026-12-21 against Malachite 0.14 and GMP 6.3, both run as black boxes on the same pseudo-random pairs (`benches/gcd`): 1, 4, 16, 64, 256, 1024 limbs take 149 ns, 1.7 µs, 12.4 µs, 63 µs, 400 µs, 3.75 ms, against Malachite's 61 ns, 0.88 µs, 5.7 µs, 29 µs, 197 µs, 1.83 ms and GMP's 102 ns, 0.81 µs, 6.4 µs, 33 µs, 216 µs, 1.73 ms (the binary GCD alone took 37.8 ms at 1024). The rest of the gap: the word sequence costs about 20 ns a step (about 30 steps a round), where a table for the inverse and a cheaper bound check would help; each round allocates its rows and copies them to shift (`odd_part` by `shr_ref`), where an owned in-place shift, or rows written into reused buffers, would not; the two rows read `a` and `b` in two passes, not one. No subquadratic recursion yet (Milestone 5; MCA Algorithm 1.22, as Azurite's `halfBinaryGcd`), and unbalanced operands are not first reduced by one division, as Azurite's `gcdUnbalanced` does. One limb is 2.4× Malachite: a `u64` path with no `Natural` shifts would close it. |
| `Lcm`, `LcmAssign` (all forms) | `a / gcd(a, b) * b` by `div_exact_ref`, and 0 when the gcd is 0 | gcd, plus an exact division and a product | as gcd, plus 2 | — |
| `trailing_zeros` | `Small`: hardware; `Large`: `limbs_shift::trailing_zeros`; `None` for zero | O(zero limbs + 1) | 0 | — |
| `shl_parts` (internal) | Shift by `bits < 64`, then put `limbs` zero limbs underneath with `Vec::append` | O(n + limbs) | 2 | Two buffers where one would do. It exists so a shift by `2 ^ 64` bits or more can be expressed for a number already in memory. |

## `natural`: square roots

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `sqrt_rem_ref` (internal) | Below `2 ^ 128`, the core library's `u128::isqrt` (a 17-bit table guess, one Newton step, a correction). Above, Zimmermann's divide-and-conquer step (MCA Algorithm 1.12; Azurite's `sqrtRem`): for `L` bits, split at `b = ⌊(L − 2) / 4⌋` bits into `N' · 2 ^ (2b) + a₁ · 2 ^ b + a₀` (`N'` then holds `2 ^ (2b)`, so its root `s'` is at least `2 ^ b`), recurse on `N'`, divide `r' · 2 ^ b + a₁` by `2 s'` (`div_rem_ref`) for `(q, u)`, and take `s = s' · 2 ^ b + q`, `r = u · 2 ^ b + a₀ − q²`; when that is negative, `s − 1` and `r + 2 s − 1` | `T(n) = T(n/2) + D(n/2, n/4) + S(n/4)`: with long division and schoolbook squaring, O(n²), dominated by the top level's division | about 12 numbers a level (two shifts down, two shifted back for the low digits, the dividend, `2 s'`, the quotient and remainder, `s`, `u · 2 ^ b + a₀`, `q²`, the result) | Splits at bits rather than limbs, so every level shifts: normalizing once (a shift by an even count so the top limb is large) would let every level split at limbs with no shifts, in one scratch buffer. The division isn't divide-and-conquer, and `q²` is a schoolbook square. The low digits `a₁` and `a₀` are formed by subtracting a shifted copy, where a mask of the low bits would do. |
| `FloorSqrt`, `FloorSqrtAssign` | `sqrt_rem_ref`, dropping the remainder | as `sqrt_rem_ref` | as `sqrt_rem_ref` | The top level's remainder isn't needed: only its sign decides the correction, and comparing `q²` with `u · 2 ^ b + a₀` could stop at the first differing limb. |
| `CeilingSqrt`, `CeilingSqrtAssign` | The floor, plus one unless the remainder is zero | as `sqrt_rem_ref` | as `sqrt_rem_ref`, plus 1 | — |
| `CheckedSqrt` | The floor if the remainder is zero, else `None` | as `sqrt_rem_ref` | as `sqrt_rem_ref` | No cheap filter first: most non-squares can be rejected by their residues mod 64, 63, 65 and 11 (Cohen, *A Course in Computational Algebraic Number Theory*, Algorithm 1.7.3) before any root is taken. |
| `SqrtRem`, `SqrtAssignRem` | `sqrt_rem_ref` | as `sqrt_rem_ref` | as `sqrt_rem_ref` | The by-value forms don't reuse the input's buffer. |

## `natural`: digits

`b` is the base, and `e` the most digits that fit in a limb: `b ^ e ≤ 2 ^ 64 − 1 < b ^ (e + 1)`,
except that base 10 uses the constant `e = 19`. `k` is the count of digits.

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `to_digits_asc_ref` (internal) | Below 30 limbs, divide by `b ^ e` (`div_mod_limb`) until zero, and split each remainder into `e` digits. From 30 limbs, a table `T[i] = b ^ (e · 2 ^ i)` by squaring, while `T[i]` has at most about a quarter of the limbs; then divide by the top entry, write the remainder's digits padded to full length and the quotient's unpadded, recursively, down to 16 groups at level 4 (MCA §1.7). Top zero digits are popped at the end. | `T(n) = 2 T(n/2) + D(n, n/2)`: O(n²) with long division, O(M(n) log n) once division is subquadratic | the table (about `log n` numbers), two a level for each split, one per group in the base case | Thresholds (30 limbs, level 4) aren't measured. A power-of-2 base could take bits directly, in O(n), and doesn't. `div_mod_limb` computes its reciprocal at every call: the base case should compute one for `b ^ e` once. Splitting each limb into digits divides by `b` with hardware division, where multiplying by a reciprocal of `b` would do, and base 10 could take two digits at a time from a 100-entry table. The table's top entry may go unused, and the division at each level isn't done by a precomputed reciprocal (Newton's, once there is one). |
| `from_digits_asc_ref` (internal) | Checks every digit is below `b` (`None` if not). Up to 16 groups of `e` digits, Horner's rule from the top, one limb-sized group at a time (`mul_limb`, then add). Above, a table of `T[i]` and digit counts `e · 2 ^ i`, and the low `e · 2 ^ (k−1)` digits and the rest recursively, joined as `hi · T[k−1] + lo` (MCA §1.7) | O(k²/e²) with schoolbook multiplication, O(M(k/e) log(k/e)) once it is subquadratic | the table, two numbers at each join, one per group in the base case | The 16-group threshold isn't measured. The top level's table entry is squared even when the high half is short. A power-of-2 base could pack bits in O(k). Horner's step in a group multiplies `sd` by `b` per digit where a table of `b ^ j` would let groups be combined in fewer steps. |
| `to_digits_asc`, `to_digits_desc` | `to_digits_asc_ref`; the descending form reverses it in place | as `to_digits_asc_ref` | as above | — |
| `from_digits_asc`, `from_digits_desc` | `from_digits_asc_ref`; the descending form copies the digits and reverses them first | as `from_digits_asc_ref` | as above, plus 1 for the copy | The descending form could read the digits backward instead of copying. |

## `natural`: text

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `in_base_bytes` (internal), `ToStringBase` | `to_digits_asc_ref`, then one byte per digit from the top (`"0"` for zero); the `String` is made by `String::from_utf8`, whose check can't fail on ASCII | as `to_digits_asc_ref`, plus O(k) | the digits (8 bytes each), the bytes, and the check's pass | The digits are a `Vec<u64>` 8 times the size of the text: the base case could write bytes directly (base 10: two digits at a time from a 100-entry table). `from_utf8` checks bytes that are ASCII by construction; an unchecked constructor isn't open to other crates. A power-of-2 base could read bits directly. |
| `from_base_bytes` (internal), `FromStringBase` | One digit per byte from the bottom into a `Vec<u64>`, stopping at the first byte that isn't a digit below the base; then `from_digits_asc_ref` | as `from_digits_asc_ref`, plus O(k) | the digits, plus `from_digits_asc_ref`'s | `from_digits_asc_ref` checks the digits again. Bytes could be combined into limb-sized groups directly, without the digit vector. |
| `Display` | `in_base_bytes(10)`, then `Formatter::pad_integral` (width, fill and `0` padding as for primitive integers) | as `in_base_bytes` | as `in_base_bytes`, plus the `String` | As `in_base_bytes`. |
| `FromStr` | An optional `+`, then `from_base_bytes(10, …)`; the error is `()` | as `from_base_bytes` | as `from_base_bytes` | — |

## `natural`: shifts

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `&a << k` (k: any primitive integer) | `shl_ref`: `limbs_shift::shl`, then trim; zero stays zero. A negative `k` shifts right (`shr_ref`); a `u128` or `i128` amount of 2 ^ 64 or more panics unless the number is zero, as it can't be stored | O(n + k/64) | 1 | A `Small` value with a small `k` goes through a vector where a `u128` would do. |
| `a << k`, `a <<= k` (k: any primitive integer; negative shifts right) | `shl_owned`: `limbs_shift::shl_in_place` on a `Large` value's limbs, then trim; a `Small` value goes through `&a << k` | O(n + k/64) | 0, or 1 to grow | As `limbs_shift::shl_in_place`. |
| `&a >> k` (k: any primitive integer; negative shifts left, as `<<`) | `shr_ref`, by a `u128`: `Small`: the primitive shift, or 0 for `k ≥ 64`; `Large`: `limbs_shift::shr`, then trim | O(n) | 0 or 1 | — |
| `a >> k`, `a >>= k` (k: any primitive integer) | `shr_owned`: `limbs_shift::shr_in_place` on a `Large` value's limbs, then trim | O(n) | 0 | As `limbs_shift::shr_in_place`. |
| `ShrRound`: `(&a).shr_round(k, rm)`, `a.shr_round(k, rm)`; `ShrRoundAssign`: `a.shr_round_assign(k, rm)` (k: any primitive integer) | Azurite's `shiftRightRound`. First `shr_round_up` reads only bits: exact if the low `k` bits are zero (`divisible_by_power_of_two`); else Down/Floor keep the floor, Up/Ceiling add one, Nearest reads bit `k − 1`, then whether the bits below it are zero, then bit `k` (the floor's parity) on a tie; Exact takes the floor, which its caller has proved exact. Then the floor: `&a >> k` by reference, `shr_owned` in place by value and assigned; and `+ 1` in place if needed | O(n) | by reference 1 or 2; by value and assigned 0, or 1 if the increment grows | Scans the low limbs twice for Nearest (`k` and `k − 1`); one scan could find the lowest set bit and answer both. A negative `k` shifts left, exactly, with order `Equal`. |
| `ShlRound`, `ShlRoundAssign` (k: signed primitives) | `k ≥ 0`: a shift left, exact; `k < 0`: as `ShrRound` by `-k` | as `<<` and `ShrRound` | as those | As those. |
| `Natural::divisible_by_power_of_two` (internal) | `Small`: mask; `Large`: `limbs_shift::divisible_by_power_of_two` | O(min(n, k/64)) | 0 | — |

## `natural`: logic and bits

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `&a & &b`, `&a \| &b`, `&a ^ &b` | `limbs_logic`, then trim; a `Small` operand as a one-limb slice | O(m) for `&`, O(n) otherwise | 1 | Two `Small`s go through vectors where one machine instruction would do. No in-place forms; by-value forms don't reuse buffers. |
| By-value and assign forms of `&`, `\|`, `^` | Into the owned `Large` operand's limbs with `limbs_logic::*_in_place` (for two owned operands, whichever is `Large`), then trim; otherwise by reference | O(m) | 0, or 1 to grow for `\|`, `^` | Two `Small`s still go through vectors. |
| `BitAccess::get_bit`, `bit_at` (internal, a `u128` index) | Read limb `i / 64`, shift and mask | O(1) | 0 | — |
| `set_bit`, `flip_bit` | `Small` with `i < 64`: one instruction; else `limbs_logic::set_bit_in_place` / `flip_bit_in_place` on the number's own limbs, then trim | O(1), or O(i/64) to grow | 0, or 1 to grow | A `Small` value with `i ≥ 64` builds a one-limb vector first. |
| `clear_bit` | `Small`: one instruction; `Large`: `limbs_logic::clear_bit_in_place`, then trim | O(1) plus the trim | 0 | — |
| `assign_bit` | `set_bit` or `clear_bit` | as those | 2 | As those. |

## `natural`: by one limb (internal)

| Function | Algorithm | Time | Alloc | Known costs |
|---|---|---|---|---|
| `mul_limb` | `Small`: one `u128` product; else `limbs_mul::mul_limb`, then trim | O(n) | 0 or 1 | — |
| `div_mod_limb` | `Small`: primitive `/` and `%`; else `limbs_div::div_mod_limb`, then trim | O(n) | 0 or 1 | See `limbs_div::div_mod_limb`. |
