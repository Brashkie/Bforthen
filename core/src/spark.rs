// SPDX-License-Identifier: GPL-3.0-or-later
//! Referencia Ada/SPARK (fase 0.7): validación cruzada del kernel ASM y de 𝔽ₚ.
//!
//! `verify/spark/src/bforthen-arith.ad[sb]` contiene la aritmética módulo p = 2⁶¹ − 1 con
//! contratos que `gnatprove` **demuestra** para toda entrada (`mulmod`: resultado =
//! a·b mod p, con enteros matemáticos de 128 bits). El ejecutable `bforthen-spark`
//! la sirve por un protocolo de texto, en un proceso aparte.
//!
//! Aquí se le envían millones de casos (aleatorios y límite) y se comparan sus respuestas con
//! el kernel ASM ([`crate::arch::mulmod61`]) y con [`crate::modp`]. Como la referencia está
//! demostrada, una discrepancia señala un error en el lado Rust/ASM.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::arch::mulmod61;
use crate::mine::parallel;
use crate::modp::{self, P};
use crate::rng::Rng;

/// Ruta del ejecutable de referencia compilado por `build.rs` (vacía si no hay GNAT).
pub fn reference_path() -> Option<&'static str> {
    let p = env!("BFORTHEN_SPARK");
    (!p.is_empty() && std::path::Path::new(p).exists()).then_some(p)
}

/// Envía las peticiones a la referencia, repartidas en `procs` procesos, y devuelve una
/// respuesta por petición, en orden.
pub fn query(reqs: &[String], procs: usize) -> Result<Vec<String>, String> {
    let exe = reference_path().ok_or("referencia SPARK no disponible (falta GNAT)")?;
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
                "la referencia respondió {} líneas de {}",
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
    /// Casos por operación: mulmod, add, sub, neg, reduce, pow, checked_mul, checked_add.
    pub cases: [u64; 8],
    pub mismatches: u64,
    pub failures: Vec<String>,
    pub elapsed: Duration,
}

pub const OPS: [&str; 8] = [
    "mulmod (ASM)",
    "addmod",
    "submod",
    "negmod",
    "reduce u64",
    "powmod",
    "producto i64 comprobado",
    "suma i64 comprobada",
];

/// Valores límite de 𝔽ₚ y de los enteros de 64 bits.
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

/// Caso esperado (texto de la petición y respuesta que da el lado Rust/ASM).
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
        _ => {
            let (a, b) = (i64v(rng), i64v(rng));
            (format!("D {a} {b}"), checked(a.checked_add(b)))
        }
    }
}

/// Compara `n` casos aleatorios (70 % mulmod) y todos los pares de valores límite de mulmod.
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
    for _ in 0..n {
        let op = if rng.below(10) < 7 {
            0
        } else {
            1 + rng.below(7) as usize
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
                "{}: SPARK = {}, Rust/ASM = {}",
                reqs[i], got[i], want[i]
            ));
        }
    }
    rep.elapsed = t0.elapsed();
    Ok(rep)
}
