# Languages

## Rule

Only **Ada/SPARK, ASM, C, Rust, Zig and Fortran**.
Python, Java, JavaScript/TypeScript and any other high-level language are forbidden, also for
helper scripts, code generation, analysis or visualisation.

**Zero third-party dependencies.** No crates, no external libraries, no package managers, no
services. Only each language's compiler and its standard library are used; everything else is
written in the project.

## Integration conventions

- The linked kernels expose `extern "C"` functions with their own prefix: `zk_` (Zig) and `ck_`
  (C). Their signature is documented in this file and in the Rust module that links them
  (`core/src/ck.rs` for C, `core/src/zk.rs` for Zig).
- Zig and C are compiled with Zig itself (`zig build-lib`, `zig cc -std=c11 -O2`), invoked from
  `core/build.rs`.
- Fortran and Ada/SPARK run as separate processes, with the text protocol described in
  [VERIFICATION.md](VERIFICATION.md).

## Responsibilities

### Rust: the core
- AST, grammar, canonical form.
- Parallel enumerator with `std::thread` (no external dependencies).
- Fingerprint table (our own open-addressing hash map with `u64` keys).
- Exact big-integer arithmetic for level (a) verification.
- Orchestration: it calls Zig/C (linked) and Fortran/SPARK (processes).

### x86-64 ASM: critical operations
- **`kernels/asm/bf_x86_64.S`**: our own assembly file (Intel syntax, System V convention). rustc
  assembles it with `global_asm!(include_str!(…))`, so NASM or any other assembler is not needed.
  - `bf_gcd_u64(a, b)`: Stein's binary GCD with `bsf` and `cmov`, without divisions. It is used by
    the exact rationals (`Q`) and the big integers (`Nat::gcd`). It is 11 % faster than the same
    algorithm in Rust and 3.8 times faster than Euclid (`bforthen selftest-asm`).
- **`mulmod61(a, b)`** (`core/src/arch/x86_64.rs`): 128-bit product with `mul` and reduction modulo
  2⁶¹ − 1. It is inlined with `asm!` because it sits in the innermost loops and a call would cost
  more than the operation itself. It is checked against the proved SPARK reference.
- Tried and discarded (2026-12-06, i5-10400): first taking a Euclid step with `div` when one GCD
  operand is 2³² times larger than the other. It gained 1–9 % depending on the run, within the
  noise, and the Q evaluator did not change: on this CPU the 64-bit division (40–90 cycles) costs
  almost as much as the Stein rounds it saves. The GCD and `mulmod61` (1.1 ns) are already close to
  the hardware limit; the ASM stays as it was.
- Tried and discarded (2027-01-01): a variant of `bf_gcd_u64` with `tzcnt` + `shrx` (BMI2), in
  theory one cycle less per round: 65–69 ns against 65–70 ns per call, within the noise.
- Later: AVX2 paths to evaluate 4 fingerprint points at once.

- `bf_addmul_1` (2026-12-23): r += a·v over n 64-bit digits, with BMI2 + ADX: `mulx` does not touch
  the flags and `adcx`/`adox` carry two carry chains at once; unrolled by 4, with the counter in
  `lea` + `jrcxz` so as not to break them. It is the inner loop of the schoolbook product of
  `kernels/zig/bignum.zig` (the base of Karatsuba), which calls it if Rust has detected BMI2 and
  ADX. Product: 1.10–1.25× against the Zig loop; the first version, without unrolling, lost. It is
  checked against Zig and against Rust's schoolbook product (`tests/phase22.rs`).

### Zig: high precision and numeric kernels
- `kernels/zig/zk.zig` (prefix `zk_`): evaluation of polynomial continued fractions in `f64` (mass
  search) and `f128` (confirmation, ~34 digits), with convergence acceleration (repeated averaging +
  Richardson).
- Reference constants in `f128` (e, π by Machin, ζ(2), ζ(3) by Apéry's series, ln 2, Catalan's G
  by Ramanujan's formula, ln 3, and ζ(5) by direct summation with the Euler–Maclaurin tail).
- `kernels/zig/cf4.zig` (2026-12-29): four continued fractions at once, in the four lanes of a
  vector, so their recurrences (chains of ~8 cycles per round) advance together. Same operations in
  the same order as the one-at-a-time kernel, without FMA: bit-for-bit the same result. It is
  compiled twice: for the base CPU (in `zk.zig`) and for x86-64-v3 with AVX2 (`zk_v3.zig`, a
  separate library); Rust chooses at run time (`BF_NO_AVX2` turns AVX2 off). 33.5 → 9.9 µs per
  fraction.
- `core/build.rs` compiles it with `zig build-lib -static -O ReleaseFast -fcompiler-rt`
  (compiler-rt provides software `f128` arithmetic); the Rust binding is in `core/src/zk.rs`.
- Sorting-network kernel `zk_net_children` (phase 0.8): applies each comparator to the set of
  possible 0/1 outputs, a bitset of 2ⁿ bits, with a mask and a shift.
- Flip-graph kernel `zk_flip_walk` (`kernels/zig/flips.zig`): search for matrix-multiplication
  algorithms. Each factor in {−1, 0, 1} is two bit masks (+1 and −1), so comparing, negating and
  adding factors take a few bit operations; fixed arrays, no dynamic memory, and incremental
  reduction (after a flip only the modified terms are checked). Rust launches one walk per thread
  with a shared atomic stop flag and **proves** every result with the Brent equations,
  independently of the kernel. Against the earlier Rust version, the same sequence of flips and
  53–86 times faster per thread.
- **Columns and SIMD** (2026-12-06): the scheme is stored by columns (all the masks of a factor
  together) and the partners of a term come from comparing its factor with 16 terms at once
  (`@Vector(16, u32)`): one bit mask per factor. Choosing a partner for a flip is counting bits and
  taking the k-th; the merge candidates are "agree on two of three factors",
  `(A∧B)∨(A∧C)∨(B∧C)`. Same randomness and same order of partners: the `bench` fingerprints do not
  change. Best of several passes: 3×3×3 1.8× (Z) and 1.45× (mod 2) per flip; 5×5×5 3.1× (Z) and
  2.4× (mod 2); full 5×5×5 search (12 threads, 36 million flips) from 31–35 s to 9.6–10.4 s.
  Compiling for the machine's CPU (`-mcpu native`, AVX2) only gained 10–15 % in Z, within the noise
  elsewhere, and the executable would stop working on other processors: **discarded**.
- **Randomness without divisions** (2026-12-06): each flip asks for 5 numbers in [0, n) and
  `x % n` is a 64-bit division. Now it is the high part of x·n (Lemire): one multiplication. Per
  flip: mod 2 3×3×3 1.38×, mod 2 5×5×5 1.15×, Z 5×5×5 1.08×; full 5×5×5 search ~13 % faster. It
  changes which numbers come out, so the 3×3×3 flip fingerprints change (`1b8ae7197afbb239` and
  `dd72f0858d367735`); the Strassen, Laderman and mod 2 tests still pass.
- Search **modulo 2** (`zk_flip_walk_gf2`): the scheme and the walk of `flips.zig` are generic over
  the field with `comptime` (integers: two masks; GF(2): one, and adding is XOR), so there is no
  copy of the kernel per field. 2.6× faster per flip; Rust lifts the result to the integers
  (`core/src/lift.rs`, a linear system over GF(2) for the signs) and checks it with Brent. If ±1
  signs are not enough, `lift::hensel` (Rust) lifts to modulo 2⁴⁰ with the Brent Jacobian over
  GF(2) and reconstructs rational coefficients; that is how 3×3×5 reached 36 products with
  coefficients {−4, −2, −1, 0, 1, 2}.
- Search **modulo 3** (`zk_flip_walk_gf3`, 2026-12-20): another field for the same generic kernel,
  with the two masks of the integers and an addition that wraps around (1 + 1 ≡ −1). That way
  coefficients such as ½ ≡ −1 fit. Rust lifts the result with 3-adic Hensel lifting
  (`core/src/lift3.rs`), solving each step over GF(3) with two bit masks.
- **Z₃-symmetric** search (`zk_flip_walk_sym`, Moosbauer and Poole): in the same `flips.zig`,
  modulo 2 only. It reuses the randomness, the SIMD blocks (`eqBlock`) and the term masks. It keeps
  one representative per orbit (A, B, C = Wᵀ, so σ is a cyclic shift) and the fixed terms X⊗X⊗X
  separately. The partner of x is any orbit with x in some column: three SIMD comparisons per
  block, regardless of position. Rust receives the expanded scheme and treats it like any other.
  507 ns per orbit flip (three flips) against 407 ns per flip of `zk_flip_walk_gf2` on 5×5×5;
  5×5×5 reaches 93 products in 87 s.
- **Random** walk `zk_flip_wander` (same `flips.zig`): `k` flips over the integers from a given
  algorithm, with no target or restarts, returning where it ends (not the best seen). It gives
  variants of a record with the same number of products (8 of the 93 of 5×5×5 in 2.3 s, when a
  symmetric search of 200 s does not get below 96). Writing the result is shared with `walk`
  (`writeOut`); the `bench` fingerprints do not change. It needs no new SPARK proof: it uses the
  same factor operations (`flip`, `reduce`) that `selftest-spark` already checks, and Rust checks
  each variant with Brent and Fortran before storing it.
- Evolutionary-search evaluator `zk_gp_values` (`kernels/zig/gpeval.zig`): exact i128 rationals by
  vectors (each node, for the 24 points or the 300 (n, k) pairs of a sum), tables of factorials,
  Fibonacci numbers and binomials computed with `comptime`. The GCD takes a Euclid step when one
  operand fits in 64 bits. Rust cross-checks it against `eval.rs` (independent) in
  `tests/phase15.rs`.

- Big integers `zk_nat_mul` / `zk_nat_divrem` (`kernels/zig/bignum.zig`, 2026-12-12). They are the
  base of `ball.rs`, which computes exp, sin/cos and ln with 1024–16384 bits in A198683.
  - **Product:** the u32 limbs of `Nat` are packed into u64. Below 24 u64 limbs it multiplies with
    the schoolbook method using u128 products, and above that with Karatsuba; unbalanced operands go
    by blocks.
  - **Division:** Knuth's algorithm D with u32 digits and 64-bit arithmetic. It replaces Rust's
    bit-by-bit long division, which was deleted (a single copy).
  - Rust allocates the working memory and reuses it between calls with a per-thread buffer.
    Allocating it on every call cost ~300 ns and made the kernel lose below 16 limbs.
  - Threshold `MUL_ZIG` = 8 u32 limbs, measured: it ties at 8, and at 16 / 32 / 64 limbs it wins
    1.6× / 2.3× / 2.5×. At 16384 bits, 4.0× (`bench`: 57 µs against 226 µs, same fingerprint).
  - End to end, on `towers 14 256 crosscheck` (interleaved A/B): 110 s → 55 s, same memory and the
    same results.
  - Tests (`tests/phase22.rs`): the product is compared with Rust's schoolbook product (17 × 17
    sizes, extreme limbs, (2^k − 1)² up to k = 50000). Division is checked with q·d + r = u, r < d
    (3000 cases and the edges of the q̂ correction). Mutations checked: without the subtraction of z₂
    in Karatsuba or without the q̂ correction, the test fails.
- Product of very large numbers (`kernels/zig/ntt.zig`, 2026-12-18): number-theoretic transform
  modulo p = 2⁶⁴ − 2³² + 1.
  - A single prime: digits of b ≤ 24 bits with min(digits)·(2^b − 1)² < p, so no CRT is needed.
    The 128-bit reduction is additions and shifts.
  - `zk_nat_mul` calls it from 2500 u64 limbs (1250 for squares). Against Karatsuba: it ties at the
    threshold, 1.0–1.5× at 3000–4096 limbs (depending on padding) and 1.9× at 8192 (`bench`).
  - Tests in `tests/phase22.rs`: against forced Karatsuba and against (2^k − 1)².

#### What was measured and discarded (`bforthen bench`, best of 5 passes, same fingerprint)
| Change | Fitness per formula | Decision |
|---|---|---|
| Earlier Rust evaluator | 30.7 µs | replaced |
| Zig by vectors (same arithmetic) | 30.0 µs (−2 %) | kept only because it puts the evaluation in one place |
| + Euclid step in the GCD | **22.7 µs (−26 %)** | ✅ |
| + 64-bit multiplication before the 128-bit one | 25.3 µs (worse) | ❌ LLVM already handles it well |
| + `u128 mod u64` with `div` in ASM | 33.8 µs against 33.3 µs | ❌ LLVM's routine already uses `div` |

Conclusion: Rust, Zig and C compile with LLVM; the same algorithm gives almost the same machine
code. A language brings speed when it offers something the others do not (bit masks and `comptime`
in Zig, vectors with a second build for AVX2, instructions the compiler does not emit in ASM); most
of the gain comes from the algorithm.

### C: library of classic algorithms
- `kernels/c/`: 39 sequences generated by **algorithms** (Euclid, the sieve of Eratosthenes, fast
  exponentiation, dynamic programming, Pascal's and Aitken's triangles, Collatz…), with our own big
  integers in base 10⁹ (`ck_big.c`, up to ~1000 digits).
- It produces the **target sequences** for which the engine looks for formulas (phase 0.5).
- Interface in `kernels/c/include/ck.h`; Rust binding in `core/src/ck.rs`.
- Optimisation (2026-12-06), with the fingerprint of the 35,228 terms (39 sequences × up to 1000)
  identical before and after:
  - `ck_big_mul` accumulates the partial products in 64 bits and propagates the carries every 16
    rows (16·(10⁹ − 1)² + 10⁹ < 2⁶⁴), instead of dividing at every product: `catalan_dp` 1.9×.
  - Addition and subtraction without branches per digit (common part and tail separately): 6–12 %
    on the sequences that only add (Pascal, Bell, partitions).
  - `domino` is still the sum of binomials, but each C(n−k, k) comes from the previous one with two
    products and an exact division: 1000 terms in 61 ms instead of 7.9 s (129×).
  - In Rust, `Nat::from_decimal` (it reads the terms C writes) works on a single vector: the simple
    sequences go from ~7.5 to ~2.6 ms per 1000 terms.
  - Full catalog (`bforthen sequences`): 1000 terms from 12.3 s to 1.4 s (8.9×); 200 terms from
    65–108 ms to 38–45 ms.
- `core/build.rs` (our own, no crates) compiles it with `zig cc -std=c11 -O2 -Wall -Wextra
  -Wpedantic -Werror`, packs it with `zig ar` and links it statically. The Zig executable can be
  changed with the `BFORTHEN_ZIG` variable.
- Not optimised further on purpose (2027-01-01): these generators run once, at start-up, so making
  them faster would not change any measured time.

### Fortran: independent verifier
- `verify/fortran/cfverify.f90` in `real(16)` (quadruple precision, ~34 digits), compiled by
  `core/build.rs` if `gfortran` is available (the `BFORTHEN_GFORTRAN` variable gives another path).
  The 32-bit MinGW gfortran works: it runs as a separate process.
- It computes the constants with **different formulas** from Zig's (`exp`, `atan` and `log` from
  gfortran's library, ζ(3) by direct summation with the Euler–Maclaurin correction, and Catalan's G
  and ζ(5) by alternating series accelerated with Cohen–Villegas–Zagier).
- Text protocol in [VERIFICATION.md](VERIFICATION.md): it answers `OK <digits> <value>` or
  `FAIL <reason>`.
- **Matrix algorithms** (2026-12-06): with the `BR` request, it expands the algorithm's tensor,
  Σ u ⊗ v ⊗ w, with array operations on 64-bit integers (one `u` column for each pair of non-zero
  coefficients of v and w) and compares it with the multiplication tensor. Every matrix record must
  pass the Brent equations in Rust **and** in Fortran; the log line says so. The Rust side
  (launching processes and distributing requests) is in `core/src/fortran.rs`, shared with the
  continued fractions.
- **OEIS A198683** (2026-12-12): with the `TI <n>` request, it computes a(1..n) with `complex(16)`
  exponents, with no balls or exact forms. It groups with a relative tolerance of 10⁻²⁴ and answers
  with the minimum separation between classes and the doubtful candidates (outside the range of
  real(16), or with |E| too large to decide Re E mod 4).
  - **It matches OEIS up to n = 11**, with 0 doubtful values and a minimum separation of
    1.6·10⁻¹⁶: less than the precision of f64, which is why the f64 prototype gave 1151.
  - At n = 12 it gives 2922, not 2926: there are pairs of values that agree to more than 24 digits
    (3 at 10⁻²⁸ and 2 even at 10⁻³¹, already in the noise of real(16)). The 256-bit balls separate
    them. This is probably why a(12) was debated for years between 2919 and 2926.
  - `bforthen towers` shows it as a "third route", and `tests/phase22.rs` requires the match up to
    n = 11.
- Being another language, another compiler and another process, an error in the Rust/Zig core
  cannot "confirm itself".

### Ada/SPARK: formal proof
- `verify/spark/src/bforthen-arith.ad[sb]`: package `Bforthen.Arith` with contracts proved by
  `gnatprove` (169/169 checks in the whole project, with no justifications or `pragma Assume`). It
  includes `Mulmod`, whose contract says `result = a·b mod (2⁶¹ − 1)` with 128-bit mathematical
  integers, as well as `Addmod`, `Submod`, `Negmod`, `Reduce`, `Powmod` and `i64` addition and
  multiplication with exact overflow detection.
- `verify/spark/src/bforthen-factors.ad[sb]`: package `Bforthen.Factors`, the **proved reference of
  the Zig matrix kernel** (`kernels/zig/flips.zig`). The same bit operations on the +1/−1 masks
  (`Neg`, `Is_Zero`, `Sign`, `Combine`), with contracts that say, coefficient by coefficient, that
  they are equivalent to negating, comparing and adding X + λ·Y in {−1, 0, 1}. The "there exists a
  coefficient that…" part is proved with a ghost lemma (`Some_Bit`, loop invariant). It was checked
  that the proof fails if the +1/−1 cancellation of `Combine` is broken.
- Since the SIMD kernel (2026-12-06) it also proves what the kernel computes per lane: the
  postcondition of `Sign` says that σ is exactly `Pos_Lane`/`Neg_Lane` (the mask comparisons of
  `Z.matches`); `Two_Of_Three` (merge candidates) bit by bit; and, modulo 2, `Add2` (XOR = addition
  of coefficients mod 2) and `Same2` (equal masks ⇔ equal coefficients). With `Two_Of_Three` or
  `Neg_Lane` broken on purpose, `gnatprove` does not prove them.
- For the symmetric search (2026-12-07): `Transpose` (bit K is bit (K mod N)·N + K / N of the
  original) and `Lemma_Involution` (transposing twice is the identity, σ³ = id). With the transpose
  broken on purpose, `gnatprove` fails; with Zig's broken, `selftest-spark` reports the failures.
- It is the **proved reference** of the ASM kernel. The `bforthen-spark` executable (separate
  process, text protocol) is compiled from `core/build.rs` with `gnatmake`, optionally;
  `bforthen selftest-spark` sends it millions of cases and compares them with the ASM and with the
  Zig flip kernel (`zk_factor_ops` and `zk_factor_ops_gf2`: the SIMD partner search of the real
  search, with Y in a lane and a number of terms that change in every case): 0 discrepancies, and
  with the cancellation broken in Zig on purpose, the comparison detects it at once.
- Proof: `gnatprove -P verify/spark/bforthen_spark.gpr` (level 2, warnings as errors).
- `verify/ada/bforthen_towers.adb` (2026-12-18): cross-check of the OEIS A198683 monsters. It is not
  proved with SPARK.
  - It uses the big integers of the Ada 2022 standard library, limited to 6400 bits; hence the
    1024-bit mantissa.
  - A logarithm is stored in two parts, the giant one and the constant one. Adding them lost factors
    such as iπ/2 and gave 6 false equalities at n = 16.
  - `build.rs` compiles it with `gnatmake`. Without GNAT, `towers` warns about it and carries on.

## Tools found on this machine (2026-11-30)

| Tool | Version | Status |
|---|---|---|
| rustc / cargo | 1.100.0, `x86_64-pc-windows-msvc` | ✅ |
| zig | 0.14.1 | ✅ (also works as the C compiler) |
| gcc | MinGW.org 6.3.0 | ⚠️ 32-bit, does not link with x64 Rust |
| gfortran | MinGW.org 6.3.0 | ✅ 32-bit with `real(16)`; used as a separate process (phase 0.6) |
| GNAT / gnatprove | 16.1 / 16.1 | ✅ obtained with Alire (only the tools, no crates) (phase 0.7) |
| NASM | — | not needed (`global_asm!`) |
| Free Pascal | 3.2.2 (with the x86-64 cross compiler) | installed (2027-01-01) but not used: its optimiser is weaker than LLVM's and GCC's and it would not beat any current kernel |

All the necessary tools are installed. `core/build.rs` finds GNAT on the PATH, in
`BFORTHEN_GNAT_BIN` or in Alire's toolchain cache.
