# Changelog

Each version lists what was added, changed and fixed.

## [Unreleased]

### Added: proofs for continued fractions (Euler fractions)

- `euler.rs`: recognises Euler fractions, b(n) = −h₁(n)·h₂(n) and a(n) = h₁(n) + h₂(n+1) (rational
  roots of −b, every way of sharing them, scale from the leading coefficient of a), rewrites them as
  x = h₁(0) + 1/Σ h₁(1)⋯h₁(k)/(h₂(1)⋯h₂(k+1)) and sums the series exactly when the roots of h₁ and h₂
  differ by integers: partial fractions with big rationals, then ζ(j), η(j), β(j) (π, G), Liⱼ(ρ)
  (with Li₂(½) = ζ(2)/2 − (ln 2)²/2) and logarithms of integers, plus a finite rational correction;
  the divergent harmonic parts must cancel. The closed form is compared with the fraction evaluated
  numerically as a check of the code.
- `cf.rs`: a finding is **PROVED** when its Euler closed form is exactly the identified value
  (p + q·c)/(r + s·c), an identity between polynomials in c checked with exact rationals. The log
  line says how it was proved. `bforthen fractions 7`: 16 PROVED and 43 CONJECTURES (before, 59
  CONJECTURES); 23 of the 59 are Euler fractions; the summary lists the 30 that are neither Euler
  fractions nor known. Brouncker's fraction for 1 + 4/π is now proved (it is Leibniz's series).
- `bforthen fraction`: without a match in the table, an Euler fraction is still proved in closed
  form, for example a(n) = 2n² + 5n + 4, b(n) = −n⁴ − 3n³ → x = 1/(ζ(2) − 49/36).
- The 5 fractions that had not been located in the literature are Euler fractions, members of two
  families: 1/(ζ(2) − H_c⁽²⁾) for a(n) = 2n² + (c+2)n + c+1, b(n) = −n³(n+c), and ln 2/c + rational
  for a(n) = 3n² + (c+4)n + 2, b(n) = −2n³(n+c) (c = 0: 1/Li₂(½)).
- Rediscovered: a(n) = (2n+1)(n² + n + 2m² + 2m + 1), b(n) = −n⁶ gives 1/Σ_{j≥1} 1/(j+m)³
  (Ramanujan, Chapter 12, Entry 32(iii), at integer x), and a(n) = 2n² + 2n + 1 + m(m+1),
  b(n) = −n⁴ gives 1/(2Σ_{j≥1} (−1)^{j−1}/(j+m)²), both checked for m = 0…4. Not of Euler type, so
  still CONJECTURES.
- Tried: a Ramanujan-type fraction for the tails of ζ(5) with b(n) = −n¹⁰ and
  a(n) = (2n+1)(u² + αu + β), u = n² + n; only Euler's (m = 0) appears among 1.4 million (α, β)
  per tail, for m = 0…3.
- Catalog: one row per fraction (a PROVED line replaces the older CONJECTURE), proofs shown in the
  note, sentences in notes no longer rendered as LaTeX, and exponents with two digits (`n¹⁰` →
  `n^{10}`).
- Tests `phase31` (6); `phase06` now expects Brouncker's fraction to be PROVED. 168 tests, 0
  failures, 2 ignored; clippy with no warnings.

### Measured: elementary functions in Edilpir

- Sampling profiler (C, dbghelp only) on a copy of Edilpir with symbols, following inline frames.
  Share of the busy time: path tracer 2.8 % (only `sinf`/`cosf`), Material viewport about 4 %,
  Solid viewport 11.3 % (Zig's generic `std.math.pow` and its `logf`/`expf`, in the studio
  highlight of `lit.zig:634`). Without that `pow` the Solid frame goes from 13.15 to 12.11 ms
  (median of 3 alternating runs each, 1920×1080, 12 threads): a ceiling of 8–10 %. Edilpir was not
  changed. The translation to English is paused from here on.

### Changed: the logs and the C library in English

- States in the logs: `DEMOSTRADO` → `PROVED`, `CONJETURA` → `CONJECTURE`, `DESCARTADO` →
  `REFUTED`, `INDECIDIDO` → `UNDECIDED` (padded to 10 characters, as before). Kinds: `identidad` →
  `identity`, `sucesion` → `sequence`, `evolutiva` → `evolutionary`, `fraccion` → `fraction`,
  `red-ordenacion` → `sorting-network` (`matrices` stays). The evidence is in English too (for
  example `method=C-finite order≤4 from=0 terms=6`, `[Brent equations 64/64; Fortran: all]`).
- The six main logs (`identities`, `sequences`, `evolutionary`, `fractions`, `algorithms`,
  `variants`) were migrated line by line in one go, together with the code that writes and reads
  them, so the duplicate check still recognises every old finding. Same number of lines and the
  same 1757 PROVED, 1183 CONJECTURE and 239 UNDECIDED as before. Rerunning `fit`, `zeilberger log`,
  `fractions 5`, `sorting 6` and `matrices 2 2 2` adds 0 lines.
- All readers of the logs now split fields with `registry::fields`, which ignores the padding.
  Before, `autonomous.rs` and `main.rs` counted fields with `split("  ")`, which only worked because
  the Spanish states happened to be 9 or 10 characters long.
- C library (`kernels/c`) in English: comments, descriptions, families (`recurrence`, `sum`,
  `combinatorics`, `numbers`) and sequence names: `hipercubo` → `hypercube`, `cadenas_sin_11` →
  `strings_no_11`, `triangulares` → `triangular`, `suma_cuadrados` → `sum_squares`, `suma_cubos` →
  `sum_cubes`, `impares` → `odd_sum`, `pentagonales` → `pentagonal`, `perezoso` → `lazy_caterer`,
  `pastel` → `cake`, `suma_fib_cuadrados` → `sum_fib_squares`, `potencias_3` → `powers_of_3`,
  `aplicaciones` → `self_maps`, `suma_factoriales` → `sum_factorials`, `binomial_central` →
  `central_binomial`, `fila_pascal` → `pascal_row`, `pares` → `pairs`, `tetraedricos` →
  `tetrahedral`, `desarreglos` → `derangements`, `involuciones` → `involutions`, `particiones` →
  `partitions`, `euclides_fib` → `euclid_fib`, `primos` → `primes`, `divisores` → `divisors`. The
  generators are renamed the same way (`ck_gen_hipercubo` → `ck_gen_hypercube`, …). The
  algorithms are unchanged.
- `catalog.rs` in English, and `discoveries/catalog.md` regenerated from the logs. It had not been
  regenerated since 2026-12-08, so it also gains the matrix algorithms logged after that date.
- Also in English: `checkpoint.rs` (`Lector` → `Reader`, `Volcado` → `Chunked`,
  `escribir_atomico` → `write_atomic`, `escribir_atomico_con` → `write_atomic_with`; the file format
  does not change, so saved progress still loads), `fit.rs`, `spark.rs`, `selftest_fp.rs` and the
  verdict texts of `prove.rs`. `main.rs` writes the sorting-network line with `sortnet::log_line`
  instead of its own copy of the format.
- 162 tests, 0 failures, 2 ignored; clippy with no warnings.

### Changed: the project moves to English (names first)

The whole project is being translated from Spanish to English: documentation, source code
(comments, messages and identifiers), commands and file names. This first step renames everything
the user types or links to; the text inside many files is still in Spanish and is translated
module by module. The older entries below were translated afterwards and use the new names.

- Rust modules: `autonomo` → `autonomous`, `azul` → `bluenoise`, `barra` → `progress`,
  `bola` → `ball`, `catalogo` → `catalog`, `formas` → `forms`, `guardado` → `checkpoint`,
  `medir` → `bench`, `potencias` → `powers`, `registro` → `registry`, `sistema` → `system`,
  `torres` → `towers`. Tests `faseNN.rs` → `phaseNN.rs`.
- C and Ada files: `ck_catalogo.c` → `ck_catalog.c`, `ck_combinatoria.c` → `ck_combinatorics.c`,
  `ck_numeros.c` → `ck_numbers.c`, `ck_recurrencias.c` → `ck_recurrences.c`,
  `bforthen_torres.adb` → `bforthen_towers.adb` (build variable `BFORTHEN_ADA_TOWERS`).
- Commands: `huella` → `fingerprint`, `igual` → `equal`, `selftest-huellas` →
  `selftest-fingerprints`, `medir` → `bench`, `catalogo` → `catalog`, `enumerar` → `enumerate`,
  `verificar` → `verify`, `minar` → `mine`, `sucesiones` → `sequences`, `ajustar` → `fit`,
  `comparar` → `compare`, `fracciones` → `fractions`, `fraccion` → `fraction`, `simetrica` →
  `symmetric`, `restringir` → `restrict`, `variantes` → `variants`, `torres` → `towers`, `torre` →
  `tower`, `azul` → `bluenoise`, `potencias` → `powers`, `ordenacion` → `sorting`, `evolucionar` →
  `evolve`, `autonomo` → `autonomous`.
- Options: `guardar=` → `save=`, `exportar=` → `export=`, `contrastar` → `crosscheck`,
  `secuencial` → `sequential`, `reanudar` → `resume`, `compuesto` → `composed`, `todas` → `all`,
  `zeilberger registro` → `zeilberger log`.
- Environment variables: `BF_HILOS` → `BF_THREADS`, `BF_PRIORIDAD` → `BF_PRIORITY`, `BF_PERFIL` →
  `BF_PROFILE`, `BF_GUARDAR_CADA` → `BF_SAVE_EVERY`, `BF_TRAZA_MONSTRUOS` → `BF_TRACE_MONSTERS`,
  `BF_COMPROBAR_FRANJA` → `BF_CHECK_BAND`, `BF_SIN_ASM` → `BF_NO_ASM`, `BF_SIN_AVX2` → `BF_NO_AVX2`.
- Files in `discoveries/`: `identidades.log` → `identities.log`, `sucesiones.log` →
  `sequences.log`, `evolutiva.log` → `evolutionary.log`, `fracciones.log` → `fractions.log`,
  `algoritmos.log` → `algorithms.log`, `variantes.log` → `variants.log`, `terminos.log` →
  `terms.log`, `azul.log` → `bluenoise.log`, `catalogo.md` → `catalog.md`, `informe-autonomo.md` →
  `autonomous-report.md`, `autonomo.log` → `autonomous.log`, `autonomo.estado` →
  `autonomous.state`, `posibles-records.log` → `possible-records.log`.
- Saved progress: `*.estado` → `*.state`, `avance.txt` → `progress.txt`; long runs go to `results/`
  (`resultados/` stays ignored by git). Progress saved before this change is not found under the
  new names.
- Documentation: `docs/ARQUITECTURA.md` → `docs/ARCHITECTURE.md`, `NUCLEO.md` → `CORE.md`,
  `LENGUAJES.md` → `LANGUAGES.md`, `VERIFICACION.md` → `VERIFICATION.md`, `INVESTIGACION.md` →
  `RESEARCH.md`. `README.md` and `.gitignore` are now in English.
- Fix found while checking the renames: a continued fraction that is a simpler one multiplied by
  c(n) = n + r no longer counts as a new identity even when the simpler one falls outside the
  search (`bforthen fractions 5` had logged (5n+3)(n+1), −6n³(n+1) → 2/ln 3, equivalent to 5n + 3,
  −6n²).
- 162 tests, 0 failures, 2 ignored; clippy with no warnings; `bforthen fractions 7` gives the same
  59 identities.

### Tried and discarded: blue noise for Edilpir

- `bforthen bluenoise [passes] [seed]` (`bluenoise.rs`): copies Edilpir's sampling bit for bit
  (`trace.zig`: Owen-scrambled Sobol and a per-pixel XOR taken from a seed) and searches, by
  simulated annealing, for how to place the 4096 seeds of a 64×64 tile so that the error of
  neighbouring pixels cancels out (energy Σ eᵀ·K·e, K Gaussian with σ = 1.5 px). The energy change of
  each swap is computed in O(d) with C = K·e. It only moves seeds around: the per-pixel error is
  exactly the same.
- New tests (`phase30`): the copy satisfies the same property as Edilpir's test (one sample in each
  rectangle of area 2^−k), ΔE matches recomputing the energy, and the search is a permutation that
  lowers the energy.
- In Bforthen, with 158 new integrals: the error after blurring (σ = 1 / σ = 2) goes down 15.8 /
  24.9 % with 1 sample, 7.6 / 10.9 % with 4, 4.8 / 7.2 % with 16 and 1.9 / 3.5 % with 64 (400 passes,
  1.7 s; with 4000 passes, 18.0 / 26.5 % with 1 sample).
- **In Edilpir it does not improve.** Measured on a separate copy (without touching the project),
  example scene at 640×360 against a 32,768-sample reference, rms in levels out of 255 with 1 / 16 /
  64 samples: with the denoiser, today 4.47 / 1.75 / 1.18 and with the table 4.51 / 1.72 / 1.15; the
  control (the same seeds shuffled at random) gives 4.66 / 1.72 / 1.16. The table stays within what
  the control varies, and repeating the tile every 64 pixels makes it 2–3 % worse than the hash.
  Discarded: the table is written to `results/` and not to `discoveries/`; the verdict, to
  `discoveries/bluenoise.log`.
- 162 tests, 0 failures, 2 ignored; clippy with no warnings. By language: only Rust
  (`bluenoise.rs`, `main.rs`). Zig, ASM, C, Fortran and Ada unchanged.

### Added: ln 3, ζ(5), a degree-5 family and equivalent fractions

- Constants ln 3 (Zig: 2·atanh(1/2); Fortran: `log`) and ζ(5) (Zig: direct summation with the
  Euler–Maclaurin tail; Fortran: 16/15·η(5) accelerated by Cohen–Villegas–Zagier).
- Symmetric-quintic family: a(n) = (2n+1)(c₁m² + c₂m + c₃) with m = n(n+1), b(n) = d·n¹⁰, like Apéry's
  for ζ(3). 3,454,464 valid fractions, generated on the fly: families no longer have to fit in memory
  (`Members::Gen`), and the search only keeps counts and hits. `bforthen fractions 7`: 4.5 million
  fractions, search 12.5 s.
- Result: the only one for ζ(5) is Euler's fraction for the series Σ 1/k⁵ (known). The catalog now
  recognises that family for every ζ(s), s = 2..8. ln 3: 6 linear identities, not located in the
  literature but probably classical (Euler and Gauss for logarithms).
- Novelty: `Cf::reductions` detects the fractions that are a simpler one multiplied by c(n) = n + r
  (the same formula, value multiplied by c(0)); they do not count as primary. 4 of the 13 new ones of
  the previous pass were (4/π, 1/ζ(2), 1/ln 2 and 1/(2 ln 2 − 1)), and the one for 8/π² is that of
  arXiv:2602.03027. Annotated in `discoveries/fractions.log`. Still unlocated: 5 (3 for ζ(2), 2 for
  ln 2).
- Two-digit exponents in superscript (n¹⁰, before "n^?").
- 158 tests, 0 failures, 2 ignored; clippy with no warnings. By language: Zig (`zk.zig`), Fortran
  (`cfverify.f90`), Rust (`cf.rs`, `main.rs`). ASM, C and Ada unchanged.

### Added: a wider fraction search, Catalan's constant and novelty

- Catalan's constant G in the search: Zig f128 with Ramanujan's formula
  (π/8·ln(2 + √3) + 3/8·Σ 1/((2k+1)²·C(2k, k))) and Fortran real(16) with the alternating series
  Σ (−1)^k/(2k+1)² accelerated (Cohen–Villegas–Zagier): two different routes.
- New families: quadratic-quartic (a(n) = a₂n² + a₁n + a₀, b(n) = b₄n⁴ + b₃n³, coefficients up to 8;
  530,888 fractions) and cubic-sextic (a cubic, b(n) = b₆n⁶ + b₅n⁵, up to 4; 162,288), without
  repeating Apéry's. `bforthen fractions 7`: 1,065,148 fractions, search 2.2 s (with the previous
  one-at-a-time kernel, about 6 s), 56 identities (before 43), all CONJECTURES with 24–32 digits.
- Novelty: the catalog of known fractions recognises published families by their shape, not only
  single fractions. The first: Naccache and Yifrach-Stav (arXiv:2210.15669), where the 3 identities
  for G fall. The one for 8/π² (Ramanujan Machine, proved in arXiv:2602.03027) is added to the
  control ones. The other 9 new ones in the log (π, ζ(2), ln 2) are to be checked against the
  literature.
- Notation: a denominator such as "2G" or "3ζ(2)" goes in parentheses (1/(2G), not 1/2G). Today's two
  lines in the fractions log were corrected.
- New tests (`phase29`): G in f64 and f128, confirmed by Fortran, the published family and the
  notation. 156 tests, 0 failures, 2 ignored; clippy with no warnings.
- By language: Zig (`zk.zig`: G), Fortran (`cfverify.f90`: G by another route), Rust (`cf.rs`,
  `main.rs`). ASM, C and Ada unchanged.

### Faster: continued fractions four at a time, with AVX2 if available

- New kernel `zk_cf_f64_x4` (`kernels/zig/cf4.zig`): four fractions in the four lanes of a vector, so
  their recurrences (chains of ~8 cycles per round) advance at once. The same operations in the same
  order as `zk_cf_f64`, without FMA: bit-for-bit identical result (new test `phase28`, 1203 fractions
  with different degrees, divergent and slow ones, base and AVX2).
- The rescaling of p and q is only done if some lane needs it (13.9 → 13.3 µs).
- A separate library `libzk_v3` (`kernels/zig/zk_v3.zig`, the same code compiled with
  `-mcpu=x86_64_v3`); Rust chooses it if the CPU has everything in x86-64-v3, and `BF_NO_AVX2` turns
  it off.
- Measured (`bforthen bench`, i5-10400, 1 thread, same fingerprint): 33.5 µs per fraction one at a
  time, 13.5 four at a time, **9.9 with AVX2 (3.4×)**. `bforthen fractions 5`: search 0.63 → 0.17 s;
  `fractions 7`: 2.14 → 0.65 s; identical output in both. Now the confirmation in f128 and Fortran
  weighs more (~1.2 s).
- By language: Zig (`cf4.zig`, `zk_v3.zig`, `zk.zig`), Rust (`zk.rs`, `cf.rs`, `bench.rs`,
  `build.rs`). ASM, C, Fortran and Ada unchanged. 152 tests, 0 failures, 2 ignored; clippy with no
  warnings.

### Result: a(18) = 977,801, the same at 256 and 512 bits

- `bforthen towers 18 256 save=…` with the recomputed subtowers: 2 h 35 min (256 bits 91 min,
  512 bits 64 min), 2.7 GB. **977,801 classes at 256 and at 512 bits**, out of 1,702,461 candidates;
  before, 977,852 / 977,847 / 977,841 depending on the precision. 506 subtowers recomputed with more
  bits.
- Proved bracket: **969,949 ≤ a(18) ≤ 977,801** (the lower bound is that of the 1024-bit pass; in this
  one, 969,876).
- Ada: 443 monster merges confirmed by substitution; 35 not confirmed (7 at n = 17, 1 at n = 16), all
  (i^A)^W = (i^W)^A with branch 0, beyond its 1024 bits; none contradicted. Sampled tests at n = 18:
  1000 equal merges, 996 distinct neighbours (4 not evaluable).
- Pending: independent cross-check of n = 18.

### Tried and discarded: GCD in ASM with BMI2

- A variant of `bf_gcd_u64` with `tzcnt` + `shrx` (a chain of 5 cycles per round instead of 6, in
  theory): 65–69 ns against 65–70 ns per call on an i5-10400, within the noise. It was removed; the
  kernel stays as it was.

### Fixed: subtowers with a lost phase are recomputed with the bits they need

- If z^w comes out "free" because an operand is so large that its phase cannot be decided with the
  pass's bits (e.g. ln E ≈ 2^1735), the whole subtower is recomputed from the letter i with log₂ of
  its size + 128 bits (up to 16384) and the result is kept (`recalcular` in `towers.rs`; also in the
  cross-check).
- **a(16) goes down from 136,448 to 136,447 and a(17) from 364,049 to 364,041**, and the 256- and
  512-bit passes agree again for n ≤ 17. The new pair of n = 16, (i^i)^W = (i^W)^i, was checked by
  hand with `bforthen tower` at 2048, 4096 and 8192 bits: i^W always comes out "almost 1", the branch
  is 0 and the equality is exact. The independent cross-check also gives 136,447. n = 15: same
  counts, lower bound 51,429 → 51,430.
- Time: n = 15 48 s (before 58 s); full n = 17 1863 s (before 1890 s): recomputing the subtowers
  barely costs anything (126 at n = 17).
- The Ada verdict says "Ada cannot confirm N merges of Rust (it does not contradict them)" when that
  is all it is: Ada goes up to 1024 bits.
- Tried and discarded: deciding the branch of a monster base by evaluating its form (no effect at
  n = 15 or n = 17).
- With `BF_PROFILE`: "profile: free values decided with more bits".
- Trade-off: the lower bound of n = 16 in the 256-bit pass alone goes down from 136,001 to 135,994
  (the bound is a greedy allocation of the undecided values and changes with them). It is still a
  proved bound, and the best known, 136,008, is that of the 1024-bit pass.

### Result: a(18) between 969,949 and 977,841; a(17) goes down to at most 364,048

- **1024-bit pass** (`bforthen towers 18 512 save=…`, 1 h 54 min; the 512-bit one was loaded from the
  saved progress): **a(17) goes from 364,049 to 364,048 and a(18) from 977,847 to 977,841**. Brackets:
  362,045 ≤ a(17) ≤ 364,048 and 969,949 ≤ a(18) ≤ 977,841; the lower bounds of n = 14..16 also go up
  (19,607, 51,431, 136,008). 364,049 is withdrawn as the value of a(17).
- The new merges all come from the family (i^i)^W = (i^W)^i, (i^(i^i))^W = (i^W)^(i^i) and
  ((i^i)^i)^W = ((i^i)^W)^i: exact when the branch of the logarithm of the base is 0, which more bits
  decide in more cases. Ada (up to 1024 bits) neither confirms these 7 (1 at n = 17, 6 at n = 18) nor
  contradicts them; its sampled tests still show no contradictions.
- First round (256 and 512 bits):
- `bforthen towers 18 256 save=…`: 1,702,479 candidates; **977,852 classes at 256 bits and 977,847 at
  512 bits**. Since the count changes with the precision, a(18) stays as a proved bracket
  **[969,848, 977,847]**: both counts are upper bounds and the smaller one holds.
- The 5 classes of difference are pairs (i^i)^W = (i^W)^i, equal only if the branch of the logarithm
  of i^W is 0; that branch is decided at 512 bits and not at 256. **Ada had already merged them by
  substitution**: at 256 bits they come out as "equal only for Ada" and at 512 they disappear. 1 pair
  of the same family remains that Rust merges and Ada does not confirm (it does not contradict it).
- Ada tests at n = 18: 1000 equal merges, 996 distinct neighbours and 4 not evaluable, with no
  contradictions. No independent cross-check yet.
- The table now gives the bracket for unstable terms too ("UNSTABLE: between … and …"), and if the
  count changes between the two passes, the Ada monster cross-check is run with both.

### Fixed: a value with a wide ball no longer compares by hand with everything before it

- **n = 18 got stuck for more than 4 hours on the last value of the normal phase** (number
  1,691,940): its ball was so wide that it collided with almost every previous value, and each pair
  was separated by re-evaluating both forms (about 16 pairs per second; about 10 hours were left).
  Now that value is refined once from its form and compared with that narrow ball: **the same value
  passed in less than a minute, with no comparison by hand**. The pairs it separates are the same
  ones the precision increase separated and they are counted the same way; n = 15 and n = 16 give
  identical results.
- Diagnosed without stopping the computation, with a stack sampler and a counter reader in C
  (Windows `dbghelp`), outside the project.
- The bar uses the window's width and puts "left" before "elapsed" (before, it was cut at 119
  characters and what was left could not be seen).
- **Opaque monsters:** of an opaque value only Im E ∈ [lo, hi] is known, so with every normal value
  inside, the comparison always came out "undecided". At n = 18 each opaque value looked at about
  960,000 normal values (1.7 s with the band; 0.8–0.9 s without it, when lo/hi do not fit in an f64).
  Now the normal values clearly inside are counted without comparing them: **1.7 s → 0 ms per opaque
  value**; the monster phase of n = 18 spent 60 % of its time on them. Same result: n = 15 and n = 16
  identical, and with `BF_CHECK_BAND` every normal value "inside" is compared anyway to keep an eye on
  it.
- `BF_TRACE_MONSTERS=file`: one line per monster (kind, values checked, time).

### Changed: saving writes in parts and in a fixed order

- The state is written in 8 MB blocks instead of being built whole in memory first (at n = 18 it
  takes 567 MB). **n = 16 with `save=`: peak of 539 MB → 415 MB (−23 %)**, same results. Same format:
  the new version resumes files of the old one.
- Tables and sets are written sorted: two runs give the same file except for the seconds of each
  phase (before, the traversal order changed from one process to another).
- The power cuts of 2026-12-24 to 27 came from a loose power adapter, since replaced.

### Added: progress bar and pause with Ctrl+C in `towers … save=`

- **Bar:** pass, level, phase (generate, separate normal values, compare monsters), percentage of
  candidates, time in the phase and what is left, approximately. It goes to the window and to
  `progress.txt` in the save folder (every 10 s; on exit it says "paused" or "finished").
- **The work is not even.** At n = 16, a single pair of giant normal values (|E| ≈ 2^500,000, it has
  to be evaluated at 524,288 bits) takes 99 of the 110 s of separating normal values. That is why what
  is left is estimated from how long each phase took at the previous level (times 6) and only from
  the current pace after half of it, and the bar warns when it is on one of those pairs ("giant pair
  at … bits").
- **Ctrl+C or closing the window pauses:** it saves the progress and exits. Tested with a real Windows
  Ctrl+Break (a test program in C, `GenerateConsoleCtrlEvent`), twice at n = 16: it exits in
  16–109 ms, and on resuming gives the same as without cuts (values, bounds, Ada tests). A second
  Ctrl+C stops without saving. A pause during the generation of a level does not save that
  generation.
- Reason: on the 25th at 17:51 and on the 27th at 12:17, the black window with no information was
  closed (`^C`) and a(18) stopped.
- **Tests:** `phase27.rs` (later and later pauses up to n = 12, the same result as without cuts). 151
  tests green, plus 2 slow ones separately, and clippy with no warnings.

### Added: saving the progress of A198683 and resuming it after a cut

- `towers n bits save=folder` saves the full state of each pass (forms, values, classes, samples and
  the half-done level) every 10 minutes (`BF_SAVE_EVERY`) and at the end of each level, with an atomic
  write (temporary file and rename). When relaunched, it resumes from there. Reason: the machine
  switched off abruptly 12 times on 2026-12-24 (Kernel-Power 41, no blue screen), and a(18) did not
  reach the end of the first pass.
- Our own binary format (`checkpoint.rs`), with no dependencies. The state carries a version mark
  and the precision: one with another precision or damaged is rejected.
- `calcular_hasta` reorganised into phases (generate, separate normal values, compare monsters, close
  level) that can be cut and resumed; the comparison logic is the same.
- **Tests** (`phase26.rs`): cuts after every 1, 7 and 97 saves up to n = 10, and by time up to n = 12;
  they all require the same result as without cuts. They detect two mutations (not saving the form
  keys, or losing the draw of the samples). Also, by hand: n = 15 killing the process three times
  gives the same values, bounds and Ada tests.
- **Measured at n = 15:** 66 s saving against 68 s without saving; peak 213 MB against 176 MB; state of
  28 MB (256 bits) and 37 MB (512 bits).

### Changed: each `towers` pass is written when it finishes

- With the passes one after the other (n ≥ 18), the result of each one (a(n), proved bound,
  candidates and monsters) comes out as soon as it finishes, instead of waiting for the next one. The
  first attempt at a(18) was cut after 225 minutes, in the second pass, without writing anything,
  although the first had finished at minute 78.
- Long runs go to `results/`, ignored by git, as a process independent of the session.

### Changed: A198683 faster at n = 17 (monster band, far evaluation, ASM)

- **Total, with the machine idle:** `towers 17 256 crosscheck` 2503 s → **1151 s (2.2×)**, 4.2 GB
  peak, same values and bounds. Ada tests at n = 17: 998 equal merges, 998 distinct neighbours,
  0 conflicts.
- **Profile by phases** (`Termino::segundos`, the "time at n = …" line of `towers`) and counters of
  the separation tools (`BF_PROFILE`). At n = 17 (256-bit pass): generate 91 s, separate normal values
  1333 s and compare monsters 834 s.
- **Monster band** (`franja_normales`): each monster is compared only with the normal values whose
  Im E could collide with it (the tails for an astronomical value, Im E ≈ 0 for a mini, the window of
  E₀ for an almost value, the band of an opaque one), found by bisection. Plus all those with an
  imprecise Im E.
  - n = 17: monsters **834 s → 265 s**; n = 16: 76 s → 23 s. Same results.
  - `BF_CHECK_BAND` checks, normal value by normal value, that everything left outside is distinct.
    That is how an error in the first version appeared (relative margin without an absolute minimum,
    bound 136002 instead of 136001), fixed before giving any result.
  - Tests `tests/phase25.rs`: n ≤ 15, and n = 16 with `--ignored` (the one that detects that error).
- **Far evaluation** (`escalate_far`): the cheap part, the bits needed, is computed first. Up to
  2^16 bits it uses the shared evaluation cache, instead of redoing each form from scratch. At
  n = 17, **2249 s → 1139 s**, with 18,712 calls.
- **ASM** (`bf_addmul_1`, kernels/asm/bf_x86_64.S): the inner loop of the schoolbook product with
  `mulx`, `adcx` and `adox` (two carry chains), unrolled by 4. Zig uses it at the base of Karatsuba
  if Rust detects BMI2 and ADX; `BF_NO_ASM` turns it off.
  - Product from 48 to 8192 limbs: 1.10–1.25× (the first version, not unrolled, was slower:
    0.77–1.04×).
  - exp + sin/cos at 8192–65,536 bits: 1.08–1.12×.
  - `towers 15 256 crosscheck`: no measurable difference (101–105 s in both cases, two interleaved
    rounds). At that scale the product weighs little.
  - Karatsuba threshold: 32 limbs against 24 with no clear difference, so it stays at 24.
  - Test `producto_asm_igual_al_zig` (phase22): ASM, Zig and Rust's schoolbook product agree,
    including all-ones and lengths that are not a multiple of 4.
- **C**: it is not on the A198683 path (only the sequence catalog), so it was not touched.
- 147 tests green.

### Changed: matrices paused

- The search for matrix algorithms is **paused**: it matches many records but beats none, and the
  modulo-3 line gave no real algorithms. The code is still complete and with its tests. The reason
  and how to resume it are in the README and in `docs/ROADMAP.md`.

### Added: passes one after the other for n ≥ 18 (or with `sequential`)

- `towers` runs the two precisions and the cross-check in parallel up to n = 17. From n = 18, or with
  the `sequential` argument, they run one after the other so as not to triple the memory. The limit
  on n goes up to 18.
- Measured on `towers 16 256 crosscheck`, with the same results:
  - memory peak 1319 MB → **581 MB (−56 %)**;
  - time 273 s → 593 s (2.2×).

### Added: thousands of tests per term and an export so that others can check A198683

- **Sampled tests in Ada** (`ada::pruebas`):
  - In every computation, 1000 merges by exact form, 1000 pairs of neighbours separated by the balls
    and up to 1000 near-equalities separated with more bits are drawn per level
    (`towers::Muestras`, a reservoir with a fixed seed).
  - Ada evaluates them again with its 1024-bit arithmetic (request `= <tower> <tower>`).
  - There is a conflict if Ada sees a merge as distinct, or a pair of neighbours as equal in all its
    bits.
  - n = 12..15: **0 conflicts**. Every merge comes out equal and 997–1000 neighbours per level come
    out distinct; the rest are not evaluable (|E| > 2^500). Of the near-equalities at n = 15, Ada sees
    113 as distinct and 77 go beyond its 1024 bits.
- **Export** (`bforthen towers <n> <bits> export=<file>`): one line per class and level, with the
  kind, the tower in prefix notation and an approximate E. That way anyone can check the terms with
  another program. The instructions are in `docs/OEIS-A198683.md`. n = 13 takes 949 KB.
- **Fixed in Ada**, found by these tests:
  - Real tiny components were deleted as "noise": now only what comes from a cancellation in the
    product is zeroed.
  - Sine and cosine of a tiny argument gave 0 in fixed point: now the series is in floating point.
  - The comparison used a minimum scale of 1 instead of each component's.
  - An argument of exactly 0 left the series in an endless loop.
  - None of them affected Rust's results; they did affect the cross-check.
- New diagnosis in Ada: `e <tower>` gives the size of Re E and Im E.

### Added: search for the free variables in 3-adic lifting (negative result)

- `lift3::Levantador`: it eliminates the Jacobian once and tries each choice of the free variables in
  milliseconds, saying up to which step it gets and how many conditions fail in the next one.
- `lift3::hensel3_escalada`: hill climbing over the free variables, with restarts.
- `tensor::muestrear_gf3`: on reaching the target, the walk carries on at the same level
  (`zk_flip_wander_gf3`; the random walk of `flips.zig` is now generic over the field) and delivers
  distinct schemes to lift.
- **Measured on 2×5·5×5:**
  - 240 distinct schemes of 40 in 90 s, with 3 s of local search each: they all pass to modulo 9 and
    none to modulo 27.
  - In a typical one, 442 conditions fail with 141 free variables; after 8 s of search, 427.
  - The system is heavily overdetermined: strong evidence, not proof, that there is no rational
    algorithm behind.
- **Fixed:** the previous entry said they failed at modulo 9 regardless of the free variables. It was
  my mistake in reading the diagnosis.

### Added: search for matrix algorithms modulo 3 and 3-adic lifting

- **Zig** (`flips.zig`): field `GF3` with the two masks of the integers, but addition wraps around
  (1 + 1 ≡ −1). New `zk_flip_walk_gf3`; the walk is the same generic code.
- **Rust**:
  - `zk::Cuerpo` (Z, GF(2), GF(3)) and `zk::flip_walk_en`.
  - `tensor::gf3_walks`: an integer record is also valid mod 3, so it can serve as a starting point.
  - `Scheme::is_correct_mod(q)`.
  - `lift3::hensel3`: 3-adic Hensel lifting up to 3^38, with elimination over GF(3) in two bit masks,
    row operations stored so the elimination is not repeated at each step, reconstruction of
    fractions (Wang) and exact Brent at the end.
- **Measured**, starting from the records with 30 s per shape:
  - 2×5·5×5 goes down to **40 modulo 3**, the best known; modulo 2 never got below 41.
  - The other five shapes one product short of the record do not go down modulo 3.
  - None of 70 distinct schemes of 40 lifts with the choice of free variables tried. They all pass to
    modulo 9 and fail at modulo 27, and that failure depends on the free variables (corrected on
    2026-12-22: this used to say they failed at modulo 9 regardless of them).
- **Controls:** Strassen, Laderman and the 41 of 2×5·5×5, reduced mod 3, lift to correct algorithms
  (0.2 s for the 2×5·5×5 one).
- Tests `tests/phase24.rs`: the mod 3 walks give correct schemes mod 3 and the lifting works and
  rejects a broken one. A mutation in the kernel's mod 3 addition is detected. The `bench`
  fingerprints of the integer and mod 2 walks do not change. 144 tests green.

### Added: pairs separated by a branch integer (i^i transcendental)

- `Formas::distintos_por_rama`: E₁ − E₂ is a polynomial in r = e^(−π/2) whose coefficients are
  Gaussian integers and branch integers K. If some coefficient of r^b, with b ≠ 0, surely does not
  vanish (a constant, or c·K with K ≠ 0), the difference is not a multiple of 4, because r = i^i is
  transcendental (Gelfond–Schneider). It also holds for two "almost" values that differ by
  X(H₁) − X(H₂) with H₁ − H₂ of that kind.
- K ≠ 0 is established when |Re E| > 2 is proved: a large normal value, or an astronomical one with a
  known phase.
- **New lower bounds:** a(14) ≥ 19606, a(15) ≥ 51429, a(16) ≥ 136001 and a(17) ≥ 362017. The values
  do not change.
- Pairs separated this way: 1, 7, 44 and 228 at n = 14..17. Pairs the numbers cannot tell apart: 0, 2
  and 31 at n = 15, 16 and 17 (before 1, 4 and 43).
- **Fixed before publishing:** the labels of the K symbols, 2^20000 + 4^n, differed by less than 2^64
  for small n, and the rule could mistake one K for another. Now they are 2^20000 + (n + 1)·2^10000
  and are decoded without ambiguity.
- Test `distintos_por_entero_de_rama`: four cases (K ≠ 0, K unknown, b = 0 and two K that could
  cancel out). It detects the three mutations tried. 142 tests green.

### Added: a(17) = 364049; a(14), a(15) and a(16) corrected

| n | value before | value now | proved bracket now | normal + monsters |
|---|---|---|---|---|
| 14 | 19620 | **19619** | 19605 – 19619 | 19589 + 30 |
| 15 | 51500 | **51491** | 51425 – 51491 | 51356 + 135 |
| 16 | 136497 | **136448** | 135993 – 136448 | 135871 + 577 |
| 17 | — | **364049** | 361988 – 364049 | 361705 + 2344 |

The earlier brackets were correct. With 256 and 512 bits the result is the same, the cross-check
gives the same values for n = 2..17 and Ada, the same partition of monsters for n = 12..17.

- **How it was detected:** the first n = 17 came out UNSTABLE (it changed with the precision), with
  454 normal values not separated and 6 fewer classes in Ada than in Rust.
- **Symbolic branch integers** (`Formas::lambda_simbolico`): Λ = E − 4K with K an integer symbol
  when k cannot be computed. Two exponents with the same formal real part, (E + conj E)/2, share K. It
  proves ((i^i)^B)^i = ((i^B)^i)^i for every B. It replaces the per-monster symbols.
- **Precision on demand** (`afinar`, `bits_abs`): normal values with |E| > 2^256 are re-evaluated from
  the form. At n = 14 one was passing as a monster.
- **Exact zeros** (`Formas::es_real`, `es_imaginario`): Im E = 0 with no radius if conj E = E.
- **Opaque values with a size:** if the whole band of Im E is giant, it is known that i^Y is almost 1
  or double; before, it stayed free.
- **Lower bound:** the minimum of doubtful normal values is set aside (`apartar`), not all their
  neighbours. A single value collided with 4706.
- **Rigour:** a normal value with an imprecise Im E is compared with all the others, not only with
  the window of neighbours.
- **Ada:**
  - Request `? <tower> <tower>`: checks an equality as an identity, with random numbers in the part
    that cannot be evaluated. It confirms 1, 6, 24 and 109 merges at n = 14..17.
  - It warns if Rust treats as a monster something Ada can evaluate.
- **Speed:** the two precisions and the cross-check run in parallel and share the evaluation at
  524,288 bits; `compare` no longer copies values (7 %). n = 15 with cross-check: from about 140 s to
  80 s, and to 61 s with precision on demand. n = 17 with cross-check: 40 minutes and 4 GB.
- New command `bforthen tower <prefix> [bits]`: classifies a tower and its subtowers.
- Pairs of monsters the numbers cannot tell apart remain: 1, 4 and 43 at n = 15, 16 and 17.
- Tests: 141 green (new: symbolic integers, single tower, `apartar`, substitution in Ada).

### Added: independent cross-check of the monsters in Ada

- **`verify/ada/bforthen_towers.adb`** (Ada 2022, standard library only): it receives the towers
  written out and evaluates them from scratch. It shares no code, balls or exact forms with
  `towers.rs`.
  - Its own 1024-bit floating point; it groups values by a numeric fingerprint.
  - It also covers opaque, double and free values, which the suspicious-pair detector does not see.
  - It is heuristic (tolerances): it looks for errors, it does not prove equalities.
- **`core/src/ada.rs`**: compares the two partitions and lists the pairs that differ. `towers` always
  runs it and takes it into account in its result.
- **Result: the same partition, class by class.**

  | n | candidates | classes in Rust | classes in Ada |
  |---|---|---|---|
  | 12 | 1 | 1 | 1 |
  | 13 | 5 | 5 | 5 |
  | 14 | 33 | 32 | 32 |
  | 15 | 159 | 149 | 149 |
  | 16 | 712 | 653 | 653 |

- There were two discrepancies along the way, and both were bugs of the Ada program: comparing two
  exact zeros, and losing the factor iπ/2 when adding it to a giant logarithm (6 false equalities at
  n = 16, refuted by hand). The values a(14) = 19620, a(15) = 51500 and a(16) = 136497 do not change.
- Tests (`tests/phase23.rs`): Ada reproduces OEIS up to n = 9 with every tower, agrees up to n = 14 and
  flags both an unmerged repeated value and a false merge. The one for a(15) includes the
  cross-check. 139 green.

### Fixed: a(14) = 19620, a(15) = 51500 and a(16) = 136497 (more repeated values among monsters)

| n | value before | value now | proved bracket | width |
|---|---|---|---|---|
| 14 | 19621 | **19620** | 19604 – 19620 | 17 → 16 |
| 15 | 51505 | **51500** | 51420 – 51500 | 85 → 80 |
| 16 | 136530 | **136497** | 135967 – 136497 | 577 → 530 |

The earlier brackets were correct. The cross-check gives the same new values, but it shares the
monster rules with the computation: on its own it does not detect these repeated values.

- **Cause:** (y^W)^a = (y^a)^W when y^W is almost 1, because then its logarithm is the principal one.
  The powers with an "almost" base carried no exact form and the equality slipped through. At n = 14:
  (i^W)^i = (i^i)^W.
- **Symbols** (`Formas::simbolo`): each monster without an exact form gets a letter of its own. It
  only cancels with itself, so it proves equalities such as (i^Y)^i = (i^i)^Y without knowing Y.
- **Suspicious-pair detector** (`Termino::sospechosas`): pairs of monsters the numbers cannot tell
  apart and whose equality is not proved. `towers` writes them as a WARNING.
  - Checked by removing the new rule: it warns about 1 pair at n = 14 and 7 at n = 15.
  - It does not cover opaque, double or free values: there are no numbers to compare for them.
  - 0 remain (n = 14), 1 (n = 15) and 4 (n = 16). By hand, four of the five are distinct:
    E₁ − E₂ = 4k·e^(−π/2) with k ≠ 0, and e^(−π/2) is transcendental. The fifth (n = 16, conjugate
    forms) is still undecided.
- `towers 16 256 crosscheck`: 679 s, with n = 15 at the same time.
- 137 tests green (new: `simbolos_para_exponentes_desconocidos`).

### Fixed: a(15) = 51505 and a(16) = 136530 (not 51512 or 136581), with narrower brackets

| n | value before | value now | bracket before | bracket now | width |
|---|---|---|---|---|---|
| 14 | 19621 | 19621 | 19588 – 19621 | **19604 – 19621** | 33 → 17 |
| 15 | 51512 | **51505** | 51351 – 51512 | **51420 – 51505** | 161 → 85 |
| 16 | 136581 | **136530** | 135843 – 136581 | **135953 – 136530** | 738 → 577 |

The earlier brackets were correct; the values counted repeated ones. The independent cross-check
gives the new values for n = 2..16.

- **"Mini" category** (`Val::Mini`): E = exp(l) with Re l ≤ −2⁵⁹. It is not a huge value but
  1 + e^(−10³⁴). Before, it was taken for an astronomical value of unknown phase.
  - Exact rules for mini^normal and normal^mini, and comparison with the other categories.
  - At n = 14 they were 7 of the 19 "astronomical" ones. The free values go down from 20 to 16
    (n = 15) and from 146 to 98 (n = 16).
- **New proved equalities:** minis and free values now carry an exact form. The 7 pairs of n = 15 are
  (i^W)^i = (i^i)^W = e^(−πW/2), with W tiny: the principal logarithm of i^W is W·iπ/2.
- **New lower bound** (`cota_inferior`): the size of a set of values proved pairwise distinct,
  chosen greedily. It replaces "value − undecided".
- **Rigour:**
  - Opaque against astronomical always gave "distinct". Now it requires |Im E| of the astronomical
    value to fall outside the band.
  - If the base is exactly 1, the form decides it, not the ball containing 0.
  - When ignoring the unknown real part of an astronomical base, ln|Im E| > p + 16 is required
    (before 64, less than the declared precision).
  - The comparison of an almost value with E₀ includes the maximum size of the perturbation.
- What stays limited: the 50 "level 3" free values of n = 16 all come from a double or from another
  free value. Combining two monsters requires n ≥ 24.
- Time of `towers 16 256 crosscheck`: 778 s, with the n = 15 run at the same time.
- Tests: a(14) and a(15) with the new bounds, and `cota_inferior` against brute force on 2000 graphs.
  136 green.

### Added: NTT product in Zig for very large numbers

- **Zig** (`kernels/zig/ntt.zig`, new): product by a number-theoretic transform modulo
  p = 2⁶⁴ − 2³² + 1.
  - A single prime with digits of up to 24 bits, instead of the three primes planned: each
    coefficient is exact and no CRT is needed.
  - Radix-4 butterflies (the fourth root of unity is ±2⁴⁸, a shift) and lengths 2^k and 3·2^k. No
    tables or memory of its own.
  - a·a saves one of the three transforms.
  - Measured thresholds: 2500 u64 limbs (160,000 bits) for the product and 1250 (80,000) for the
    square. Below that, Karatsuba stays.
- **Rust** (`bigint.rs`): `Nat::mul_zig` allows forcing the algorithm (`Alg`) in tests and
  measurements.
- **Balls** (`ball.rs`), only above 4096 bits, except for the last point:
  - The Taylor terms of `exp` and `sin_cos` carry only the bits that matter in the sum.
  - π and ln 2 round T and B·Q before dividing: B·Q had several times more bits than needed.
- Measured at 524,288 bits, same radius. "Without NTT" already has the `ball.rs` changes:

  | | Before (with NTT) | Without NTT | All |
  |---|---|---|---|
  | π | 4.1 s | 1.4 s | **1.2 s** |
  | ln 2 | 6.6 s | 2.1 s | **1.2 s** |
  | `exp` | 9.7–11.3 s | 9.4 s | **5.4 s** |
  | `sin_cos` | 11.0–13.8 s | 12.9 s | **7.5 s** |

  "Before (with NTT)": the NTT already on, without the `ball.rs` changes.
- `bench`, product of 524,288 bits: 9.7 ms (Karatsuba) → 5.2 ms (NTT), same fingerprint (two new
  rows). The earlier fingerprints do not change.
- `towers 16 256 crosscheck`, old and new versions at the same time: 893 s → **670 s (1.33×)**; the
  256-bit pass, 491 s → 282 s. Same results.
- `towers 15 256 crosscheck`: 168 s → 161 s. A single round, close to the noise.
- Test `producto_ntt_igual_a_karatsuba` (phase22): 120 pairs of sizes, squares and (2^k − 1)² up to
  k = 6,500,000. The five mutants tried are detected; one, the carry of the reduction, is already
  rejected by the compile-time check.

### Changed: π and ln 2 by *binary splitting*

- `ball.rs`, `atan_inv`: atan(1/m) and atanh(1/m) are summed exactly as T/(B·Q).
  - Leaves (qⱼ, 2j + 1, 1), with q₀ = m and qⱼ = ∓m²; the halves are combined with Zig's Karatsuba
    product.
  - Bound on the remainder: 2/m^(2N+1).
  - It replaces the series with divisions by m², which was quadratic; there is still a single copy.
- Measured (A/B, same radius):

  | Precision | π before | π now | ln 2 before | ln 2 now |
  |---|---|---|---|---|
  | 131,072 bits | 5.1 s | **0.23 s** | 5.7 s | 0.38 s |
  | 262,144 bits | 19.6 s | **0.84 s** | 22.4 s | 1.4 s |
  | 524,288 bits | — | 3.2 s | — | 5.6 s |

- `towers 16 256 crosscheck`: 1038 s → 942 s (256-bit pass: 628 s → 505 s), same results.
- `towers 15 256 crosscheck`: no measurable change (153–157 s against 153–154 s, interleaved A/B).
  At those precisions π barely weighs.
- The ball test kills three mutants of the *splitting*: a merge without Q_d, half the terms and the
  sign of qⱼ flipped.
- What is left of the evaluation at 524,288 bits (~345 s) is the ~1800 full products of each exp and
  sin/cos.

### Added: a(16) with bracket [135843, 136581] and fast balls at high precision

- **Directed escalation** (`towers.rs`, `escalate_far`):
  - It applies to two giant normal values that neither 16384 bits nor the E₀ + δ split separate.
  - It evaluates both forms once with log₂|E| + 256 bits, rounded up to a power of 2, up to 2^20.
  - The verdict is stored per pair of written forms, so the 2p-bit pass and the cross-check reuse
    it.
- **a(16):** of the 2 unseparated normal values, the one with |E| ≈ 2^504,581 is **proved distinct**
  at 524,288 bits (468 s). The other, with |E| ≈ 2^402,000,000, is still undecided.
  - In both, the forms are conjugate and E₁ − E₂ is real.
  - Bracket **135843 ≤ a(16) ≤ 136581**.
  - Same cross-check: 1 unseparated pair, the same undecided one.
  - `towers 16 256 crosscheck`: 17 minutes.
- **Balls** (`ball.rs`):
  - π (Machin) and ln 2 (atanh 1/3) with `atan_inv`: each power is obtained by dividing by m², which
    takes one limb. Before it was a full product: more than 100,000 products of 524,288 bits.
  - `exp` and `sin_cos` with a reduction s ≈ √wp above 4096 bits (Brent). Below that, the usual s.
  - `Real::div` shifts the dividend only as much as needed for p + 2 bits of quotient.
  - Cached constants are stored with a margin of p/16: growing requests no longer recompute them.
  - Measured:
    - π at 131,072 bits: 8.0 s → 4.3 s.
    - `exp` at 131,072 bits: 6 s → 1 s.
    - `towers 15 256 crosscheck`, interleaved A/B: 178 s → **139 s (1.29×)**, same results.
    - Test of a(15): 40 s → 27 s.
  - `bench` fingerprints unchanged.
- New test `bolas_a_gran_precision_contienen_las_de_siempre` (phase22):
  - It compares π with 4·atan(1) and ln 2 with ln(3/2) + ln(4/3), by independent routes.
  - It checks exp and sin/cos with argument 349,750, and the division.
  - It kills three mutants: signs of the series, atanh/atan swapped and a short division.

### Added: A198683 a(16) = 136581, big integers in Zig, the Fortran third route and the rule "never merge without proof"

- **a(16) = 136581**, proved bracket **[135842, 136581]** (`towers 16 256`, 187 s with 256 bits,
  386 MB; the same with 512 bits):
  - 238,619 candidates, 102,038 proved equalities and 4221 near-equalities separated.
  - 737 monsters: 282 astronomical, 213 opaque, 146 free, 38 double, 32 "almost 1" and 26 "almost
    normal".
  - 2 unseparated normal values, counted as distinct (the rigour rule below).
  - Free values by reason: 64 of level 3, 35 with an undecidable phase, 14 with a bound too large,
    11 with an opaque band too wide, 11 with an insufficient perturbation, 6 with an undecidable
    phase of an astronomical base and 5 with an imaginary part too small.
  - Independent cross-check: also **136581** (135,844 keys = 135,842 classes + the 2 undecided ones;
    3253 neighbours separated; the 2 unseparated pairs are those same 2). It takes 245 s and uses a
    566 MB peak.
- **Cross-check 6.0× faster**:
  - Cause: classes with |Im E| outside the range of f64 gave ±∞ and broke the neighbour window
    (∞ − ∞ is not larger than anything), so each one was compared with all the others.
  - Fix: now they are compared separately, among themselves and with the finite ones with
    |Im E| > 10³⁰⁰.
  - Measured on `towers 15 256 crosscheck`: 608 s → 101 s, same values. Escalations go from 56,056 to
    4780 at n = 15, and from 514 to 16 at n = 14 (the others were useless giant–normal pairs).
  - The n = 16 one did not finish in 3 hours (stopped at 1.8 GB) and now takes 4 minutes.
  - "Equal?" now requires the unseparated pairs of the cross-check to match the undecided ones of the
    main computation, instead of requiring 0.

- **Zig** (`kernels/zig/bignum.zig`, new):
  - `zk_nat_mul`: u64 limbs with u128 products, and Karatsuba from 24 u64 limbs; unbalanced operands
    go by blocks.
  - `zk_nat_divrem`: Knuth's algorithm D. It replaces Rust's bit-by-bit long division, which was
    deleted (a single copy).
  - Rust (`bigint.rs`) calls the kernel from 8 u32 limbs (measured threshold) and reuses the working
    memory with a per-thread buffer. Allocating it on every call cost ~300 ns and cancelled the gain
    on small numbers.
  - Measured:
    - `bench`, product of 16384 bits: 57 µs against 226 µs for Rust's schoolbook product (4.0×), same
      fingerprint.
    - `towers 14 256 crosscheck`, interleaved A/B: 110 s → 55 s (2.0×), same memory (85 MB) and the
      same results.
    - A198683 tests (phase21): 15.6 s → 8.5 s; the a(15) one (ignored by default), 63 s → 40 s.
  - The fingerprints of all the earlier kernels in `bench` do not change. The new rows use their own
    generator so as not to alter the inputs of the others.
- **Fortran** (`cfverify.f90`, request `TI <n>`): a third route for A198683 in `complex(16)`, with no
  balls or forms.
  - It matches OEIS up to n = 11, with 0 doubtful values and a minimum separation of 1.6·10⁻¹⁶.
  - At n = 12 it gives 2922: there are pairs that agree to more than 24 digits (and 2 even to more than
    31), which real(16) cannot separate. It probably explains OEIS's old 2919/2926 doubt.
  - Rust: `fortran::torres`, the "third route" line of `bforthen towers` and a test.
- **Rigour** (`towers.rs`):
  - A normal value that nothing separates from another (different forms, with no escalation or
    E₀ + δ split that works) is no longer merged: it counts as distinct and undecided.
  - The same for a numeric-only `Igual` between monsters, in the computation and in the cross-check.
  - It appeared at n = 16: normal values with |E| > 10³⁰⁸ and a radius larger than the period 4 had
    been merged without proof (3 in the first pass; with the rule, 2 remain unseparated). For
    n ≤ 15 nothing changes, because there were none.
  - The "unproved" column of `towers` is renamed "unseparated".
- Tests: `tests/phase22.rs` (Zig product against the schoolbook one, Knuth division, Fortran third
  route), with mutations checked in both kernels.

### Added: A198683 up to a(15) = 51512, with proved bracket [51351, 51512]

- Rust (`towers.rs`):
  - **E₀ + δ split** (`split`, `casi_cmp`) for the near-equalities that not even 16384 bits
    separate.
    - The terms c·X(F) with |X(F₀)| < 2^(−16384) are the perturbation δ = exp(L), with L computed at
      1024 bits.
    - X(F₀ + δ) = X(F₀)·(1 + iπ/2·δ + O(δ²)) propagates it outwards. If there are several, the one
      dominant by more than e^64 is kept and the rest goes to the radius of L.
    - With the same exact form of E₀, the values differ exactly by δ₁ − δ₂, and they are distinct if
      the L are separated (in modulus or in phase).
    - It separates 8 pairs of n = 15 with δ ≈ 10^(−150000).
  - **Free value**: a candidate that falls outside the method no longer stops the computation. It is
    stored without claiming anything (only how it was built), every comparison with it is
    undecidable and it counts as undecided, so the bracket stays rigorous. The reason is recorded.
  - `band_abs` returns an `Option`: an opaque band too wide caused a panic; now it gives a free
    value.
  - **Shared cache** of form evaluations per precision (per thread; emptied at the start of each
    computation), in `escalate`, `decide_k` and the cross-check.
    - Measured on `towers 14 256 crosscheck`: 262 s → 108 s (2.4×), with an 84–85 MB memory peak and
      identical results.
    - n = 15 at 256 bits: 368 s → 84 s.
- CLI: `towers` groups the kinds of monster with their count, lists the reasons for the free values
  and limits the assumptions to 12 lines per level.
- Result:

  | n | a(n) | Proved bracket | Normal classes | Monsters | Unproved equalities |
  |---|---|---|---|---|---|
  | 15 | **51512** | **51351 – 51512** | 51351 | 161 | 0 |

  - 90,254 candidates.
  - 38,742 equalities proved by exact form.
  - 443 near-equalities separated.
  - Monsters: 74 astronomical, 43 opaque, 10 "almost 1", 5 "almost normal", 9 double and 20 free.
  - Independent cross-check: also 51512 (56,056 neighbours separated, 0 unseparated, 0 not
    evaluable; 23 min, 371 MB).
- Tests:
  - New `a198683_a15_con_horquilla_rigurosa`, marked `#[ignore]` (1 min in release).
  - 130 tests green and clippy with no warnings.

### Added: A198683 up to a(14) = 19621, with proved bracket [19588, 19621]

- Rust (`towers.rs`): value categories generalised for level 3.
  - **Opaque** with a band [lo, hi] for Im E (before, only symmetric). It propagates through any
    power with a normal value: opaque^w, z^opaque, and an astronomical base raised to ±i.
  - **"Almost E₀"**: E = E₀ + δ with E₀ known (ball and exact form) and δ = c·δ_base ≠ 0 doubly
    small. It propagates in (almost)^w and z^(almost); it is compared by E₀, by c (same base) or by
    κ (different bases).
  - A "normal" base with |E| > 2¹¹⁰⁰: Re E mod 4 cannot be computed. The result is an opaque value
    with a shifted band, Im E ∈ Re(c)·Im E_z ± 2|Im c|.
  - Exact branch cuts (`decide_k`): if the balls do not decide k, the form is used (constant: k
    exact, and Re Λ = 2 holds because arg = π) or it is re-evaluated with more bits, only if it fits
    in 16384.
  - **Bracket**: each monster with undecidable comparisons can match at most one class.
    `Termino::indecisos` gives the proved lower bound, a(n) ≥ value − undecided.
  - Rigour: two astronomical values are only taken as equal with narrow balls (with an unknown
    phase, overlapping proves nothing).
  - Speed: a cache of ln|Im E| per astronomical value, and immediate exit when the phase uncertainty
    is already ≥ π. n = 14 went from not finishing in 30 min to 29 s.
- Rust (`ball.rs`): `sin_cos` returns `None` if the uncertainty is ≥ π or the argument exceeds 2²⁰
  bits; `round_mid_to_int` returns an `Option` (`None` for centres of more than 2²⁴ bits, and 0
  directly if |x| < ½). Before, reductions of astronomical arguments asked for 192 GB to 7.8 TB of
  memory.
- Result:

  | n | a(n) | Proved bracket | Normal classes | Monsters | Unproved equalities |
  |---|---|---|---|---|---|
  | 13 | 7541 | 7540 – 7541 | 7536 | 5 | 0 |
  | 14 | **19621** | **19588 – 19621** | 19588 | 33 | 0 |

  At n = 14: 34,398 candidates, 14,777 equalities proved by exact form and 18 near-equalities
  separated with more bits. The monsters are 19 astronomical, 8 opaque, 3 double, 2 "almost 1" and 1
  "almost normal". The independent cross-check also gives 19621 (514 neighbours separated, 0
  unseparated, 0 not evaluable).
- CLI: `towers` shows the bracket and the kinds of monster; the cross-check, the classes not
  evaluable.
- Tests: a(14) = 19621 with bracket [19588, 19621] and 0 unproved equalities. 130 tests, clippy
  clean. Time: 29 s up to n = 14 (256 bits) and 230 s for the cross-check.
- Languages: all in Rust. Zig, C, Fortran, ASM and SPARK unchanged.

### Added: a^a^…^a with exact forms (8 OEIS sequences reproduced); no new term

- Rust: `powers.rs` and `bforthen powers <base> [n]`. For a positive real base, (xʸ)ᶻ = x^(yz) holds,
  so there are no branch cuts and equality is decided **without numeric arithmetic**: if v = a^E and
  E = a^S, then S(a) = 0 and S(z^w) = S(z) + a^(S(w)). Each S is a sum of powers a^(Sⱼ), that is, a
  number in base a whose positions are S's in turn. The canonical form is obtained by carrying (a
  copies of a^S give one of a^(S+1)); two values are equal if and only if the forms agree, and that is
  a proof. The forms are interned: comparing is comparing integers.
- Checked against OEIS, without a single discrepancy: A002845 (a = 2), A003018 (3), A003019 (4),
  A145545 (5), A145546 (6), A145547 (7), A145548 (8) and A145549 (9). Every term up to n = 16 of the 8
  sequences in under 1 s; base 3 checked up to a(21) = 23,327,249 in 72 s.
- **No new term, because of memory** (measured: 157–182 bytes per form; 607 MB at n = 19, 3.6 GB at
  n = 21, a factor of 2.66 per level):

  | Sequence | Known | First unknown | Classes | Memory |
  |---|---|---|---|---|
  | A003018 (a = 3) | a(23) | a(24) | 4.4·10⁸ | ~62 GB |
  | A145545 (a = 5) | a(23) | a(24) | 6.8·10⁸ | ~95 GB |
  | A145547 (a = 7) | a(24) | a(25) | 2.0·10⁹ | ~275 GB |
  | A002845 (a = 2) | a(31) | a(32) | 2.5·10¹⁰ | ~3.5 TB |

  Here the limit is memory, not precision or time: it is not Bforthen's ground. What remains is a
  fast, independent check of 8 sequences, with a proof.
- Tests: the 8 bases against the OEIS terms, and the carry in base 2 (a(3) = 1, against 2 in base 5).
  129 tests, clippy clean.
- Languages: all in Rust. Zig, C, Fortran, ASM and SPARK unchanged.

### Added: independent cross-check of A198683 (a(13) = 7541 holds)

- Rust: `towers::contrastar` and `bforthen towers <n> <bits> crosscheck`. Another route of
  computation: first it groups every candidate by exact key (form up to a multiple of 4, without
  looking at the balls); then it evaluates each class from its form with 1024 bits (not with the
  incremental balls); finally it requires every pair of neighbouring classes to be separated,
  raising up to 16384 bits.
- Result: the same values for n = 2..13. At n = 13 there are 7536 keys of normal values and 5
  astronomical ones, **7541** in total; 406 neighbouring pairs are separated by raising the bits and
  none is left unseparated. 91.6 s.
- Fixed thanks to the cross-check: at n = 13 there are exponents up to 10⁶⁰, which overflowed i128,
  and those values were left without an exact form. The forms now use our own big integers (`Int`);
  the main result does not change (7541), but now every normal value has a form.
- `ball.rs`: `to_f64` returned NaN for 0·2¹¹⁰⁰; the sorts use `total_cmp`.
- Tests: cross-check up to n = 11. 128 tests, clippy clean.
- Languages: all in Rust. Zig, C, Fortran, ASM and SPARK unchanged.

### Added: proved equalities in A198683; a(13) = 7537 corrected to 7541

- Rust: `forms.rs`. Each exponent E is also stored as an exact form c₀ + Σ cⱼ·X(Fⱼ)
  (X(F) = exp(iπ/2·F), Gaussian-integer coefficients, interned forms). Exact rules:
  X(a + F) = iᵃ·X(F) for an integer a (and X(0) = 1), X(F)·X(G) = X(F + G) and
  E(z^w) = X(E_w)·(E_z − 4k), with k decided by the balls. Two values with the same form up to a
  multiple of 4 are equal: **proved**.
- Result: every merge up to n = 13 is proved (5683 at n = 13). None stays at "equal according to the
  balls".
- **Correction**: 5 pairs of n = 13 that 256 and 512 bits took as equal are near-equalities, for
  example X(i·X(i·X(−i·X(−i)))) ≈ 1 − 10⁻¹²⁹⁹. Re-evaluated from the exact form with increasing
  precision (1024 … 16384 bits), the balls separate. a(13) goes from 7537 to **7541**. Lesson:
  repeating with twice the bits is not enough to take two values as equal; now only an exact form
  merges, and what the balls do not separate is re-evaluated with more bits.
- The forms also prove the "c = i exactly" of the opaque value (before it was an assumption) and that
  the "almost 1" value differs from the normal one that looked like 1 at 256 bits. **A single
  assumption** remains: the opaque value M^i, of undecidable phase, distinct from the 7032 values in
  its modulus band (if it matched one, a(13) = 7540).
- CLI: `towers` shows proved equalities, unproved ones and near-equalities separated.
- Tests: rules of the forms, and a(13) = 7541 with 0 unproved equalities, 5 near-equalities and 1
  assumption. 127 tests, clippy clean. Time: 10.6 s up to n = 13 (before 10.8 s).
- Languages: all in Rust. Zig, C, Fortran, ASM and SPARK unchanged.

### Added: ball arithmetic and OEIS A198683 up to a(13)

- Rust: `ball.rs`, arbitrary-precision reals and complex numbers with a proved error bound, on top of
  our own `Nat`/`Int` (no dependencies). Addition, multiplication, division, square root, exp, ln,
  sine and cosine (with 113-bit argument reduction), atan, atan2 and the constants π (Machin) and
  ln 2. If something cannot be decided (the sign of a ball that contains 0, a branch cut), it returns
  `None` instead of a doubtful value. `bigint.rs`: `Nat::shr`.
- Rust: `towers.rs` and the command `bforthen towers [n] [bits]`, which computes OEIS A198683
  (distinct values of i^i^…^i over all parenthesisations). Each value is stored by its exponent E
  (value = exp(iπ/2·E)); E(z^w) = exp(iπ/2·E_w)·(E_z − 4k). Values with an astronomical |E| are
  stored by ln E, and what cannot be decided is recorded as an assumption. The computation is
  repeated with twice the bits and the same result is required.
- Measured (up to n = 13, 256 bits, 10.8 s):

  | n | 11 | 12 | 13 |
  |---|---|---|---|
  | OEIS | 1152 | 2926 | unknown |
  | f64 prototype | 1151 | 2914 | — |
  | Bforthen | 1152 | 2926 (no assumptions) | 7537 (later corrected to 7541, see above) |

  a(1..10) match too. The assumption of a(13): the value M^i (M, the astronomical one of n = 12) has
  an undecidable phase (it depends on ~10³⁵ digits); it is assumed distinct from the 7028 values in
  its modulus band. If it matched one, a(13) = 7536. Log: `discoveries/terms.log`.
- Tests: `tests/phase21.rs` (π, e and ln 2 with 100 decimals; identities that must contain 0;
  quadrants and branch cut; increasing precision; a(1..12) of A198683). 125 tests, clippy clean.
- Languages: all in Rust. Zig, C, Fortran, ASM and SPARK unchanged. Checked: Fortran real(16) does
  not reach the astronomical moduli, but it can serve as an independent check for the normal values
  (pending in the ROADMAP).

### Analysed: the Hopcroft and Kerr construction (2×n·n×n)

- Goal: build 2×5·5×5 = 40 (Hopcroft and Kerr, 1971) directly instead of searching for it.
- The paper could not be read (Cornell's PDF refuses the download and the other copy is a scan).
  The structure was deduced: (3n² + n)/2 products, 2 per index and 3 per pair of indices. Each index
  has a type (a pair of lines of the plane, span{P, I − P}); a pair is solved with 3 products of its
  own if and only if the two types share exactly one line. With integers there are only 3
  compatible lines ({e₁, e₂, e₁ + e₂}), so the pairwise version reaches n = 3; with more indices it
  needs coefficients 1/(t_k − t_j) or cancellations between pairs, as in the published algorithm.
- Measured: the search in the 5×2·2×5 orientation (same rank) does not reach 40; 3×2·2×3 gives 15
  (the best known) and went into the algorithms log.
- Result: 2×5·5×5 stays at 41. The catalog's algorithm is not imported (zero third parties).
- Languages: no code change (Zig, Rust, C, Fortran, ASM and SPARK untouched).
- Next ground chosen: OEIS A198683 (i^i^…^i), with a(13) unknown. See the ROADMAP.

### Tried and discarded: "plus" transitions in the general search

- Test: the same "plus" transition as in the symmetric search
  (A⊗B⊗C + A′⊗B′⊗C′ = (A − A′)⊗B⊗C + A′⊗B⊗(C + C′) + A′⊗(B′ − B)⊗C′, which raises the rank by 1) in
  the general walk of `flips.zig`, modulo 2. To escape the plateaus of the rectangular shapes, as
  Kauers and Wood do.
- It works: the schemes stay correct modulo 2 (test with "plus" every 50 flips) and the walk changes
  (another number of flips). If it is too frequent (every 100 flips), 2×4×5 gets worse, from 33 to
  34.
- Measured with `restrict`, seed 7:

  | Shape | Without "plus" | Plateau 2·10⁵, "plus" every 2·10⁴ | Plateau 2·10⁷, every 5·10⁴ | Plateau 2·10⁶, every 2·10⁴ |
  |---|---|---|---|---|
  | 4×4×5, 60 s | 62 | 62 | 62 | 62 |
  | 3×4×5, 60 s | 48 | 48 | 48 | 48 |
  | 3×5×5, 60 s | 59 | 59 | 59 | 59 |
  | 2×4×5, 60 s | 33 | 33 | 33 | 33 |
  | 4×4×5, 600 s | 62 | — | 62 | — |
  | 3×4×5, 600 s | 48 | — | 48 | — |

  No gain, not even with 600 s (the length of a task of the autonomous mode). All the code was
  removed (kernel, binding and test); the `bench` fingerprints are the earlier ones and 119 tests
  remain.
- Conclusion: on these shapes, neither the starting point, nor the seeds, nor the "plus" transitions
  change the result. The missing records (2×4×5 = 32, 4×4×5 = 61, 3×4×5 = 47) come from AlphaTensor
  and AlphaEvolve, with much more computation; 2×5×5 = 40 is the Hopcroft and Kerr construction
  (1971).
- Languages: Zig, Rust and the test return to their earlier state. SPARK, Fortran, ASM and C were not
  touched.

### Added: variants of a record (random flip walk)

- Zig: `zk_flip_wander` in `kernels/zig/flips.zig`. It does `k` flips over the integers from an
  algorithm and returns where it ends (with the same number of products or fewer). Writing the result
  is shared with `walk` (`writeOut`). `bench` fingerprints unchanged.
- Rust: `zk::flip_wander`, `tensor::wander`. In `autonomous`: `VARIANTS` (the variants log),
  `integer_schemes`, `save_variant` and `restricted_seeds` (the restriction looks at records and
  variants of the larger shapes).
- Commands:
  - `bforthen variants <n m p> [how many] [flips] [seed]`: stores the distinct variants, checked with
    Brent and Fortran.
  - `restrict … k`: starts from the k-th restriction.
  - `symmetric`: stores as a variant an algorithm with the same number of products as the record.
- Generated: 8 variants of the 93 of 5×5×5 (2.3 s), 8 of the 76 of 4×5×5 and 8 of the 62 of 4×4×5.
  Before, 6 symmetric searches of 200 s (seeds 1 to 6) did not get below 96.
- Measured and discarded: rotating the starting point among all the restrictions. It was compared,
  at 60 s, against always starting from the restriction of the records with 4 seeds:

  | Shape | 4 seeds, one start | 4 starts, one seed |
  |---|---|---|
  | 4×4×5 | 62, 62, 62, 62 (start 65) | 62, 62, 62, 62 (starts 64–65) |
  | 3×4×5 | 48, 48, 48, 48 (51) | 48, 48, 48, 48 (51) |
  | 3×5×5 | 59, 59, 59, 59 (67) | 59, 59, 59, 59 (65–66) |

  The autonomous mode starts from the restriction with the fewest products, which can now come from a
  variant.
- New tests in `phase20.rs`: sorted restrictions without repeats; correct walks, different depending
  on the seed, and `None` if they do not fit. 119 tests, clippy clean.
- Languages:
  - Zig: new function.
  - SPARK: no changes. The walk uses the same factor operations that `selftest-spark` already
    compares (0 discrepancies).
  - Fortran: checks each variant with Brent.
  - ASM and C: not involved.

### Changed: the restriction, on 2 of every 3 visits

- Full 6 h autonomous run (`autonomous 6 3` and `autonomous resume 3`): 19 cycles, 0 new findings, 0
  errors, integrity 3 times with 0 discrepancies. The second half already ran with the two fixes:
  4×4×4 stays at 49 (not 50), and alternating by visits spreads the starting points.
- Comparison with 600 s in that session (restriction against composed): 3×4×5 48 against 50 and 50;
  3×5×5 59 and 59 against 63; 4×4×5 62 against 63 and 63; 2×5×5 41 and 41 against 42; 2×4×5 33
  against 34 and 33. The restriction matches or wins on all of them (also on 2×5×5, where with 120 s
  it lost by 1). Now it starts from it on 2 of every 3 visits, and from the composed one on the
  third.
- 117 tests, clippy clean. Languages: only Rust changes; Zig, ASM, C, Fortran and SPARK unchanged.

### Fixed: alternation of the starting point and 4×4×4 without symmetry

- 3 h autonomous session (`autonomous 6 3`, first half): 0 findings. 2×5×5 = 41 and 3×5×5 = 59
  repeat; integrity twice, 0 discrepancies.
- The alternation was random and came out 6 to 2 in favour of the composed one; with it, 3×4×5 stayed
  at 50 (48 with the restriction) and 4×4×5 at 63 (62). Now it alternates by visits to each shape,
  without randomness.
- 4×4×4 used the Z₃-symmetric search and stayed at 50 (two 600 s tasks), worse than the composed
  49. Symmetry is kept only for 3×3×3 and 5×5×5; without it, 4×4×4 reaches 49 in 120 s from both
  starting points (restriction 53 and composed 49).
- 117 tests, clippy clean. Languages: only Rust changes; Zig, ASM, C, Fortran and SPARK unchanged.

### Added: new rectangular shapes and a possible-record warning

- Five shapes in the autonomous mode's rotation (`autonomous::SHAPES`, now 18): 2×3×5, 2×4×5,
  2×5×5, 3×4×5 and 3×5×5. First results (`bforthen restrict`, 120 s, all with Brent and Fortran):
  **2×3×5 = 25** (the best known), 2×4×5 = 33 (32), 2×5×5 = 41 (40), 3×4×5 = 48 (47) and 3×5×5 = 59
  (58).
- Changed: the autonomous mode no longer starts from the algorithm with the fewest products, but
  alternates between the restriction and the composed one. Measured with 2 seeds (7 and 11) and
  120 s:

  | Shape | Restriction (start) | Composed (start) |
  |---|---|---|
  | 2×3×5 | 25 (28) | 25 (26) |
  | 2×4×5 | 33 and 33 (38) | 34 and 34 (34) |
  | 2×5×5 | 42 and 42 (49) | 41 and 41 (44) |
  | 3×4×5 | 48 and 48 (51) | 50 and 50 (50) |
  | 3×5×5 | 59 and 59 (67) | 61 and 63 (64) |

  With the previous rule (the one with the fewest products), it always started from the composed
  one, which loses on 3 of the 5 shapes.
- `discoveries/possible-records.log`: when a proved algorithm goes below the best known, the
  autonomous mode and the `matrices`, `symmetric` and `restrict` commands record it as a **possible**
  record, which must be checked against the catalog before announcing it. The summary says
  "POSSIBLE RECORD" instead of "BEATS THE BEST KNOWN!".
- New test in `phase20.rs` (every shape in the rotation has a best known; the warning only appears
  below it): 117 tests, clippy clean.
- Languages: Rust changes (orchestration). Fortran checks each new shape with Brent without changes
  (dynamic arrays), and the Zig kernel already supports dimensions up to 5. SPARK, ASM and C are not
  involved.

### Fixed: "best known" checked against the public catalog

- The table `tensor::best_known` had been written from memory. Checked against Sedoglavic's catalog
  (fmm.univ-lille.fr, 2026-12-08): **4×4·4×4 is 48, not 49** (AlphaEvolve 2025 with complex numbers;
  Dumas, Pernet and Sedoglavic 2025 without them). The other 13 figures match. Bforthen stays at 49
  on that shape, so it no longer counts as "equal to the best known".
- Rectangular shapes from the catalog added: 2×3×5 = 25, 2×4×5 = 32, 2×5×5 = 40, 3×4×5 = 47 and
  3×5×5 = 58 (still outside the autonomous mode's rotation).
- Effect on the autonomous mode: 4×4×4 comes back to the matrix rotation, together with 4×4×5.
- New test in `phase10.rs`. 116 tests, clippy clean. Languages: only Rust changes (a data table);
  Zig, ASM, C, Fortran and SPARK are not involved in it.

### Full 6 h autonomous run

- `bforthen autonomous 6 3` and `autonomous resume 3`: 20 cycles, 1 finding (**4×5×5 = 76**), 0
  errors, ASM integrity against SPARK 3 times with 0 discrepancies. 4×4×5 stays at 62 in its 12
  matrix tasks (about 112 minutes).

### Record: 4×5×5 with 76 products (the best known)

- 3 h autonomous session (`bforthen autonomous 6 3`), the first that starts from the restriction of
  larger records: in cycle 3, **4×5×5 went down from 78 to 76** in 374 s (8,003,940,531 mod 2 flips,
  start 84, 8 of 8 lifted with ±1 signs). PROVED: Brent 10,000/10,000 and Fortran. It matches the best
  known.
- 4×4×5 stays at 62 (best known 61): 7 tasks of 600 s in the session, and 300 s more starting from the
  restricted 76 (65 products), all at 62.
- Rest of the session: 0 new findings in sequences, mining, fractions, networks and evolutionary;
  ASM integrity against SPARK twice, 1,068,069 cases, 0 discrepancies.
- Languages: no code changes. Fortran checked the 76 (Brent) when logging it; SPARK, Zig, ASM and C
  do not change, and the cross-check stays at 0 discrepancies.

### Added: the transpose of the symmetric search, proved in SPARK and compared with Zig

- `Bforthen.Factors.Transpose` (Ada/SPARK): the proved reference of `transpose` in
  `kernels/zig/flips.zig`. The symmetric search stores the third matrix transposed and transposes it
  back when writing each algorithm. Contract: bit K of the result is bit (K mod N)·N + K / N of the
  original, with no bits from N² on. `Lemma_Involution`: transposing twice leaves the matrix
  unchanged, which is what makes σ³ = identity. `Lemma_Set_Bit` is the ghost lemma the loop invariant
  needs.
- `gnatprove`: **169/169** checks (before 141), with no justifications. Mutation: if the transpose
  copies the bit instead of transposing it, the proof fails.
- `bforthen-spark` protocol: request `T x n`. `zk_transpose` (Zig) exposes it and `selftest-spark`
  compares the two: every matrix from 1×1 to 4×4 (66,066 masks) and random 5×5 ones, as the operation
  "symmetric transpose (Zig)". 1,068,069 cases, 0 discrepancies. Mutation: with Zig's transpose broken
  the failures appear (`T 2 2: SPARK = 4, kernel = 2`).
- Other languages checked: Fortran already checks every new record with Brent (also the 78); C and
  ASM are not involved in the matrix search.

### Tried and discarded: several starting points at once

- Test: each thread starts from a different restriction, using the six variants of each larger
  record (transpose and cyclic rotations). Measured with the same seeds, 60 s and alternating runs:
  4×5×5 gave 79/78 with several and 79/78 with one; 4×4×5 gave 62/62 in both cases. No gain, so it was
  removed and a single starting point remains (the best restriction).
- Result of those tests: **4×5×5 with 78 products** (before 79; best known 76), with Brent and
  Fortran. It also comes out with a single starting point (seed 22).

### Added: restriction of larger records as a starting point (Kauers and Wood) — 4×5×5 = 79, 4×4×5 = 62

- `Scheme::restrict(ii, kk, jj)`: the algorithm for a submatrix (remove rows of A and C, columns of A
  and rows of B, columns of B and C). It is correct whenever the original is; terms with a zero factor
  disappear. `tensor::restrict_best` tries which indices to remove and keeps the one with the fewest
  products, checked with Brent.
- `autonomous::integer_record` reads the best integer record of a shape from the log.
  `autonomous::restricted_seed` restricts every record of larger shapes and returns the best. In the
  autonomous run, the rectangular shapes start from that restriction or from the composed algorithm;
  at equal rank the restriction wins.
- Command `bforthen restrict <n m p> [s] [seed] [composed]` (with `composed` it starts from the
  composed algorithm, to compare).
- **Measured** on 4×5×5, same seeds (11 and 12) and 60 s, alternating runs:

  | Starting point | Starting rank | Result |
  |---|---|---|
  | Restriction | 84 | 79 and 79 |
  | Composed | 84 | 84 and 84 |
  | Own record | 79 | 79 and 79 (no gain; discarded) |

- **Results** (Brent and Fortran): 4×5×5 with **79** products (before 84; best known 76) and 4×4×5
  with **62** (before 63; best known 61), in 2 minutes each.
- `tests/phase20.rs`: the restricted schoolbook algorithm is the smaller schoolbook one; symmetric
  Laderman restricted to five smaller shapes is always correct. 116 tests.

### Added: flip graph with cyclic Z₃ symmetry (Moosbauer and Poole) — 5×5×5 with 93 products

- `kernels/zig/flips.zig`, `zk_flip_walk_sym`: modulo-2 search for n×n algorithms invariant under
  σ: A⊗B⊗C ↦ B⊗C⊗A (with the third matrix transposed). The scheme is orbits of three terms, stored by
  a representative in the same SIMD columns, and fixed terms X⊗X⊗X. A flip between two orbits does the
  three flips at once. The partner of x at a position is any orbit that has x in one of its factors
  (rotated afterwards). It includes the reduction between orbits with any rotation, moving a
  representative X⊗X⊗X to a fixed term, the "plus" transition every 5·10⁴ flips without improvement
  and the starting point by a partition of the diagonal (definition 6 of the paper; for n = 5, {1,5},
  {2,4}, {3}). It returns the expanded scheme, which Rust checks and lifts as always.
- `tensor::search_sym` and `tensor::sym_partition`. `search_gf2` and the symmetric search share the
  loop of rounds and lifting (`lifting_rounds`) and the distribution over threads (`run_parallel`),
  with no duplicated code. The symmetric one uses no ladder: each walk aims at the final target
  without interruptions. With a ladder it stayed at 99, because each step restarted every walk.
- Command `bforthen symmetric <n> [s] [target] [seed]`. In the autonomous run, the square shapes use
  the symmetric search.
- **Result**: 5×5×5 with **93 products** (the best known) in 87 s with 12 threads, ±1 coefficients,
  Brent 15,625/15,625 and Fortran. The 24 h without symmetry had stopped at 105. With 2 minutes and
  the ladder, 99. 3×3 reaches 23 in 0.1 s; 4×4 stays at 50 (the paper's 49 needs the larger C₃×Z₂
  symmetry).
- Measured (`bforthen bench`): 507 ns per orbit flip (three flips) against 407 ns per flip of the
  modulo-2 walk on 5×5×5. The fingerprints of the existing walks do not change (3×3×3:
  `1b8ae7197afbb239` and `dd72f0858d367735`).
- `tests/phase20.rs`: a correct and invariant starting point, symmetric Laderman with 5 seeds, 4×4
  and 5×5 walks correct mod 2 and invariant at any rank, lifting to the integers and rejection of
  dimensions that do not fit. 115 tests.

### Phase 1.0 complete: 24 h autonomous run

- Finished on 2026-12-07 after 9 sessions (from 2026-12-02): 73 cycles, 280 tasks, 56 findings logged
  and 0 errors. The 15 integrity checks (ASM kernel against the Ada/SPARK reference, 1,002,003 cases
  each) gave 0 discrepancies.
- The last two sessions (21.82 → 24 h) gave no new records; the large shapes stay at 63 / 84 / 105
  products.

### Result: 3×3×5 with 36 products, now with integer coefficients (autonomous session 6)

- In cycle 60, the simplification and the search logged an **integer** version of the 36 of 3×3×5:
  coefficients {±1, ±2, ±3, ±4, ±5}, height 6501 → 1620. It satisfies the Brent equations
  (2025/2025) in Rust and Fortran. The catalog shows it instead of the rational one.
- 3 h session: 21.82 h of 24 in total. No other records: 4×4×5 stays at 63, 4×5×5 at 84 and 5×5×5 at
  105. ASM integrity against SPARK: 1,002,003 cases, 0 discrepancies.

### Added: simplification of records with rational coefficients

- `lift::parse_show` reads an algorithm from its log text (integers or rationals) and
  `QScheme::mod2` reduces it modulo 2 (odd denominators).
- `lift::hensel_simplest`: the best of several random liftings and hill climbing (flipping the sign
  of a free variable if it lowers the height), until a time limit or until it gives integer
  coefficients.
- In the autonomous session, a shape whose record only exists in rationals still gets its turn:
  first the record is simplified (up to 60 s) and logged if it comes out integer or simpler; then the
  search also accepts an integer version of the same rank. The catalog shows the integer one, or the
  most recent rational one (the simplest).
- Measured with the logged 36 of 3×3×5: from more than 80 distinct fractions (159/41, 263/41…,
  height 6501) to {−4, −3, −2, −1, 0, 1, 2, 3, 5, ±1/3, ±4/3} (height 1708) in 30 s. That mod 2 scheme
  gave no integer version; another 3×3×5 scheme of 36 does (`tests/phase19.rs`).

### Added: full Hensel lifting (coefficients beyond ±1)

- `lift::hensel`: lifts the modulo-2 solution to modulo 2⁴⁰ by solving at each step
  J·y ≡ F(x)/2ᵏ (mod 2), with the Brent Jacobian reduced to echelon form only once (each row stores
  which combination of equations forms it). Rational reconstruction and exact check. Of 16 choices of
  the free variables it keeps the one with the simplest coefficients.
- It is used when ±1 signs are not enough and the scheme fits (variables × equations ≤ 2.5·10⁷: up to
  4×4×5; 5×5×5 is out).
- If the result is integer (for example with coefficients 2 or −4) it is a normal algorithm; if not,
  a `QScheme` (rational) with its log line, and Fortran checks it scaled to integers (request `BQ`:
  Σ u′⊗v′⊗w′ = D·T).
- `Scheme::show` writes the coefficients other than ±1 (`2·A21`, `−4·M3`).
- Measured with the real search (12 threads, rounds of 60 s): **3×3×5 reaches 36 products (the best
  known) in 41 s**, with coefficients {−4, −2, −1, 0, 1, 2}, checked in Rust and in Fortran; before,
  10 minutes stopped at 37. On 3×4×4 it lifted a 39 that gave 40 with signs.
- `tests/phase19.rs`: a mod 2 scheme of 3×3×5 with 36 products that signs do not lift and Hensel
  does; a broken coefficient detected by Rust and Fortran; integer scale; Strassen; limit.

### Improved: the C sequence library and the randomness of the flip kernel

- C (`kernels/c`): big-integer product with deferred carries (every 16 rows), addition and subtraction
  without branches, and `domino` with chained binomials. Rust reads the terms on a single vector
  (`Nat::from_decimal`). The same 35,228 terms (identical fingerprint). Full catalog with 1000 terms:
  from 12.3 s to 1.4 s; with 200, from 65–108 ms to 38–45 ms; `domino` 129×.
- Zig: the randomness of the flips uses a multiplication instead of `%` (5 fewer 64-bit divisions per
  flip). 5×5×5 search ~13 % faster; the 3×3×3 flip fingerprints change.
- ASM: a Euclid step with `div` in the GCD for very unequal operands was tried; it gained 1–9 %,
  within the noise, and was discarded.

### Improved: matrix kernel by columns with SIMD (Zig)

- `kernels/zig/flips.zig` stores the scheme by columns and looks for partners by comparing a factor
  with 16 terms at once. Choosing a partner and finding merges are operations on bit masks. Same
  randomness and same order: the `bforthen bench` fingerprints do not change.
- Measured (best of several passes, `bench`): per flip, 3×3×3 1.8× (integers) and 1.45× (mod 2);
  5×5×5 3.1× and 2.4×. Full 5×5×5 search (12 threads, 36 million flips): from 31–35 s to 9.6–10.4 s.
- Tried and discarded: compiling for the machine's CPU (AVX2), +10–15 % only on integers and an
  executable that would not work on other processors.
- `bench` measures the flips on the best of 3 walks and adds 5×5×5 rows.

### Added: SPARK proves the SIMD search and the modulo-2 field

- `Bforthen.Factors`: `Sign` proves that its result is exactly the kernel's per-lane comparison
  (`Pos_Lane`, `Neg_Lane`); also `Two_Of_Three` (merge candidates), `Add2` and `Same2` (modulo 2).
  141/141 checks proved (before 127); with `Two_Of_Three` or `Neg_Lane` broken on purpose, the proof
  fails.
- `zk_factor_ops` gives σ with the real SIMD search, with Y in a different lane in each case, and
  there are `zk_factor_ops_gf2` and the SPARK request `G`. `selftest-spark 2000000`: 68,174 factor
  cases over the integers and 66,793 modulo 2, 0 discrepancies.

### Added: Fortran checks the matrix algorithms

- `cfverify.f90` accepts the `BR` request: it expands the tensor Σ u ⊗ v ⊗ w with array operations
  and compares it with that of the multiplication. It reads lines of any length.
- A matrix record must satisfy the Brent equations in Rust and in Fortran. If Fortran refutes it, it
  is not logged. The log line says so (`; Fortran: todas`).
- `core/src/fortran.rs` gathers the launching of processes that used to be only in `cf.rs`.
- `tests/phase18.rs`: Fortran accepts Strassen, Strassen², 5×5×5 by blocks and others, and agrees
  with Rust on 300 algorithms broken on purpose.

### Fixed: choice of shape and best known results of the large matrices

- 3×3×5, 4×4×5, 4×5×5 and 5×5×5 had no best known and the session showed "best known 1". Now they have
  the values from the literature: 36, 61, 76 and 93.
- The autonomous session always chose the first shape with room, so 3×4×4 (stuck at 39, because the
  modulo-2 38 cannot be lifted with ±1 signs) hogged consecutive cycles. Now the shapes with room take
  turns.

### Added: matrix search modulo 2 with lifting to the integers
- `kernels/zig/flips.zig`: the scheme and the walk are generic over the field (`comptime`): integers
  (two masks, −1/0/1) and **GF(2)** (one mask; adding is XOR). The same code for both, with no
  copies; the integer one gives the same fingerprint as before and the same speed (minimum of 6
  passes: 1248 against 1276 ns/flip, within the noise). Modulo 2: ~420 ns/flip, 2.6× faster.
- `core/src/lift.rs`: lifting of a scheme correct mod 2 to the integers with ±1 coefficients.
  Requiring the Brent equations modulo 4 gives a **linear system over GF(2)** in the signs (Gaussian
  elimination with bit rows); then a descent through the space of mod 4 solutions until error 0 over
  the integers. Every result is checked with the Brent equations.
- `tensor::search_gf2`: rounds of mod 2 walks in parallel, from the composition (Kronecker or
  blocks), with a **ladder** (each round aims at one less than the best lifted). The matrix task of
  the autonomous session uses it.
- A/B, 60 s and 12 threads, rank over the integers: integer search from the composition against
  modulo 2 with lifting: 2×4×4 28 → **26** and 3×3×4 30 → **29** (the best known), 4×4×5 64 → **63**,
  5×5×5 107 → **106**; the same on 3×4×4 (40), 3×3×5 (38), 4×5×5 (84) and 4×4×4 (49). Mod 2 reaches 38
  on 3×4×4 and 36 on 3×3×5, but those schemes have no ±1 signs.
- Measured and fixed along the way: trying random mod 4 solutions did not even lift Strassen²
  (4×4×4 = 49); the descent does.
- `bench`: a row for the mod 2 flip graph. 3 new tests (`tests/phase17.rs`).

### Added: composed algorithms as a starting point for the matrix search
- `Scheme::kron` (Kronecker product: multiply by blocks with one algorithm and each block with
  another) and `block_seed` (split each dimension in two, e.g. 5 = 2 + 3, and add the best algorithms
  of each block). `seed_scheme` chooses the best composition; it is always checked with the Brent
  equations. Starting points: 4×4×4 = 49 (Strassen ⊗ Strassen), 3×4×4 = 40, 3×3×5 = 38, 4×4×5 = 65,
  4×5×5 = 84, 5×5×5 = 108.
- The Zig kernel starts from a given scheme (`start`) and restarts from it; with several threads,
  half start from the composition and the other half from the trivial one.
- A/B, 60 s and 12 threads, rank reached from the trivial against from the composition: 4×4×4
  60 → **49**, 3×4×4 43 → **40**, 3×3×4 31 → **30**, 3×3×5 40 → **38**, 4×4×5 78 → **64**,
  4×5×5 99 → **84**, 5×5×5 124 → **107** (the search improves on the composition for 4×4×5 and
  5×5×5).
- Autonomous session: new shapes 3×3×5, 4×4×5, 4×5×5 and 5×5×5, and those already at the best known
  rank are skipped (before, they spent 10 minutes per cycle with no possible room).

### Fixed: stuck walks in the flip graph
- A scheme with no possible flips (no pair of terms shares a factor) did not restart, because the
  plateau only counted successful flips. Now, after 16,384 consecutive failed attempts, it starts
  again. 2×3×3, 2·10⁶ flips on one thread: before 86,766 flips and 0 restarts in 6.7 s; now the 2·10⁶
  in 2.4 s. On the other shapes, the same flips and restarts as before (the `bench` fingerprint does
  not change).
- 3 new tests in `tests/phase15.rs`.

### Fixed: the verifier now refutes formulas it used to leave "UNDECIDED"
- Exact evaluators (`exact.rs`, `eval.rs`, `gpeval.zig`): C(−m, k) with a large k is computed with
  the short product, (−1)^k C(m + k − 1, m − 1), and (±1)^e or 0^e with an exponent that does not fit
  in 128 bits (e.g. 40!) by its parity or its sign.
- The "formula" for π(n) from autonomous session 2 (it hit n = 0…24) is refuted at n = 25 (π(25) = 9,
  the formula gives 10). It was removed from the evolutionary log and from the catalog. 3 new tests
  (`tests/phase16.rs`).

### Added: proved SPARK reference of the Zig matrix kernel
- `verify/spark/src/bforthen-factors.ad[sb]` (`Bforthen.Factors`): the bit operations of
  `kernels/zig/flips.zig` on the +1/−1 masks (`Neg`, `Is_Zero`, `Sign`, `Combine`), with
  coefficient-by-coefficient contracts that `gnatprove` proves for every input: 34 new checks,
  127/127 in the project, 0 justified, 0 `pragma Assume`.
- It was checked that the proof is useful: with the +1/−1 cancellation of `Combine` broken on
  purpose, `gnatprove` does not prove it ("cannot prove Valid (R)").
- `zk_factor_ops` (Zig) exposes the same functions the search uses, and `selftest-spark` (and the
  integrity task of each autonomous session) compares them with the reference: 76,456 cases (1458
  exhaustive), 0 discrepancies. With the same bug put into Zig, the comparison detects it at once.
- Request `F` in the `bforthen-spark` protocol; 1 new test (`tests/phase15.rs`).

### Added: `bforthen bench` and the evolutionary evaluator in Zig
- CLI `bench [scale]` (then `medir`): a bench of the hot kernels of each language (ASM, Rust, Zig) on
  one thread, with fixed inputs and a fingerprint of the results, to compare versions: if the time
  goes down and the fingerprint does not change, the improvement is real and alters nothing.
- `kernels/zig/gpeval.zig` (`zk_gp_values`): the evolutionary-search evaluator moves from Rust to Zig
  (vectorial, tables with `comptime`). The duplicated Rust evaluator was removed (~250 lines). Fitness
  per formula, best of 5 passes: 30.7 → 22.7 µs (−26 %), identical fingerprint; 300,000 trees
  compared one by one with the earlier version without a single difference.
- 128-bit GCD (Zig and Rust's `rational::gcd`): a Euclid step when one operand fits in 64 bits,
  instead of ~128 rounds of the binary algorithm. The `Q` rationals of the whole engine: 116.6 →
  107.6 µs per formula (−8 %), identical fingerprint.
- Measured and discarded: a 64-bit multiplication before the 128-bit one (slower) and `u128 mod u64`
  with `div` in ASM (the same as what LLVM already generates). Details in `docs/LANGUAGES.md`.
- `build.rs` watches every `.zig` in `kernels/zig` (before, a change in an imported file did not
  rebuild the library).
- 4 new tests (`tests/phase15.rs`): the Zig evaluator against `eval.rs` on 40,000 formulas,
  `i128::MIN / −1`, a malformed tree and flips in parallel.

### Changed: matrix search in Zig and in parallel
- `kernels/zig/flips.zig` (`zk_flip_walk`): the flip graph moves from Rust to Zig, with factors as
  bit masks and incremental reduction. The same sequence of flips as before and, on one thread, 53×
  faster on 2×2×3 and 86× on 3×3×3 (10⁶ flips: 37.7 s → 0.71 s and 161.7 s → 1.87 s).
- `tensor::walk_until` launches one walk per thread (before it used 1 of the 12): the first one to
  reach the target stops the others. 2×3×4 with 20 products (the best known) in 1.1 s; autonomous
  session 1 had stopped at 21 after 600 s.
- The duplicated code in Rust (`flip`, `reduce_once`, `combine`…) was removed: the kernel lives in a
  single place and Rust only orchestrates and proves (Brent equations).

### Added: progress bar in `autonomous`
- `core/src/progress.rs` (then `barra.rs`): the last line of the terminal, redrawn every second:
  percentage of the session, time left, accumulated hours of the total and the current task with its
  time. It fits in 80 columns; messages are written above it. If the output goes to a file, it is not
  drawn. Each redraw is a single write to the terminal and is skipped if the text did not change.
- `core/src/system.rs` (then `sistema.rs`): `autonomous` lowers the process priority (Windows: below
  normal, with kernel32's `SetPriorityClass`; Unix: `nice +10`). It uses all the free CPU but yields
  at once to other programs. `BF_PRIORITY=normal` turns it off.
- `BF_THREADS=n` limits the worker threads of every command (by default, all the logical ones).
- 1 new test (`tests/phase14.rs`).

### Fixed: crash of autonomous session 1
- `gp.rs`: `i128::MIN % −1` overflowed in the division of the evolutionary search (with `primes`)
  and brought down the whole session; now division and powers use checked operations with
  `i128::MIN`. Regression test in `gp.rs`.
- `autonomous`: a panic inside a task is logged as an `ERROR … PANIC: …` and the session carries on
  with the next task, instead of losing the session.

### Added: catalog of findings for GitHub
- `core/src/latex.rs`: the engine's formulas in LaTeX (walking the expression tree), for Markdown
  with GitHub math; also the text of the logs (`ζ(3)`, `4n − 2`, `n⁶`).
- `core/src/catalog.rs` and CLI `catalog`: `discoveries/catalog.md` with a summary, Zeilberger
  theorems with their proof and certificate, formulas for sequences, identities, continued fractions
  and algorithms (with collapsible details). No PDF or external tools: text, 0.05 s.
- `autonomous` regenerates the catalog at the end of each session. Link from the README.
- 3 new tests (`tests/phase13.rs`).

### Added: phase 1.1 (Zeilberger prover)
- `core/src/zeil.rs`: proves `Σ_k F(n,k) = a(n)` for every `n` with hypergeometric sums: certificate
  `G = Q·C` (Q by exact linear algebra, with a filter modulo 2⁶¹−1), polynomial identities proved on
  grids of (degree+1)², boundary terms, domain checked symbolically (n₀) and initial values. The
  right-hand side can be a sequence from the catalog or a closed term (`2^n`, `C(2n, n)`…).
- C library: `ck_precursive`, recurrences with polynomial coefficients that the generators implement
  literally (Motzkin, derangements, involutions, factorial, Fibonacci, Lucas, Pell, Jacobsthal),
  checked against their terms before being used.
- CLI `zeilberger <sequence|"T(n)"> "<sum>"`, `zeilberger log` and `selftest-zeilberger`. `evolve`
  and `autonomous` try to prove each formula when they find it.
- Result: the 5 CONJECTURES of phase 0.9 (Motzkin, derangements, involutions, Pell, Jacobsthal)
  become PROVED, and a new formula for Jacobsthal was found and proved on the spot. Soundness: 3,000
  random claims, 1,135 proved, 0 false.
- 5 new tests (`tests/phase12.rs`).

### Added: licence and our own ASM
- **GPL-3.0-or-later** licence: `LICENSE` (the FSF's official text), `license` in `Cargo.toml` and a
  `SPDX-License-Identifier` header in the 59 source files (Rust, C, Zig, Fortran, Ada/SPARK, ASM).
- `kernels/asm/bf_x86_64.S`: x86-64 assembly in a file of its own, assembled by rustc with
  `global_asm!`. First kernel: `bf_gcd_u64`, Stein's binary GCD with `bsf` and `cmov`, 11 % faster
  than Stein in Rust and 3.8 times faster than Euclid. CLI `selftest-asm` (2·10⁷ cases, 0
  discrepancies).
- 7 new tests (`tests/phase11.rs`).

### Changed: optimisation (same results, 0 discrepancies)
- `Q`: addition and multiplication of integers without a GCD; binary GCD (ASM) instead of `u128 %`.
- Exact evaluator: a fast path in `i128`; it only uses big integers if that one overflows.
- Big integers: powers of rationals without a GCD, product with cross reduction, GCD with a shortcut
  for 64-bit operands (before quadratic) and Fibonacci by fast doubling.
- Parallel cross-validation of the enumerator.
- Result: `enumerate 9` from 129 s to 10.9 s; `mine 8` from 42.7 s to 7.1 s; `selftest-fingerprints`
  from 16,265 to 92,367 fingerprints/s.

### Fixed
- `sorting` and `matrices` (CLI) only log an algorithm if it improves on the logged record, like
  `autonomous`. 4 repeated sorting-network lines were removed from the algorithms log.

### Added: phase 1.0 (autonomous run)
- `core/src/autonomous.rs` and CLI `autonomous <hours> | resume`: cycles of integrity, mining,
  sequences, fractions with growing families, matrix and sorting-network records, and evolutionary
  search, with a time limit per task.
- `core/src/registry.rs`: logs that only grow and admit no duplicates, counts by state and the
  fingerprint of the executable. Event log `discoveries/autonomous.log`, resumable state
  `autonomous.state` and report `autonomous-report.md`.
- `tensor::walk_until` (a walk with a time limit; it fixes a possible endless loop when there are no
  possible flips), `fit::evolve_sequence` and log lines in the library.
- Hours **accumulated over sessions**: `autonomous <total h> [session h]` and
  `autonomous resume [session h]`; the state stores the time worked (`hecho_s`) and each session ends
  in `PAUSE` or `END`.
- 5 new tests (`tests/phase10.rs`). 15-minute demonstration: optimal networks for n = 11 (35) and
  n = 12 (39), 2×2·2×4 with 14 products and 9 new continued fractions.

### Added: phase 0.9 (evolutionary search)
- `core/src/gp.rs`: evolutionary search with sums over two variables `Σ_k g(n, k)`, on parallel
  islands. It has two species, "hypergeometric" (a genome of binomial, factorial, linear and power
  factors, with memetic local search) and "free trees" (classic genetic programming), as well as
  simplification of the result and restarting stagnant islands.
- A fast evaluator in `i128` with tables, with exact handling of overflow (0·x = 0 and a check with
  big integers), cross-checked against the exact evaluator in the tests.
- CLI `evolve`; log `discoveries/evolutionary.log`; 6 new tests (`tests/phase09.rs`).
- Result: Motzkin (size 19), derangements (19), involutions (18), Pell (16) and Jacobsthal (12),
  verified with 120 terms.

### Added: phase 0.8 (algorithm discovery)
- `core/src/tensor.rs`: matrix-multiplication algorithms as tensor decompositions; search in the
  flip graph (Kauers–Moosbauer) with merges, coefficients in {−1, 0, 1} and exact verification with
  the Brent equations. CLI `matrices`.
- `core/src/sortnet.rs` and the Zig kernel `zk_net_children`: sorting networks by beam search over
  bitsets of 0/1 outputs, with pruning of redundant comparators and verification by the 0-1
  principle. CLI `sorting`.
- Log `discoveries/algorithms.log`; 7 new tests (`tests/phase08.rs`).
- Results: 2×2 with 7 products (Strassen), 2×2×3 with 11, 2×3×3 with 15 and 3×3 with 23 (Laderman),
  all proved; size-optimal networks for n ≤ 9 (n = 10: 30 against 29).

### Added: phase 0.7 (Ada/SPARK, formal proof)
- `verify/spark/`: package `Bforthen.Arith` with contracts proved by `gnatprove`: `Mulmod`
  (= A·B mod p for every input), `Addmod`, `Submod`, `Negmod`, `Reduce`, `Powmod` and `i64` addition
  and multiplication with exact overflow detection. 93/93 checks proved, 0 justified.
- Reference executable `bforthen-spark` (separate process, text protocol), compiled by
  `core/build.rs` with `gnatmake` if GNAT is available (PATH, `BFORTHEN_GNAT_BIN` or Alire's cache).
- `core/src/spark.rs` and CLI `selftest-spark`: the ASM kernel and `modp` compared with the proved
  reference: 10⁷ cases, 0 discrepancies. 3 new tests (`tests/phase07.rs`).

### Added: phase 0.6 (continued fractions for constants)
- `kernels/zig/zk.zig`: evaluation of polynomial continued fractions in `f64` and `f128` with
  convergence acceleration (repeated averaging + Richardson) and reference constants in `f128`.
  Prefix `zk_`; Rust binding in `core/src/zk.rs`.
- `verify/fortran/cfverify.f90`: an independent verifier in `real(16)`, as a separate process, with
  constants computed by other formulas. Text protocol `CF … → OK <digits> <value>`.
- `core/build.rs` also compiles Zig (`zig build-lib -fcompiler-rt`) and Fortran (optional, if
  gfortran is available).
- `core/src/cf.rs`: search families, a table of Möbius transformations, double confirmation, removal
  of shifted tails and marking of known fractions.
- CLI `fractions` and `fraction`; log `discoveries/fractions.log`; 7 new tests (`tests/phase06.rs`).
- Result: 37 CONJECTURE identities (23.9–31.8 digits in Zig and Fortran), among them those of Euler
  (e), Brouncker (π) and Apéry (ζ(3), ζ(2)), rediscovered in 1.9 s.

### Added: phase 0.5 (C library and formulas for sequences)
- `kernels/c/`: our own C11 library with 39 sequences generated by algorithms (recurrences, sums in
  loops, dynamic programming, Pascal's and Aitken's triangles, a sieve, Euclid, Collatz…) and big
  integers in base 10⁹ (`ck_big.c`). Interface `ck.h` with prefix `ck_`.
- `core/build.rs`: compiles the library with `zig cc` (`-Wall -Wextra -Wpedantic -Werror`) and links
  it statically, with no third-party crates.
- `core/src/ck.rs` (C binding) and `core/src/fit.rs`: look for the smallest formula with the same
  trace, verify it with 120 exact terms and prove it if the algorithm declares its linear recurrence.
- CLI `sequences`, `fit` and `compare`; log `discoveries/sequences.log`; 7 new tests
  (`tests/phase05.rs`), among them the cross-validation of C's big integers against Rust's.
- `bigint`: decimal reading (`Nat/Int::from_decimal`) and remainder by a `u64` (`Nat::rem_u64`).
- Result (size ≤ 9, 4.5 s): 24 of 39 sequences with a formula, 14 PROVED and 10 CONJECTURES.

### Changed
- `prove::affine` recognises `Σ_{k=lo}^{αn+β} c` as affine if the number of terms is never
  negative: `fib(Σ_{k=0}^{n} 1)` is now C-finite (Lucas goes from CONJECTURE to PROVED).

### Added: phase 0.4 (identity mining)
- Our own arbitrary-precision integers and rationals (`bigint.rs`): addition, subtraction,
  multiplication, long division, binary GCD, power and decimal conversion.
- Exact evaluator without the 128-bit limit (`exact.rs`).
- Prover by the C-finite method (`prove.rs`): an order bound read from the formula and an exact check
  of the terms needed → PROVED / CONJECTURE / REFUTED / UNDECIDED.
- Mining (`mine.rs`): the enumerator records the equalities and a funnel of filters (weak, algebra,
  constants, generic laws by random substitution, one per function) keeps the relevant ones.
- CLI `verify` and `mine`; log `discoveries/identities.log`; 9 new tests (`tests/phase04.rs`).
- Result (size ≤ 8): 1,660 identities proved, 1,100 conjectures; Nicomachus, Σk, Σk² and Σfib
  rediscovered and proved; a counterexample at n = 24 detected after matching on the fingerprint.

### Added: phase 0.3 (enumerator)
- A parallel enumerator by size with observational equivalence (`enumerate.rs`): traces composed
  point by point, our own hash table, 256 *shards* with batch insertion and a deterministic result.
- Cross-validation of the enumerator with the phase 0.2 evaluator (`selftest_enum.rs`).
- CLI `enumerate <size> [memory MB] [seed]`; 7 new tests (`tests/phase03.rs`).
- Exit criterion exceeded: size ≤ 9 complete (17.3·10⁶ candidates, 6.7·10⁶ classes) at
  1.5–2.05·10⁶ candidates/s; 0 discrepancies in the cross-validation.

### Added: phase 0.2 (fingerprints)
- x86-64 ASM kernel `mulmod61` (`arch/x86_64.rs`), 15–20 % faster than the best pure-Rust version.
- Finite field 𝔽ₚ, p = 2⁶¹ − 1 (`modp.rs`): inverse, power and Fibonacci by fast doubling.
- Semantic fingerprints (`fingerprint.rs`): double evaluation, residue + exact, at n = 0…23, with a
  universal hash.
- Our own pseudo-random generator (`rng.rs`).
- CLI: `fingerprint`, `equal` and `selftest-fingerprints`; 9 new tests (`tests/phase02.rs`).
- Exit criterion exceeded: 10⁸ ASM pairs and 2.4·10⁷ fingerprint points, 0 discrepancies.

### Changed
- No `README.md` per folder: documentation lives in `docs/` and in the root README (the core's one
  moved to `docs/CORE.md`).
- Explicit rule: zero third-party dependencies in the whole project.

### Added: phase 0.1 (Rust core)
- `core/`: the `bforthen` crate with no external dependencies.
- Exact rationals over `i128` with checked arithmetic (`rational.rs`).
- Expression tree in an arena with *hash-consing* (`expr.rs`).
- Text parser (`parse.rs`): `+ - * / ^ !`, `fib`, `C`, `fact`, `sum`.
- Exact evaluator (`eval.rs`) with negative Fibonacci and the generalised binomial.
- Canonical form that preserves value and errors (`canon.rs`), with *out of range* detection.
- CLI `bforthen eval | canon | selftest` and 9 integration tests.
- Exit criterion exceeded: 29·10⁶ random expressions, 0 discrepancies.

### Added: phase 0.0
- Initial documentation: architecture, languages, verification, research and roadmap (`docs/`).
- Official logo: Collatz coral (`media/logo/`).
- Folder layout: `core/`, `kernels/`, `verify/`, `discoveries/`, `media/`.
