# Architecture

## Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                  MATHEMATICAL LIBRARY  (C)                      │
│  classic algorithms → target sequences, constants, data         │
└───────────────────────────────┬─────────────────────────────────┘
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│                      CORE  (Rust + ASM)                         │
│                                                                 │
│  1. Grammar / AST ──► 2. Parallel enumerator (12 threads)       │
│                              │                                  │
│                              ▼                                  │
│  3. Semantic fingerprint (eval. mod p at random points, ASM)    │
│                              │                                  │
│              ┌───────────────┼────────────────┐                 │
│              ▼               ▼                ▼                 │
│     new fingerprint  repeated          fingerprint = target     │
│     → kept as a      → candidate       → candidate              │
│       base             identity!          formula!              │
└──────────────────────────────┬──────────────────────────────────┘
                               ▼
┌─────────────────────────────────────────────────────────────────┐
│                    VERIFICATION  (3 levels)                     │
│  a) Rust: exact arithmetic (big integers/rationals)             │
│  b) Zig f128 + Fortran real(16): high, independent precision    │
│  c) Ada/SPARK: kernels with formal proof                        │
└──────────────────────────────┬──────────────────────────────────┘
                               ▼
┌─────────────────────────────────────────────────────────────────┐
│           DISCOVERIES  (discoveries/*.log, plain text)          │
│     PROVED | CONJECTURE (N values / P digits) | REFUTED         │
└─────────────────────────────────────────────────────────────────┘
```

## The four engines

### 1. Symbolic engine
- Represents formulas as a compact **AST**: an arena of `u32` nodes, with no pointers.
- Initial operators: `+ − × ÷ ^`, `n!`, `C(n,k)`, `F(n)` (Fibonacci), `Σ`, `Π`, small integer
  constants, the variable `n`.
- Canonical form: it sorts commutative operands and folds constants, so `n+1` and `1+n` are not
  counted twice.

### 2. Enumeration engine (algorithm evolution)
- **Bottom-up enumeration by size** with *observational equivalence*: an expression is kept only
  if its fingerprint is new. This shrinks the search space by orders of magnitude, and it is what
  makes testing **millions** of formulas per second possible.
- Then: evolutionary search (mutation/crossover of ASTs) for sizes where exhaustive enumeration
  explodes.

### 3. Semantic fingerprint (the performance core)
- Each expression is evaluated at the **natural numbers n = 0…23**, the domain where combinatorial
  identities are stated. With negative integers, `Σk³ = (n(n+1)/2)²` no longer holds.
- **Double evaluation** at each point:
  - the **residue modulo p = 2⁶¹ − 1**, which never overflows;
  - the **exact value** while it fits in `i128`, needed for exponents, factorials, Fibonacci,
    binomials and `sum` bounds.
- Result per point: a value, **undefined** (division by zero, domain) or **unknown** (an exact value
  that overflowed would be needed).
- The trace is summarised with a **universal polynomial hash** with a random base: two different
  traces collide with probability ≤ 2·24/p ≈ 2·10⁻¹⁷.
- For polynomials of degree < 24, agreeing at the 24 points implies equality (except for multiples
  of p). For everything else, an equal fingerprint is only a **candidate** that must be verified.
- Modular multiplication is in **x86-64 ASM** (`mul` + `shrd` + `cmov`), 15–20 % faster than the
  best pure-Rust version.

### 4. Verification engine
See [VERIFICATION.md](VERIFICATION.md). A fingerprint match is **never** a result: it is a
candidate.

## Folder layout

```
Bforthen/
├── core/                 Rust: AST, enumerator, fingerprints, orchestration
│   └── src/arch/         ASM binding and inline mulmod61 (asm!)
├── kernels/
│   ├── asm/              x86-64 ASM: bf_x86_64.S (global_asm!)
│   ├── zig/              f128 evaluation, continued fractions, matrices, big integers
│   └── c/                library of classic algorithms
├── verify/
│   ├── fortran/          independent real(16) verifier
│   ├── ada/              independent cross-check of A198683 (Ada 2022)
│   └── spark/            Ada/SPARK kernels with contracts
├── discoveries/          results (plain text, one line per finding)
├── docs/                 technical documentation
└── media/                images: logo/, banners/, diagrams/…
```

Documentation lives only in `docs/` and in the root `README.md`; code folders carry no `.md`
files.

## Integration between languages

| Component | Mechanism | Reason |
|---|---|---|
| Zig → Rust | static library, C ABI | Direct call, no per-process cost |
| C → Rust | compiled with `zig cc`, C ABI | Same linker as Zig, no dependency on MSVC |
| ASM → Rust | `global_asm!(include_str!("kernels/asm/….S"))` and `asm!` | No external assembler (there is no NASM) |
| Fortran | **separate process**, text protocol over stdin/stdout | The local gfortran is 32-bit MinGW; besides, a separate process gives a truly independent verification |
| Ada/SPARK | **separate processes** (SPARK reference and the A198683 cross-check), text protocol over stdin/stdout | The proved reference stays isolated from the code it verifies |

## Discovery format

Plain text, one line per finding, readable and comparable with `diff`:

```
2026-11-30T12:00:00Z  PROVED      identity  Σ_{k=1..n} k³ = (n(n+1)/2)²  method=polynomial-degree4-5pts
2026-11-30T12:00:01Z  CONJECTURE  const     ζ(3) ≟ CF(a=…, b=…)          digits=30  verif=zig,fortran
```

The state is padded to 10 characters (`CONJECTURE` is the longest), so fields are separated by two
or more spaces; every reader splits them with `registry::fields`. Two lines are the same finding if
they agree without the date and the evidence (`registry::key`). The logs were moved from Spanish
to English on 2027-01-01, every existing line at once, so a finding that is found again is still
recognised as a duplicate.
