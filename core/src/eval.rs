// SPDX-License-Identifier: GPL-3.0-or-later
//! Exact evaluator.
//!
//! It returns an exact rational or an [`Error`]. It never returns an approximate or incorrect
//! value: if something does not fit in `i128`, the result is `Error::Overflow`.

use crate::expr::{Arena, Id, Node};
use crate::rational::{Error, Q, R};

/// Maximum steps (iterations of `sum`) per evaluation.
pub const DEFAULT_BUDGET: u64 = 1_000_000;
/// Maximum `k` in `C(n, k)` with a negative `n` (with `n >= 0` and `k > n` it is 0 without iterating).
pub const MAX_BINOM_K: i128 = 10_000;
/// Maximum `|n|` in `fib(n)`: F(185) no longer fits in i128.
pub const MAX_FIB: i128 = 200;

pub struct Env {
    vals: Vec<Option<Q>>,
    budget: u64,
}

impl Default for Env {
    fn default() -> Self {
        Env {
            vals: vec![None; 256],
            budget: DEFAULT_BUDGET,
        }
    }
}

impl Env {
    pub fn new() -> Env {
        Env::default()
    }
    pub fn set(&mut self, v: u8, q: Q) {
        self.vals[v as usize] = Some(q);
    }
    pub fn reset_budget(&mut self) {
        self.budget = DEFAULT_BUDGET;
    }
    /// Budget of steps for the next evaluation.
    pub fn set_budget(&mut self, b: u64) {
        self.budget = b;
    }
    pub fn unset(&mut self, v: u8) {
        self.vals[v as usize] = None;
    }
}

fn int_of(q: Q) -> R<i128> {
    q.to_int().ok_or(Error::Domain)
}

pub fn eval(a: &Arena, id: Id, env: &mut Env) -> R<Q> {
    match a.get(id) {
        Node::Num(n, d) => Q::new(n as i128, d as i128),
        Node::Var(v) => env.vals[v as usize].ok_or(Error::Unbound),
        Node::Neg(x) => eval(a, x, env)?.neg(),
        Node::Add(x, y) => eval(a, x, env)?.add(eval(a, y, env)?),
        Node::Sub(x, y) => eval(a, x, env)?.sub(eval(a, y, env)?),
        Node::Mul(x, y) => eval(a, x, env)?.mul(eval(a, y, env)?),
        Node::Div(x, y) => eval(a, x, env)?.div(eval(a, y, env)?),
        Node::Pow(b, e) => {
            let base = eval(a, b, env)?;
            let k = int_of(eval(a, e, env)?)?;
            base.pow(k)
        }
        Node::Fact(x) => fact(int_of(eval(a, x, env)?)?),
        Node::Fib(x) => fib(int_of(eval(a, x, env)?)?),
        Node::Binom(n, k) => {
            let n = int_of(eval(a, n, env)?)?;
            let k = int_of(eval(a, k, env)?)?;
            binom(n, k)
        }
        Node::Sum { var, lo, hi, body } => {
            let lo = int_of(eval(a, lo, env)?)?;
            let hi = int_of(eval(a, hi, env)?)?;
            if hi < lo {
                return Ok(Q::ZERO);
            }
            let terms = hi
                .checked_sub(lo)
                .and_then(|t| t.checked_add(1))
                .ok_or(Error::Overflow)?;
            if terms > env.budget as i128 {
                return Err(Error::Overflow);
            }
            env.budget -= terms as u64;
            let saved = env.vals[var as usize];
            let mut acc = Q::ZERO;
            let mut i = lo;
            let result = loop {
                env.vals[var as usize] = Some(Q::int(i));
                match eval(a, body, env).and_then(|v| acc.add(v)) {
                    Ok(s) => acc = s,
                    Err(e) => break Err(e),
                }
                if i == hi {
                    break Ok(acc);
                }
                i += 1;
            };
            env.vals[var as usize] = saved;
            result
        }
    }
}

pub fn fact(k: i128) -> R<Q> {
    if k < 0 {
        return Err(Error::Domain);
    }
    if k > 40 {
        return Err(Error::Overflow); // 34! no longer fits in i128
    }
    let mut acc: i128 = 1;
    for i in 2..=k {
        acc = acc.checked_mul(i).ok_or(Error::Overflow)?;
    }
    Ok(Q::int(acc))
}

/// Fibonacci extended to negatives: F(-n) = (-1)^(n+1) F(n).
pub fn fib(k: i128) -> R<Q> {
    let m = k.unsigned_abs();
    if m > MAX_FIB as u128 {
        return Err(Error::Overflow);
    }
    let (mut a, mut b): (i128, i128) = (0, 1);
    for _ in 0..m {
        let c = a.checked_add(b).ok_or(Error::Overflow)?;
        a = b;
        b = c;
    }
    Ok(Q::int(if k < 0 && m.is_multiple_of(2) { -a } else { a }))
}

/// Generalised binomial coefficient: C(n, k) = n(n-1)…(n-k+1)/k!, with C(n, k) = 0 if k < 0.
pub fn binom(n: i128, k: i128) -> R<Q> {
    if k < 0 || (n >= 0 && k > n) {
        return Ok(Q::ZERO);
    }
    // C(−m, k) = (−1)^k C(m + k − 1, m − 1): with a small m and a large k, the short product
    let (top, sign) = if n >= 0 {
        (n, false)
    } else {
        let t = k.checked_sub(n).and_then(|t| t.checked_sub(1));
        (t.ok_or(Error::Overflow)?, k % 2 == 1)
    };
    let k = k.min(top - k);
    if k > MAX_BINOM_K {
        return Err(Error::Overflow);
    }
    let mut acc = Q::ONE;
    for i in 0..k {
        let f = top.checked_sub(i).ok_or(Error::Overflow)?;
        acc = acc.mul(Q::int(f))?.div(Q::int(i + 1))?;
    }
    if sign { acc.neg() } else { Ok(acc) }
}
