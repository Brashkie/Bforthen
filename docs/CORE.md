# Core (`core/`, Rust + ASM)

The engine's core: representation of formulas, exact evaluation, canonical form, enumeration,
fingerprints, provers and orchestration.

**Status:** phases 0.1 to 1.1 completed (see [ROADMAP.md](ROADMAP.md)).

## Usage

Commands run from `core/`:

```text
cargo build --release                                           (also compiles kernels/c, kernels/zig, verify/fortran, verify/spark and verify/ada)
target/release/bforthen eval  "sum(k, 1, n, k^3)" n=10        → 3025
target/release/bforthen canon "sum(j, 1, n, j) + sum(i, 1, n, i)"  → 2*sum(k, 1, n, k)
target/release/bforthen fingerprint "n!"                        → trace at n = 0..23 and hash
target/release/bforthen equal "sum(k,1,n,k^3)" "(n*(n+1)/2)^2"  → same fingerprint
target/release/bforthen selftest 1000000                        → mass check (0.1)
target/release/bforthen selftest-fingerprints 100000000 1000000 → mass check (0.2)
target/release/bforthen enumerate 9 1400                        → every formula up to size 9 (0.3)
target/release/bforthen verify "fib(n+1)*fib(n-1) - fib(n)^2" "(-1)^n"  → PROVED (0.4)
target/release/bforthen mine 8                                  → identity mining (0.4)
target/release/bforthen sequences                               → catalog of C algorithms (0.5)
target/release/bforthen fit 9                                   → closed formula for each sequence (0.5)
target/release/bforthen compare jacobsthal "(2^n - (-1)^n)/3"   → PROVED (0.5)
target/release/bforthen fractions 5                             → continued fractions for constants (0.6)
target/release/bforthen fraction "34*n^3+51*n^2+27*n+5" "-n^6"  → x = 6/ζ(3), 30.9 digits (0.6)
target/release/bforthen selftest-spark 10000000                 → ASM against the proved SPARK reference (0.7)
target/release/bforthen selftest-asm                            → kernels in kernels/asm against Rust references
target/release/bforthen bench                                   → time and fingerprint of every hot kernel
target/release/bforthen zeilberger motzkin "sum(k, 0, n, C(n, 2*k)*(2*k)!/((k+1)!*k!))"  → proof by Zeilberger
target/release/bforthen zeilberger "C(2*n, n)" "sum(k, 0, n, C(n, k)^2)"   → with a closed right-hand side
target/release/bforthen zeilberger log                          → proves the CONJECTURES in evolutionary.log
target/release/bforthen selftest-zeilberger 3000                → soundness: no false claim proved
target/release/bforthen catalog                                 → discoveries/catalog.md with every finding (GitHub)
target/release/bforthen matrices 2 2 2                          → 7-product algorithm (Strassen), PROVED (0.8)
target/release/bforthen matrices 3 3 3 23                       → 23 products (Laderman), ~5 min (0.8)
target/release/bforthen symmetric 5 300                         → 5×5 with Z₃ symmetry: 93 products in ~1.5 min (0.8)
target/release/bforthen restrict 4 5 5 120                      → 4×5·5×5 from the restricted 93: 79 products (0.8)
target/release/bforthen restrict 3 4 5 60 7 2                   → starts from the 2nd restriction (records and variants, fewest products first)
target/release/bforthen variants 5 5 5 8 100000                 → 8 distinct 93-product algorithms (random flip walk), to discoveries/variants.log
target/release/bforthen towers 15 256                           → OEIS A198683 up to a(15), with 256 and 512 bits
target/release/bforthen towers 18 256 save=results              → the same up to a(18), resumable after a cut, with a progress bar
target/release/bforthen tower "^^iii" 1024                      → classifies one tower and its subtowers (diagnosis)
target/release/bforthen powers 3 18                             → A003018 (and bases 2 to 9): values of a^a^…^a, exact forms
target/release/bforthen sorting 8                               → optimal sorting networks n ≤ 8 (0.8)
target/release/bforthen evolve all 150                          → evolutionary search for the sequences without a formula (0.9)
target/release/bforthen evolve motzkin 60                       → Σ C(n,2k)(2k)!/(k!(k+1)!), size 19 (0.9)
target/release/bforthen autonomous 24 3                         → 24 h in total, 3 h session (1.0)
target/release/bforthen autonomous resume 3                     → another 3 h session, until the 24 are complete (1.0)
target/release/bforthen bluenoise 400                           → blue-noise seed table for Edilpir (tried and discarded)
cargo test --release                                            → tests
```

Syntax: `+ - * / ^ !`, parentheses, `fib(x)`, `C(n, k)` or `binom(n, k)`, `fact(x)`,
`sum(k, from, to, body)`. Values can be integers or rationals (`x=3/4`).

## Layout

```
core/
├── Cargo.toml          no external dependencies
├── build.rs            compiles kernels/c (zig cc), kernels/zig (zig, base and x86-64-v3), verify/fortran (gfortran) and verify/spark, verify/ada (gnatmake), with no crates
├── src/
│   ├── lib.rs
│   ├── main.rs         CLI (see "Usage")
│   ├── rational.rs     exact rationals over i128 with checked arithmetic
│   ├── expr.rs         nodes, arena with hash-consing, printing, substitution
│   ├── parse.rs        text → expression
│   ├── eval.rs         exact evaluator (fib, C(n,k), n!, sum…)
│   ├── canon.rs        canonical form
│   ├── modp.rs         finite field 𝔽ₚ, p = 2⁶¹ − 1 (inverse, power, fast Fibonacci)
│   ├── fingerprint.rs  fingerprints: double evaluation, residue + exact, at n = 0..23
│   ├── rng.rs          our own pseudo-random generator (xorshift64*)
│   ├── testgen.rs      random expressions and equivalent variants
│   ├── selftest.rs     mass check of phase 0.1
│   ├── selftest_fp.rs  mass check of phase 0.2
│   ├── selftest_asm.rs ASM kernels against Rust references
│   ├── enumerate.rs    parallel enumerator with observational equivalence
│   ├── euler.rs        Euler continued fractions: detection, series summed exactly, proofs
│   ├── selftest_enum.rs cross-validation of the enumerator
│   ├── bigint.rs       arbitrary-precision integers and rationals (our own)
│   ├── ball.rs         ball arithmetic: reals and complex numbers with an error bound (exp, ln, sin, cos, atan2, π)
│   ├── forms.rs        exact forms of the exponents of i^i^…^i: proved equalities
│   ├── exact.rs        exact evaluator without the 128-bit limit
│   ├── powers.rs       distinct values of a^a^…^a: exact canonical forms in base a (A003018 and family)
│   ├── prove.rs        proof by the C-finite method and exact verification
│   ├── mine.rs         identity mining with a filter funnel
│   ├── ck.rs           binding to the C library of algorithms (prefix ck_)
│   ├── fit.rs          closed formulas for sequences of algorithms
│   ├── zk.rs           binding to the Zig kernels (prefix zk_), with AVX2 chosen at run time
│   ├── cf.rs           continued fractions for constants, novelty checks
│   ├── fortran.rs      processes of the Fortran verifier (shared by fractions, matrices and A198683)
│   ├── spark.rs        cross-validation against the proved Ada/SPARK reference
│   ├── ada.rs          cross-check of the A198683 monsters with the Ada program
│   ├── tensor.rs       matrix-multiplication algorithms (flip graph, Brent equations)
│   ├── lift.rs         lifting from modulo 2 to the integers (signs, Hensel, rational reconstruction)
│   ├── lift3.rs        3-adic Hensel lifting from modulo 3
│   ├── towers.rs       OEIS A198683: distinct values of i^i^…^i (balls, forms, monsters, E₀ + δ, bracket)
│   ├── checkpoint.rs   saving and resuming long runs (state in parts, in a fixed order)
│   ├── progress.rs     progress bar and pause with Ctrl+C
│   ├── system.rs       threads, priority and memory of the machine
│   ├── zeil.rs         Zeilberger prover: certificates, boundary, symbolic domain
│   ├── latex.rs        LaTeX notation (GitHub Markdown) for formulas and logs
│   ├── catalog.rs      catalog of findings: discoveries/catalog.md
│   ├── sortnet.rs      sorting networks (beam search, Zig kernel, 0-1 principle)
│   ├── gp.rs           evolutionary search: free trees and hypergeometric sums, local search
│   ├── autonomous.rs   autonomous run: task cycles, resumable state, report
│   ├── registry.rs     logs in discoveries/ (append-only, no duplicates), fingerprint of the executable
│   ├── bench.rs        `bforthen bench`: time and fingerprint of the hot kernels of each language
│   ├── bluenoise.rs    blue-noise seed table for Edilpir (bit-for-bit copy of its sampler)
│   └── arch/
│       ├── mod.rs      kernel selection by architecture
│       └── x86_64.rs   ASM: inline mulmod61 and binding to kernels/asm/bf_x86_64.S
└── tests/
    ├── phase01.rs … phase10.rs   tests of phases 0.1 to 1.0
    ├── phase11.rs      optimisation (ASM kernels and fast paths)
    ├── phase12.rs      Zeilberger prover (true, false, soundness)
    ├── phase13.rs      catalog and LaTeX notation
    ├── phase14.rs …    matrices (flip graph, modulo 2 and 3, symmetry, restriction, lifting), evolutionary evaluator,
    │   phase20.rs      big integers and balls
    ├── phase21.rs …    OEIS A198683 (towers, forms, cross-checks, Fortran third route, Ada, precision,
    │   phase27.rs      saving, resuming and pausing)
    ├── phase28.rs      continued fractions four at a time (base and AVX2): bit-for-bit equal to one at a time
    ├── phase29.rs      Catalan's G, ln 3, ζ(5), published families, equivalent fractions, notation
    ├── phase30.rs      blue noise for Edilpir: copy of the sampler, ΔE of the swap, permutation
    └── phase31.rs      Euler fractions: classic ones, the ζ(2) and ln 2 families, Apéry not claimed
```

## Guarantees of the canonical form

1. **Value:** `canon(e)` has the same value as `e`.
2. **Errors:** if `e` fails (division by zero, domain), `canon(e)` fails too. `1/n − 1/n` is **not**
   turned into `0`.
3. **Idempotence:** `canon(canon(e)) = canon(e)`.
4. **Canonicity modulo AC:** the order and grouping of sums and products, `a−b` against `a+(−b)`,
   `a/b` against `a·b⁻¹`, and the names of bound variables do not change the result.

Guarantees 3 and 4 require every constant to fit in `i64`. If they do not, the expression is marked
**out of range** (`canon_checked(..).in_range == false`); guarantees 1 and 2 always hold.

## Results of phase 0.1 (2026-11-30)

| Run | Expressions | Evaluations compared | Failures |
|---|---|---|---|
| 9 seeds | 29,000,000 | 87,000,000 | **0** |

~300,000–420,000 expressions/s on 12 threads (i5-10400). 0.44 % of the expressions are out of range
(constants of more than 19 digits).

## Fingerprints (phase 0.2)

Each expression is evaluated at n = 0…23 in two ways at once: the residue modulo p = 2⁶¹ − 1 (it
never overflows) and the exact value while it fits in `i128`, needed for arguments that must be real
integers, such as exponents, `n!`, `fib`, `C` and the bounds of `sum`. Each point gives a **value**,
**undefined** or **unknown**, and the trace is summarised with a universal polynomial hash.

Domain n ≥ 0: with negative n, classic identities such as `Σk³ = (n(n+1)/2)²` stop holding (the
empty sum gives 0 and the right-hand side does not). The fingerprint also detects the exact point
where an identity stops holding; for example, Catalan's recurrence fails only at n = 0.

### ASM kernel

`arch/x86_64.rs`: `mul` (128-bit product), Mersenne reduction with `shrd` and a single conditional
subtraction without branches (`cmov`). Measured on an i5-10400:

| Variant | Latency | Throughput |
|---|---|---|
| ASM | 2.54 ns | 1.03 ns/op |
| Pure Rust, Mersenne reduction | 2.95 ns | 1.27 ns/op |
| Pure Rust, `%` | 4.1 ns | 1.66 ns/op |

`kernels/asm/bf_x86_64.S`, `bf_gcd_u64`: Stein's binary GCD. In each round it computes `tz(b − a)`
before the absolute value (negation keeps the trailing zeros), so `bsf` and the min/abs selection
with `cmov` run in parallel. `bforthen selftest-asm`: 20,000,000 cases, 0 discrepancies against Stein
in Rust and against Euclid.

| Variant | Time per call |
|---|---|
| ASM `bf_gcd_u64` | 49.8 ns |
| Rust, Stein | 56.2 ns |
| Rust, Euclid with `%` | 189.4 ns |

### Results of phase 0.2 (2026-12-01)

| Check | Count | Failures |
|---|---|---|
| ASM against the u128 reference: random pairs | 100,000,000 | **0** |
| ASM against the u128 reference: pairs of edge cases | 400 | **0** |
| Fingerprint against exact evaluation (points) | 24,000,000 | **0** |
| Fingerprint invariant under the canonical form (expressions) | 995,634 | **0** |

The fingerprint gives a value where the exact one already overflows at 4.45 % of the points, and
stays *unknown* at 0.38 %. Performance then: ~52,000 fingerprints/s (24 points each, re-evaluating
the whole tree). The phase 0.3 enumerator composes the traces of the children instead of
re-evaluating, which is what reaches the target of ≥ 10⁶ expressions/s.

## Enumerator (phase 0.3)

It generates **every** expression by size (number of nodes) with this grammar:

| Kind | Operations |
|---|---|
| Leaves (size 1) | `n`, `1`, `2`, `3` |
| Unary (+1) | `-x`, `x!`, `fib(x)`, `Σ_{k=0}^{n} x(k)`, `Σ_{k=1}^{n} x(k)` |
| Binary (+1) | `+ − × ÷ ^ C(·,·)` (only one order for `+` and `×`) |

Expressions with the same trace at n = 0…23 form a **class**. Only the first one to appear is kept,
which is the smallest: so `n(n+1)/2` is never a new class, because `Σ_{k=0}^{n} k` came first. Design
keys:

- **Composed traces, not re-evaluated:** the trace of `a ∘ b` is computed point by point from those
  of `a` and `b`. A sum is the running sum of the trace of its body.
- **Two values per point:** the residue modulo 2⁶¹ − 1 and the exact integer in 32 bits (with
  "not an integer" and "unknown" sentinels) for the structural arguments.
- Candidates with some unknown point and those undefined at every point **are discarded**.
- **125-bit key:** a universal polynomial hash (collision ≤ 10⁻¹⁷ per pair) plus a 64-bit mixer. The
  hash table (open addressing) is our own too.
- **Parallel and deterministic:** 12 threads, 256 *shards* with batch insertion. The smallest
  generation key wins, so the result is identical with any number of threads and with any hash seed
  (the tests check it).
- **Bounded memory:** the last size stores no traces, and if a size does not fit in the limit, the
  enumeration stops cleanly.
- **Batch inversion** (Montgomery's trick) in divisions: a single inverse for the 24 points.

### Results of phase 0.3 (2026-12-01)

| Size | Candidates | New classes | Cumulative classes |
|---|---|---|---|
| 1 | 4 | 4 | 4 |
| 2 | 20 | 13 | 17 |
| 3 | 149 | 73 | 90 |
| 4 | 885 | 447 | 537 |
| 5 | 6,013 | 2,890 | 3,427 |
| 6 | 41,820 | 19,069 | 22,496 |
| 7 | 295,773 | 126,207 | 148,703 |
| 8 | 2,095,805 | 846,825 | 995,528 |
| 9 | 14,870,567 | 5,711,887 | **6,707,415** |

- **Size ≤ 9 complete:** 17.3 million candidates in 8.4–11.6 s, with ~740 MB.
- **Speed:** 1.5–2.05 million candidates/s overall; size 9 reaches 2.27 million/s. It varies with
  the machine's free memory.
- **Cross-validation:** 20,090 classes (482,160 points) rebuilt and evaluated with the independent
  evaluator of phase 0.2: **0 discrepancies**.
- Size 10 would need ~40 million classes, which do not fit in the free memory available.

## Identity mining (phase 0.4)

`bforthen mine 8` enumerates up to size 8 recording every fingerprint equality, filters it (see
[VERIFICATION.md](VERIFICATION.md)) and verifies the survivors with exact arithmetic.

### Results of phase 0.4 (2026-12-01, size ≤ 8, 38 s)

| Stage | Identities |
|---|---|
| Equalities recorded | 713,505 |
| − weak | 93,694 |
| − school algebra | 36,229 |
| − constants | 395,554 |
| − cases of a generic law | 181,679 |
| = survivors | 6,349 |
| → one per function | 3,063 |
| → verified (the 3,000 smallest) | **1,660 PROVED · 1,100 CONJECTURES · 239 UNDECIDED · 1 REFUTED** |

The 2,999 not refuted are in `discoveries/identities.log`. Some, found without help:

| Identity | State |
|---|---|
| `Σk³ = (Σk)²` (Nicomachus) | PROVED |
| `C(−n, 2) = Σ_{k=0}^{n} k` | PROVED |
| `C(n+2, 3) = Σ_k Σ_{j≤k} j` (tetrahedral numbers) | PROVED |
| `1 + Σ fib(k) = fib(n+2)` | PROVED |
| `Σ_{k=1}^{n} fib(k−2) = fib(n)` | PROVED |
| `fib(−n)² = fib(n)²` | PROVED |
| `Σ_{k=0}^{n} (1−k)/k! = 1/n!` (telescoping) | CONJECTURE (40 exact values) |
| `C(n, n−3) = C(n, 3)` | CONJECTURE |
| `n!/n = (n−1)!` | CONJECTURE |

The only refuted one, `fib(−C(n,20)) = fib(C(n,20))`, matches at the 24 fingerprint points and fails
at n = 24: exact verification did its job.

**Control identities:** Σk, Σk², Nicomachus and Σfib are **rediscovered and proved**. Cassini is
proved with `verify`, but its minimal form has size 14 and is not reached by enumeration.
`Σ C(n,k) = 2ⁿ` and `Σ C(n,k)² = C(2n, n)` are confirmed as conjectures with 80 exact values, but
they need sums over two variables to be mined and Zeilberger's algorithm to be proved.

## Formulas for sequences of algorithms (phase 0.5)

The C library (`kernels/c`) computes 39 sequences with **algorithms**: loops, dynamic programming,
sieves, Euclid… `bforthen fit 9` enumerates every formula up to size 9 and looks, for each
sequence, for the class with the same trace at n = 0…23. Since classes are created by increasing
size, **the first one that matches is the smallest formula**. Then:

1. it is evaluated exactly against **120 terms** of the algorithm (5 times those of the
   fingerprint);
2. if the C code is a linear recurrence (the catalog declares it, see
   [VERIFICATION.md](VERIFICATION.md)) and the formula is C-finite, the result is **PROVED**;
   otherwise, **CONJECTURE** with the number of terms checked.

`bforthen compare <sequence> "<formula>"` does the same with a formula written by hand.

### Results of phase 0.5 (2026-12-01, size ≤ 9, 4.5 s in total)

| Sequence (C algorithm) | Formula found | Size | State |
|---|---|---|---|
| Iterative Fibonacci | `fib(n)` | 2 | PROVED |
| Lucas | `fib(Σ_{k=0}^{n} 1) + fib(n−1)` (= fib(n+1) + fib(n−1)) | 8 | PROVED |
| Towers of Hanoi | `2ⁿ − 1` | 5 | PROVED |
| Edges of the hypercube | `n·2ⁿ/2` | 7 | PROVED |
| Binary strings without `11` (DP) | `fib(n+2)` | 4 | PROVED |
| Σk, Σk², Σk³ in a loop | `Σk`, `Σk·k`, `Σk³` | 2–4 | PROVED |
| Sum of odd numbers | `n·n` | 3 | PROVED |
| Pentagonal numbers | `Σ_{k=1}^{n} (3k − 2)` | 5 | PROVED |
| Lazy caterer | `1 + Σk` | 4 | PROVED |
| Cake numbers | `Σ_{k=0}^{n} (1 + C(k, 2))` | 6 | PROVED |
| Σ fib(k)² | `Σ fib(k)²` | 5 | PROVED |
| 3ⁿ by fast exponentiation | `3ⁿ` | 3 | PROVED |
| Binary trees (convolution) | `C(2n, n)/(n+1)` (Catalan) | 7 | CONJECTURE (120) |
| Centre of Pascal's triangle | `C(2n, n)` | 4 | CONJECTURE (120) |
| Sum of a row of Pascal's triangle | `2ⁿ` | 3 | CONJECTURE (120) |
| Pairs with two loops | `C(n, 2)` | 3 | CONJECTURE (120) |
| Triples with three loops | `Σ_k Σ_{j≤k} j` (= C(n+2, 3)) | 3 | CONJECTURE (120) |
| 2×n dominoes (sum of binomials) | `fib(n+1)` | 3 | CONJECTURE (120) |
| n!, nⁿ, Σk! | `n!`, `nⁿ`, `Σk!` | 2–3 | CONJECTURE (120) |
| Euclid's steps on consecutive Fibonacci numbers | `Σ_{k=0}^{n} C(1, C(2, k))` (= max(1, n)) | 6 | CONJECTURE (92) |

**14 proved, 10 conjectures, 0 refuted.** The remaining 15 have no formula of size ≤ 9 in the
grammar: Pell, Jacobsthal, Tribonacci, Perrin, derangements, involutions, Bell, Motzkin, partitions,
φ, π(n), σ, τ, Collatz and popcount. That is expected: almost none of them has a known elementary
closed form. Jacobsthal does, but of size 10: `compare jacobsthal "(2^n - (-1)^n)/3"` **proves** it.

Observations:
- The engine prefers `Σ_{k=0}^{n} 1` to `n + 1` because it takes one node less. So that those forms
  can be proved, `prove::affine` recognises `Σ_{k=lo}^{αn+β} c` as affine when the number of terms is
  never negative.
- The Euclid formula is a **creation** of the engine: `C(1, C(2, k))` is 1 except at k = 1, an
  indicator built only from binomials.
- Cross-validation: C's big integers (base 10⁹) and Rust's (base 2³²) give the same n!, Catalan,
  Fibonacci and nⁿ up to n = 149 (`tests/phase05.rs`).

## Continued fractions for constants (phase 0.6)

`bforthen fractions 5` sweeps families of fractions `x = a(0) + b(1)/(a(1) + b(2)/(a(2) + …))`. Each
one is evaluated in Zig `f64` (four at a time) with convergence acceleration, and its value is
looked up among the transformations `(p + q·c)/(r + s·c)`, with |p|, |q|, |r|, |s| ≤ 6 and
c ∈ {e, π, ζ(2), ζ(3), ζ(5), ln 2, ln 3, G}. Matches are confirmed in Zig `f128` and in the Fortran
`real(16)` verifier, which runs in another process (see [VERIFICATION.md](VERIFICATION.md)). Shifted
tails of another fraction found, and fractions equivalent to a simpler one, are not counted
separately.

### Results of phase 0.6 (2026-12-01, 1.9 s in total)

| Family | Fractions | Converge | Identified |
|---|---|---|---|
| linear a, quadratic b, coefficients in [−5, 5] | 71,474 | 50,168 | 49 |
| Apéry cubic: a = (2n+1)(c₁n² + c₁n + c₂), b = c₃n⁶ | 12,000 | 11,804 | 3 |
| Apéry quadratic: a = c₁n² + c₁n + c₂, b = c₃n⁴ | 12,000 | 11,501 | 5 |

**37 primary identities, all 37 CONJECTURES**, with between 23.9 and 31.8 equal digits in the two
implementations: 8 for e, 12 for π, 5 for ζ(2), 3 for ζ(3) and 9 for ln 2. There are 0 refuted and
0 undecided.

| Fraction | Value | Digits | |
|---|---|---|---|
| a = n + 1, b = n | 1/(e − 2) | 31.3 | Euler |
| a = 2, b = (2n − 1)² | 1 + 4/π | 25.4 | Brouncker |
| a = 34n³ + 51n² + 27n + 5, b = −n⁶ | 6/ζ(3) | 30.9 | Apéry |
| a = 11n² + 11n + 3, b = n⁴ | 5/ζ(2) | 31.4 | Apéry |
| a = 2n + 1, b = n² | 4/π | 31.6 | classical, was not in the control list |
| a = n³ + (n+1)³, b = −n⁶ | 1/ζ(3) | 24.5 | classical, comes from the series Σ1/k³ |
| a = 3n + 1, b = −2n² + n | 2/π | 31.4 | to be checked |
| a = 7n² + 7n + 2, b = 8n⁴ | 4/ζ(2) | 31.5 | to be checked |
| a = 1, b = n² | 1/ln 2 | 24.4 | classical |

The four control fractions (Euler, Brouncker and the two of Apéry) are **rediscovered**. Brouncker's
converges like 1/n and is only identified thanks to the acceleration: without it, thousands of terms
give only 3 or 4 digits. Every identity is in `discoveries/fractions.log`. Many appear in the
literature (Euler, the Ramanujan Machine), and none is claimed to be new.

The later searches (2026-12-29 and 2027-01-01) are in the [README](../README.md): four fractions
at once with AVX2 (3.4×), the constants G, ln 3 and ζ(5), families up to degree 5 and 10 generated on
the fly (4.5 million fractions in 12.5 s), and novelty checks against published families.

## Proved reference in Ada/SPARK (phase 0.7)

`verify/spark/` contains the package `Bforthen.Arith` (arithmetic modulo p = 2⁶¹ − 1 and checked
64-bit integers), with contracts that `gnatprove` proves for every input (see
[VERIFICATION.md](VERIFICATION.md)). `build.rs` compiles with `gnatmake` the `bforthen-spark`
executable, which serves that arithmetic in a separate process. `bforthen selftest-spark` uses it as
a **proved oracle** for the ASM kernel.

### Results of phase 0.7 (2026-12-01)

| Check | Result |
|---|---|
| `gnatprove -P verify/spark/bforthen_spark.gpr` (level 2) | **93/93 proved**: 56 run-time, 14 assertions, 7 functional contracts, 7 termination and 9 initialisation. 0 justified, 0 `pragma Assume`, 0 warnings. ~5 min |
| `Mulmod`: `Result = A·B mod p` for every input | proved (26 checks) |
| `selftest-spark 10000000` | **10,000,289 cases, 0 discrepancies**, in 45 s with 12 processes. About 7·10⁶ are ASM `mulmod`, including the 361 pairs of edge values; about 4.3·10⁵ for each of `addmod`, `submod`, `negmod`, `reduce`, `powmod` and `i64` addition and multiplication |
| `Bforthen.Factors` (2026-12-02) | **34 more checks proved** (127/127 in total, ~10 s); with the +1/−1 cancellation of `Combine` broken on purpose, `gnatprove` does not prove it. `selftest-spark 2000000`: 76,456 factor cases against the Zig kernel (1458 exhaustive ones with 3 coefficients), 0 discrepancies; with the same bug put into Zig, the comparison detects it |

There is a limitation: the functional correctness of `Powmod` is not proved, only its absence of
errors. It is compared with `modp::pow` in the cross-validation.

## Algorithm discovery (phase 0.8)

### Matrix multiplication

`bforthen matrices n m p [target]` searches for algorithms that multiply an n×m matrix by an m×p one
with fewer products than the schoolbook method. An algorithm with R products is a decomposition of
the multiplication tensor into R rank-one terms. The search walks the **flip graph** (Kauers and
Moosbauer, 2022): it starts from the trivial algorithm, applies transformations that preserve
correctness and merges terms when it can, so the rank goes down. The result is checked with the
**Brent equations** in exact integer arithmetic; that is a proof that the algorithm is correct for
any pair of matrices.

| Size | Trivial | Found | Best known | Brent equations | Time |
|---|---|---|---|---|---|
| 2×2 · 2×2 | 8 | **7** | 7 (Strassen 1969; optimal, Winograd 1971) | 64/64 | 0.03 s |
| 2×2 · 2×3 | 12 | **11** | 11 (optimal) | 144/144 | 0.3 s |
| 2×3 · 3×3 | 18 | **15** | 15 | 324/324 | 36 s |
| 3×3 · 3×3 | 27 | **23** | 23 (Laderman 1976) | 729/729 | 316 s |

All use coefficients in {−1, 0, 1} and are in `discoveries/algorithms.log`, with the full list of
products M_r and combinations C_ij. The later results (modulo 2 and 3, lifting, Z₃ symmetry,
restriction of larger records) are in the [README](../README.md).

### Sorting networks

`bforthen sorting [max n]` runs a beam search over the set of possible 0/1 outputs. A bitset of 2ⁿ
bits represents that set, and the Zig kernel applies a comparator to the whole set with a shift and
a mask. Then it removes the redundant comparators and verifies the network with the 2ⁿ binary
inputs. By the **0-1 principle**, that proves it sorts any input.

| n | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|
| comparators found | 1 | 3 | 5 | 9 | 12 | 16 | **19** | **25** | 30 |
| known optimum | 1 | 3 | 5 | 9 | 12 | 16 | 19 | 25 | 29 |
| depth found / optimal | 1/1 | 3/3 | 3/3 | 6/5 | 6/5 | 8/6 | **6/6** | 11/7 | 10/7 |

Every network up to n = 9 reaches the **optimal size** (n ≤ 8 in 2 s; n = 9 in 1 s with width 4000).
At n = 10 it stays one comparator short of the optimum: 30 against 29, in 103 s. The search
minimises the number of comparators, not the depth. Even so, the network for 8 has optimal depth.

## Evolutionary search (phase 0.9)

`bforthen evolve [names|all] [seconds] [seed]` searches for formulas for the sequences that
enumeration of size ≤ 9 left without one. The grammar adds **sums over two variables**
`Σ_{k=0|1}^{n} g(n, k)`, whose body uses n and k; the enumerator could not generate them. There are
two species on 12 islands of 3000 individuals:

1. **hypergeometric:** genomes `c · Σ_k Π factor^(±1)` with factors `C(αn+βk+γ, …)`, `(αn+βk+γ)!`,
   `(αn+βk+γ)` and `bᵅⁿ⁺ᵝᵏ⁺ᵞ`. It uses mutation, crossover and **local search** (memetic
   algorithm): the best of each island try all their neighbours, with each coefficient ±1 and adding
   a factor from a library of frequent factors.
2. **free trees:** classic genetic programming over the full grammar, with the rest of the time.

The fitness counts the exact hits at n = 0…23 and the logarithmic closeness elsewhere, and penalises
size. Stagnant islands are renewed. Every formula that hits the 24 points is simplified and verified
against the **120 terms** of the C algorithm, in exact arithmetic.

### Results of phase 0.9 (2026-12-01)

| Sequence (C algorithm) | Formula found | Size | Time | State |
|---|---|---|---|---|
| Motzkin | `Σ C(n,2k)·(2k)!/((k+1)!·k!)` (= Σ C(n,2k)·Catalan(k)) | **19** | 9–14 s | CONJECTURE (120) |
| Derangements | `Σ C(−(k+1), n−k)·(n−k)!/(−1)ⁿ` (= n!·Σ(−1)ᵏ/k!) | **19** | 80–102 s | CONJECTURE (120) |
| Involutions | `Σ C(n,2k)·(2k)!/(2ᵏ·k!)` | **18** | 98–109 s ¹ | CONJECTURE (120) |
| Pell | `Σ_{k≥1} 2^(k−1)·C(n, n+1−2k)` | **16** | 4.5 s | CONJECTURE (120) |
| Jacobsthal | `Σ C(n, 2n−3k−2)` | 12 | 1.4 s | CONJECTURE (120) |

¹ With seed 12345. With other seeds it does not always appear in 225 s: the search is stochastic.

**Exit criterion met:** four formulas of size > 15 (16, 18, 19, 19), out of the reach of
enumeration, and verified with 120 terms. The one for derangements is a form **invented** by the
engine: it uses binomials with a negative argument, C(−(k+1), m) = (−1)ᵐ·C(k+m, m), and is
equivalent to the classical one. The one for Jacobsthal, a sum of binomials C(n, 2n−3k−2), is not
the textbook form either.

There is no formula for Tribonacci, Perrin, Bell, partitions, φ, π(n), σ, τ, Collatz or popcount.
That is expected, because none of them has a known simple hypergeometric sum. The "almost formulas"
that appear, such as 21/24 points for π(n), are accidental fits that never get verified.

**What did not work:** pure genetic programming, on free trees, solved no hard target. It gets stuck
in local optima that interpolate the first terms with binomials C(n, j). The structured genome and
the local search were needed. **Overflow** also had to be handled: terms with (2k)! ≥ 34! overflowed
`i128` even when multiplied by C(n,2k) = 0. Now 0·(overflowed) = 0, and the remaining points are
decided with exact integers.

## Autonomous run (phase 1.0)

`bforthen autonomous <hours> [seconds per task] [seed]` chains all the engines in cycles until the
time runs out, without intervention:

| Cycle | Tasks |
|---|---|
| start | **integrity**: ASM kernel against the SPARK reference, 10⁶ cases; **sequences**: formulas for the C library, size ≤ 9 |
| 0 | identity **mining**, size 8 |
| 0…3 | continued **fractions** with coefficients ≤ 5, 6, 7, 8 |
| every cycle | **matrices**: one shape out of the 18 in the rotation (from 2×2·2×3 to 5×5·5×5, with the rectangular 2×3·3×5 … 3×5·5×5), only those with room, starting from the restriction on 2 of every 3 visits and from the composed algorithm on the third; Z₃ symmetry only on 3×3·3×3 and 5×5·5×5; an algorithm below the best known is written to `possible-records.log`; **networks**: an n from 9 to 12, with a beam that grows with the cycles; **evolutionary**: a sequence still without a formula |
| end | **integrity** again |

Everything goes to `discoveries/`:

- each finding, to its log (`identities`, `sequences`, `fractions`, `algorithms`,
  `evolutionary`.log), which only grows and admits no duplicates (`registry.rs`);
- each task, to **`autonomous.log`**: start, end, parameters, seed, duration, number of new findings
  and result, with the **fingerprint of the executable** (64-bit FNV-1a) at the start;
- the state, to `autonomous.state`, with the **accumulated working time**: the requested hours can be
  completed over several sessions (`bforthen autonomous 24 3` and, another day,
  `bforthen autonomous resume 3`), without leaving the machine on all night. Each session ends with
  `PAUSE` (or `END` when the total is complete), and it can run over by at most the length of one
  task, because a task is never cut halfway;
- the **report** `autonomous-report.md`, regenerated after each task, with integrity, tasks, new
  findings, record tables and counts for each log.

A task that fails is logged as `ERROR` and the run carries on. A discrepancy in the integrity check
is logged as an error.

### Demonstration (2026-12-01, 15 min, 60 s per task)

8 cycles and 30 tasks without errors; integrity 0 discrepancies at the start and at the end. New
findings:

- **size-optimal sorting networks for n = 11 (35) and n = 12 (39)**, in 2.5 s each;
- **2×2·2×4 with 14 products** (the known optimum), 2×3·3×4 with 22 (best known 20) and 3×3·3×4 with
  35 (best known 29);
- 9 new continued fractions with the larger families, for example a = 7n+4, b = 8n² − 4n → 3/ln 2.

In that demonstration, two matrix lines equal to the schoolbook method (32 and 48 products) were
logged because of a too-lax criterion. It was fixed, now only an algorithm that improves on the
schoolbook method counts, and they were removed from the log.

## Optimisation (2026-12-02)

Measured on an i5-10400 (12 threads), with the same results before and after:

| Command | Before | After | Change |
|---|---|---|---|
| `enumerate 9` (with cross-validation) | 129 s | 10.9 s | parallel validation; `Q` arithmetic without divisions |
| `selftest-fingerprints` | 16,265 fingerprints/s | 92,367 fingerprints/s | integer shortcuts in `Q`; ASM GCD |
| `mine 8` | 42.7 s | 7.1 s | fast `i128` path in the exact evaluator; powers and Fibonacci of big integers |

- **`Q`** (`rational.rs`): addition and multiplication of integers without a GCD; the GCD, when
  needed, is binary (ASM kernel `bf_gcd_u64` if it fits in 64 bits) instead of `u128 % u128`.
- **Exact evaluator** (`exact.rs`): it first tries the `i128` evaluator, which gives the exact value,
  the same mathematical error, or gives up (`Overflow`). Only then does it use big integers.
- **Big integers** (`bigint.rs`): `(n/d)ᵉ = nᵉ/dᵉ` without a GCD (it is already reduced); product of
  rationals with cross reduction; GCD with a shortcut when one operand fits in 64 bits (before,
  quadratic); Fibonacci by fast doubling.
- **Cross-validation** of the enumerator, parallel and deterministic.
- `tests/phase11.rs` compares each shortcut with the direct definition it replaces.

## Zeilberger prover (phase 1.1, 2026-12-02)

`zeil.rs` proves formulas with hypergeometric sums for every `n` (method in
[VERIFICATION.md](VERIFICATION.md)). The five CONJECTURES of the evolutionary search became PROVED,
each one in milliseconds:

| Sequence | Formula | Certificate G(n,k) | n₀ |
|---|---|---|---|
| Motzkin | Σ C(n,2k)·(2k)!/((k+1)!·k!) | −4(n+1)·n!/(k!·(k−1)!·(n−2k+2)!) | 1 |
| Involutions | Σ C(n,2k)·(2k)!/(2ᵏ·k!) | −2(n+1)·2⁻ᵏ·n!/((k−1)!·(n−2k+2)!) | 1 |
| Derangements | Σ C(−(k+1), n−k)·(n−k)!/(−1)ⁿ | 0 (the recurrence holds term by term) | 0 |
| Pell | Σ_{k≥1} 2ᵏ⁻¹·C(n, n+1−2k) | −2ᵏ⁻¹·n!/((n−2k+3)!·(2k−3)!) | 2 |
| Jacobsthal | Σ C(n, 2n−3k−2) | −3(n−k+1)·n!/((2n−3k+2)!·(3k−n−1)!) | 0 |

Also, `evolve` found and proved on the spot another formula for Jacobsthal,
`Σ_{k=1}^{n} C(k−1, n−k)·2ⁿ⁻ᵏ`. The C library now declares P-recursive recurrences
(`ck_precursive`) for Motzkin, derangements, involutions, factorial, Fibonacci, Lucas, Pell and
Jacobsthal. Every evolutionary formula is tried for a proof when it is found, also in `autonomous`.

## Rules
- **Zero third-party dependencies:** only `std` (`Cargo.lock` contains a single package, our own).
- All `unsafe` code is concentrated in `arch/` (ASM), `ck.rs` (C), `zk.rs` and `sortnet.rs` (Zig).
- `cargo clippy --all-targets` with no warnings and `cargo fmt` before every change.
