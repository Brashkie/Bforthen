// SPDX-License-Identifier: GPL-3.0-or-later
//! Ada/SPARK reference (phase 0.7): cross-validation of the ASM kernel and of 𝔽ₚ.
//!
//! `verify/spark/src/bforthen-arith.ad[sb]` holds the arithmetic modulo p = 2⁶¹ − 1 with
//! contracts that `gnatprove` **proves** for every input (`mulmod`: result =
//! a·b mod p, with 128-bit mathematical integers). The executable `bforthen-spark`
//! serves it over a text protocol, in a separate process.
//!
//! Here it is sent millions of cases (random and edge ones) and its answers are compared with
//! the ASM kernel ([`crate::arch::mulmod61`]) and with [`crate::modp`]. Since the reference is
//! proved, a mismatch points to an error on the Rust/ASM side.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::arch::mulmod61;
use crate::mine::parallel;
use crate::modp::{self, P};
use crate::rng::Rng;

/// Path of the reference executable built by `build.rs` (empty if there is no GNAT).
pub fn reference_path() -> Option<&'static str> {
    let p = env!("BFORTHEN_SPARK");
    (!p.is_empty() && std::path::Path::new(p).exists()).then_some(p)
}

/// Sends the requests to the reference, spread over `procs` processes, and returns one
/// answer per request, in order.
pub fn query(reqs: &[String], procs: usize) -> Result<Vec<String>, String> {
    let exe = reference_path().ok_or("SPARK reference not available (GNAT missing)")?;
    query_exe(exe, reqs, procs)
}

/// Like [`query`], with any executable that answers one line per request.
pub fn query_exe(exe: &str, reqs: &[String], procs: usize) -> Result<Vec<String>, String> {
    let procs = procs.clamp(1, 32).min(reqs.len().max(1));
    let chunk = reqs.len().div_ceil(procs);
    let parts: Vec<Result<Vec<String>, String>> = parallel(procs, procs, |i| {
        let slice = &reqs[(i * chunk).min(reqs.len())..((i + 1) * chunk).min(reqs.len())];
        if slice.is_empty() {
            return Ok(vec![]);
        }
        let mut child = Command::new(exe)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut input = String::with_capacity(slice.len() * 44);
        for r in slice {
            input.push_str(r);
            input.push('\n');
        }
        let mut stdin = child.stdin.take().ok_or("stdin")?;
        let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
        let out: Vec<String> = BufReader::new(child.stdout.take().ok_or("stdout")?)
            .lines()
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        let _ = writer.join();
        let _ = child.wait();
        if out.len() != slice.len() {
            return Err(format!(
                "the reference answered {} lines out of {}",
                out.len(),
                slice.len()
            ));
        }
        Ok(out)
    });
    let mut all = Vec::with_capacity(reqs.len());
    for p in parts {
        all.extend(p?);
    }
    Ok(all)
}

#[derive(Debug, Default)]
pub struct CrossReport {
    /// Cases per operation: mulmod, add, sub, neg, reduce, pow, checked_mul, checked_add and
    /// factors of the flip graph (Zig), factors modulo 2 (Zig) and transpose of the symmetric
    /// search (Zig).
    pub cases: [u64; 11],
    pub mismatches: u64,
    pub failures: Vec<String>,
    pub elapsed: Duration,
}

pub const OPS: [&str; 11] = [
    "mulmod (ASM)",
    "addmod",
    "submod",
    "negmod",
    "reduce u64",
    "powmod",
    "checked i64 product",
    "checked i64 sum",
    "±1 factors of flips (Zig)",
    "mod 2 factors of flips (Zig)",
    "symmetric transpose (Zig)",
];

/// Edge values of 𝔽ₚ and of 64-bit integers.
fn edge_residues() -> Vec<u64> {
    let mut v = vec![0, 1, 2, 3, P - 1, P - 2, P - 3, P / 2, P / 2 + 1];
    for k in [31, 32, 33, 59, 60] {
        v.push(1 << k);
        v.push((1 << k) - 1);
    }
    v.sort();
    v.dedup();
    v
}

/// Expected case (text of the request and answer given by the Rust/ASM side).
fn case(op: usize, rng: &mut Rng, edges: &[u64]) -> (String, String) {
    let res = |rng: &mut Rng| -> u64 {
        match rng.below(8) {
            0 => edges[rng.below(edges.len() as u64) as usize],
            1 => P - 1 - rng.below(1 << 20),
            _ => rng.below(P),
        }
    };
    let i64v = |rng: &mut Rng| -> i64 {
        let x = rng.next_u64() as i64;
        match rng.below(4) {
            0 => x >> rng.below(64),
            1 => {
                [i64::MIN, i64::MAX, 0, -1, 1, 3_037_000_499, -3_037_000_500][rng.below(7) as usize]
            }
            _ => x >> 32,
        }
    };
    let checked = |r: Option<i64>| r.map_or("0".to_string(), |v| format!("1 {v}"));
    match op {
        0 => {
            let (a, b) = (res(rng), res(rng));
            (format!("M {a} {b}"), mulmod61(a, b).to_string())
        }
        1 => {
            let (a, b) = (res(rng), res(rng));
            (format!("A {a} {b}"), modp::add(a, b).to_string())
        }
        2 => {
            let (a, b) = (res(rng), res(rng));
            (format!("S {a} {b}"), modp::sub(a, b).to_string())
        }
        3 => {
            let a = res(rng);
            (format!("N {a}"), modp::neg(a).to_string())
        }
        4 => {
            let x = rng.next_u64();
            (format!("R {x}"), (x % P).to_string())
        }
        5 => {
            let b = res(rng);
            let e = if rng.below(2) == 0 {
                rng.below(64)
            } else {
                rng.next_u64()
            };
            (format!("P {b} {e}"), modp::pow(b, e as u128).to_string())
        }
        6 => {
            let (a, b) = (i64v(rng), i64v(rng));
            (format!("X {a} {b}"), checked(a.checked_mul(b)))
        }
        7 => {
            let (a, b) = (i64v(rng), i64v(rng));
            (format!("D {a} {b}"), checked(a.checked_add(b)))
        }
        8 => factor_pair(rng),
        9 => gf2_pair(rng),
        _ => {
            let n = 1 + rng.below(5) as u32;
            transpose_case(rng.next_u64() as u32 >> rng.below(32), n)
        }
    }
}

/// Random factor of `len` coefficients in {−1, 0, 1}: (+1 mask, −1 mask).
fn rand_factor(rng: &mut Rng, len: u32) -> (u32, u32) {
    let (mut p, mut n) = (0u32, 0u32);
    for i in 0..len {
        match rng.below(3) {
            0 => p |= 1 << i,
            1 => n |= 1 << i,
            _ => {}
        }
    }
    (p, n)
}

/// Request `F` and expected answer of the Zig kernel.
fn factor_case(x: (u32, u32), y: (u32, u32), lambda: i32) -> (String, String) {
    let want = match crate::zk::factor_ops(x, y, lambda) {
        Some((s, Some((p, n)))) => format!("{s} 1 {p} {n}"),
        Some((s, None)) => format!("{s} 0"),
        None => "ERR".to_string(),
    };
    (format!("F {} {} {} {} {lambda}", x.0, x.1, y.0, y.1), want)
}

/// Pair of factors related as in the search: equal, opposite, almost equal or
/// independent (the cases that exercise each branch of `sign` and `combine`).
fn factor_pair(rng: &mut Rng) -> (String, String) {
    let len = 1 + rng.below(32) as u32;
    let x = rand_factor(rng, len);
    let y = match rng.below(4) {
        0 => x,
        1 => (x.1, x.0),
        2 => {
            // one different coefficient
            let i = rng.below(len as u64) as u32;
            let (mut p, mut n) = (x.0 & !(1 << i), x.1 & !(1 << i));
            match rng.below(3) {
                0 => p |= 1 << i,
                1 => n |= 1 << i,
                _ => {}
            }
            (p, n)
        }
        _ => rand_factor(rng, len),
    };
    factor_case(x, y, if rng.below(2) == 0 { 1 } else { -1 })
}

/// Request `G` and expected answer of the Zig kernel modulo 2.
fn gf2_case(x: u32, y: u32) -> (String, String) {
    let (s, sum) = crate::zk::factor_ops_gf2(x, y);
    (format!("G {x} {y}"), format!("{s} {sum}"))
}

/// Request `T` and expected answer (transpose of the Zig kernel).
fn transpose_case(x: u32, n: u32) -> (String, String) {
    let t = crate::zk::transpose(x, n).expect("n in 1..5");
    (format!("T {x} {n}"), t.to_string())
}

/// Pair modulo 2: equal, one different bit or independent.
fn gf2_pair(rng: &mut Rng) -> (String, String) {
    let x = rng.next_u64() as u32 >> rng.below(32);
    let y = match rng.below(3) {
        0 => x,
        1 => x ^ (1 << rng.below(32)),
        _ => rng.next_u64() as u32,
    };
    gf2_case(x, y)
}

/// Every pair of factors with 3 coefficients, with λ = ±1 (27 · 27 · 2 cases).
fn factor_exhaustive() -> Vec<(String, String)> {
    let all: Vec<(u32, u32)> = (0..27u32)
        .map(|mut v| {
            let (mut p, mut n) = (0, 0);
            for i in 0..3 {
                match v % 3 {
                    1 => p |= 1 << i,
                    2 => n |= 1 << i,
                    _ => {}
                }
                v /= 3;
            }
            (p, n)
        })
        .collect();
    let mut out = Vec::new();
    for &x in &all {
        for &y in &all {
            for l in [1, -1] {
                out.push(factor_case(x, y, l));
            }
        }
    }
    out
}

/// Compares `n` random cases (70 % mulmod), every pair of mulmod edge values and
/// every pair of flip factors with 3 coefficients.
pub fn cross_check(n: usize, seed: u64, procs: usize) -> Result<CrossReport, String> {
    let t0 = Instant::now();
    let edges = edge_residues();
    let mut rng = Rng::new(seed);
    let mut reqs = Vec::with_capacity(n + edges.len() * edges.len());
    let mut want = Vec::with_capacity(reqs.capacity());
    let mut ops = Vec::with_capacity(reqs.capacity());
    for &a in &edges {
        for &b in &edges {
            reqs.push(format!("M {a} {b}"));
            want.push(mulmod61(a, b).to_string());
            ops.push(0);
        }
    }
    for (q, w) in factor_exhaustive() {
        reqs.push(q);
        want.push(w);
        ops.push(8);
    }
    // modulo 2: every pair of 4-bit masks (16 · 16)
    for x in 0..16 {
        for y in 0..16 {
            let (q, w) = gf2_case(x, y);
            reqs.push(q);
            want.push(w);
            ops.push(9);
        }
    }
    // transpose: every 1×1 … 4×4 matrix (2 + 16 + 512 + 65 536 masks)
    for n in 1..=4u32 {
        for x in 0..1u32 << (n * n) {
            let (q, w) = transpose_case(x, n);
            reqs.push(q);
            want.push(w);
            ops.push(10);
        }
    }
    for _ in 0..n {
        let op = if rng.below(10) < 7 {
            0
        } else {
            1 + rng.below(10) as usize
        };
        let (q, w) = case(op, &mut rng, &edges);
        reqs.push(q);
        want.push(w);
        ops.push(op);
    }
    let got = query(&reqs, procs)?;
    let mut rep = CrossReport::default();
    for i in 0..reqs.len() {
        rep.cases[ops[i]] += 1;
        if got[i] != want[i] {
            rep.mismatches += 1;
        }
        if got[i] != want[i] && rep.failures.len() < 20 {
            rep.failures.push(format!(
                "{}: SPARK = {}, kernel (ASM/Rust/Zig) = {}",
                reqs[i], got[i], want[i]
            ));
        }
    }
    rep.elapsed = t0.elapsed();
    Ok(rep)
}
