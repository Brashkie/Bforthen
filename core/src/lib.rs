// SPDX-License-Identifier: GPL-3.0-or-later
//! Bforthen: núcleo del motor de descubrimiento.
//!
//! Sin dependencias de terceros: solo `std`.
//!
//! Fase 0.1:
//! - [`rational`]: racionales exactos sobre `i128` con aritmética comprobada.
//! - [`expr`]: árbol de expresiones en arena con *hash-consing*.
//! - [`parse`]: texto → expresión.
//! - [`eval`]: evaluador exacto.
//! - [`canon`]: forma canónica que conserva valor y errores.
//! - [`testgen`] y [`selftest`]: generación aleatoria y comprobación masiva.
//!
//! Fase 0.2:
//! - [`arch`]: kernels en ensamblador (multiplicación módulo 2⁶¹ − 1).
//! - [`modp`]: aritmética en 𝔽ₚ, p = 2⁶¹ − 1.
//! - [`fingerprint`]: huellas semánticas (evaluación doble: residuo + exacto).
//! - [`rng`]: generador pseudoaleatorio propio.
//! - [`selftest_fp`]: comprobación masiva del kernel y de las huellas.
//!
//! Fase 0.3:
//! - [`enumerate`]: enumerador paralelo por tamaño con equivalencia observacional.
//! - [`selftest_enum`]: validación cruzada del enumerador con el evaluador de la fase 0.2.
//!
//! Fase 0.4:
//! - [`bigint`]: enteros y racionales de precisión arbitraria, propios.
//! - [`exact`]: evaluador exacto sin límite de 128 bits.
//! - [`prove`]: demostración por el método C-finito y verificación exacta.
//! - [`mine`]: minería de identidades con embudo de filtros.
//!
//! Fase 0.5:
//! - [`ck`]: enlace con la biblioteca C de algoritmos clásicos (`kernels/c`).
//! - [`fit`]: fórmulas cerradas para las sucesiones que generan esos algoritmos.
//!
//! Fase 0.6:
//! - [`zk`]: enlace con los kernels Zig (fracciones continuas en f64 y f128).
//! - [`cf`]: fracciones continuas polinómicas para constantes, con verificador Fortran aparte.
//!
//! Fase 0.7:
//! - [`spark`]: validación cruzada contra la aritmética demostrada en Ada/SPARK (`verify/spark`).
//!
//! Fase 0.8:
//! - [`tensor`]: algoritmos de multiplicación de matrices (grafo de flips, Strassen).
//! - [`sortnet`]: redes de ordenación (búsqueda en haz con kernel Zig, principio 0-1).
//!
//! Fase 0.9:
//! - [`gp`]: búsqueda evolutiva (programación genética) con sumas de dos variables.
//!
//! Fase 1.0:
//! - [`autonomous`]: ejecución autónoma continua de todos los motores, con registro auditable.
//! - [`registry`]: registros de hallazgos en `discoveries/` (solo se añade, sin duplicados).

pub mod ada;
pub mod arch;
pub mod autonomous;
pub mod bluenoise;
pub mod progress;
pub mod bigint;
pub mod ball;
pub mod canon;
pub mod catalog;
pub mod cf;
pub mod ck;
pub mod enumerate;
pub mod eval;
pub mod exact;
pub mod expr;
pub mod fingerprint;
pub mod fit;
pub mod forms;
pub mod fortran;
pub mod gp;
pub mod checkpoint;
pub mod latex;
pub mod lift;
pub mod lift3;
pub mod bench;
pub mod mine;
pub mod modp;
pub mod parse;
pub mod powers;
pub mod prove;
pub mod rational;
pub mod registry;
pub mod rng;
pub mod selftest;
pub mod selftest_asm;
pub mod selftest_enum;
pub mod selftest_fp;
pub mod system;
pub mod sortnet;
pub mod spark;
pub mod tensor;
pub mod testgen;
pub mod towers;
pub mod zeil;
pub mod zk;
