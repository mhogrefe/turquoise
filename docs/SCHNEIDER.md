# Schneider's theorem for the AGM

`float/lemmas/Schneider/` proves, over AnTT's reals and with no axiom, that the arithmetic-geometric mean of two
different positive rationals is apart from every rational:

```
schneider_agm : (p q : ℚ) → 0 < p → 0 < q → ¬ (p ≡ q) → (s : ℚ) → agm (rat p) (rat q) # rat s
```

(`Schneider/Schneider.antt`; `agm` is that of `float/lemmas/Agm.antt`.) `float/lemmas/AgmIrrational.antt` states it for
the values of two floats, and the proofs of `agm.rt` use it to show that the retry loop is promised to end for all operands.

The proof is 71 files and about 11,100 lines. It was written for Turquoise on 2026-12-29. [Azurite](https://github.com/mhogrefe/azurite)
proves the same theorem with Weierstrass's `℘`, complex analysis and Siegel's lemma; it was read for the shape of the
argument only. AnTT's reals have no complex analysis, so this proof works with the Fourier coefficients of theta
functions instead: every function is a sequence over ℤ that falls fast, products are convolutions, and derivatives at a
point are moments. Apartness is positive (`<` or `>`), so each step carries a tolerance: the parameters are near
rationals, never equal to them.

## Objects

Fix a nome `0 < r < 1`.

- `Θ = Σ_m r^(m²) z^m`, with even part `x` and odd part `y`. `t3 = x(1)`, `t2 = y(1)`, and `t3 > t2 > 0`.
- `D = z d/dz` multiplies the term `m` by `m`. The moments `Σ_m m^s g_m` of a sequence are its derivatives at `z = 1`;
  taking them is a ring map into the sequences of derivatives with Leibniz's product (the Hurwitz ring).
- The half-shift `g(z) ↦ r z g(r² z)` swaps `x` and `y`; `z ↦ 1/z` and `z ↦ −z` fix them up to a sign.

## Identities

1. **A differential equation.** With `W = y'x − yx'` and `N = xW' − 2x'W`, both `N` and the cubes `y³`, `y x²` lie in a
   space of sequences that two coordinates determine. Two functionals tell the cubes apart, so
   `Δ N = w (−2λ² y³ + σ y x²)`, with `λ = t2 t3`, `σ = t2⁴ + t3⁴`, `Δ = t2 t3 (t3⁴ − t2⁴)` and `w = W'(1)`.
2. **Landen's transformation.** `x²` and `y²` at the nome `r` are combinations of `x` and `y` at the nome `r²`. At `z = 1`:
   `t3² = t3'² + t2'²` and `t2² = 2 t2' t3'`.
3. **The constant is 1.** By 2, `w / Δ` is the same at `r` and at `r²`; at a small nome it is near 1; so `w = Δ` at every
   nome, and `Δ ≠ 0`.
4. **The solution.** `F = λ y / x`, in the sequences of derivatives at 1, solves `F'' = −2F³ + σF` with `F(1) = ρ = t2²` and
   `F'(1) = 0`. Its derivatives are polynomials in `ρ` and `σ` with integer coefficients, of known weight and size.
5. **The AGM.** With `a = t3² + t2²` and `b = t3² − t2²`, one AGM step squares the nome (by 2), and at a small nome both
   are near 1. So `agm a b = 1` at every nome.

## The transcendence argument

Suppose that `ρ` and `σ` are within `η` of rationals with denominator `d`.

- **Auxiliary function.** `G = A(1/z) x + λ B(1/z) y` for integer polynomials `A`, `B` with `16n` coefficients in all. That the
  first `12n` moments of `A + F B` vanish at the rational parameters is a system of integer equations, and Siegel's lemma
  (by the pigeonhole principle) gives a small integer solution that is not zero.
- **Small moments.** The first moments of `G` are then at most `η` times a cost of size `exp(O(n log n))`.
- **From moments to coefficients.** Outside a window the coefficients of `G` decay as `r^(distance²)`. Inside it, applying
  the product of `D − k` over the other points of the window leaves one coefficient, so each is small. No second use of
  integrality and no extrapolation is needed.
- **The end.** Small coefficients give small values of `G`, and of its twist `G(−z)`, at the nodes `1/k` and at `r⁴/k`.
  Eliminating `y` between them bounds from below one of two explicit quantities in the lowest coefficients of `A` and `B`
  that are not zero, which are integers. With `n` large and then `η` small the two bounds contradict each other.

So for each pair of rationals there is an `η > 0` such that no nome in a given range has `(ρ, σ)` within `η` of them
(`Core2.core`).

## From the core to the AGM

For rational `0 < κ < 1` and `S > 0`: the approximate intermediate value theorem gives a nome, between two fixed nomes,
with `|b − κ a| ≤ ε` (`Ivt.nome_for`; `t3` and `t2` are Lipschitz in the nome, `Lip`, and `b / a` falls to 0 along the square
roots of a nome, `Gap`). By 5 and the homogeneity of the AGM, `a · agm 1 κ` is then near 1. Were `agm 1 κ` within a small
distance of `S`, `ρ = (a − b)/2` and `σ = (a² + b²)/2` would be near `(1 − κ)/(2S)` and `(1 + κ²)/(2S²)`, which are rational:
the core forbids it (`Bridge.agm_apart`). `Schneider.schneider_agm` scales two rationals to `1` and `κ`.

## Files

| Part | Modules of `float/lemmas/Schneider/` |
|---|---|
| Sums over ℤ and convolutions | `Exchange`, `ZSum`, `Conv`, `Bounds`, `Rapid`, `Ops`, `Star`, `Laws`, `Geo`, `ZPow`, `Double`, `Tail`, `Dom` |
| Derivatives at a point | `Hurwitz`, `HRing`, `Jet`, `Eval`, `RRing`, `Idx` |
| Theta sequences | `Theta`, `Half`, `XY`, `Unif` |
| The differential equation | `Plane`, `Ode`, `Inj`, `Values`, `Landen`, `Small`, `Small2`, `Small3`, `Desc`, `Mu`, `ExprZ`, `ExprR`, `Transfer` |
| Siegel's lemma and the system | `Pigeon`, `Siegel`, `Poly`, `Comb`, `SysZ`, `SysR`, `Aux`, `AuxZ`, `MatBound`, `SiegelInst` |
| Moments, coefficients, values | `Moments`, `PolyExp`, `Fourier`, `Decay`, `Window`, `Vals`, `Chain` |
| The end of the argument | `Endgame`, `FE`, `Elim`, `Cases`, `Final`, `Node`, `Cost`, `Core1`, `Choose`, `Core2` |
| The AGM | `LinkAlg`, `Link`, `Lip`, `Gap`, `Ivt`, `Bridge`, `Wit`, `Schneider` |

Twenty of the files use the ring and ideal solvers of AnTT's `solver` library, which a Rattle crate cannot mount. The
crate `//solver` holds a copy of the 19 files of it that they need ([PROVENANCE.md](PROVENANCE.md)).
