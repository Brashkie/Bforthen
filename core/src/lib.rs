// SPDX-License-Identifier: GPL-3.0-or-later
//! Bforthen: the core of the discovery engine.
//!
//! No third-party dependencies: only `std`.
//!
//! Phase 0.1:
//! - [`rational`]: exact rationals over `i128` with checked arithmetic.
//! - [`expr`]: expression tree in an arena with *hash-consing*.
//! - [`parse`]: text → expression.
//! - [`eval`]: exact evaluator.
//! - [`canon`]: canonical form that preserves value and errors.
//! - [`testgen`] and [`selftest`]: random generation and mass checking.
//!
//! Phase 0.2:
//! - [`arch`]: assembly kernels (multiplication modulo 2⁶¹ − 1, binary GCD).
//! - [`modp`]: arithmetic in 𝔽ₚ, p = 2⁶¹ − 1.
//! - [`fingerprint`]: semantic fingerprints (double evaluation: residue + exact).
//! - [`rng`]: our own pseudo-random generator.
//! - [`selftest_fp`]: mass check of the kernel and the fingerprints.
//!
//! Phase 0.3:
//! - [`enumerate`]: parallel enumerator by size with observational equivalence.
//! - [`selftest_enum`]: cross-validation of the enumerator with the phase 0.2 evaluator.
//!
//! Phase 0.4:
//! - [`bigint`]: our own arbitrary-precision integers and rationals.
//! - [`exact`]: exact evaluator without the 128-bit limit.
//! - [`prove`]: proof by the C-finite method and exact verification.
//! - [`mine`]: identity mining with a filter funnel.
//!
//! Phase 0.5:
//! - [`ck`]: binding to the C library of classic algorithms (`kernels/c`).
//! - [`fit`]: closed formulas for the sequences those algorithms generate.
//!
//! Phase 0.6:
//! - [`zk`]: binding to the Zig kernels (continued fractions in f64 and f128, matrices, big
//!   integers).
//! - [`cf`]: polynomial continued fractions for constants, with a separate Fortran verifier
//!   ([`fortran`]).
//!
//! Phase 0.7:
//! - [`spark`]: cross-validation against the arithmetic proved in Ada/SPARK (`verify/spark`).
//!
//! Phase 0.8:
//! - [`tensor`], [`lift`], [`lift3`]: matrix-multiplication algorithms (flip graph, Strassen,
//!   lifting from modulo 2 and 3).
//! - [`sortnet`]: sorting networks (beam search with a Zig kernel, 0-1 principle).
//!
//! Phase 0.9:
//! - [`gp`]: evolutionary search (genetic programming) with sums over two variables.
//!
//! Phase 1.0:
//! - [`autonomous`]: continuous autonomous run of every engine, with an auditable log.
//! - [`registry`]: logs of findings in `discoveries/` (append-only, no duplicates).
//! - [`progress`], [`system`]: progress bar, process priority and threads.
//!
//! Phase 1.1:
//! - [`zeil`]: Zeilberger prover for hypergeometric sums.
//! - [`latex`], [`catalog`]: notation and catalog of findings.
//!
//! OEIS A198683 and related:
//! - [`ball`]: ball arithmetic (reals and complex numbers with a proved error bound).
//! - [`forms`]: exact forms of the exponents: proved equalities.
//! - [`towers`]: distinct values of i^i^…^i; [`powers`]: the same for a^a^…^a.
//! - [`checkpoint`]: saving and resuming long runs; [`ada`]: cross-check in Ada.
//!
//! Tools:
//! - [`mod@bench`]: time and fingerprint of the hot kernels; [`selftest_asm`]: ASM against Rust.
//! - [`bluenoise`]: blue-noise seed table for Edilpir (tried and discarded).

pub mod ada;
pub mod arch;
pub mod autonomous;
pub mod ball;
pub mod bench;
pub mod bigint;
pub mod bluenoise;
pub mod canon;
pub mod catalog;
pub mod cf;
pub mod checkpoint;
pub mod ck;
pub mod enumerate;
pub mod euler;
pub mod eval;
pub mod exact;
pub mod expr;
pub mod fingerprint;
pub mod fit;
pub mod forms;
pub mod fortran;
pub mod gp;
pub mod latex;
pub mod lift;
pub mod lift3;
pub mod mine;
pub mod modp;
pub mod parse;
pub mod powers;
pub mod progress;
pub mod prove;
pub mod rational;
pub mod registry;
pub mod rng;
pub mod selftest;
pub mod selftest_asm;
pub mod selftest_enum;
pub mod selftest_fp;
pub mod sortnet;
pub mod spark;
pub mod system;
pub mod tensor;
pub mod testgen;
pub mod towers;
pub mod zeil;
pub mod zk;
