// SPDX-License-Identifier: GPL-3.0-or-later
//! Checking and measuring the kernels of `kernels/asm/` against portable references.
//!
//! Each ASM kernel is compared with two independent implementations in Rust: the portable version
//! of the same algorithm ([`crate::arch::gcd_u64_ref`]) and Euclid's algorithm with divisions,
//! which shares nothing with the binary one.

use std::time::Instant;

use crate::arch;
use crate::rng::Rng;

/// Euclid with divisions: a reference independent of the binary algorithm.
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
    /// Nanoseconds per call: ASM, binary Rust, Euclid.
    pub ns: [f64; 3],
}

/// A test pair: a mix of uniform cases, with a large common factor, powers of 2, zeros and
/// extremes (the ones that exercise every branch of the kernel).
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
                    "gcd({a}, {b}): ASM {got}, Rust {port}, Euclid {want}"
                ));
            }
        }
    }
    // Measurement: the same pairs for the three versions.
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
