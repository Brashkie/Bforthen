// SPDX-License-Identifier: GPL-3.0-or-later
//! Huellas semánticas.
//!
//! La huella de una expresión es su comportamiento en un conjunto fijo de puntos
//! enteros `n = 0, …, 23` (los naturales: las identidades de combinatoria se
//! enuncian para n ≥ 0), resumido en un hash de 61 bits.
//!
//! En cada punto se evalúa en **doble vía**:
//! - **residuo módulo p = 2⁶¹ − 1**: nunca se desborda, así que permite seguir
//!   calculando donde los enteros exactos ya no caben (n!, potencias enormes…);
//! - **valor exacto** (`Q`) mientras quepa en `i128`: hace falta para los argumentos
//!   que deben ser enteros reales (exponentes, factoriales, Fibonacci, binomiales,
//!   límites de `sum`).
//!
//! Resultado por punto ([`Point`]):
//! - `Val(r)`: el valor existe y vale r módulo p;
//! - `Undef`: la expresión no está definida (división entre cero, dominio…);
//! - `Unknown`: no se puede saber sin el valor exacto, que se desbordó.
//!
//! Dos expresiones con la misma huella son **candidatas** a ser iguales, no iguales
//! demostradas (ver docs/VERIFICACION.md). Para polinomios de grado < 24, coincidir
//! en los 24 puntos sí implica igualdad, salvo un múltiplo de p (verificación exacta: fase 0.4).

use crate::eval;
use crate::expr::{Arena, Id, Node};
use crate::modp::{self, P};
use crate::rational::{Error, Q};
use crate::rng::Rng;

/// Puntos de evaluación por defecto: n = 0..=23.
pub const DEFAULT_POINTS: std::ops::RangeInclusive<i64> = 0..=23;
/// Pasos máximos por punto (iteraciones de `sum`, `n!`, `C(n,k)`).
pub const MAX_STEPS: u64 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Point {
    Val(u64),
    Undef,
    Unknown,
}

/// Valor en un punto: residuo y, si cabe, valor exacto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dual {
    pub r: u64,
    pub exact: Option<Q>,
}

impl Dual {
    fn int(i: i128) -> Dual {
        Dual {
            r: modp::from_i128(i),
            exact: Some(Q::int(i)),
        }
    }
}

type DR = Result<Dual, Point>;

/// Espacio de huellas: variable libre, puntos y base del hash.
/// Solo son comparables huellas calculadas con el mismo espacio.
#[derive(Clone, Debug)]
pub struct Space {
    pub var: u8,
    pub points: Vec<i64>,
    z: u64,
}

impl Space {
    pub fn new(var: u8, seed: u64) -> Space {
        let mut rng = Rng::new(seed);
        let z = 2 + rng.below(P - 3);
        Space {
            var,
            points: DEFAULT_POINTS.collect(),
            z,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fingerprint {
    /// Hash polinómico universal de la traza (< 2⁶¹).
    pub hash: u64,
    /// Puntos con resultado `Unknown`: cuantos más, menos informativa es la huella.
    pub unknown: u16,
}

/// Resultado detallado en cada punto (residuo y valor exacto si se conoce).
pub fn trace_full(a: &Arena, id: Id, sp: &Space) -> Vec<Result<Dual, Point>> {
    let mut cx = Ctx {
        env: vec![None; 256],
        steps: 0,
    };
    sp.points
        .iter()
        .map(|&n| {
            cx.env[sp.var as usize] = Some(Dual::int(n as i128));
            cx.steps = MAX_STEPS;
            dv(a, id, &mut cx)
        })
        .collect()
}

/// Resultado en cada punto.
pub fn trace(a: &Arena, id: Id, sp: &Space) -> Vec<Point> {
    trace_full(a, id, sp)
        .into_iter()
        .map(|r| r.map_or_else(|e| e, |d| Point::Val(d.r)))
        .collect()
}

/// Huella: hash de la traza. Cada punto aporta dos coeficientes (residuo, etiqueta)
/// a un polinomio evaluado en la base aleatoria `z`, así que dos trazas distintas
/// colisionan con probabilidad ≤ 2·puntos/p ≈ 2·10⁻¹⁷.
pub fn fingerprint(a: &Arena, id: Id, sp: &Space) -> Fingerprint {
    let mut h = 0u64;
    let mut unknown = 0u16;
    for p in trace(a, id, sp) {
        let (r, tag) = match p {
            Point::Val(r) => (r, 1),
            Point::Undef => (0, 2),
            Point::Unknown => {
                unknown += 1;
                (0, 3)
            }
        };
        h = modp::add(modp::mul(h, sp.z), r);
        h = modp::add(modp::mul(h, sp.z), tag);
    }
    Fingerprint { hash: h, unknown }
}

// ---- evaluador doble ------------------------------------------------------------

struct Ctx {
    env: Vec<Option<Dual>>,
    steps: u64,
}

impl Ctx {
    fn spend(&mut self, n: u128) -> Result<(), Point> {
        if n > self.steps as u128 {
            return Err(Point::Unknown);
        }
        self.steps -= n as u64;
        Ok(())
    }
}

fn lift(e: Error) -> Point {
    if e.is_math() {
        Point::Undef
    } else {
        Point::Unknown
    }
}

/// Argumento que debe ser un entero real: requiere el valor exacto.
fn exact_int(d: Dual) -> Result<i128, Point> {
    match d.exact {
        None => Err(Point::Unknown),
        Some(q) => q.to_int().ok_or(Point::Undef),
    }
}

fn both(x: Option<Q>, y: Option<Q>, f: fn(Q, Q) -> Result<Q, Error>) -> Option<Q> {
    f(x?, y?).ok()
}

fn dv(a: &Arena, id: Id, cx: &mut Ctx) -> DR {
    match a.get(id) {
        Node::Num(n, d) => {
            let q = Q::new(n as i128, d as i128).map_err(lift)?;
            Ok(Dual {
                r: modp::from_q(q).ok_or(Point::Unknown)?,
                exact: Some(q),
            })
        }
        Node::Var(v) => cx.env[v as usize].ok_or(Point::Undef),
        Node::Neg(x) => {
            let v = dv(a, x, cx)?;
            Ok(Dual {
                r: modp::neg(v.r),
                exact: v.exact.and_then(|q| q.neg().ok()),
            })
        }
        Node::Add(x, y) => {
            let (p, q) = (dv(a, x, cx)?, dv(a, y, cx)?);
            Ok(Dual {
                r: modp::add(p.r, q.r),
                exact: both(p.exact, q.exact, Q::add),
            })
        }
        Node::Sub(x, y) => {
            let (p, q) = (dv(a, x, cx)?, dv(a, y, cx)?);
            Ok(Dual {
                r: modp::sub(p.r, q.r),
                exact: both(p.exact, q.exact, Q::sub),
            })
        }
        Node::Mul(x, y) => {
            let (p, q) = (dv(a, x, cx)?, dv(a, y, cx)?);
            Ok(Dual {
                r: modp::mul(p.r, q.r),
                exact: both(p.exact, q.exact, Q::mul),
            })
        }
        Node::Div(x, y) => {
            let (p, q) = (dv(a, x, cx)?, dv(a, y, cx)?);
            divide(p, q)
        }
        Node::Pow(b, e) => {
            let bv = dv(a, b, cx)?;
            let k = exact_int(dv(a, e, cx)?)?;
            power(bv, k)
        }
        Node::Fact(x) => {
            let k = exact_int(dv(a, x, cx)?)?;
            if k < 0 {
                return Err(Point::Undef);
            }
            // k ≥ p ⇒ p divide a k! ⇒ residuo 0.
            let r = if k >= P as i128 {
                0
            } else {
                cx.spend(k as u128)?;
                (2..=k as u64).fold(1, modp::mul)
            };
            Ok(Dual {
                r,
                exact: eval::fact(k).ok(),
            })
        }
        Node::Fib(x) => {
            let k = exact_int(dv(a, x, cx)?)?;
            Ok(Dual {
                r: modp::fib(k),
                exact: eval::fib(k).ok(),
            })
        }
        Node::Binom(n, k) => {
            let n = exact_int(dv(a, n, cx)?)?;
            let k = exact_int(dv(a, k, cx)?)?;
            binomial(n, k, cx)
        }
        Node::Sum { var, lo, hi, body } => {
            let lo = exact_int(dv(a, lo, cx)?)?;
            let hi = exact_int(dv(a, hi, cx)?)?;
            if hi < lo {
                return Ok(Dual::int(0));
            }
            let terms = hi
                .checked_sub(lo)
                .and_then(|t| t.checked_add(1))
                .ok_or(Point::Unknown)?;
            cx.spend(terms as u128)?;
            let saved = cx.env[var as usize];
            let mut acc = Dual::int(0);
            let mut i = lo;
            let result = loop {
                cx.env[var as usize] = Some(Dual::int(i));
                match dv(a, body, cx) {
                    Ok(v) => {
                        acc = Dual {
                            r: modp::add(acc.r, v.r),
                            exact: both(acc.exact, v.exact, Q::add),
                        };
                    }
                    Err(e) => break Err(e),
                }
                if i == hi {
                    break Ok(acc);
                }
                i += 1;
            };
            cx.env[var as usize] = saved;
            result
        }
    }
}

fn divide(p: Dual, q: Dual) -> DR {
    if q.r == 0 {
        // Exactamente cero ⇒ indefinido. Múltiplo no nulo de p ⇒ no se puede saber.
        return Err(if q.exact == Some(Q::ZERO) {
            Point::Undef
        } else {
            Point::Unknown
        });
    }
    let r = modp::mul(p.r, modp::inv(q.r).expect("q.r ≠ 0"));
    Ok(Dual {
        r,
        exact: both(p.exact, q.exact, Q::div),
    })
}

fn power(b: Dual, k: i128) -> DR {
    let exact = b.exact.and_then(|q| q.pow(k).ok());
    if k == 0 {
        return Ok(Dual {
            r: 1,
            exact: Some(Q::ONE),
        }); // 0^0 = 1, como en eval
    }
    if b.r == 0 {
        if k > 0 {
            return Ok(Dual { r: 0, exact });
        }
        return Err(if b.exact == Some(Q::ZERO) {
            Point::Undef
        } else {
            Point::Unknown
        });
    }
    // b ≢ 0 ⇒ b^(p−1) ≡ 1: el exponente se reduce módulo p − 1.
    let e = k.unsigned_abs() % (P as u128 - 1);
    let base = if k < 0 {
        modp::inv(b.r).expect("b.r ≠ 0")
    } else {
        b.r
    };
    Ok(Dual {
        r: modp::pow(base, e),
        exact,
    })
}

fn binomial(n: i128, k: i128, cx: &mut Ctx) -> DR {
    let exact = eval::binom(n, k).ok();
    if k < 0 || (n >= 0 && k > n) {
        return Ok(Dual::int(0));
    }
    let k = if n >= 0 { k.min(n - k) } else { k };
    cx.spend(k as u128)?; // k < MAX_STEPS < p ⇒ el denominador k! no es múltiplo de p
    let (mut num, mut den) = (1u64, 1u64);
    for i in 0..k {
        num = modp::mul(
            num,
            modp::from_i128(n.checked_sub(i).ok_or(Point::Unknown)?),
        );
        den = modp::mul(den, modp::from_i128(i + 1));
    }
    Ok(Dual {
        r: modp::mul(num, modp::inv(den).expect("k! ≢ 0")),
        exact,
    })
}
