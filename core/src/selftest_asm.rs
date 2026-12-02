// SPDX-License-Identifier: GPL-3.0-or-later
//! Comprobación y medición de los kernels de `kernels/asm/` contra referencias portables.
//!
//! Cada kernel ASM se compara con dos implementaciones independientes en Rust: la versión
//! portable del mismo algoritmo ([`crate::arch::gcd_u64_ref`]) y el algoritmo de Euclides
//! con divisiones, que no comparte nada con el binario.

use std::time::Instant;

use crate::arch;
use crate::rng::Rng;

/// Euclides con divisiones: referencia independiente del algoritmo binario.
pub fn gcd_euclid(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[derive(Debug, Default)]
pub struct AsmReport {
    pub cases: u64,
    pub mismatches: u64,
    pub failures: Vec<String>,
    /// Nanosegundos por llamada: ASM, Rust binario, Euclides.
    pub ns: [f64; 3],
}

/// Par de prueba: mezcla de casos uniformes, con factor común grande, potencias de 2,
/// ceros y extremos (los que ejercitan cada rama del kernel).
fn case(rng: &mut Rng, i: u64) -> (u64, u64) {
    match i % 6 {
        0 => (rng.next_u64(), rng.next_u64()),
        1 => {
            let g = rng.next_u64() >> (rng.below(64) as u32);
            let (x, y) = (rng.next_u64() >> 40, rng.next_u64() >> 40);
            (g.wrapping_mul(x), g.wrapping_mul(y))
        }
        2 => {
            let s = rng.below(64) as u32;
            (rng.next_u64() << s, rng.next_u64() << rng.below(64) as u32)
        }
        3 => (rng.next_u64() >> rng.below(64) as u32, rng.below(4)),
        4 => (u64::MAX - rng.below(3), rng.next_u64() | 1),
        _ => (rng.below(1000), rng.below(1000)),
    }
}

pub fn check(cases: u64, seed: u64) -> AsmReport {
    let mut r = AsmReport::default();
    let mut rng = Rng::new(seed);
    for i in 0..cases {
        let (a, b) = case(&mut rng, i);
        let want = gcd_euclid(a, b);
        let got = arch::gcd_u64(a, b);
        let port = arch::gcd_u64_ref(a, b);
        r.cases += 1;
        if got != want || port != want {
            r.mismatches += 1;
            if r.failures.len() < 5 {
                r.failures.push(format!(
                    "gcd({a}, {b}): ASM {got}, Rust {port}, Euclides {want}"
                ));
            }
        }
    }
    // Medición: los mismos pares para las tres versiones.
    let mut rng = Rng::new(seed ^ 0xA5A5);
    let pairs: Vec<(u64, u64)> = (0..200_000).map(|i| case(&mut rng, i)).collect();
    let fs: [fn(u64, u64) -> u64; 3] = [arch::gcd_u64, arch::gcd_u64_ref, gcd_euclid];
    for (k, f) in fs.iter().enumerate() {
        let t = Instant::now();
        let mut acc = 0u64;
        for _ in 0..5 {
            for &(a, b) in &pairs {
                acc = acc.wrapping_add(std::hint::black_box(f)(a, b));
            }
        }
        std::hint::black_box(acc);
        r.ns[k] = t.elapsed().as_nanos() as f64 / (5 * pairs.len()) as f64;
    }
    r
}
