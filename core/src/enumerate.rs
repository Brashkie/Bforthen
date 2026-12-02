// SPDX-License-Identifier: GPL-3.0-or-later
//! Enumerador ascendente con equivalencia observacional (fase 0.3).
//!
//! Genera todas las expresiones por tamaño (número de nodos) y agrupa las que tienen la
//! misma **traza** en n = 0…23 en una sola **clase**. Cada clase se representa por la
//! primera expresión que la produjo (orden determinista), y las expresiones de tamaño s
//! se construyen combinando clases de tamaño menor:
//!
//! - hojas (tamaño 1): `n`, `1`, `2`, `3`;
//! - unarias: `-x`, `x!`, `fib(x)`, `Σ_{k=0}^{n} x(k)`, `Σ_{k=1}^{n} x(k)`;
//! - binarias: `+ − × ÷ ^ C(·,·)` (en `+` y `×` solo se genera un orden).
//!
//! **La traza de una expresión se calcula a partir de las trazas de sus hijos**, punto a
//! punto, sin reevaluar árboles. Por punto se guarda el residuo módulo p = 2⁶¹ − 1 (o
//! «indefinido») y, si se conoce, el valor entero en 32 bits, que necesitan los argumentos
//! estructurales (exponente, factorial, Fibonacci, binomial).
//!
//! Se descartan las candidatas con algún punto **desconocido** (haría falta un entero
//! exacto que no cabe) y las indefinidas en todos los puntos. Así, toda clase tiene una
//! traza totalmente conocida.
//!
//! La clave de cada clase son dos hashes polinómicos universales independientes de su
//! traza (122 bits en total): la probabilidad de fusionar por error dos clases distintas
//! es despreciable incluso con miles de millones de candidatas.

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use crate::expr::{Arena, BOUND_BASE, Id, Node};
use crate::modp::{self, P};
use crate::rng::Rng;

/// Puntos de evaluación: n = 0..NP-1 (los mismos que [`crate::fingerprint`]).
pub const NP: usize = 24;
/// Código de residuo para «indefinido» (ningún residuo válido vale p).
const UNDEF: u64 = P;
/// Valor exacto desconocido (puede ser entero o no).
const EX_UNKNOWN: i32 = i32::MIN;
/// Se sabe que el valor exacto NO es entero.
const EX_NONINT: i32 = i32::MIN + 1;
/// Mayor argumento de `n!` y `fib` con tabla precalculada.
const MAX_TABLE: usize = 10_000;
/// Mayor `k` efectivo en `C(n, k)`.
const MAX_BINOM_K: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Op {
    N = 0,
    C1,
    C2,
    C3,
    Neg,
    Fact,
    Fib,
    Sum0,
    Sum1,
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Binom,
}

impl Op {
    pub const LEAVES: [Op; 4] = [Op::N, Op::C1, Op::C2, Op::C3];
    pub const UNARY: [Op; 5] = [Op::Neg, Op::Fact, Op::Fib, Op::Sum0, Op::Sum1];
    pub const BINARY: [Op; 6] = [Op::Add, Op::Sub, Op::Mul, Op::Div, Op::Pow, Op::Binom];
    const ALL: [Op; 15] = [
        Op::N,
        Op::C1,
        Op::C2,
        Op::C3,
        Op::Neg,
        Op::Fact,
        Op::Fib,
        Op::Sum0,
        Op::Sum1,
        Op::Add,
        Op::Sub,
        Op::Mul,
        Op::Div,
        Op::Pow,
        Op::Binom,
    ];
    fn commutative(self) -> bool {
        matches!(self, Op::Add | Op::Mul)
    }
    fn from_u8(v: u8) -> Op {
        Op::ALL[v as usize]
    }
}

/// Clave de generación: (op, a, b) empaquetado; el menor gana, así el resultado es determinista.
fn gen_key(op: Op, a: u32, b: u32) -> u64 {
    ((op as u64) << 60) | ((a as u64) << 30) | b as u64
}
pub fn ungen(g: u64) -> (Op, u32, u32) {
    (
        Op::from_u8((g >> 60) as u8),
        ((g >> 30) & 0x3FFF_FFFF) as u32,
        (g & 0x3FFF_FFFF) as u32,
    )
}

// ---- tabla hash propia (direccionamiento abierto) -----------------------------------------

const EMPTY: u64 = u64::MAX;

/// Tabla clave (122 bits) → valor `u64`. Las claves son hashes de residuos (< 2⁶¹),
/// así que `u64::MAX` nunca es una clave real y sirve de hueco vacío.
pub struct KeyMap {
    k1: Vec<u64>,
    k2: Vec<u64>,
    v: Vec<u64>,
    len: usize,
}

impl KeyMap {
    pub fn new(capacity: usize) -> KeyMap {
        let cap = (capacity * 2).next_power_of_two().max(16);
        KeyMap {
            k1: vec![EMPTY; cap],
            k2: vec![0; cap],
            v: vec![0; cap],
            len: 0,
        }
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn bytes(&self) -> usize {
        self.k1.len() * 24
    }
    #[inline]
    fn slot(&self, k1: u64) -> usize {
        (k1.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 20) as usize & (self.k1.len() - 1)
    }
    pub fn get(&self, k1: u64, k2: u64) -> Option<u64> {
        let mask = self.k1.len() - 1;
        let mut i = self.slot(k1);
        loop {
            if self.k1[i] == EMPTY {
                return None;
            }
            if self.k1[i] == k1 && self.k2[i] == k2 {
                return Some(self.v[i]);
            }
            i = (i + 1) & mask;
        }
    }
    /// Como [`KeyMap::insert_min`], pero si la clave ya existía devuelve el valor descartado
    /// (el mayor de los dos).
    pub fn insert_min_report(&mut self, k1: u64, k2: u64, v: u64) -> Option<u64> {
        if let Some(old) = self.get(k1, k2) {
            self.insert_min(k1, k2, v);
            return Some(old.max(v));
        }
        self.insert_min(k1, k2, v);
        None
    }

    /// Inserta o, si ya existe, se queda con el menor valor. Devuelve `true` si la clave es nueva.
    pub fn insert_min(&mut self, k1: u64, k2: u64, v: u64) -> bool {
        if (self.len + 1) * 10 > self.k1.len() * 7 {
            self.grow();
        }
        let mask = self.k1.len() - 1;
        let mut i = self.slot(k1);
        loop {
            if self.k1[i] == EMPTY {
                self.k1[i] = k1;
                self.k2[i] = k2;
                self.v[i] = v;
                self.len += 1;
                return true;
            }
            if self.k1[i] == k1 && self.k2[i] == k2 {
                self.v[i] = self.v[i].min(v);
                return false;
            }
            i = (i + 1) & mask;
        }
    }
    fn grow(&mut self) {
        let old = std::mem::replace(self, KeyMap::new(self.k1.len()));
        for i in 0..old.k1.len() {
            if old.k1[i] != EMPTY {
                self.insert_min(old.k1[i], old.k2[i], old.v[i]);
            }
        }
    }
    pub fn entries(&self) -> impl Iterator<Item = (u64, u64, u64)> + '_ {
        (0..self.k1.len())
            .filter(|&i| self.k1[i] != EMPTY)
            .map(|i| (self.k1[i], self.k2[i], self.v[i]))
    }
}

// ---- aritmética exacta en 32 bits con centinelas ------------------------------------------

#[inline]
fn xi(v: i32) -> Option<i64> {
    (v > EX_NONINT).then_some(v as i64)
}
#[inline]
fn pack(v: i64) -> i32 {
    if v > EX_NONINT as i64 && v <= i32::MAX as i64 {
        v as i32
    } else {
        EX_UNKNOWN
    }
}
fn ex_add(a: i32, b: i32) -> i32 {
    match (xi(a), xi(b)) {
        (Some(p), Some(q)) => pack(p + q),
        (Some(_), None) if b == EX_NONINT => EX_NONINT,
        (None, Some(_)) if a == EX_NONINT => EX_NONINT,
        _ => EX_UNKNOWN,
    }
}
fn ex_neg(a: i32) -> i32 {
    match xi(a) {
        Some(p) => pack(-p),
        None => a,
    }
}
fn ex_mul(a: i32, b: i32) -> i32 {
    match (xi(a), xi(b)) {
        (Some(0), _) | (_, Some(0)) => 0,
        (Some(p), Some(q)) => pack(p * q),
        _ => EX_UNKNOWN,
    }
}
/// División exacta con divisor no nulo.
fn ex_div(a: i32, b: i32) -> i32 {
    match (xi(a), xi(b)) {
        (Some(0), _) => 0,
        (Some(p), Some(q)) => {
            if p % q == 0 {
                pack(p / q)
            } else {
                EX_NONINT
            }
        }
        (None, Some(_)) if a == EX_NONINT => EX_NONINT,
        _ => EX_UNKNOWN,
    }
}

// ---- composición de trazas ------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Ok,
    Unknown,
    AllUndef,
}

/// Traza: residuo (o `UNDEF`) y entero exacto (o centinela) en cada punto.
#[derive(Clone, Copy)]
pub struct Trace {
    pub r: [u64; NP],
    pub x: [i32; NP],
}

impl Trace {
    pub const ZERO: Trace = Trace {
        r: [0; NP],
        x: [0; NP],
    };
    pub fn is_undef(&self, i: usize) -> bool {
        self.r[i] == UNDEF
    }
}

/// Tablas precalculadas (residuos de n!, F(n), 1/k!).
pub struct Tables {
    fact: Vec<u64>,
    fib: Vec<u64>,
    inv_fact: Vec<u64>,
}

impl Default for Tables {
    fn default() -> Self {
        Self::new()
    }
}

impl Tables {
    pub fn new() -> Tables {
        let mut fact = vec![1u64; MAX_TABLE + 1];
        for i in 1..=MAX_TABLE {
            fact[i] = modp::mul(fact[i - 1], i as u64);
        }
        let mut fib = vec![0u64; MAX_TABLE + 2];
        fib[1] = 1;
        for i in 2..fib.len() {
            fib[i] = modp::add(fib[i - 1], fib[i - 2]);
        }
        let inv_fact = (0..=MAX_BINOM_K)
            .map(|k| modp::inv(fact[k]).unwrap())
            .collect();
        Tables {
            fact,
            fib,
            inv_fact,
        }
    }

    fn fib_r(&self, k: i64) -> u64 {
        let m = k.unsigned_abs() as usize;
        let f = if m <= MAX_TABLE {
            self.fib[m]
        } else {
            modp::fib(k.unsigned_abs() as i128)
        };
        if k < 0 && m.is_multiple_of(2) {
            modp::neg(f)
        } else {
            f
        }
    }

    /// Traza de `op` aplicado a las trazas `a` y `b` (b solo en binarias). Devuelve el estado.
    pub fn compose(&self, op: Op, a: &Trace, b: &Trace, out: &mut Trace) -> Status {
        let mut status = Status::Ok;
        match op {
            Op::N | Op::C1 | Op::C2 | Op::C3 => {
                for i in 0..NP {
                    let v = match op {
                        Op::N => i as i32,
                        Op::C1 => 1,
                        Op::C2 => 2,
                        _ => 3,
                    };
                    out.r[i] = v as u64;
                    out.x[i] = v;
                }
            }
            Op::Sum0 | Op::Sum1 => {
                let (mut acc_r, mut acc_x, mut undef) = (0u64, 0i32, false);
                for i in 0..NP {
                    if !(op == Op::Sum1 && i == 0) {
                        if a.is_undef(i) {
                            undef = true;
                        } else {
                            acc_r = modp::add(acc_r, a.r[i]);
                            acc_x = ex_add(acc_x, a.x[i]);
                        }
                    }
                    if undef {
                        out.r[i] = UNDEF;
                        out.x[i] = 0;
                    } else {
                        out.r[i] = acc_r;
                        out.x[i] = acc_x;
                    }
                }
            }
            Op::Div => {
                // Inversión por lotes (truco de Montgomery): 1 inverso para los 24 puntos.
                let mut prefix = [1u64; NP];
                let mut acc = 1u64;
                for i in 0..NP {
                    prefix[i] = acc;
                    if a.is_undef(i) || b.is_undef(i) {
                        continue;
                    }
                    if b.r[i] == 0 {
                        if b.x[i] != 0 {
                            return Status::Unknown; // múltiplo no nulo de p: no se puede saber
                        }
                        continue;
                    }
                    acc = modp::mul(acc, b.r[i]);
                }
                let mut inv = modp::inv(acc).expect("producto de no nulos");
                for i in (0..NP).rev() {
                    if a.is_undef(i) || b.is_undef(i) || b.r[i] == 0 {
                        out.r[i] = UNDEF;
                        out.x[i] = 0;
                        continue;
                    }
                    let inv_i = modp::mul(inv, prefix[i]);
                    inv = modp::mul(inv, b.r[i]);
                    out.r[i] = modp::mul(a.r[i], inv_i);
                    out.x[i] = ex_div(a.x[i], b.x[i]);
                }
            }
            _ => {
                for i in 0..NP {
                    let unary = matches!(op, Op::Neg | Op::Fact | Op::Fib);
                    if a.is_undef(i) || (!unary && b.is_undef(i)) {
                        out.r[i] = UNDEF;
                        out.x[i] = 0;
                        continue;
                    }
                    match self.point(op, a.r[i], a.x[i], b.r[i], b.x[i]) {
                        Ok((r, x)) => {
                            out.r[i] = r;
                            out.x[i] = x;
                        }
                        Err(Status::Unknown) => return Status::Unknown,
                        Err(_) => {
                            out.r[i] = UNDEF;
                            out.x[i] = 0;
                        }
                    }
                }
            }
        }
        if status == Status::Ok && out.r.iter().all(|&r| r == UNDEF) {
            status = Status::AllUndef;
        }
        status
    }

    /// Un punto de una operación puntual. `Err(AllUndef)` = indefinido en este punto.
    #[inline]
    fn point(&self, op: Op, ra: u64, xa: i32, rb: u64, xb: i32) -> Result<(u64, i32), Status> {
        const UND: Status = Status::AllUndef;
        // Argumento estructural: tiene que ser un entero conocido.
        let int = |x: i32| -> Result<i64, Status> {
            match x {
                EX_UNKNOWN => Err(Status::Unknown),
                EX_NONINT => Err(UND),
                v => Ok(v as i64),
            }
        };
        match op {
            Op::Neg => Ok((modp::neg(ra), ex_neg(xa))),
            Op::Add => Ok((modp::add(ra, rb), ex_add(xa, xb))),
            Op::Sub => Ok((modp::sub(ra, rb), ex_add(xa, ex_neg(xb)))),
            Op::Mul => Ok((modp::mul(ra, rb), ex_mul(xa, xb))),
            Op::Fact => {
                let k = int(xa)?;
                if k < 0 {
                    return Err(UND);
                }
                if k as usize > MAX_TABLE {
                    return Err(Status::Unknown);
                }
                let x = if k <= 12 {
                    (1..=k).product::<i64>() as i32
                } else {
                    EX_UNKNOWN
                };
                Ok((self.fact[k as usize], x))
            }
            Op::Fib => {
                let k = int(xa)?;
                let x = if k.abs() <= 46 {
                    let f = crate::eval::fib(k as i128).expect("|k| ≤ 46").num();
                    f as i32
                } else {
                    EX_UNKNOWN
                };
                Ok((self.fib_r(k), x))
            }
            Op::Pow => {
                let k = int(xb)?;
                if k == 0 {
                    return Ok((1, 1));
                }
                if ra == 0 {
                    if xa == 0 {
                        return if k > 0 { Ok((0, 0)) } else { Err(UND) };
                    }
                    return if k > 0 {
                        Ok((0, EX_UNKNOWN))
                    } else {
                        Err(Status::Unknown)
                    };
                }
                let e = k.unsigned_abs() as u128 % (P as u128 - 1);
                let base = if k < 0 {
                    modp::inv(ra).expect("ra ≠ 0")
                } else {
                    ra
                };
                let x = match xi(xa) {
                    Some(v) if k > 0 => v
                        .checked_pow(k.min(64) as u32)
                        .filter(|_| k < 64)
                        .map_or(EX_UNKNOWN, pack),
                    Some(v) if v == 1 || v == -1 => pack(if k % 2 == 0 { 1 } else { v }),
                    Some(_) => EX_NONINT, // |v| ≥ 2 con k < 0: 1/v^|k| no es entero
                    None if xa == EX_NONINT && k > 0 => EX_NONINT,
                    None => EX_UNKNOWN,
                };
                Ok((modp::pow(base, e), x))
            }
            Op::Binom => {
                let (n, k) = (int(xa)?, int(xb)?);
                if k < 0 || (n >= 0 && k > n) {
                    return Ok((0, 0));
                }
                let k = if n >= 0 { k.min(n - k) } else { k } as usize;
                if k > MAX_BINOM_K {
                    return Err(Status::Unknown);
                }
                let mut num = 1u64;
                // Exacto: C(n, i+1) = C(n, i)·(n−i)/(i+1), división siempre exacta.
                // Se abandona en cuanto |C| deja de caber en 32 bits.
                let mut c: i128 = 1;
                for i in 0..k as i64 {
                    num = modp::mul(num, modp::from_i128((n - i) as i128));
                    if c != i128::MAX {
                        c = c * (n - i) as i128 / (i + 1) as i128;
                        if c.abs() > i32::MAX as i128 {
                            c = i128::MAX;
                        }
                    }
                }
                let x = if c == i128::MAX {
                    EX_UNKNOWN
                } else {
                    pack(c as i64)
                };
                Ok((modp::mul(num, self.inv_fact[k]), x))
            }
            _ => unreachable!("operación no puntual"),
        }
    }
}

// ---- almacén de clases ------------------------------------------------------------------------

/// Todas las clases encontradas. La clase `id` tiene la expresión representante
/// `op(a, b)` y su traza guardada si su tamaño es menor que el máximo.
pub struct Classes {
    pub op: Vec<Op>,
    pub a: Vec<u32>,
    pub b: Vec<u32>,
    pub size: Vec<u8>,
    traces: Vec<Trace>,
    /// Rango de ids de cada tamaño (`by_size[s]`).
    pub by_size: Vec<std::ops::Range<u32>>,
}

impl Classes {
    pub fn len(&self) -> usize {
        self.op.len()
    }
    pub fn is_empty(&self) -> bool {
        self.op.is_empty()
    }

    /// Traza de una clase (guardada o recalculada a partir de sus hijos).
    pub fn trace(&self, t: &Tables, id: u32) -> Trace {
        if let Some(tr) = self.traces.get(id as usize) {
            return *tr;
        }
        let (op, a, b) = (
            self.op[id as usize],
            self.a[id as usize],
            self.b[id as usize],
        );
        let ta = if (op as u8) >= Op::Neg as u8 {
            self.trace(t, a)
        } else {
            Trace::ZERO
        };
        let tb = if (op as u8) >= Op::Add as u8 {
            self.trace(t, b)
        } else {
            Trace::ZERO
        };
        let mut out = Trace::ZERO;
        t.compose(op, &ta, &tb, &mut out);
        out
    }

    /// Construye la expresión representante en la arena. `n` es la variable libre.
    pub fn build(&self, arena: &mut Arena, id: u32, n: Id, depth: u8) -> Id {
        let (op, a, b) = (
            self.op[id as usize],
            self.a[id as usize],
            self.b[id as usize],
        );
        let node = match op {
            Op::N => return n,
            Op::C1 => return arena.int(1),
            Op::C2 => return arena.int(2),
            Op::C3 => return arena.int(3),
            Op::Sum0 | Op::Sum1 => {
                let k = BOUND_BASE + depth;
                let kv = arena.var(k);
                let body = self.build(arena, a, kv, depth + 1);
                let lo = arena.int(if op == Op::Sum0 { 0 } else { 1 });
                Node::Sum {
                    var: k,
                    lo,
                    hi: n,
                    body,
                }
            }
            Op::Neg => Node::Neg(self.build(arena, a, n, depth)),
            Op::Fact => Node::Fact(self.build(arena, a, n, depth)),
            Op::Fib => Node::Fib(self.build(arena, a, n, depth)),
            _ => {
                let (x, y) = (
                    self.build(arena, a, n, depth),
                    self.build(arena, b, n, depth),
                );
                match op {
                    Op::Add => Node::Add(x, y),
                    Op::Sub => Node::Sub(x, y),
                    Op::Mul => Node::Mul(x, y),
                    Op::Div => Node::Div(x, y),
                    Op::Pow => Node::Pow(x, y),
                    _ => Node::Binom(x, y),
                }
            }
        };
        arena.intern(node)
    }
}

// ---- enumeración ------------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct SizeStats {
    pub size: u8,
    pub candidates: u64,
    pub unknown: u64,
    pub all_undef: u64,
    pub dup_old: u64,
    pub dup_same: u64,
    pub new_classes: u64,
    pub elapsed: Duration,
}

pub struct Report {
    pub sizes: Vec<SizeStats>,
    pub classes: Classes,
    pub memory_bytes: usize,
    pub stopped: Option<String>,
    /// Ejemplos de igualdades encontradas: (expresión candidata, clase existente).
    pub samples: Vec<(u64, u32)>,
    /// Si se pidió recogerlas: todas las igualdades candidata ≡ clase cuya traza está
    /// definida en al menos [`MIN_DEFINED`] puntos y no es constante.
    pub pairs: Vec<(u64, u32)>,
}

/// Puntos definidos mínimos para que una igualdad se considere (las coincidencias en
/// muy pocos puntos son casualidades del dominio, como `fib(−(1/n)!) ≡ (1/n)!`).
pub const MIN_DEFINED: usize = 20;

/// ¿Vale la pena registrar una igualdad con esta traza? Exige al menos [`MIN_DEFINED`]
/// puntos definidos y al menos 3 valores distintos (una función que solo toma uno o dos
/// valores coincide con muchas otras por casualidad).
pub fn worth_mining(t: &Trace) -> bool {
    let defined: Vec<u64> = t.r.iter().copied().filter(|&r| r != UNDEF).collect();
    if defined.len() < MIN_DEFINED {
        return false;
    }
    let mut distinct = [defined[0]; 3];
    let mut k = 1;
    for &r in &defined {
        if k < 3 && !distinct[..k].contains(&r) {
            distinct[k] = r;
            k += 1;
        }
    }
    k >= 3
}

const SHARDS: usize = 256;
const MAX_SAMPLES: usize = 40;

/// Clave de una traza: `h1` es un hash polinómico universal módulo p (dos trazas distintas
/// colisionan con probabilidad ≤ 24/p ≈ 10⁻¹⁷); `h2` es un mezclador rápido de 64 bits con
/// semilla aleatoria que añade otros ~64 bits de separación.
struct Hasher {
    z: u64,
    undef: u64,
    salt: u64,
}

impl Hasher {
    fn new(seed: u64) -> Hasher {
        let mut rng = Rng::new(seed);
        Hasher {
            z: 2 + rng.below(P - 3),
            undef: 1 + rng.below(P - 2),
            salt: rng.next_u64() | 1,
        }
    }
    #[inline]
    fn key(&self, t: &Trace) -> (u64, u64) {
        let (mut h1, mut h2) = (0u64, self.salt);
        for &r in &t.r {
            let c = if r == UNDEF { self.undef } else { r };
            h1 = modp::add(modp::mul(h1, self.z), c);
            h2 = (h2 ^ c).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29);
        }
        (h1, h2 ^ (h2 >> 31))
    }
}

/// Lote de inserciones pendientes por shard, para bloquear una vez cada `BATCH` claves.
const BATCH: usize = 512;

/// Enumera hasta `max_size` con `threads` hilos y un límite de memoria aproximado.
pub fn run(
    max_size: u8,
    threads: usize,
    mem_limit: usize,
    seed: u64,
    progress: impl FnMut(&SizeStats),
) -> Report {
    run_opts(max_size, threads, mem_limit, seed, false, progress)
}

/// Como [`run`]; con `collect` también registra las igualdades encontradas (`Report::pairs`).
pub fn run_opts(
    max_size: u8,
    threads: usize,
    mem_limit: usize,
    seed: u64,
    collect: bool,
    mut progress: impl FnMut(&SizeStats),
) -> Report {
    let tables = Tables::new();
    let hasher = Hasher::new(seed);
    let mut cl = Classes {
        op: vec![],
        a: vec![],
        b: vec![],
        size: vec![],
        traces: vec![],
        // Rango vacío del «tamaño 0»: así `by_size[s]` es directamente el tamaño s.
        by_size: std::iter::once(0..0).collect(),
    };
    let mut global = KeyMap::new(1 << 10);
    let mut sizes = Vec::new();
    let mut samples: Vec<(u64, u32)> = Vec::new();
    let mut pairs: Vec<(u64, u32)> = Vec::new();
    let mut stopped = None;

    for s in 1..=max_size {
        let t0 = Instant::now();
        // --- trabajos de este tamaño
        let mut jobs: Vec<(Op, u32, u32, u8)> = Vec::new(); // (op, a_desde, a_hasta, tamaño de b)
        if s == 1 {
            for op in Op::LEAVES {
                jobs.push((op, 0, 1, 0));
            }
        } else {
            let r = cl.by_size[s as usize - 1].clone();
            for op in Op::UNARY {
                let mut x = r.start;
                while x < r.end {
                    let y = (x + 4096).min(r.end);
                    jobs.push((op, x, y, 0));
                    x = y;
                }
            }
            for op in Op::BINARY {
                for i in 1..s - 1 {
                    let j = s - 1 - i;
                    if op.commutative() && i > j {
                        continue;
                    }
                    let (ra, rb) = (
                        cl.by_size[i as usize].clone(),
                        cl.by_size[j as usize].clone(),
                    );
                    let step = (200_000 / (rb.len().max(1) as u32)).max(1);
                    let mut x = ra.start;
                    while x < ra.end {
                        let y = (x + step).min(ra.end);
                        jobs.push((op, x, y, j));
                        x = y;
                    }
                }
            }
        }

        // --- generación paralela: claves nuevas → clave de generación mínima
        let shards: Vec<Mutex<KeyMap>> = (0..SHARDS)
            .map(|_| Mutex::new(KeyMap::new(1 << 8)))
            .collect();
        let next = AtomicUsize::new(0);
        let found: Mutex<Vec<(u64, u32)>> = Mutex::new(Vec::new());
        let old_pairs: Mutex<Vec<(u64, u32)>> = Mutex::new(Vec::new());
        let same_pairs: Mutex<Vec<(u64, u64, u64)>> = Mutex::new(Vec::new());
        let stats: Vec<SizeStats> = std::thread::scope(|sc| {
            let hs: Vec<_> = (0..threads.max(1))
                .map(|_| {
                    let (cl, tables, hasher, global, shards, next, jobs, found) = (
                        &cl, &tables, &hasher, &global, &shards, &next, &jobs, &found,
                    );
                    let (old_pairs, same_pairs) = (&old_pairs, &same_pairs);
                    sc.spawn(move || {
                        let mut st = SizeStats::default();
                        let mut out = Trace::ZERO;
                        let mut local_found = Vec::new();
                        let mut local_old: Vec<(u64, u32)> = Vec::new();
                        let mut local_same: Vec<(u64, u64, u64)> = Vec::new();
                        let mut pending: Vec<Vec<(u64, u64, u64)>> =
                            (0..SHARDS).map(|_| Vec::with_capacity(BATCH)).collect();
                        // Inserta un lote; con `collect`, guarda la candidata perdedora de cada
                        // colisión del mismo tamaño (su clase se resuelve tras la fusión).
                        let flush =
                            |buf: &mut Vec<(u64, u64, u64)>,
                             sh: usize,
                             st: &mut SizeStats,
                             same: &mut Vec<(u64, u64, u64)>| {
                                let mut map = shards[sh].lock().unwrap();
                                for &(k1, k2, g) in buf.iter() {
                                    if collect {
                                        if let Some(loser) = map.insert_min_report(k1, k2, g) {
                                            st.dup_same += 1;
                                            same.push((loser, k1, k2));
                                        }
                                    } else if !map.insert_min(k1, k2, g) {
                                        st.dup_same += 1;
                                    }
                                }
                                buf.clear();
                            };
                        loop {
                            let j = next.fetch_add(1, Ordering::Relaxed);
                            let Some(&(op, a0, a1, bsize)) = jobs.get(j) else {
                                break;
                            };
                            for a in a0..a1 {
                                let ta = if s == 1 {
                                    Trace::ZERO
                                } else {
                                    cl.traces[a as usize]
                                };
                                let brange = if (op as u8) >= Op::Add as u8 {
                                    let rb = cl.by_size[bsize as usize].clone();
                                    let start = if op.commutative() && bsize == s - 1 - bsize {
                                        rb.start.max(a)
                                    } else {
                                        rb.start
                                    };
                                    start..rb.end
                                } else {
                                    0..1
                                };
                                for b in brange {
                                    let tb = if (op as u8) >= Op::Add as u8 {
                                        &cl.traces[b as usize]
                                    } else {
                                        &Trace::ZERO
                                    };
                                    st.candidates += 1;
                                    match tables.compose(op, &ta, tb, &mut out) {
                                        Status::Unknown => {
                                            st.unknown += 1;
                                            continue;
                                        }
                                        Status::AllUndef => {
                                            st.all_undef += 1;
                                            continue;
                                        }
                                        Status::Ok => {}
                                    }
                                    let (k1, k2) = hasher.key(&out);
                                    let g = gen_key(op, a, b);
                                    if let Some(old) = global.get(k1, k2) {
                                        st.dup_old += 1;
                                        if local_found.len() < 4 {
                                            local_found.push((g, old as u32));
                                        }
                                        if collect && worth_mining(&out) {
                                            local_old.push((g, old as u32));
                                        }
                                        continue;
                                    }
                                    let sh = (k2 as usize) % SHARDS;
                                    pending[sh].push((k1, k2, g));
                                    if pending[sh].len() == BATCH {
                                        flush(&mut pending[sh], sh, &mut st, &mut local_same);
                                    }
                                }
                            }
                        }
                        for (sh, buf) in pending.iter_mut().enumerate() {
                            flush(buf, sh, &mut st, &mut local_same);
                        }
                        found.lock().unwrap().extend(local_found);
                        old_pairs.lock().unwrap().extend(local_old);
                        same_pairs.lock().unwrap().extend(local_same);
                        st
                    })
                })
                .collect();
            hs.into_iter()
                .map(|h| h.join().expect("hilo del enumerador"))
                .collect()
        });

        // --- fusión determinista: ordenar por clave de generación y asignar ids
        let mut new: Vec<(u64, u64, u64)> = Vec::new();
        for sh in shards {
            new.extend(sh.into_inner().unwrap().entries());
        }
        new.sort_unstable_by_key(|e| e.2);
        let mut st = SizeStats {
            size: s,
            ..Default::default()
        };
        for p in &stats {
            st.candidates += p.candidates;
            st.unknown += p.unknown;
            st.all_undef += p.all_undef;
            st.dup_old += p.dup_old;
            st.dup_same += p.dup_same;
        }
        st.new_classes = new.len() as u64;

        // --- memoria: ¿caben las clases nuevas (y sus trazas si hacen falta)?
        let keep_traces = s < max_size;
        let extra = new.len()
            * (13
                + 48
                + if keep_traces {
                    std::mem::size_of::<Trace>()
                } else {
                    0
                });
        let projected = memory(&cl, &global) + extra + pairs.len() * 16;
        if projected > mem_limit {
            stopped = Some(format!(
                "tamaño {s}: las {} clases nuevas necesitarían ~{} MB (límite {} MB)",
                new.len(),
                projected >> 20,
                mem_limit >> 20
            ));
            st.elapsed = t0.elapsed();
            sizes.push(st.clone());
            progress(&st);
            break;
        }

        let first = cl.op.len() as u32;
        let mut tmp = Trace::ZERO;
        for &(k1, k2, g) in &new {
            let (op, a, b) = ungen(g);
            let id = cl.op.len() as u32;
            cl.op.push(op);
            cl.a.push(a);
            cl.b.push(b);
            cl.size.push(s);
            if keep_traces {
                let ta = if s == 1 {
                    Trace::ZERO
                } else {
                    cl.traces[a as usize]
                };
                let tb = if (op as u8) >= Op::Add as u8 {
                    cl.traces[b as usize]
                } else {
                    Trace::ZERO
                };
                tables.compose(op, &ta, &tb, &mut tmp);
                cl.traces.push(tmp);
            }
            global.insert_min(k1, k2, id as u64);
        }
        cl.by_size.push(first..cl.op.len() as u32);
        for (g, old) in found.into_inner().unwrap() {
            if samples.len() < MAX_SAMPLES {
                samples.push((g, old));
            }
        }
        if collect {
            pairs.extend(old_pairs.into_inner().unwrap());
            for (loser, k1, k2) in same_pairs.into_inner().unwrap() {
                let class = global
                    .get(k1, k2)
                    .expect("la clave ganadora ya está registrada");
                pairs.push((loser, class as u32));
            }
        }
        st.elapsed = t0.elapsed();
        progress(&st);
        sizes.push(st);
    }
    let memory_bytes = memory(&cl, &global);
    Report {
        sizes,
        classes: cl,
        memory_bytes,
        stopped,
        samples,
        pairs,
    }
}

fn memory(cl: &Classes, global: &KeyMap) -> usize {
    cl.op.len() * 13 + cl.traces.len() * std::mem::size_of::<Trace>() + global.bytes()
}

/// Expresión (como texto) de una clave de generación, usando las clases ya existentes.
pub fn show_gen(cl: &Classes, g: u64) -> String {
    let (op, a, b) = ungen(g);
    let mut arena = Arena::new();
    let n = arena.var_index("n").unwrap();
    let nv = arena.var(n);
    let child = |arena: &mut Arena, id| cl.build(arena, id, nv, 0);
    let id = match op {
        Op::N | Op::C1 | Op::C2 | Op::C3 => {
            return match op {
                Op::N => "n".into(),
                Op::C1 => "1".into(),
                Op::C2 => "2".into(),
                _ => "3".into(),
            };
        }
        Op::Neg => {
            let x = child(&mut arena, a);
            arena.intern(Node::Neg(x))
        }
        Op::Fact => {
            let x = child(&mut arena, a);
            arena.intern(Node::Fact(x))
        }
        Op::Fib => {
            let x = child(&mut arena, a);
            arena.intern(Node::Fib(x))
        }
        Op::Sum0 | Op::Sum1 => {
            let kv = arena.var(BOUND_BASE);
            let body = cl.build(&mut arena, a, kv, 1);
            let lo = arena.int(if op == Op::Sum0 { 0 } else { 1 });
            arena.intern(Node::Sum {
                var: BOUND_BASE,
                lo,
                hi: nv,
                body,
            })
        }
        _ => {
            let (x, y) = (child(&mut arena, a), child(&mut arena, b));
            arena.intern(match op {
                Op::Add => Node::Add(x, y),
                Op::Sub => Node::Sub(x, y),
                Op::Mul => Node::Mul(x, y),
                Op::Div => Node::Div(x, y),
                Op::Pow => Node::Pow(x, y),
                _ => Node::Binom(x, y),
            })
        }
    };
    arena.show(id)
}

/// Texto de la expresión representante de una clase.
pub fn show_class(cl: &Classes, id: u32) -> String {
    let mut arena = Arena::new();
    let n = arena.var_index("n").unwrap();
    let nv = arena.var(n);
    let e = cl.build(&mut arena, id, nv, 0);
    arena.show(e)
}
