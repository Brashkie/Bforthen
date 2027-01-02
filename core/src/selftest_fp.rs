// SPDX-License-Identifier: GPL-3.0-or-later
//! Mass check of phase 0.2.
//!
//! 1. **ASM kernel:** `mulmod61` (ASM) = `mulmod_ref` (u128) on every pair of
//!    edge cases and on `count` random pairs.
//! 2. **Fingerprints against exact evaluation:** at each point, if the exact evaluation gives
//!    a value `q`, the fingerprint must give `q mod p` (and the same exact `q`); if it gives a
//!    mathematical error, the fingerprint must give `Undef`.
//! 3. **Fingerprints invariant under the canonical form:** `trace(e) = trace(canon(e))` at
//!    every point where both are known.

use std::time::{Duration, Instant};

use crate::canon::canon_checked;
use crate::eval::{Env, eval};
use crate::expr::Arena;
use crate::fingerprint::{Point, Space, fingerprint, trace, trace_full};
use crate::modp::{self, P};
use crate::rational::Q;
use crate::rng::Rng;
use crate::testgen::random_expr;

const MAX_EXAMPLES: usize = 5;

fn split<T: Send>(
    count: u64,
    seed: u64,
    threads: usize,
    f: impl Fn(u64, u64) -> T + Sync,
) -> Vec<T> {
    let threads = threads.max(1) as u64;
    std::thread::scope(|s| {
        let f = &f;
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                let c = count / threads + u64::from(t < count % threads);
                let sd = seed.wrapping_add(t.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                s.spawn(move || f(c, sd))
            })
            .collect();
        hs.into_iter()
            .map(|h| h.join().expect("a test thread failed"))
            .collect()
    })
}

// ---- 1. ASM kernel ---------------------------------------------------------------

#[derive(Default, Debug, Clone)]
pub struct MulmodReport {
    pub edge_pairs: u64,
    pub random_pairs: u64,
    pub mismatches: u64,
    pub examples: Vec<String>,
    pub elapsed: Duration,
}

/// Edge values: 0, 1, p−1, powers of 2 close to 2⁶¹, 2³², etc.
pub fn edge_values() -> Vec<u64> {
    let mut v = vec![
        0,
        1,
        2,
        3,
        P - 1,
        P - 2,
        P - 3,
        P / 2,
        P / 2 + 1,
        1 << 60,
        (1 << 60) - 1,
        (1 << 60) + 1,
    ];
    v.extend([
        1 << 32,
        (1 << 32) - 1,
        (1 << 32) + 1,
        1 << 31,
        u32::MAX as u64,
        0x0123_4567_89AB_CDEF & P,
    ]);
    v.extend([0x1555_5555_5555_5555, 0x0AAA_AAAA_AAAA_AAAA]);
    v
}

pub fn run_mulmod(count: u64, seed: u64, threads: usize) -> MulmodReport {
    let t0 = Instant::now();
    let mut rep = MulmodReport::default();
    let check = |a: u64, b: u64, rep: &mut MulmodReport| {
        let (x, y) = (modp::mul(a, b), modp::mulmod_ref(a, b));
        if x != y {
            rep.mismatches += 1;
            if rep.examples.len() < MAX_EXAMPLES {
                rep.examples
                    .push(format!("{a} · {b}: ASM = {x}, reference = {y}"));
            }
        }
    };
    let edges = edge_values();
    for &a in &edges {
        for &b in &edges {
            check(a, b, &mut rep);
            rep.edge_pairs += 1;
        }
    }
    let parts = split(count, seed, threads, |c, sd| {
        let mut rng = Rng::new(sd);
        let mut r = MulmodReport::default();
        for i in 0..c {
            // 1 in 8 pairs near the edges (p − small, powers of 2).
            let pick = |rng: &mut Rng| match rng.below(8) {
                0 => P - 1 - rng.below(1 << 16),
                1 => rng.below(1 << 16),
                _ => rng.below(P),
            };
            let (a, b) = if i % 8 == 0 {
                (pick(&mut rng), pick(&mut rng))
            } else {
                (rng.below(P), rng.below(P))
            };
            check(a, b, &mut r);
        }
        r.random_pairs = c;
        r
    });
    for p in parts {
        rep.random_pairs += p.random_pairs;
        rep.mismatches += p.mismatches;
        for e in p.examples {
            if rep.examples.len() < MAX_EXAMPLES {
                rep.examples.push(e);
            }
        }
    }
    rep.elapsed = t0.elapsed();
    rep
}

// ---- 2 and 3. fingerprints -----------------------------------------------------------

#[derive(Default, Debug, Clone)]
pub struct FpReport {
    pub exprs: u64,
    pub points: u64,
    pub exact_value: u64,
    pub exact_undef: u64,
    pub beyond_exact: u64,
    pub unknown: u64,
    pub value_fail: u64,
    pub canon_checked: u64,
    pub canon_fail: u64,
    pub examples: Vec<String>,
    pub elapsed: Duration,
    pub fp_per_sec: f64,
}

impl FpReport {
    pub fn failures(&self) -> u64 {
        self.value_fail + self.canon_fail
    }
}

pub fn run_fingerprints(count: u64, seed: u64, threads: usize) -> FpReport {
    let t0 = Instant::now();
    let parts = split(count, seed, threads, |c, sd| {
        let mut rng = Rng::new(sd);
        let mut r = FpReport::default();
        let mut a = Arena::new();
        let mut n = 0u8;
        let mut sp = Space::new(0, sd);
        let mut env = Env::new();
        for i in 0..c {
            if i % 4_000 == 0 {
                a = Arena::new();
                n = a.var_index("n").unwrap();
                sp = Space::new(n, sd ^ i);
            }
            let e = random_expr(&mut a, &mut rng, n, 5);
            r.exprs += 1;
            let fail = |r: &mut FpReport, msg: String, a: &Arena| {
                if r.examples.len() < MAX_EXAMPLES {
                    r.examples.push(format!("{msg}\n    e = {}", a.show(e)));
                }
            };
            // 2. against the exact evaluation
            let full = trace_full(&a, e, &sp);
            for (k, &nv) in sp.points.iter().enumerate() {
                env.set(n, Q::int(nv as i128));
                env.reset_budget();
                let ex = eval(&a, e, &mut env);
                r.points += 1;
                match (ex, full[k]) {
                    (_, Err(Point::Unknown)) => r.unknown += 1,
                    (Ok(q), Ok(d)) if Some(d.r) == modp::from_q(q) && d.exact == Some(q) => {
                        r.exact_value += 1
                    }
                    (Err(er), Err(Point::Undef)) if er.is_math() => r.exact_undef += 1,
                    (Err(er), _) if !er.is_math() => r.beyond_exact += 1,
                    (ex, got) => {
                        r.value_fail += 1;
                        fail(
                            &mut r,
                            format!("n = {nv}: exact {ex:?}, fingerprint {got:?}"),
                            &a,
                        );
                    }
                }
            }
            // 3. invariance under the canonical form
            let c = canon_checked(&mut a, e);
            if c.in_range {
                r.canon_checked += 1;
                let (te, tc) = (trace(&a, e, &sp), trace(&a, c.id, &sp));
                let bad = te
                    .iter()
                    .zip(&tc)
                    .position(|(x, y)| *x != Point::Unknown && *y != Point::Unknown && x != y);
                if let Some(k) = bad {
                    r.canon_fail += 1;
                    let msg = format!(
                        "canon changes the fingerprint at n = {}: {:?} → {:?}\n    canon = {}",
                        sp.points[k],
                        te[k],
                        tc[k],
                        a.show(c.id)
                    );
                    fail(&mut r, msg, &a);
                }
            }
        }
        r
    });
    let mut rep = FpReport::default();
    for p in parts {
        rep.exprs += p.exprs;
        rep.points += p.points;
        rep.exact_value += p.exact_value;
        rep.exact_undef += p.exact_undef;
        rep.beyond_exact += p.beyond_exact;
        rep.unknown += p.unknown;
        rep.value_fail += p.value_fail;
        rep.canon_checked += p.canon_checked;
        rep.canon_fail += p.canon_fail;
        for e in p.examples {
            if rep.examples.len() < MAX_EXAMPLES {
                rep.examples.push(e);
            }
        }
    }
    rep.elapsed = t0.elapsed();
    rep.fp_per_sec = throughput(count.min(400_000), seed, threads);
    rep
}

/// Fingerprints per second (only the fingerprint computation, no checks).
fn throughput(count: u64, seed: u64, threads: usize) -> f64 {
    // Each thread first generates its expressions and then times only the fingerprints.
    let parts = split(count, seed ^ 0xF00D, threads, |c, sd| {
        let mut rng = Rng::new(sd);
        let mut a = Arena::new();
        let n = a.var_index("n").unwrap();
        let sp = Space::new(n, sd);
        let ids: Vec<_> = (0..c)
            .map(|_| random_expr(&mut a, &mut rng, n, 5))
            .collect();
        let t = Instant::now();
        let acc = ids
            .iter()
            .fold(0u64, |h, &e| h ^ fingerprint(&a, e, &sp).hash);
        (std::hint::black_box(acc), t.elapsed())
    });
    let slowest = parts.iter().map(|p| p.1).max().unwrap_or_default();
    count as f64 / slowest.as_secs_f64().max(1e-9)
}
