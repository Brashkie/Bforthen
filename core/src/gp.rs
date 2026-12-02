// SPDX-License-Identifier: GPL-3.0-or-later
//! Búsqueda evolutiva de fórmulas (fase 0.9): programación genética para los tamaños que la
//! enumeración completa no alcanza.
//!
//! - **Individuos:** árboles en notación prefija con la gramática del enumerador (`n`, `1`, `2`,
//!   `3`, `−x`, `x!`, `fib`, `+ − × ÷ ^ C`) y **sumas de dos variables** `Σ_{k=0|1}^{n} g(n, k)`,
//!   cuyo cuerpo puede usar `n` y `k`: el enumerador solo admitía `g(k)`.
//! - **Evaluación** exacta en racionales (i128) en n = 0…23, con la misma semántica que
//!   [`crate::eval`].
//! - **Aptitud:** términos exactos acertados (lo principal), cercanía en escala logarítmica en
//!   los demás (guía la magnitud) y una pequeña penalización por tamaño.
//! - **Operadores:** cruce de subárboles, mutación de subárbol, mutación puntual y reducción
//!   (sustituir un subárbol por un hijo). Varias islas independientes, una por hilo.
//! - Una fórmula que acierta los 24 puntos se **simplifica** (borrando subárboles mientras siga
//!   acertando) y se **verifica** después con todos los términos del algoritmo C ([`crate::fit`]).
//!
//! Tamaño: el mismo criterio que el enumerador (número de nodos; las sumas Σ_{k=0|1}^{n}
//! cuentan 1 más su cuerpo).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::eval::binom;
use crate::rational::Q;
use crate::rng::Rng;

/// Puntos de ajuste: n = 0…NP−1 (los mismos que la huella).
pub const NP: usize = 24;
/// Tamaño máximo de un individuo.
pub const MAX_SIZE: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum G {
    N,
    K,
    One,
    Two,
    Three,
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

impl G {
    pub fn arity(self) -> usize {
        match self {
            G::N | G::K | G::One | G::Two | G::Three => 0,
            G::Neg | G::Fact | G::Fib | G::Sum0 | G::Sum1 => 1,
            _ => 2,
        }
    }
}

const LEAVES: [G; 5] = [G::N, G::K, G::One, G::Two, G::Three];
const UNARY: [G; 5] = [G::Neg, G::Fact, G::Fib, G::Sum0, G::Sum1];
const BINARY: [G; 6] = [G::Add, G::Sub, G::Mul, G::Div, G::Pow, G::Binom];

pub type Tree = Vec<G>;

/// Índice siguiente al subárbol que empieza en `i`.
pub fn subtree_end(t: &[G], i: usize) -> usize {
    let mut need = 1usize;
    let mut j = i;
    while need > 0 {
        need = need - 1 + t[j].arity();
        j += 1;
    }
    j
}

/// Válido: `k` solo dentro de una suma y sin sumas anidadas.
pub fn valid(t: &[G]) -> bool {
    fn go(t: &[G], i: usize, in_sum: bool) -> Option<usize> {
        let g = t.get(i)?;
        match g {
            G::K if !in_sum => None,
            G::Sum0 | G::Sum1 if in_sum => None,
            G::Sum0 | G::Sum1 => go(t, i + 1, true),
            _ => {
                let mut j = i + 1;
                for _ in 0..g.arity() {
                    j = go(t, j, in_sum)?;
                }
                Some(j)
            }
        }
    }
    !t.is_empty() && t.len() <= MAX_SIZE && go(t, 0, false) == Some(t.len())
}

// ---- evaluación ------------------------------------------------------------------------------
//
// Racionales i128 con camino rápido entero (sin MCD si ambos operandos son enteros) y tablas
// de binomiales, factoriales y Fibonacci. Semántica idéntica a `crate::eval` (que se usa
// como respaldo fuera de las tablas); la verificación final la hace el evaluador exacto.

use std::sync::OnceLock;

/// Mayor n de la tabla de binomiales (C(120, 60) ≈ 9,7·10³⁴ cabe en i128).
const BINOM_MAX: usize = 120;
/// Mayor |n| de la tabla de Fibonacci (F(180) ≈ 1,9·10³⁷).
const FIB_MAX: usize = 180;

struct Tables {
    binom: Vec<Vec<i128>>,
    fact: Vec<i128>,
    fib: Vec<i128>,
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let mut binom = vec![vec![0i128; BINOM_MAX + 1]; BINOM_MAX + 1];
        for n in 0..=BINOM_MAX {
            binom[n][0] = 1;
            for k in 1..=n {
                binom[n][k] = binom[n - 1][k - 1] + if k < n { binom[n - 1][k] } else { 0 };
            }
        }
        let mut fact = vec![1i128; 34];
        for i in 1..34 {
            fact[i] = fact[i - 1] * i as i128;
        }
        let mut fib = vec![0i128; FIB_MAX + 1];
        fib[1] = 1;
        for i in 2..=FIB_MAX {
            fib[i] = fib[i - 1] + fib[i - 2];
        }
        Tables { binom, fact, fib }
    })
}

use crate::rational::gcd;

/// Racional n/d con d > 0, normalizado; `d == 0` codifica **desbordamiento** (el valor existe
/// pero no cabe en i128). `None` en las operaciones significa **indefinido** (dominio).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fr {
    n: i128,
    d: i128,
}

const OV: Fr = Fr { n: 0, d: 0 };

impl Fr {
    const fn int(n: i128) -> Fr {
        Fr { n, d: 1 }
    }
    fn is_ov(self) -> bool {
        self.d == 0
    }
    fn is_zero(self) -> bool {
        self.d != 0 && self.n == 0
    }
    /// n/d (d ≠ 0); desbordamiento → OV.
    fn make(n: Option<i128>, d: Option<i128>) -> Fr {
        let (Some(n), Some(d)) = (n, d) else {
            return OV;
        };
        let (n, d) = if d < 0 {
            match (n.checked_neg(), d.checked_neg()) {
                (Some(a), Some(b)) => (a, b),
                _ => return OV,
            }
        } else {
            (n, d)
        };
        if d == 1 {
            return Fr { n, d };
        }
        let g = gcd(n.unsigned_abs(), d as u128) as i128;
        Fr { n: n / g, d: d / g }
    }
    fn as_int(self) -> Option<i128> {
        (self.d == 1).then_some(self.n)
    }
    fn add(self, o: Fr) -> Fr {
        if self.is_ov() || o.is_ov() {
            return OV;
        }
        if self.d == 1 && o.d == 1 {
            return self.n.checked_add(o.n).map_or(OV, Fr::int);
        }
        let n = self
            .n
            .checked_mul(o.d)
            .zip(o.n.checked_mul(self.d))
            .and_then(|(a, b)| a.checked_add(b));
        Fr::make(n, self.d.checked_mul(o.d))
    }
    fn neg(self) -> Fr {
        if self.is_ov() {
            return OV;
        }
        self.n.checked_neg().map_or(OV, |n| Fr { n, d: self.d })
    }
    fn mul(self, o: Fr) -> Fr {
        // 0 · x = 0 aunque x no quepa en i128 (su valor exacto es finito)
        if self.is_zero() || o.is_zero() {
            return Fr::int(0);
        }
        if self.is_ov() || o.is_ov() {
            return OV;
        }
        if self.d == 1 && o.d == 1 {
            return self.n.checked_mul(o.n).map_or(OV, Fr::int);
        }
        Fr::make(self.n.checked_mul(o.n), self.d.checked_mul(o.d))
    }
    /// `None` si el divisor es 0.
    fn div(self, o: Fr) -> Option<Fr> {
        if o.is_zero() {
            return None;
        }
        if self.is_zero() {
            return Some(Fr::int(0)); // 0 / x = 0, también si x desborda (x ≠ 0)
        }
        if self.is_ov() || o.is_ov() {
            return Some(OV);
        }
        if self.d == 1 && o.d == 1 && self.n % o.n == 0 {
            return Some(Fr::int(self.n / o.n));
        }
        Some(Fr::make(self.n.checked_mul(o.d), self.d.checked_mul(o.n)))
    }
    /// `None` si es 0 elevado a un exponente negativo.
    fn pow(self, e: i128) -> Option<Fr> {
        if self.is_ov() {
            return Some(if e == 0 { Fr::int(1) } else { OV });
        }
        let base = if e < 0 {
            if self.n == 0 {
                return None;
            }
            Fr::make(Some(self.d), Some(self.n))
        } else {
            self
        };
        if base.n == 0 || base.n.abs() == 1 && base.d == 1 {
            // 0^e, 1^e, (−1)^e sin bucle
            let v = if e == 0 {
                1
            } else if base.n == 0 {
                0
            } else if base.n == 1 || e % 2 == 0 {
                1
            } else {
                -1
            };
            return Some(Fr::int(v));
        }
        if e.abs() > 512 {
            return Some(OV); // |base| ≥ 2 (o ≤ 1/2): no cabe
        }
        let mut acc = Fr::int(1);
        let mut b = base;
        let mut k = e.unsigned_abs();
        while k > 0 {
            if k & 1 == 1 {
                acc = acc.mul(b);
            }
            k >>= 1;
            if k > 0 {
                b = b.mul(b);
            }
            if acc.is_ov() {
                return Some(OV);
            }
        }
        Some(acc)
    }
}

/// Resultado de un argumento entero: `Err(true)` si desborda, `Err(false)` si no es entero.
fn int_arg(x: Fr) -> Result<i128, bool> {
    if x.is_ov() {
        Err(true)
    } else {
        x.as_int().ok_or(false)
    }
}

fn fact_fast(x: i128) -> Option<Fr> {
    if x < 0 {
        return None; // dominio
    }
    if x >= 34 {
        return Some(OV); // 34! no cabe en i128
    }
    Some(Fr::int(tables().fact[x as usize]))
}

fn fib_fast(x: i128) -> Fr {
    if x.unsigned_abs() > FIB_MAX as u128 {
        return OV;
    }
    let m = x.unsigned_abs() as usize;
    let f = tables().fib[m];
    Fr::int(if x < 0 && m.is_multiple_of(2) { -f } else { f })
}

fn binom_fast(n: i128, k: i128) -> Fr {
    if k < 0 || (n >= 0 && k > n) {
        return Fr::int(0);
    }
    let t = tables();
    if (0..=BINOM_MAX as i128).contains(&n) {
        return Fr::int(t.binom[n as usize][k as usize]);
    }
    if n < 0 {
        // C(−m, k) = (−1)^k C(m + k − 1, k)
        if let Some(top) = k.checked_sub(n).and_then(|x| x.checked_sub(1))
            && (0..=BINOM_MAX as i128).contains(&top)
        {
            let v = t.binom[top as usize][k as usize];
            return Fr::int(if k % 2 == 0 { v } else { -v });
        }
    }
    match binom(n, k) {
        Ok(q) => Fr::make(Some(q.num()), Some(q.den())),
        Err(_) => OV,
    }
}

/// Valor en el punto (n, k): `None` si no está definido, `Some(OV)` si no cabe en i128.
fn eval_at(t: &[G], i: usize, n: i128, k: i128) -> (Option<Fr>, usize) {
    let g = t[i];
    match g {
        G::N => (Some(Fr::int(n)), i + 1),
        G::K => (Some(Fr::int(k)), i + 1),
        G::One => (Some(Fr::int(1)), i + 1),
        G::Two => (Some(Fr::int(2)), i + 1),
        G::Three => (Some(Fr::int(3)), i + 1),
        G::Sum0 | G::Sum1 => {
            let body = i + 1;
            let end = subtree_end(t, body);
            let lo = if g == G::Sum0 { 0 } else { 1 };
            let mut acc = Fr::int(0);
            for kk in lo..=n {
                match eval_at(t, body, n, kk).0 {
                    Some(v) => acc = acc.add(v),
                    None => return (None, end),
                }
            }
            (Some(acc), end)
        }
        G::Neg | G::Fact | G::Fib => {
            let (x, j) = eval_at(t, i + 1, n, k);
            let v = x.and_then(|x| match g {
                G::Neg => Some(x.neg()),
                _ => match int_arg(x) {
                    Err(true) => Some(OV),
                    Err(false) => None,
                    Ok(a) if g == G::Fact => fact_fast(a),
                    Ok(a) => Some(fib_fast(a)),
                },
            });
            (v, j)
        }
        _ => {
            let (x, j) = eval_at(t, i + 1, n, k);
            let (y, j2) = eval_at(t, j, n, k);
            let v = match (x, y) {
                (Some(x), Some(y)) => match g {
                    G::Add => Some(x.add(y)),
                    G::Sub => Some(x.add(y.neg())),
                    G::Mul => Some(x.mul(y)),
                    G::Div => x.div(y),
                    G::Pow => match int_arg(y) {
                        Err(true) => Some(OV),
                        Err(false) => None,
                        Ok(e) => x.pow(e),
                    },
                    _ => match (int_arg(x), int_arg(y)) {
                        (Ok(a), Ok(b)) => Some(binom_fast(a, b)),
                        (Err(false), _) | (_, Err(false)) => None,
                        _ => Some(OV),
                    },
                },
                _ => None,
            };
            (v, j2)
        }
    }
}

/// Punto evaluado: valor, indefinido o desbordado.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Point {
    Val(Q),
    Undef,
    Overflow,
}

/// Valores en n = 0…NP−1.
pub fn values(t: &[G]) -> [Point; NP] {
    std::array::from_fn(|n| match eval_at(t, 0, n as i128, 0).0 {
        None => Point::Undef,
        Some(v) if v.is_ov() => Point::Overflow,
        Some(v) => Q::new(v.n, v.d).map_or(Point::Overflow, Point::Val),
    })
}

// ---- texto ----------------------------------------------------------------------------------

/// Texto que entiende [`crate::parse`].
pub fn to_text(t: &[G]) -> String {
    fn go(t: &[G], i: usize) -> (String, usize) {
        match t[i] {
            G::N => ("n".into(), i + 1),
            G::K => ("k".into(), i + 1),
            G::One => ("1".into(), i + 1),
            G::Two => ("2".into(), i + 1),
            G::Three => ("3".into(), i + 1),
            G::Sum0 | G::Sum1 => {
                let (b, j) = go(t, i + 1);
                let lo = if t[i] == G::Sum0 { 0 } else { 1 };
                (format!("sum(k, {lo}, n, {b})"), j)
            }
            G::Neg => {
                let (x, j) = go(t, i + 1);
                (format!("(-({x}))"), j)
            }
            G::Fact => {
                let (x, j) = go(t, i + 1);
                (format!("fact({x})"), j)
            }
            G::Fib => {
                let (x, j) = go(t, i + 1);
                (format!("fib({x})"), j)
            }
            g => {
                let (x, j) = go(t, i + 1);
                let (y, j2) = go(t, j);
                let s = match g {
                    G::Add => format!("({x} + {y})"),
                    G::Sub => format!("({x} - {y})"),
                    G::Mul => format!("({x} * {y})"),
                    G::Div => format!("({x} / {y})"),
                    G::Pow => format!("({x})^({y})"),
                    _ => format!("C({x}, {y})"),
                };
                (s, j2)
            }
        }
    }
    go(t, 0).0
}

// ---- aptitud --------------------------------------------------------------------------------

/// Sucesión objetivo: a(0…NP−1) (None si el término no cabe en i128).
pub type Target = [Option<i128>; NP];

fn ln1(x: f64) -> f64 {
    (x.abs() + 1.0).ln()
}

/// Comprueba con el evaluador exacto (enteros grandes) los puntos que desbordan i128.
fn exact_hits(t: &[G], target: &Target, points: &[usize]) -> usize {
    use crate::bigint::BigQ;
    use crate::exact::{self, ExactEnv, Limits};
    let mut a = crate::expr::Arena::new();
    let Some(v) = a.var_index("n") else { return 0 };
    let Ok(e) = crate::parse::parse(&mut a, &to_text(t)) else {
        return 0;
    };
    let mut env = ExactEnv::new(Limits::default());
    points
        .iter()
        .filter(|&&n| {
            let Some(w) = target[n] else { return false };
            env.set(v, BigQ::from_i128(n as i128));
            env.reset_steps();
            exact::eval(&a, e, &mut env).is_ok_and(|q| q == BigQ::from_i128(w))
        })
        .count()
}

/// (aciertos, aptitud)
pub fn fitness(t: &[G], target: &Target) -> (usize, f64) {
    let vals = values(t);
    let mut hits = 0;
    let mut close = 0.0;
    let mut overflow = Vec::new();
    let mut misses = 0;
    for (i, (v, w)) in vals.iter().zip(target).enumerate() {
        let Some(w) = w else { continue };
        match v {
            Point::Val(v) if v.is_int() && v.num() == *w => {
                hits += 1;
                close += 1.0;
            }
            Point::Val(v) => {
                misses += 1;
                let x = v.num() as f64 / v.den() as f64;
                let y = *w as f64;
                if x.signum() == y.signum() || y == 0.0 {
                    close += 1.0 - ((ln1(x) - ln1(y)).abs() / 4.0).min(1.0);
                }
            }
            Point::Overflow => overflow.push(i),
            Point::Undef => misses += 1,
        }
    }
    // los puntos que no caben en i128 se deciden con aritmética exacta, solo si todo lo
    // demás acierta (es caro y raro)
    if misses == 0 && !overflow.is_empty() && overflow.len() <= 8 {
        let h = exact_hits(t, target, &overflow);
        hits += h;
        close += h as f64;
    }
    let score = hits as f64 + 0.5 * close / NP as f64 - 0.004 * t.len() as f64;
    (hits, score)
}

fn known_points(target: &Target) -> usize {
    target.iter().filter(|x| x.is_some()).count()
}

// ---- operadores -----------------------------------------------------------------------------

fn random_tree(rng: &mut Rng, depth: usize, in_sum: bool, out: &mut Tree) {
    let leaf = depth == 0 || rng.below(10) < 3;
    if leaf {
        loop {
            let g = LEAVES[rng.below(LEAVES.len() as u64) as usize];
            if g != G::K || in_sum {
                // k aparece más a menudo dentro de las sumas
                out.push(if in_sum && rng.below(3) == 0 { G::K } else { g });
                return;
            }
        }
    }
    if rng.below(3) == 0 {
        let g = UNARY[rng.below(UNARY.len() as u64) as usize];
        if matches!(g, G::Sum0 | G::Sum1) && in_sum {
            out.push(G::Neg);
            random_tree(rng, depth - 1, in_sum, out);
            return;
        }
        out.push(g);
        let inner = in_sum || matches!(g, G::Sum0 | G::Sum1);
        random_tree(rng, depth - 1, inner, out);
    } else {
        out.push(BINARY[rng.below(BINARY.len() as u64) as usize]);
        random_tree(rng, depth - 1, in_sum, out);
        random_tree(rng, depth - 1, in_sum, out);
    }
}

fn new_tree(rng: &mut Rng) -> Tree {
    loop {
        let mut t = Vec::new();
        let depth = 2 + rng.below(4) as usize;
        random_tree(rng, depth, false, &mut t);
        if valid(&t) {
            return t;
        }
    }
}

fn random_node(rng: &mut Rng, t: &[G]) -> usize {
    rng.below(t.len() as u64) as usize
}

/// ¿Está el nodo `i` dentro del cuerpo de una suma?
fn inside_sum(t: &[G], i: usize) -> bool {
    let mut j = 0;
    while j < i {
        if matches!(t[j], G::Sum0 | G::Sum1) {
            let end = subtree_end(t, j);
            if i < end {
                return true;
            }
            j = end;
        } else {
            j += 1;
        }
    }
    false
}

fn splice(t: &[G], i: usize, sub: &[G]) -> Tree {
    let end = subtree_end(t, i);
    let mut out = Vec::with_capacity(t.len() - (end - i) + sub.len());
    out.extend_from_slice(&t[..i]);
    out.extend_from_slice(sub);
    out.extend_from_slice(&t[end..]);
    out
}

fn crossover(rng: &mut Rng, a: &[G], b: &[G]) -> Tree {
    let i = random_node(rng, a);
    let j = random_node(rng, b);
    splice(a, i, &b[j..subtree_end(b, j)])
}

fn mutate_subtree(rng: &mut Rng, a: &[G]) -> Tree {
    let i = random_node(rng, a);
    let mut sub = Vec::new();
    let depth = 1 + rng.below(3) as usize;
    random_tree(rng, depth, inside_sum(a, i), &mut sub);
    splice(a, i, &sub)
}

fn mutate_point(rng: &mut Rng, a: &[G]) -> Tree {
    let mut t = a.to_vec();
    let i = random_node(rng, &t);
    let pool: &[G] = match t[i].arity() {
        0 => &LEAVES,
        1 => &[G::Neg, G::Fact, G::Fib],
        _ => &BINARY,
    };
    if t[i].arity() == 1 && matches!(t[i], G::Sum0 | G::Sum1) {
        t[i] = if t[i] == G::Sum0 { G::Sum1 } else { G::Sum0 };
    } else {
        t[i] = pool[rng.below(pool.len() as u64) as usize];
    }
    t
}

/// Sustituye un subárbol por uno de sus hijos (reduce el tamaño).
fn hoist(rng: &mut Rng, a: &[G]) -> Tree {
    let i = random_node(rng, a);
    if a[i].arity() == 0 {
        return a.to_vec();
    }
    let mut c = i + 1;
    if a[i].arity() == 2 && rng.below(2) == 0 {
        c = subtree_end(a, c);
    }
    let child = a[c..subtree_end(a, c)].to_vec();
    splice(a, i, &child)
}

/// Variante sin bucles de sumas: `k` fuera de suma pasa a ser `n`.
fn repair(mut t: Tree) -> Tree {
    for i in 0..t.len() {
        if t[i] == G::K && !inside_sum(&t, i) {
            t[i] = G::N;
        }
    }
    t
}

/// Simplificación voraz: borra subárboles (sustituyéndolos por un hijo o una hoja) mientras
/// la fórmula siga acertando los mismos puntos.
pub fn simplify(t: &[G], target: &Target) -> Tree {
    let need = fitness(t, target).0;
    let mut cur = t.to_vec();
    loop {
        let mut improved = false;
        'scan: for i in 0..cur.len() {
            let end = subtree_end(&cur, i);
            let mut options: Vec<Vec<G>> = Vec::new();
            let mut c = i + 1;
            for _ in 0..cur[i].arity() {
                let ce = subtree_end(&cur, c);
                options.push(cur[c..ce].to_vec());
                c = ce;
            }
            for l in LEAVES {
                options.push(vec![l]);
            }
            for sub in options {
                if sub.len() >= end - i {
                    continue;
                }
                let cand = splice(&cur, i, &sub);
                if valid(&cand) && fitness(&cand, target).0 >= need {
                    cur = cand;
                    improved = true;
                    break 'scan;
                }
            }
        }
        if !improved {
            return cur;
        }
    }
}

// ---- especies --------------------------------------------------------------------------------

/// Una especie: cómo nacen, mutan y se cruzan sus genomas, y cómo se traducen a un árbol.
pub trait Species: Clone + Send + Sync {
    const NAME: &'static str;
    fn random(rng: &mut Rng) -> Self;
    fn mutate(&self, rng: &mut Rng) -> Self;
    fn cross(&self, other: &Self, rng: &mut Rng) -> Self;
    fn tree(&self) -> Tree;
    /// Vecinos para la búsqueda local (vacío: sin búsqueda local).
    fn neighbors(&self) -> Vec<Self> {
        Vec::new()
    }
}

/// Especie 1: árboles generales (programación genética clásica).
#[derive(Clone, Debug)]
pub struct Free(pub Tree);

impl Species for Free {
    const NAME: &'static str = "arboles";
    fn random(rng: &mut Rng) -> Self {
        Free(new_tree(rng))
    }
    fn mutate(&self, rng: &mut Rng) -> Self {
        loop {
            let c = match rng.below(100) {
                0..45 => mutate_subtree(rng, &self.0),
                45..85 => mutate_point(rng, &self.0),
                85..95 => hoist(rng, &self.0),
                _ => new_tree(rng),
            };
            let c = repair(c);
            if valid(&c) {
                return Free(c);
            }
        }
    }
    fn cross(&self, other: &Self, rng: &mut Rng) -> Self {
        for _ in 0..8 {
            let c = repair(crossover(rng, &self.0, &other.0));
            if valid(&c) {
                return Free(c);
            }
        }
        self.clone()
    }
    fn tree(&self) -> Tree {
        self.0.clone()
    }
}

/// Forma lineal αn + βk + γ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Lin {
    pub a: i8,
    pub b: i8,
    pub c: i8,
}

/// Factor de un término hipergeométrico.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Factor {
    Binom(Lin, Lin),
    Fact(Lin),
    Linear(Lin),
    /// base^(forma lineal), base ∈ {−1, 2, 3}
    Pow(i8, Lin),
}

/// Especie 2: sumas de términos hipergeométricos
/// `(num/den) · Σ_{k=0}^{n(−1)} Π factor^(±1)`, o solo el producto si `sum` es falso.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Hyper {
    pub num: i8,
    pub den: i8,
    pub sum: bool,
    /// Σ_{k=0}^{n−1} en lugar de Σ_{k=0}^{n}.
    pub shift: bool,
    /// (factor, divide)
    pub factors: Vec<(Factor, bool)>,
}

const MAX_FACTORS: usize = 5;
const BASES: [i8; 3] = [-1, 2, 3];

fn rlin(rng: &mut Rng, sum: bool) -> Lin {
    Lin {
        a: rng.below(3) as i8,
        b: if sum { rng.below(5) as i8 - 2 } else { 0 },
        c: rng.below(5) as i8 - 2,
    }
}

fn rfactor(rng: &mut Rng, sum: bool) -> Factor {
    match rng.below(10) {
        0..4 => Factor::Binom(rlin(rng, sum), rlin(rng, sum)),
        4..6 => Factor::Fact(rlin(rng, sum)),
        6..8 => Factor::Linear(rlin(rng, sum)),
        _ => Factor::Pow(BASES[rng.below(3) as usize], rlin(rng, sum)),
    }
}

fn tweak(rng: &mut Rng, l: Lin, sum: bool) -> Lin {
    let mut l = l;
    let d = if rng.below(2) == 0 { 1 } else { -1 };
    match rng.below(if sum { 3 } else { 2 }) {
        0 => l.a = (l.a + d).clamp(-3, 3),
        1 => l.c = (l.c + d).clamp(-3, 3),
        _ => l.b = (l.b + d).clamp(-3, 3),
    }
    l
}

/// Constante entera pequeña como árbol.
fn tconst(x: i64, out: &mut Tree) {
    match x {
        1 => out.push(G::One),
        2 => out.push(G::Two),
        3 => out.push(G::Three),
        x if x < 0 => {
            out.push(G::Neg);
            tconst(-x, out);
        }
        x if x % 3 == 0 => {
            out.extend([G::Mul, G::Three]);
            tconst(x / 3, out);
        }
        x if x % 2 == 0 => {
            out.extend([G::Mul, G::Two]);
            tconst(x / 2, out);
        }
        x => {
            out.extend([G::Add, G::One]);
            tconst(x - 1, out);
        }
    }
}

/// |coef|·var
fn tterm(coef: i8, var: Option<G>, out: &mut Tree) {
    let m = coef.unsigned_abs() as i64;
    match var {
        None => tconst(m, out),
        Some(v) if m == 1 => out.push(v),
        Some(v) => {
            out.push(G::Mul);
            tconst(m, out);
            out.push(v);
        }
    }
}

/// αn + βk + γ como árbol: (positivos) − (negativos).
fn tlin(l: Lin, out: &mut Tree) {
    let terms: Vec<(i8, Option<G>)> = [(l.a, Some(G::N)), (l.b, Some(G::K)), (l.c, None)]
        .into_iter()
        .filter(|t| t.0 != 0)
        .collect();
    let pos: Vec<(i8, Option<G>)> = terms.iter().copied().filter(|t| t.0 > 0).collect();
    let neg: Vec<(i8, Option<G>)> = terms.iter().copied().filter(|t| t.0 < 0).collect();
    let sum_of = |v: &[(i8, Option<G>)], out: &mut Tree| {
        for _ in 1..v.len() {
            out.push(G::Add);
        }
        for &(c, g) in v {
            tterm(c, g, out);
        }
    };
    match (pos.is_empty(), neg.is_empty()) {
        (true, true) => out.extend([G::Sub, G::One, G::One]), // 0
        (false, true) => sum_of(&pos, out),
        (true, false) => {
            out.push(G::Neg);
            sum_of(&neg, out);
        }
        (false, false) => {
            out.push(G::Sub);
            sum_of(&pos, out);
            sum_of(&neg, out);
        }
    }
}

fn tfactor(f: Factor, out: &mut Tree) {
    match f {
        Factor::Binom(x, y) => {
            out.push(G::Binom);
            tlin(x, out);
            tlin(y, out);
        }
        Factor::Fact(x) => {
            out.push(G::Fact);
            tlin(x, out);
        }
        Factor::Linear(x) => tlin(x, out),
        Factor::Pow(b, x) => {
            out.push(G::Pow);
            tconst(b as i64, out);
            tlin(x, out);
        }
    }
}

fn tproduct(fs: &[Factor], out: &mut Tree) {
    if fs.is_empty() {
        out.push(G::One);
        return;
    }
    for _ in 1..fs.len() {
        out.push(G::Mul);
    }
    for &f in fs {
        tfactor(f, out);
    }
}

impl Hyper {
    /// Factores efectivos: Σ_{k=0}^{n−1} T(k) se escribe Σ_{k=1}^{n} T(k − 1) (γ ← γ − β).
    fn effective(&self) -> Vec<(Factor, bool)> {
        let s = |l: Lin| Lin {
            c: (l.c - l.b).clamp(-9, 9),
            ..l
        };
        let shift = self.sum && self.shift;
        self.factors
            .iter()
            .map(|&(f, d)| {
                let f = if !shift {
                    f
                } else {
                    match f {
                        Factor::Binom(x, y) => Factor::Binom(s(x), s(y)),
                        Factor::Fact(x) => Factor::Fact(s(x)),
                        Factor::Linear(x) => Factor::Linear(s(x)),
                        Factor::Pow(b, x) => Factor::Pow(b, s(x)),
                    }
                };
                (f, d)
            })
            .collect()
    }
}

/// Biblioteca de factores frecuentes en sumas combinatorias (para la búsqueda local).
fn common_factors() -> Vec<Factor> {
    let l = |a, b, c| Lin { a, b, c };
    let lins = [
        l(1, 0, 0),
        l(0, 1, 0),
        l(0, 2, 0),
        l(1, 1, 0),
        l(1, -1, 0),
        l(1, -2, 0),
        l(0, 1, 1),
        l(0, 2, 1),
        l(1, 0, 1),
        l(0, 1, -1),
        l(1, 1, 1),
        l(1, -1, -1),
    ];
    let mut v = Vec::new();
    for &x in &lins {
        v.push(Factor::Fact(x));
        v.push(Factor::Linear(x));
    }
    for b in BASES {
        for x in [
            l(0, 1, 0),
            l(1, 0, 0),
            l(1, -1, 0),
            l(0, 2, 0),
            l(1, -1, -1),
        ] {
            v.push(Factor::Pow(b, x));
        }
    }
    let tops = [
        l(1, 0, 0),
        l(1, 1, 0),
        l(1, -1, 0),
        l(0, 2, 0),
        l(1, 0, 1),
        l(0, 1, 0),
    ];
    let bots = [
        l(0, 1, 0),
        l(0, 2, 0),
        l(0, 2, 1),
        l(1, -2, 0),
        l(0, 1, 1),
        l(1, -1, 0),
    ];
    for &t in &tops {
        for &b in &bots {
            if t != b {
                v.push(Factor::Binom(t, b));
            }
        }
    }
    v
}

fn lin_variants(x: Lin, sum: bool) -> Vec<Lin> {
    let mut v = Vec::new();
    for d in [-1i8, 1] {
        v.push(Lin {
            a: (x.a + d).clamp(-3, 3),
            ..x
        });
        v.push(Lin {
            c: (x.c + d).clamp(-3, 3),
            ..x
        });
        if sum {
            v.push(Lin {
                b: (x.b + d).clamp(-3, 3),
                ..x
            });
        }
    }
    v.retain(|&y| y != x);
    v
}

impl Hyper {
    /// Vecindario completo: cada coeficiente ±1, cambio de base, invertir o quitar un factor,
    /// añadir un factor de la biblioteca, desplazar la suma y cambiar la constante.
    fn all_neighbors(&self) -> Vec<Hyper> {
        let mut out = Vec::new();
        let sum = self.sum;
        for (i, &(f, d)) in self.factors.iter().enumerate() {
            let mut put = |nf: Factor, nd: bool| {
                let mut h = self.clone();
                h.factors[i] = (nf, nd);
                out.push(h);
            };
            match f {
                Factor::Binom(x, y) => {
                    for x2 in lin_variants(x, sum) {
                        put(Factor::Binom(x2, y), d);
                    }
                    for y2 in lin_variants(y, sum) {
                        put(Factor::Binom(x, y2), d);
                    }
                }
                Factor::Fact(x) => {
                    for x2 in lin_variants(x, sum) {
                        put(Factor::Fact(x2), d);
                    }
                }
                Factor::Linear(x) => {
                    for x2 in lin_variants(x, sum) {
                        put(Factor::Linear(x2), d);
                    }
                }
                Factor::Pow(b, x) => {
                    for x2 in lin_variants(x, sum) {
                        put(Factor::Pow(b, x2), d);
                    }
                    for b2 in BASES {
                        if b2 != b {
                            put(Factor::Pow(b2, x), d);
                        }
                    }
                }
            }
            put(f, !d);
            if self.factors.len() > 1 {
                let mut h = self.clone();
                h.factors.remove(i);
                out.push(h);
            }
        }
        if self.factors.len() < MAX_FACTORS {
            for f in common_factors() {
                if !sum && matches!(f, Factor::Binom(..)) {
                    continue;
                }
                for d in [false, true] {
                    let mut h = self.clone();
                    h.factors.push((f, d));
                    out.push(h);
                }
            }
        }
        let mut h = self.clone();
        h.shift = !h.shift;
        out.push(h);
        for (num, den) in [(1, 1), (-1, 1), (2, 1), (1, 2), (1, 3), (3, 1)] {
            if (num, den) != (self.num, self.den) {
                let mut h = self.clone();
                h.num = num;
                h.den = den;
                out.push(h);
            }
        }
        out
    }
}

impl Species for Hyper {
    fn neighbors(&self) -> Vec<Self> {
        self.all_neighbors()
    }
    const NAME: &'static str = "hipergeometrica";
    fn random(rng: &mut Rng) -> Self {
        let sum = rng.below(5) != 0;
        let nf = 1 + rng.below(3) as usize;
        Hyper {
            num: 1,
            den: 1,
            sum,
            shift: rng.below(4) == 0,
            factors: (0..nf)
                .map(|_| (rfactor(rng, sum), rng.below(4) == 0))
                .collect(),
        }
    }
    fn mutate(&self, rng: &mut Rng) -> Self {
        let mut h = self.clone();
        let nf = h.factors.len();
        let sum = h.sum;
        match rng.below(100) {
            0..50 if nf > 0 => {
                let i = rng.below(nf as u64) as usize;
                h.factors[i].0 = match h.factors[i].0 {
                    Factor::Binom(x, y) => {
                        if rng.below(2) == 0 {
                            Factor::Binom(tweak(rng, x, sum), y)
                        } else {
                            Factor::Binom(x, tweak(rng, y, sum))
                        }
                    }
                    Factor::Fact(x) => Factor::Fact(tweak(rng, x, sum)),
                    Factor::Linear(x) => Factor::Linear(tweak(rng, x, sum)),
                    Factor::Pow(b, x) => {
                        if rng.below(3) == 0 {
                            Factor::Pow(BASES[rng.below(3) as usize], x)
                        } else {
                            Factor::Pow(b, tweak(rng, x, sum))
                        }
                    }
                };
            }
            50..62 if nf < MAX_FACTORS => {
                let f = rfactor(rng, sum);
                h.factors.push((f, rng.below(3) == 0));
            }
            62..72 if nf > 1 => {
                h.factors.remove(rng.below(nf as u64) as usize);
            }
            72..80 if nf > 0 => {
                let i = rng.below(nf as u64) as usize;
                h.factors[i].1 = !h.factors[i].1;
            }
            80..86 if nf > 0 => {
                let i = rng.below(nf as u64) as usize;
                h.factors[i].0 = rfactor(rng, sum);
            }
            86..91 => h.shift = !h.shift,
            91..96 => {
                h.num = [1, -1, 2, 3, -2][rng.below(5) as usize];
                h.den = [1, 1, 2, 3, 4, 6][rng.below(6) as usize];
            }
            _ => return Hyper::random(rng),
        }
        h
    }
    fn cross(&self, other: &Self, rng: &mut Rng) -> Self {
        let mut h = self.clone();
        if h.sum != other.sum {
            return h;
        }
        let mut pool: Vec<(Factor, bool)> = self.factors.clone();
        pool.extend(other.factors.iter().copied());
        let n = 1 + rng.below(MAX_FACTORS.min(pool.len()) as u64) as usize;
        h.factors = (0..n)
            .map(|_| pool[rng.below(pool.len() as u64) as usize])
            .collect();
        h
    }
    fn tree(&self) -> Tree {
        let fs = self.effective();
        let num: Vec<Factor> = fs.iter().filter(|f| !f.1).map(|f| f.0).collect();
        let den: Vec<Factor> = fs.iter().filter(|f| f.1).map(|f| f.0).collect();
        let mut body = Vec::new();
        if den.is_empty() {
            tproduct(&num, &mut body);
        } else {
            body.push(G::Div);
            tproduct(&num, &mut body);
            tproduct(&den, &mut body);
        }
        let mut t = Vec::new();
        if self.den != 1 {
            t.push(G::Div);
        }
        if self.num != 1 {
            t.push(G::Mul);
            tconst(self.num as i64, &mut t);
        }
        if self.sum {
            t.push(if self.shift { G::Sum1 } else { G::Sum0 });
            t.extend(body);
        } else {
            t.extend(body);
        }
        if self.den != 1 {
            tconst(self.den as i64, &mut t);
        }
        t
    }
}

// ---- evolución ------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Params {
    pub population: usize,
    pub islands: usize,
    pub time_limit: Duration,
    pub seed: u64,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    /// Mejor individuo (simplificado si acierta todos los puntos).
    pub best: Tree,
    pub species: &'static str,
    pub hits: usize,
    pub points: usize,
    pub generations: u64,
    pub evaluations: u64,
    pub elapsed: Duration,
}

impl Outcome {
    pub fn solved(&self) -> bool {
        self.hits == self.points
    }
}

type Scored<S> = (f64, usize, S);

/// Generaciones sin mejora tras las que una isla se renueva (salvo la élite).
const STALE_GENERATIONS: u32 = 40;
/// Individuos de cada isla que reciben búsqueda local en cada generación.
const LOCAL_SEARCH: usize = 3;

/// Evoluciona una especie hasta acertar todos los puntos conocidos o agotar el tiempo.
pub fn evolve<S: Species>(target: &Target, prm: &Params) -> Outcome {
    let t0 = Instant::now();
    let points = known_points(target);
    let stop = AtomicBool::new(false);
    let best: Mutex<(f64, usize, Tree)> = Mutex::new((f64::MIN, 0, vec![G::N]));
    let stats = Mutex::new((0u64, 0u64));
    let score = |s: &S| -> (f64, usize) {
        let t = s.tree();
        if !valid(&t) {
            return (f64::MIN, 0);
        }
        let (h, f) = fitness(&t, target);
        (f, h)
    };
    std::thread::scope(|sc| {
        for island in 0..prm.islands.max(1) {
            let (stop, best, stats, score) = (&stop, &best, &stats, &score);
            sc.spawn(move || {
                let mut rng = Rng::new(prm.seed ^ (island as u64 + 1).wrapping_mul(0x9E37_79B9));
                let mut pop: Vec<Scored<S>> = (0..prm.population)
                    .map(|_| {
                        let s = S::random(&mut rng);
                        let (f, h) = score(&s);
                        (f, h, s)
                    })
                    .collect();
                let (mut gens, mut evals) = (0u64, prm.population as u64);
                let (mut island_best, mut stale) = (f64::MIN, 0u32);
                while !stop.load(Ordering::Relaxed) && t0.elapsed() < prm.time_limit {
                    pop.sort_by(|a, b| b.0.total_cmp(&a.0));
                    {
                        let mut b = best.lock().unwrap();
                        if pop[0].0 > b.0 {
                            *b = (pop[0].0, pop[0].1, pop[0].2.tree());
                        }
                    }
                    if pop[0].1 == points {
                        stop.store(true, Ordering::Relaxed);
                        break;
                    }
                    let elite = (prm.population / 50).max(2);
                    // isla estancada: se conserva la élite y se renueva el resto
                    if pop[0].0 > island_best + 1e-9 {
                        island_best = pop[0].0;
                        stale = 0;
                    } else {
                        stale += 1;
                    }
                    if stale > STALE_GENERATIONS {
                        for slot in pop.iter_mut().skip(elite) {
                            let s = S::random(&mut rng);
                            let (f, h) = score(&s);
                            *slot = (f, h, s);
                        }
                        evals += (prm.population - elite) as u64;
                        stale = 0;
                    }
                    // búsqueda local (memética) sobre los mejores: mejor vecino mientras mejore
                    for j in 0..LOCAL_SEARCH.min(pop.len()) {
                        for _ in 0..8 {
                            let nb = pop[j].2.neighbors();
                            evals += nb.len() as u64;
                            let cand = nb
                                .into_iter()
                                .map(|s| {
                                    let (f, h) = score(&s);
                                    (f, h, s)
                                })
                                .max_by(|a, b| a.0.total_cmp(&b.0));
                            match cand {
                                Some(c) if c.0 > pop[j].0 + 1e-9 => pop[j] = c,
                                _ => break,
                            }
                        }
                    }
                    let mut next: Vec<Scored<S>> = pop[..elite].to_vec();
                    while next.len() < prm.population {
                        // torneo de 5 (la población está ordenada: menor índice = mejor)
                        let mut pick = || {
                            (0..5)
                                .map(|_| rng.below(pop.len() as u64) as usize)
                                .min()
                                .unwrap()
                        };
                        let (ia, ib) = (pick(), pick());
                        let child = if rng.below(100) < 40 {
                            pop[ia].2.cross(&pop[ib].2, &mut rng)
                        } else {
                            pop[ia].2.mutate(&mut rng)
                        };
                        let (f, h) = score(&child);
                        evals += 1;
                        next.push((f, h, child));
                    }
                    pop = next;
                    gens += 1;
                }
                let mut st = stats.lock().unwrap();
                st.0 = st.0.max(gens);
                st.1 += evals;
            });
        }
    });
    let (_, hits, tree) = best.into_inner().unwrap();
    let (gens, evals) = stats.into_inner().unwrap();
    let best = if hits == points {
        simplify(&tree, target)
    } else {
        tree
    };
    Outcome {
        hits: fitness(&best, target).0,
        best,
        species: S::NAME,
        points,
        generations: gens,
        evaluations: evals,
        elapsed: t0.elapsed(),
    }
}

/// Las dos especies en secuencia: primero la hipergeométrica (`share` del tiempo) y, si no
/// resuelve, árboles generales con el resto.
pub fn evolve_all(target: &Target, prm: &Params, share: f64) -> Outcome {
    let first = Params {
        time_limit: prm.time_limit.mul_f64(share),
        ..prm.clone()
    };
    let o = evolve::<Hyper>(target, &first);
    if o.solved() {
        return o;
    }
    let second = Params {
        time_limit: prm.time_limit.saturating_sub(o.elapsed),
        ..prm.clone()
    };
    let o2 = evolve::<Free>(target, &second);
    if o2.solved() || o2.hits > o.hits {
        o2
    } else {
        o
    }
}
