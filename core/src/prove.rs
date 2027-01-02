// SPDX-License-Identifier: GPL-3.0-or-later
//! Verificación exacta y demostración de identidades `L(n) = R(n)` para todo n ≥ 0.
//!
//! ## Demostración: método de las sucesiones C-finitas
//!
//! Una sucesión es **C-finita de orden ≤ r a partir de s** si cumple una recurrencia lineal
//! con coeficientes constantes `a(m+r) = c₀a(m) + … + c_{r−1}a(m+r−1)` para todo m ≥ s.
//! Propiedades clásicas (cierre), que [`order`] aplica leyendo la fórmula:
//!
//! | Expresión | Cota de orden |
//! |---|---|
//! | constante | 1 |
//! | `n`, polinomio de grado d | d + 1 |
//! | `c^(αn+β)` (c constante) | 1 |
//! | `fib(αn+β)` | 2 |
//! | `C(αn+β, k)` (k constante) | k + 1 (es un polinomio de grado k) |
//! | `C(A, k)` (A entera y C-finita) | Σ_{i=0..k} C(r_A + i − 1, i) (polinomio de grado k en A) |
//! | `A / c^(αn+β)` | r_A (es A · (1/c)^(αn+β)) |
//! | `A ± B` | r_A + r_B |
//! | `A · B` | r_A · r_B |
//! | `A^k` (k natural constante) | C(r_A + k − 1, k) |
//! | `A / c` (c constante no nula) | r_A |
//! | `Σ_{k=lo}^{n+c} f(k)` | r_f + 1 |
//!
//! Entonces `D = L − R` cumple una recurrencia de orden ≤ r = r_L + r_R a partir de
//! s = max(s_L, s_R). **Si D se anula en n = 0, …, s + r − 1, se anula para todo n ≥ 0**:
//! la recurrencia determina cada término a partir de los r anteriores. Es una demostración
//! completa, no una comprobación estadística.
//!
//! ## Cuando no se puede demostrar
//!
//! Si algún lado no es C-finito según estas reglas (`n!`, `C(2n, n)`, divisiones entre
//! expresiones con `n`…), se comprueban exactamente n = 0…N y el resultado es una
//! **conjetura** con N valores, o se **descarta** con un contraejemplo.

use std::fmt;

use crate::bigint::BigQ;
use crate::eval::{Env, eval};
use crate::exact::{self, ExactEnv, Limits};
use crate::expr::{Arena, Id, Node};
use crate::rational::Q;

/// Cota de orden C-finito y punto desde el que vale la recurrencia.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub r: u64,
    pub start: i64,
}

/// Órdenes mayores no se intentan demostrar (habría que comprobar demasiados términos).
pub const MAX_ORDER: u64 = 400;
/// Términos comprobados para una conjetura.
pub const CONJECTURE_TERMS: i64 = 80;

fn closed_value(a: &Arena, id: Id) -> Option<Q> {
    if !a.is_closed(id) {
        return None;
    }
    eval(a, id, &mut Env::new()).ok()
}

fn closed_int(a: &Arena, id: Id) -> Option<i128> {
    closed_value(a, id)?.to_int()
}

/// ¿Aparece la variable `v` libre en la expresión?
fn mentions(a: &Arena, id: Id, v: u8) -> bool {
    match a.get(id) {
        Node::Var(x) => x == v,
        Node::Num(..) => false,
        Node::Sum { var, lo, hi, body } => {
            mentions(a, lo, v) || mentions(a, hi, v) || (var != v && mentions(a, body, v))
        }
        n => {
            let (k, c) = n.kids();
            k[..c].iter().any(|&x| mentions(a, x, v))
        }
    }
}

/// Si la expresión es afín en `v` (α·v + β), devuelve (α, β).
pub fn affine(a: &Arena, id: Id, v: u8) -> Option<(Q, Q)> {
    if !mentions(a, id, v) {
        return closed_value(a, id).map(|c| (Q::ZERO, c));
    }
    match a.get(id) {
        Node::Var(x) if x == v => Some((Q::ONE, Q::ZERO)),
        Node::Neg(x) => {
            let (p, q) = affine(a, x, v)?;
            Some((p.neg().ok()?, q.neg().ok()?))
        }
        Node::Add(x, y) | Node::Sub(x, y) => {
            let ((p1, q1), (p2, q2)) = (affine(a, x, v)?, affine(a, y, v)?);
            if matches!(a.get(id), Node::Add(..)) {
                Some((p1.add(p2).ok()?, q1.add(q2).ok()?))
            } else {
                Some((p1.sub(p2).ok()?, q1.sub(q2).ok()?))
            }
        }
        Node::Mul(x, y) => {
            let ((p1, q1), (p2, q2)) = (affine(a, x, v)?, affine(a, y, v)?);
            match (p1 == Q::ZERO, p2 == Q::ZERO) {
                (true, _) => Some((p2.mul(q1).ok()?, q2.mul(q1).ok()?)),
                (_, true) => Some((p1.mul(q2).ok()?, q1.mul(q2).ok()?)),
                _ => None,
            }
        }
        Node::Div(x, y) => {
            let c = closed_value(a, y)?;
            let (p, q) = affine(a, x, v)?;
            Some((p.div(c).ok()?, q.div(c).ok()?))
        }
        // Σ_{k=lo}^{αv+β} c = c · (αv + β − lo + 1), si el número de términos nunca es
        // negativo para v ≥ 0 (una suma vacía vale 0, no un número negativo de veces c).
        Node::Sum { var, lo, hi, body } => {
            if mentions(a, body, var) || mentions(a, body, v) {
                return None;
            }
            let c = closed_value(a, body)?;
            let lo = closed_int(a, lo)?;
            let (p, q) = int_affine(a, hi, v)?;
            let count0 = q.checked_sub(lo)?.checked_add(1)?;
            if p < 0 || count0 < 0 {
                return None;
            }
            let (p, count0) = (Q::int(p), Q::int(count0));
            Some((c.mul(p).ok()?, c.mul(count0).ok()?))
        }
        _ => None,
    }
}

fn int_affine(a: &Arena, id: Id, v: u8) -> Option<(i128, i128)> {
    let (p, q) = affine(a, id, v)?;
    Some((p.to_int()?, q.to_int()?))
}

/// ¿Toma la expresión valores enteros para todo valor entero ≥ 0 de `v` (y siempre está
/// definida)? Comprobación estructural y conservadora: sin divisiones ni exponentes negativos.
pub fn int_valued(a: &Arena, id: Id, v: u8) -> bool {
    if !mentions(a, id, v) {
        return closed_value(a, id).is_some_and(|q| q.is_int());
    }
    match a.get(id) {
        Node::Var(x) => x == v,
        Node::Neg(x) => int_valued(a, x, v),
        Node::Add(x, y) | Node::Sub(x, y) | Node::Mul(x, y) => {
            int_valued(a, x, v) && int_valued(a, y, v)
        }
        Node::Pow(b, e) => match closed_int(a, e) {
            Some(k) => k >= 0 && int_valued(a, b, v),
            None => {
                closed_value(a, b).is_some_and(|c| c.is_int())
                    && int_affine(a, e, v).is_some_and(|(al, be)| al >= 0 && be >= 0)
            }
        },
        Node::Fib(x) => int_valued(a, x, v),
        Node::Binom(x, k) => int_valued(a, x, v) && int_valued(a, k, v),
        Node::Sum { var, lo, hi, body } => {
            closed_int(a, lo).is_some()
                && int_affine(a, hi, v).is_some()
                && !mentions(a, body, v)
                && int_valued(a, body, var)
        }
        _ => false,
    }
}

fn binom_u(n: u64, k: u64) -> Option<u64> {
    let mut acc: u128 = 1;
    for i in 0..k {
        acc = acc * (n - i) as u128 / (i + 1) as u128;
        if acc > MAX_ORDER as u128 * 1000 {
            return None;
        }
    }
    Some(acc as u64)
}

/// Cota de orden C-finito de la expresión vista como sucesión en la variable `v`,
/// o `None` si estas reglas no permiten asegurar que es C-finita.
pub fn order(a: &Arena, id: Id, v: u8) -> Option<Order> {
    let cap = |o: Order| (o.r <= MAX_ORDER).then_some(o);
    if !mentions(a, id, v) {
        // Constante: debe estar definida (si no, la sucesión no existe).
        return closed_value(a, id).map(|_| Order { r: 1, start: 0 });
    }
    let o = match a.get(id) {
        Node::Var(x) if x == v => Order { r: 2, start: 0 },
        Node::Neg(x) => order(a, x, v)?,
        Node::Add(x, y) | Node::Sub(x, y) => {
            let (p, q) = (order(a, x, v)?, order(a, y, v)?);
            Order {
                r: p.r + q.r,
                start: p.start.max(q.start),
            }
        }
        Node::Mul(x, y) => {
            let (p, q) = (order(a, x, v)?, order(a, y, v)?);
            Order {
                r: p.r.checked_mul(q.r)?,
                start: p.start.max(q.start),
            }
        }
        Node::Div(x, y) => {
            if let Some(c) = closed_value(a, y) {
                if c == Q::ZERO {
                    return None;
                }
                order(a, x, v)?
            } else {
                // x / c^(αn+β) = x · (1/c)^(αn+β): una geométrica de orden 1 (c ≠ 0).
                let Node::Pow(b, e) = a.get(y) else {
                    return None;
                };
                let c = closed_value(a, b)?;
                if c == Q::ZERO || closed_int(a, e).is_some() {
                    return None;
                }
                int_affine(a, e, v)?;
                order(a, x, v)?
            }
        }
        Node::Pow(b, e) => {
            if let Some(k) = closed_int(a, e) {
                if k < 0 {
                    return None;
                }
                let p = order(a, b, v)?;
                let r = if k == 0 {
                    1
                } else {
                    binom_u(p.r + k as u64 - 1, k as u64)?
                };
                Order { r, start: p.start }
            } else {
                let c = closed_value(a, b)?;
                let (al, be) = int_affine(a, e, v)?;
                if c == Q::ZERO && (al < 0 || be < 0) {
                    return None;
                }
                Order { r: 1, start: 0 }
            }
        }
        Node::Fib(x) => {
            int_affine(a, x, v)?;
            Order { r: 2, start: 0 }
        }
        Node::Binom(x, k) => {
            let k = closed_int(a, k)?;
            if k < 0 {
                Order { r: 1, start: 0 }
            } else if int_affine(a, x, v).is_some() {
                // C(αn+β, k): polinomio de grado k en n.
                Order {
                    r: k as u64 + 1,
                    start: 0,
                }
            } else {
                // C(x, k) con x entero y C-finita: polinomio de grado k en x, es decir,
                // combinación de x⁰, …, x^k → orden ≤ Σᵢ C(r+i−1, i).
                if !int_valued(a, x, v) {
                    return None;
                }
                let p = order(a, x, v)?;
                let mut r = 1u64;
                for i in 1..=k as u64 {
                    r = r.checked_add(binom_u(p.r + i - 1, i)?)?;
                }
                Order { r, start: p.start }
            }
        }
        Node::Sum { var, lo, hi, body } => {
            let lo = closed_int(a, lo)?;
            let (al, c) = int_affine(a, hi, v)?;
            if al != 1 || mentions(a, body, v) {
                return None;
            }
            let f = order(a, body, var)?;
            let start = (lo - c).max(f.start as i128 - c) + 1;
            Order {
                r: f.r + 1,
                start: i64::try_from(start.max(0)).ok()?,
            }
        }
        _ => return None,
    };
    cap(o)
}

// ---- verdict -------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Proved for every n ≥ 0 by the C-finite method.
    Proved {
        order: u64,
        start: i64,
        checked: i64,
    },
    /// Matches exactly at `checked` consecutive values from n = 0 (at `undefined` of them
    /// both sides are undefined). Not proved.
    Conjecture { checked: i64, undefined: i64 },
    /// Counterexample.
    Refuted { n: i64, lhs: String, rhs: String },
    /// Could not be evaluated far enough (resources exhausted in the first values).
    Undecided { checked: i64 },
}

impl Verdict {
    /// State written in the logs (`discoveries/*.log`), padded to 10 characters there.
    pub fn tag(&self) -> &'static str {
        match self {
            Verdict::Proved { .. } => "PROVED",
            Verdict::Conjecture { .. } => "CONJECTURE",
            Verdict::Refuted { .. } => "REFUTED",
            Verdict::Undecided { .. } => "UNDECIDED",
        }
    }
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Verdict::Proved {
                order,
                start,
                checked,
            } => write!(
                f,
                "PROVED for every n ≥ 0 (C-finite method: order ≤ {order} from n = {start}; {checked} exact terms)"
            ),
            Verdict::Conjecture { checked, undefined } => {
                write!(f, "CONJECTURE: matches exactly at n = 0..{}", checked - 1)?;
                if *undefined > 0 {
                    write!(f, " ({undefined} points undefined on both sides)")?;
                }
                Ok(())
            }
            Verdict::Refuted { n, lhs, rhs } => write!(f, "REFUTED: at n = {n}, {lhs} ≠ {rhs}"),
            Verdict::Undecided { checked } => {
                write!(
                    f,
                    "UNDECIDED: only n = 0..{} could be evaluated",
                    checked - 1
                )
            }
        }
    }
}

enum Cmp {
    Equal,
    BothUndef,
    Differ(String, String),
    Resources,
}

fn compare_at(a: &Arena, l: Id, r: Id, v: u8, n: i64, env: &mut ExactEnv) -> Cmp {
    env.set(v, BigQ::from_i128(n as i128));
    env.reset_steps();
    let x = exact::eval(a, l, env);
    env.reset_steps();
    let y = exact::eval(a, r, env);
    let show = |e: &Result<BigQ, crate::rational::Error>| match e {
        Ok(q) => q.to_string(),
        Err(err) => format!("indefinido ({err})"),
    };
    match (&x, &y) {
        (Ok(p), Ok(q)) if p == q => Cmp::Equal,
        (Err(e1), Err(e2)) if e1.is_math() && e2.is_math() => Cmp::BothUndef,
        (Err(e), _) | (_, Err(e)) if !e.is_math() => Cmp::Resources,
        _ => Cmp::Differ(show(&x), show(&y)),
    }
}

/// Verifica `L(v) = R(v)` para v ≥ 0.
pub fn verify(a: &Arena, l: Id, r: Id, v: u8) -> Verdict {
    verify_with(a, l, r, v, Limits::default(), CONJECTURE_TERMS)
}

pub fn verify_with(a: &Arena, l: Id, r: Id, v: u8, lim: Limits, conj_terms: i64) -> Verdict {
    let mut env = ExactEnv::new(lim);
    // 1. ¿Demostrable?
    if let (Some(ol), Some(or)) = (order(a, l, v), order(a, r, v)) {
        let rr = ol.r + or.r;
        let start = ol.start.max(or.start);
        let need = start + rr as i64 + 2; // dos términos de margen
        let mut ok = true;
        for n in 0..need {
            match compare_at(a, l, r, v, n, &mut env) {
                Cmp::Equal => {}
                Cmp::Differ(x, y) => return Verdict::Refuted { n, lhs: x, rhs: y },
                // Un lado C-finito siempre está definido: si no, las reglas no aplican.
                Cmp::BothUndef | Cmp::Resources => {
                    ok = false;
                    break;
                }
            }
        }
        if ok {
            return Verdict::Proved {
                order: rr,
                start,
                checked: need,
            };
        }
    }
    // 2. Conjetura: comprobación exacta de los primeros valores.
    let (mut checked, mut undefined) = (0, 0);
    for n in 0..conj_terms {
        match compare_at(a, l, r, v, n, &mut env) {
            Cmp::Equal => {}
            Cmp::BothUndef => undefined += 1,
            Cmp::Differ(x, y) => return Verdict::Refuted { n, lhs: x, rhs: y },
            Cmp::Resources => break,
        }
        checked += 1;
    }
    if checked >= conj_terms.min(30) {
        Verdict::Conjecture { checked, undefined }
    } else {
        Verdict::Undecided { checked }
    }
}
