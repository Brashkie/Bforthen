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
    query_exe(exe, reqs, procs)
}

/// Como [`query`], con cualquier ejecutable que responda una línea por petición.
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
    /// Casos por operación: mulmod, add, sub, neg, reduce, pow, checked_mul, checked_add y
    /// factores del grafo de flips (Zig), factores módulo 2 (Zig) y traspuesta de la búsqueda
    /// simétrica (Zig).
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
    "producto i64 comprobado",
    "suma i64 comprobada",
    "factores ±1 de flips (Zig)",
    "factores mod 2 de flips (Zig)",
    "traspuesta simétrica (Zig)",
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

/// Factor aleatorio de `len` coeficientes en {−1, 0, 1}: (máscara +1, máscara −1).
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

/// Petición `F` y respuesta esperada del kernel Zig.
fn factor_case(x: (u32, u32), y: (u32, u32), lambda: i32) -> (String, String) {
    let want = match crate::zk::factor_ops(x, y, lambda) {
        Some((s, Some((p, n)))) => format!("{s} 1 {p} {n}"),
        Some((s, None)) => format!("{s} 0"),
        None => "ERR".to_string(),
    };
    (format!("F {} {} {} {} {lambda}", x.0, x.1, y.0, y.1), want)
}

/// Pareja de factores relacionados como en la búsqueda: iguales, opuestos, casi iguales o
/// independientes (los casos que ejercitan cada rama de `sign` y `combine`).
fn factor_pair(rng: &mut Rng) -> (String, String) {
    let len = 1 + rng.below(32) as u32;
    let x = rand_factor(rng, len);
    let y = match rng.below(4) {
        0 => x,
        1 => (x.1, x.0),
        2 => {
            // un coeficiente distinto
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

/// Petición `G` y respuesta esperada del kernel Zig módulo 2.
fn gf2_case(x: u32, y: u32) -> (String, String) {
    let (s, sum) = crate::zk::factor_ops_gf2(x, y);
    (format!("G {x} {y}"), format!("{s} {sum}"))
}

/// Petición `T` y respuesta esperada (traspuesta del kernel Zig).
fn transpose_case(x: u32, n: u32) -> (String, String) {
    let t = crate::zk::transpose(x, n).expect("n en 1..5");
    (format!("T {x} {n}"), t.to_string())
}

/// Pareja módulo 2: iguales, un bit distinto o independientes.
fn gf2_pair(rng: &mut Rng) -> (String, String) {
    let x = rng.next_u64() as u32 >> rng.below(32);
    let y = match rng.below(3) {
        0 => x,
        1 => x ^ (1 << rng.below(32)),
        _ => rng.next_u64() as u32,
    };
    gf2_case(x, y)
}

/// Todas las parejas de factores de 3 coeficientes, con λ = ±1 (27 · 27 · 2 casos).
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
/// Compara `n` casos aleatorios (70 % mulmod), todos los pares de valores límite de mulmod y
/// todas las parejas de factores de flips de 3 coeficientes.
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
    // módulo 2: todas las parejas de máscaras de 4 bits (16 · 16)
    for x in 0..16 {
        for y in 0..16 {
            let (q, w) = gf2_case(x, y);
            reqs.push(q);
            want.push(w);
            ops.push(9);
        }
    }
    // traspuesta: todas las matrices 1×1 … 4×4 (2 + 16 + 512 + 65 536 máscaras)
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
