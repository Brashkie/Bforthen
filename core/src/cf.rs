// SPDX-License-Identifier: GPL-3.0-or-later
//! Fracciones continuas polinómicas para constantes (fase 0.6), al estilo de la
//! *Ramanujan Machine*.
//!
//! Una fracción `x = a(0) + b(1)/(a(1) + b(2)/(a(2) + …))`, con a(n), b(n) polinomios de
//! coeficientes enteros, se **identifica** si su valor coincide con una transformación de
//! Möbius `(p + q·c)/(r + s·c)` de una constante c ∈ {e, π, ζ(2), ζ(3), ln 2}, con enteros
//! pequeños y `ps − qr ≠ 0`.
//!
//! 1. **Búsqueda** (Zig, f64): se evalúa cada fracción de una familia con aceleración de
//!    convergencia y se busca su valor en una tabla ordenada de transformaciones.
//! 2. **Confirmación** (Zig, f128): ~34 cifras, con las constantes calculadas en Zig.
//! 3. **Verificación independiente** (Fortran, real(16), otro proceso): mismas cifras con
//!    constantes calculadas por fórmulas distintas.
//!
//! Ninguna cantidad de cifras demuestra una identidad de constantes: el estado máximo es
//! `CONJETURA (P cifras)`, con P el mínimo de las dos implementaciones.

use std::collections::HashSet;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::eval::{Env, eval};
use crate::expr::Arena;
use crate::mine::parallel;
use crate::parse::parse;
use crate::rational::Q;
use crate::zk::{self, Fast};

/// Cifras mínimas (en ambas implementaciones) para una CONJETURA.
pub const MIN_DIGITS: f64 = 20.0;
/// Por debajo de estas cifras en f128, la coincidencia en f64 fue casual: DESCARTADO.
pub const REFUTE_DIGITS: f64 = 12.0;
/// Cota de |p|, |q|, |r|, |s| en la tabla de transformaciones de la búsqueda.
pub const MOBIUS_BOUND: i64 = 6;

// ---- fracciones y polinomios ---------------------------------------------------------------

/// Fracción continua polinómica; coeficientes en orden ascendente (c₀ + c₁n + …).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Cf {
    pub a: Vec<i64>,
    pub b: Vec<i64>,
}

fn trim(mut c: Vec<i64>) -> Vec<i64> {
    while c.len() > 1 && c.last() == Some(&0) {
        c.pop();
    }
    if c.is_empty() {
        c.push(0);
    }
    c
}

fn poly_at(c: &[i64], n: i64) -> i128 {
    c.iter()
        .rev()
        .fold(0i128, |acc, &x| acc * n as i128 + x as i128)
}

/// Coeficientes de f(n − 1) a partir de los de f(n).
fn shift_back(c: &[i64]) -> Vec<i64> {
    let mut out = vec![0i64; c.len()];
    for (k, &ck) in c.iter().enumerate() {
        // ck · (n − 1)^k = ck · Σ_j C(k, j) n^j (−1)^(k−j)
        let mut binom = 1i64;
        for (j, slot) in out.iter_mut().enumerate().take(k + 1) {
            let sign = if (k - j) % 2 == 0 { 1 } else { -1 };
            *slot += ck * binom * sign;
            binom = binom * (k - j) as i64 / (j + 1) as i64;
        }
    }
    out
}

impl Cf {
    pub fn new(a: Vec<i64>, b: Vec<i64>) -> Cf {
        Cf {
            a: trim(a),
            b: trim(b),
        }
    }
    /// La fracción que empieza un paso antes: a(n − 1), b(n − 1). Si `self` es la cola de
    /// otra fracción encontrada, es una variante desplazada de ella.
    pub fn shifted_back(&self) -> Cf {
        Cf::new(shift_back(&self.a), shift_back(&self.b))
    }
    pub fn degree(&self) -> (usize, usize) {
        (self.a.len() - 1, self.b.len() - 1)
    }
}

/// Polinomio en notación legible: `34n³ + 51n² + 27n + 5`.
pub fn show_poly(c: &[i64]) -> String {
    const SUP: [&str; 10] = ["", "", "²", "³", "⁴", "⁵", "⁶", "⁷", "⁸", "⁹"];
    let mut s = String::new();
    for (k, &x) in c.iter().enumerate().rev() {
        if x == 0 {
            continue;
        }
        let mag = x.unsigned_abs();
        if s.is_empty() {
            if x < 0 {
                s.push('−');
            }
        } else {
            s.push_str(if x < 0 { " − " } else { " + " });
        }
        if mag != 1 || k == 0 {
            s.push_str(&mag.to_string());
        }
        if k >= 1 {
            s.push('n');
            s.push_str(SUP.get(k).copied().unwrap_or("^?"));
        }
    }
    if s.is_empty() { "0".into() } else { s }
}

/// Coeficientes enteros de un polinomio escrito como expresión en `n` (grado ≤ 10).
pub fn poly_coeffs(text: &str) -> Result<Vec<i64>, String> {
    const PTS: usize = 14;
    let mut a = Arena::new();
    let v = a.var_index("n").ok_or("variables")?;
    let e = parse(&mut a, text)?;
    let mut vals = Vec::with_capacity(PTS);
    for n in 0..PTS {
        let mut env = Env::new();
        env.set(v, Q::int(n as i128));
        vals.push(eval(&a, e, &mut env).map_err(|x| format!("{text} en n = {n}: {x:?}"))?);
    }
    // diferencias finitas: Δᵏf(0)
    let mut diffs = Vec::with_capacity(PTS);
    let mut row = vals;
    while !row.is_empty() {
        diffs.push(row[0]);
        row = row
            .windows(2)
            .map(|w| w[1].sub(w[0]))
            .collect::<Result<_, _>>()
            .map_err(|e| format!("{e:?}"))?;
    }
    let deg = diffs.iter().rposition(|d| *d != Q::ZERO).unwrap_or(0);
    if deg > 10 {
        return Err(format!("«{text}» no es un polinomio de grado ≤ 10"));
    }
    // f(n) = Σ Δᵏf(0) · C(n, k); C(n, k) = n(n−1)…(n−k+1)/k!
    let err = |e| format!("{e:?}");
    let mut coef = vec![Q::ZERO; deg + 1];
    let mut falling = vec![Q::ONE]; // coeficientes de n(n−1)…(n−k+1)
    let mut kfact = Q::ONE;
    for (k, d) in diffs.iter().enumerate().take(deg + 1) {
        if k > 0 {
            kfact = kfact.mul(Q::int(k as i128)).map_err(err)?;
            let mut next = vec![Q::ZERO; falling.len() + 1];
            for (j, &f) in falling.iter().enumerate() {
                next[j + 1] = next[j + 1].add(f).map_err(err)?;
                next[j] = next[j]
                    .sub(f.mul(Q::int(k as i128 - 1)).map_err(err)?)
                    .map_err(err)?;
            }
            falling = next;
        }
        let w = d.div(kfact).map_err(err)?;
        for (j, &f) in falling.iter().enumerate() {
            coef[j] = coef[j].add(w.mul(f).map_err(err)?).map_err(err)?;
        }
    }
    coef.iter()
        .map(|q| {
            q.to_int()
                .and_then(|x| i64::try_from(x).ok())
                .ok_or_else(|| format!("«{text}» no tiene coeficientes enteros"))
        })
        .collect::<Result<Vec<_>, _>>()
        .map(trim)
}

// ---- constantes y transformaciones de Möbius -----------------------------------------------

#[derive(Clone, Debug)]
pub struct Constant {
    pub id: i32,
    /// Nombre en el protocolo (`e`, `pi`, `zeta2`, `zeta3`, `ln2`).
    pub name: String,
    pub symbol: String,
    pub value: f64,
}

pub fn constants() -> Vec<Constant> {
    zk::constants()
        .into_iter()
        .map(|(id, name, value)| {
            let symbol = match name.as_str() {
                "pi" => "π",
                "zeta2" => "ζ(2)",
                "zeta3" => "ζ(3)",
                "ln2" => "ln 2",
                other => other,
            }
            .to_string();
            Constant {
                id,
                name,
                symbol,
                value,
            }
        })
        .collect()
}

/// `(p + q·c) / (r + s·c)`, con `ps − qr ≠ 0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Mobius {
    pub p: i64,
    pub q: i64,
    pub r: i64,
    pub s: i64,
}

fn lin(a: i64, b: i64, c: &str) -> String {
    let term = |m: u64| {
        if m == 1 {
            c.to_string()
        } else {
            format!("{m}{c}")
        }
    };
    let num = |x: i64| {
        if x < 0 {
            format!("−{}", x.unsigned_abs())
        } else {
            x.to_string()
        }
    };
    let bm = b.unsigned_abs();
    match (a, b) {
        (_, 0) => num(a),
        (0, b) if b < 0 => format!("−{}", term(bm)),
        (0, _) => term(bm),
        (a, b) if a < 0 && b > 0 => format!("{} − {}", term(bm), a.unsigned_abs()),
        (_, b) if b < 0 => format!("{} − {}", num(a), term(bm)),
        _ => format!("{} + {}", num(a), term(bm)),
    }
}

impl Mobius {
    pub fn as_array(&self) -> [i64; 4] {
        [self.p, self.q, self.r, self.s]
    }
    fn height(&self) -> (i64, i64) {
        let m = [self.p, self.q, self.r, self.s].map(i64::abs);
        (*m.iter().max().unwrap(), m.iter().sum())
    }
    pub fn show(&self, c: &str) -> String {
        let num = lin(self.p, self.q, c);
        let den = lin(self.r, self.s, c);
        let wrap = |x: String| {
            if x.contains(' ') { format!("({x})") } else { x }
        };
        if den == "1" {
            num
        } else {
            format!("{}/{}", wrap(num), wrap(den))
        }
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// Tabla ordenada de valores `(p + q·c)/(r + s·c)` de todas las constantes.
pub struct Table {
    entries: Vec<(f64, u8, Mobius)>,
}

impl Table {
    pub fn new(consts: &[Constant], bound: i64) -> Table {
        let mut entries = Vec::new();
        let range = -bound..=bound;
        for (ci, c) in consts.iter().enumerate() {
            for p in range.clone() {
                for q in range.clone() {
                    for r in range.clone() {
                        for s in range.clone() {
                            if p * s - q * r == 0 {
                                continue;
                            }
                            // forma normal: mcd 1 y denominador con signo positivo
                            if gcd(gcd(p, q), gcd(r, s)) != 1 || s < 0 || (s == 0 && r < 0) {
                                continue;
                            }
                            let den = r as f64 + s as f64 * c.value;
                            if den.abs() < 1e-6 {
                                continue;
                            }
                            let v = (p as f64 + q as f64 * c.value) / den;
                            entries.push((v, ci as u8, Mobius { p, q, r, s }));
                        }
                    }
                }
            }
        }
        entries.sort_by(|x, y| x.0.total_cmp(&y.0));
        Table { entries }
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    /// La transformación más sencilla cuyo valor está a menos de `rel` (relativo) de `x`.
    pub fn lookup(&self, x: f64, rel: f64) -> Option<(usize, Mobius)> {
        let tol = rel * x.abs().max(1.0);
        let lo = self.entries.partition_point(|e| e.0 < x - tol);
        self.entries[lo..]
            .iter()
            .take_while(|e| e.0 <= x + tol)
            .min_by_key(|e| e.2.height())
            .map(|e| (e.1 as usize, e.2))
    }
}

// ---- familias de búsqueda -------------------------------------------------------------------

pub struct Family {
    pub name: &'static str,
    pub desc: String,
    pub members: Vec<Cf>,
}

/// No es múltiplo de otra: (c·a, c²·b) da c·x, una variante trivial.
fn primitive(cf: &Cf) -> bool {
    let ga = cf.a.iter().fold(0, |g, &x| gcd(g, x));
    let gb = cf.b.iter().fold(0, |g, &x| gcd(g, x));
    !(2..=ga.max(1)).any(|c| ga % c == 0 && gb % (c * c) == 0)
}

/// b(n) ≠ 0 para n ≥ 1 (si no, la fracción termina y su valor es racional).
fn never_terminates(cf: &Cf) -> bool {
    // las raíces enteras dividen al término independiente (o son 0)
    let bound = cf.b.iter().map(|x| x.abs()).max().unwrap_or(0) + 1;
    (1..=bound).all(|n| poly_at(&cf.b, n) != 0)
}

pub fn families(k: i64) -> Vec<Family> {
    let mut out = Vec::new();

    // 1. a lineal, b cuadrático, coeficientes en [−k, k]
    let mut m = Vec::new();
    for a1 in 0..=k {
        for a0 in -k..=k {
            if a1 == 0 && a0 <= 0 {
                continue; // signo normalizado: x(−a, b) = −x(a, b)
            }
            for b2 in -k..=k {
                for b1 in -k..=k {
                    for b0 in -k..=k {
                        if a1 == 0 && b2 == 0 && b1 == 0 {
                            continue; // a y b constantes: irracional cuadrático
                        }
                        let cf = Cf::new(vec![a0, a1], vec![b0, b1, b2]);
                        if cf.b == [0] || !primitive(&cf) || !never_terminates(&cf) {
                            continue;
                        }
                        m.push(cf);
                    }
                }
            }
        }
    }
    out.push(Family {
        name: "lineal-cuadratica",
        desc: format!("a(n) = a₁n + a₀, b(n) = b₂n² + b₁n + b₀, coeficientes en [−{k}, {k}]"),
        members: m,
    });

    // 2. estructura de Apéry para ζ(3): a(n) = (2n+1)(c₁n² + c₁n + c₂), b(n) = c₃n⁶
    let mut m = Vec::new();
    for c1 in 1..=40 {
        for c2 in 1..=20 {
            for c3 in -8..=8 {
                if c3 == 0 {
                    continue;
                }
                let a = vec![c2, c1 + 2 * c2, 3 * c1, 2 * c1];
                let cf = Cf::new(a, vec![0, 0, 0, 0, 0, 0, c3]);
                if primitive(&cf) {
                    m.push(cf);
                }
            }
        }
    }
    out.push(Family {
        name: "apery-cubica",
        desc: "a(n) = (2n+1)(c₁n² + c₁n + c₂), b(n) = c₃n⁶; c₁ ≤ 40, c₂ ≤ 20, |c₃| ≤ 8".into(),
        members: m,
    });

    // 3. estructura de Apéry para ζ(2): a(n) = c₁n² + c₁n + c₂, b(n) = c₃n⁴
    let mut m = Vec::new();
    for c1 in 1..=40 {
        for c2 in 1..=20 {
            for c3 in -8..=8 {
                if c3 == 0 {
                    continue;
                }
                let cf = Cf::new(vec![c2, c1, c1], vec![0, 0, 0, 0, c3]);
                if primitive(&cf) {
                    m.push(cf);
                }
            }
        }
    }
    out.push(Family {
        name: "apery-cuadratica",
        desc: "a(n) = c₁n² + c₁n + c₂, b(n) = c₃n⁴; c₁ ≤ 40, c₂ ≤ 20, |c₃| ≤ 8".into(),
        members: m,
    });
    out
}

// ---- conocidas ------------------------------------------------------------------------------

/// Fracciones clásicas (biblioteca local de conocidas).
pub const KNOWN: [(&str, &[i64], &[i64]); 4] = [
    ("Euler: 1/(e − 2)", &[1, 1], &[0, 1]),
    ("Brouncker: 1 + 4/π", &[2], &[1, -4, 4]),
    ("Apéry: 6/ζ(3)", &[5, 27, 51, 34], &[0, 0, 0, 0, 0, 0, -1]),
    ("Apéry: 5/ζ(2)", &[3, 11, 11], &[0, 0, 0, 0, 1]),
];

/// ¿Es una fracción clásica o una de sus colas (desplazada hasta 8 pasos)?
pub fn known(cf: &Cf) -> Option<&'static str> {
    let mut c = cf.clone();
    for _ in 0..=8 {
        if let Some(k) = KNOWN.iter().find(|k| c.a == k.1 && c.b == k.2) {
            return Some(k.0);
        }
        c = c.shifted_back();
    }
    None
}

// ---- verificador Fortran ------------------------------------------------------------------

/// Ruta del verificador Fortran compilado por `build.rs` (vacía si no hay gfortran).
pub fn fortran_path() -> Option<&'static str> {
    let p = env!("BFORTHEN_CFVERIFY");
    (!p.is_empty() && std::path::Path::new(p).exists()).then_some(p)
}

/// Pide al verificador Fortran las cifras de coincidencia de cada petición, repartidas en
/// varios procesos. `None` si el verificador no está disponible o no respondió.
pub fn fortran_verify(reqs: &[(Cf, String, Mobius)], threads: usize) -> Vec<Option<f64>> {
    let Some(exe) = fortran_path() else {
        return vec![None; reqs.len()];
    };
    let line = |(cf, c, m): &(Cf, String, Mobius)| {
        let j = |v: &[i64]| v.iter().map(i64::to_string).collect::<Vec<_>>().join(" ");
        format!(
            "CF {} {} {} {} {c} {} {} {} {}\n",
            cf.a.len(),
            j(&cf.a),
            cf.b.len(),
            j(&cf.b),
            m.p,
            m.q,
            m.r,
            m.s
        )
    };
    let procs = threads.clamp(1, 16).min(reqs.len().max(1));
    let chunk = reqs.len().div_ceil(procs);
    let parts: Vec<Vec<Option<f64>>> = parallel(procs, procs, |i| {
        let slice = &reqs[(i * chunk).min(reqs.len())..((i + 1) * chunk).min(reqs.len())];
        if slice.is_empty() {
            return vec![];
        }
        let run = || -> Option<Vec<Option<f64>>> {
            let mut child = Command::new(exe)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .ok()?;
            let input: String = slice.iter().map(line).collect();
            let mut stdin = child.stdin.take()?;
            // escritura en otro hilo: así no se bloquea si la salida llena su tubería
            let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
            let out = BufReader::new(child.stdout.take()?);
            let res: Vec<Option<f64>> = out
                .lines()
                .map(|l| {
                    let l = l.ok()?;
                    let mut it = l.split_whitespace();
                    match it.next() {
                        Some("OK") => it.next()?.parse().ok(),
                        _ => Some(0.0),
                    }
                })
                .collect();
            let _ = writer.join();
            let _ = child.wait();
            Some(res)
        };
        let mut r = run().unwrap_or_default();
        r.resize(slice.len(), None);
        r
    });
    parts.into_iter().flatten().collect()
}

// ---- búsqueda ------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Finding {
    pub cf: Cf,
    pub family: &'static str,
    pub constant: Constant,
    pub mobius: Mobius,
    /// No es una cola desplazada de otra fracción encontrada.
    pub primary: bool,
    pub zig: Option<zk::Check128>,
    pub fortran: Option<f64>,
    pub known: Option<&'static str>,
}

impl Finding {
    pub fn digits(&self) -> f64 {
        let z = self.zig.as_ref().map_or(0.0, |c| c.digits);
        self.fortran.map_or(z, |f| z.min(f))
    }
    pub fn tag(&self) -> &'static str {
        let z = self.zig.as_ref().map_or(0.0, |c| c.digits);
        if z < REFUTE_DIGITS {
            "DESCARTADO"
        } else if self.digits() >= MIN_DIGITS {
            "CONJETURA"
        } else {
            "INDECIDIDO"
        }
    }
    /// `x = (p + q·c)/(r + s·c)` en texto.
    pub fn identity(&self) -> String {
        self.mobius.show(&self.constant.symbol)
    }
}

#[derive(Default)]
pub struct FamilyStats {
    pub name: &'static str,
    pub desc: String,
    pub members: usize,
    pub converged: usize,
    pub slow: usize,
    pub diverged: usize,
    pub hits: usize,
}

pub struct SearchReport {
    pub table: usize,
    pub families: Vec<FamilyStats>,
    pub findings: Vec<Finding>,
    pub fortran: bool,
    pub search_time: Duration,
    pub confirm_time: Duration,
}

/// Confirma una lista de identidades: Zig f128 (todas) y Fortran real(16) (las que no
/// quedaron descartadas en Zig).
fn confirm(findings: &mut [Finding], threads: usize) {
    let checks = parallel(findings.len(), threads, |i| {
        let f = &findings[i];
        zk::cf_f128_check(&f.cf.a, &f.cf.b, f.constant.id, f.mobius.as_array())
    });
    for (f, c) in findings.iter_mut().zip(checks) {
        f.zig = c;
    }
    let idx: Vec<usize> = (0..findings.len())
        .filter(|&i| {
            findings[i]
                .zig
                .as_ref()
                .is_some_and(|c| c.digits >= REFUTE_DIGITS)
        })
        .collect();
    let reqs: Vec<(Cf, String, Mobius)> = idx
        .iter()
        .map(|&i| {
            let f = &findings[i];
            (f.cf.clone(), f.constant.name.clone(), f.mobius)
        })
        .collect();
    let res = fortran_verify(&reqs, threads);
    for (&i, r) in idx.iter().zip(res) {
        findings[i].fortran = r;
    }
}

/// Recorre todas las familias con coeficientes acotados por `k`.
pub fn search(k: i64, threads: usize) -> SearchReport {
    let t0 = Instant::now();
    let consts = constants();
    let table = Table::new(&consts, MOBIUS_BOUND);
    let mut stats = Vec::new();
    let mut findings = Vec::new();
    for fam in families(k) {
        let res = parallel(fam.members.len(), threads, |i| {
            let cf = &fam.members[i];
            let fast = zk::cf_f64(&cf.a, &cf.b);
            let hit = match fast {
                Fast::Converged(x, e) => table.lookup(x, (2.0 * e).max(1e-11)),
                _ => None,
            };
            (fast, hit)
        });
        let mut st = FamilyStats {
            name: fam.name,
            desc: fam.desc.clone(),
            members: fam.members.len(),
            ..Default::default()
        };
        for (cf, (fast, hit)) in fam.members.iter().zip(res) {
            match fast {
                Fast::Converged(..) => st.converged += 1,
                Fast::Slow(..) => st.slow += 1,
                Fast::Diverged => st.diverged += 1,
            }
            if let Some((ci, m)) = hit {
                st.hits += 1;
                findings.push(Finding {
                    cf: cf.clone(),
                    family: fam.name,
                    constant: consts[ci].clone(),
                    mobius: m,
                    primary: true,
                    zig: None,
                    fortran: None,
                    known: known(cf),
                });
            }
        }
        stats.push(st);
    }
    // colas desplazadas de otra fracción encontrada
    let all: HashSet<Cf> = findings.iter().map(|f| f.cf.clone()).collect();
    for f in &mut findings {
        f.primary = !all.contains(&f.cf.shifted_back());
    }
    let search_time = t0.elapsed();

    let t1 = Instant::now();
    let mut primary: Vec<Finding> = findings.into_iter().filter(|f| f.primary).collect();
    confirm(&mut primary, threads);
    primary.sort_by(|x, y| {
        (x.constant.id, x.cf.degree(), x.mobius.height())
            .cmp(&(y.constant.id, y.cf.degree(), y.mobius.height()))
            .then_with(|| x.cf.a.cmp(&y.cf.a))
            .then_with(|| x.cf.b.cmp(&y.cf.b))
    });
    SearchReport {
        table: table.len(),
        families: stats,
        findings: primary,
        fortran: fortran_path().is_some(),
        search_time,
        confirm_time: t1.elapsed(),
    }
}

/// Identifica una fracción concreta (comando `fraccion`), con una tabla más amplia.
pub fn identify(cf: &Cf, threads: usize) -> (Fast, Option<Finding>) {
    let fast = zk::cf_f64(&cf.a, &cf.b);
    let Fast::Converged(x, e) = fast else {
        return (fast, None);
    };
    let consts = constants();
    let table = Table::new(&consts, 12);
    let Some((ci, m)) = table.lookup(x, (2.0 * e).max(1e-11)) else {
        return (fast, None);
    };
    let mut f = vec![Finding {
        cf: cf.clone(),
        family: "manual",
        constant: consts[ci].clone(),
        mobius: m,
        primary: true,
        zig: None,
        fortran: None,
        known: known(cf),
    }];
    confirm(&mut f, threads);
    (fast, f.pop())
}

/// Línea del registro `discoveries/fracciones.log`.
pub fn log_line(date: &str, f: &Finding) -> String {
    let fortran = f
        .fortran
        .map_or("sin verificador Fortran".to_string(), |d| {
            format!("Fortran real(16) {d:.1}")
        });
    format!(
        "{date}  {:<10}  fraccion  a(n) = {}  b(n) = {}  →  {}  [{:.1} cifras: Zig f128 {:.1}, {fortran}; {}]",
        f.tag(),
        show_poly(&f.cf.a),
        show_poly(&f.cf.b),
        f.identity(),
        f.digits(),
        f.zig.as_ref().map_or(0.0, |c| c.digits),
        f.known.map_or("por revisar contra la literatura", |k| k),
    )
}
