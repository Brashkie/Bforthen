# Research lines

## 1. Identity mining

**Question:** which pairs of different expressions always have the same value?

**Method:** enumerate every expression up to size s; group them by fingerprint; every group with
more than one **non-trivial** member is a candidate identity. Then, verification.

**Expected scale:** with observational equivalence, size 9–11 → tens of millions of expressions
evaluated and a few million distinct classes.

**Examples it must rediscover (control):**
- `Σ k = n(n+1)/2`, `Σ k³ = (Σ k)²`
- `F(n+1)·F(n−1) − F(n)² = (−1)ⁿ` (Cassini)
- `Σ C(n,k) = 2ⁿ`, `C(2n,n)/(n+1) = Catalan(n)`

If it does not rediscover what is known, nothing it claims to be new can be trusted.

## 2. Closed formulas for sequences (exact symbolic regression)

**Question:** given a sequence produced by an algorithm (C), what is the shortest formula that
generates it?

**Method:** the fingerprint of the target sequence is computed at the same points and looked up in
the table during enumeration. For sequences without a polynomial form: search for linear
recurrences (Berlekamp–Massey mod p) and formulas with `n!`, `C(n,k)`, `2ⁿ`.

## 3. Formulas for constants

**Question:** which polynomial continued fractions

```
           b(1)
a(0) + ─────────────────
              b(2)
       a(1) + ──────────
              a(2) + ⋱
```

with a(n), b(n) polynomials with small integer coefficients converge to π, e, ζ(3), ln 2,
G (Catalan)…?

**Method:**
1. Enumerate (a, b) with coefficients in [−c, c] and degree ≤ 2–3 (later, structured families of
   higher degree).
2. Evaluate in `f64` (fast filter, ~12 digits) against a table of rational combinations
   `(p·K + q)/(r·K + s)` of each constant K.
3. Candidates → Zig `f128` + Fortran `real(16)` with many more terms.
4. Measure the **speed of convergence** (digits per term), an indicator of real structure.
5. Check novelty: known fractions, published parametric families, tails and equivalent fractions
   (a simpler one multiplied by c(n) = n + r) are not counted as new.

Reference: *The Ramanujan Machine* (Raayoni et al., Nature 2021).

## 4. Algorithm discovery

**Question:** are there compositions or transformations of known algorithms with **provably
better complexity**?

**Concrete, measurable sub-problems:**
- **Small matrix multiplication:** search for low-rank decompositions of the multiplication
  tensor (2×2 → 7 products, Strassen; 3×3 → best known 23) over ℤ₂ and ℤ. Reference: AlphaTensor
  (Nature 2022).
- Shorter **addition chains** for exponentiation (they improve fast exponentiation for fixed
  exponents).
- **Sorting networks** with fewer comparators for small n.

These problems have an advantage: **correctness is verified exactly and finitely**. So a new
finding is proved from the very first moment.

## 5. Later

- Inequalities (interval checks + SOS).
- Definite integrals with a closed form.
- Conjectures about arithmetic functions (φ, σ, μ) with massive verification.

## References

| Work | Relevance |
|---|---|
| Raayoni et al., *Generating conjectures on fundamental constants with the Ramanujan Machine*, Nature 2021 | Line 3 |
| Fawzi et al., *Discovering faster matrix multiplication algorithms with reinforcement learning* (AlphaTensor), Nature 2022 | Line 4 |
| Romera-Paredes et al., *Mathematical discoveries from program search with LLMs* (FunSearch), Nature 2024 | Guided program search |
| Udrescu & Tegmark, *AI Feynman*, Science Advances 2020 | Symbolic regression |
| Schwartz (1980), Zippel (1979) | Probabilistic proof of polynomial identities |
| Petkovšek, Wilf, Zeilberger, *A = B* | Automatic proof of identities with sums |
| OEIS (oeis.org) | Novelty check for sequences |
