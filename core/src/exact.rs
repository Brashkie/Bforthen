// SPDX-License-Identifier: GPL-3.0-or-later
//! Arbitrary-precision exact evaluator (the same behaviour as [`crate::eval`], but with
//! [`BigQ`]: it does not overflow at 128 bits).
//!
//! It only returns `Error::Overflow` if the resource limits are exceeded (size in bits of a value,
//! iterations), never because of the size of `i128`.

use crate::bigint::{BigQ, Int, Nat};
use crate::expr::{Arena, Id, Node};
use crate::rational::{Error, Q};

/// Resource limits per evaluation.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_bits: u64,
    pub max_steps: u64,
    pub max_fact: i128,
    pub max_fib: i128,
    pub max_binom_k: i128,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_bits: 200_000,
            max_steps: 2_000_000,
            max_fact: 5_000,
            max_fib: 100_000,
            max_binom_k: 10_000,
        }
    }
}

pub struct ExactEnv {
    vals: Vec<Option<BigQ>>,
    steps: u64,
    lim: Limits,
    /// Copy of the variables for the fast `i128` evaluator.
    fast: crate::eval::Env,
    /// Variables whose value does not fit in `Q` (`i128`): with any of them, the fast path is not used.
    wide: Vec<bool>,
    n_wide: usize,
}

impl ExactEnv {
    pub fn new(lim: Limits) -> ExactEnv {
        ExactEnv {
            vals: vec![None; 256],
            steps: lim.max_steps,
            lim,
            fast: crate::eval::Env::new(),
            wide: vec![false; 256],
            n_wide: 0,
        }
    }
    pub fn set(&mut self, v: u8, q: BigQ) {
        let small = to_q(&q);
        match small {
            Some(s) => self.fast.set(v, s),
            None => self.fast.unset(v),
        }
        let w = small.is_none();
        if self.wide[v as usize] != w {
            self.wide[v as usize] = w;
            if w {
                self.n_wide += 1;
            } else {
                self.n_wide -= 1;
            }
        }
        self.vals[v as usize] = Some(q);
    }
    pub fn reset_steps(&mut self) {
        self.steps = self.lim.max_steps;
    }
    fn spend(&mut self, n: u128) -> Result<(), Error> {
        if n > self.steps as u128 {
            return Err(Error::Overflow);
        }
        self.steps -= n as u64;
        Ok(())
    }
    fn check(&self, q: BigQ) -> Result<BigQ, Error> {
        if q.bits() > self.lim.max_bits {
            Err(Error::Overflow)
        } else {
            Ok(q)
        }
    }
}

/// Integer of a structural argument (exponent, factorial…). If it does not fit in `i128` the
/// computation would be intractable anyway: `Overflow`.
fn int_arg(q: &BigQ) -> Result<i128, Error> {
    if !q.is_int() {
        return Err(Error::Domain);
    }
    q.to_i128().ok_or(Error::Overflow)
}

/// `BigQ` → `Q` if the numerator and the denominator fit in `i128`.
fn to_q(q: &BigQ) -> Option<Q> {
    let n = q.num().to_i128()?;
    let d = i128::try_from(q.den().to_u128()?).ok()?;
    Q::new(n, d).ok()
}

/// Arbitrary-precision exact evaluation.
///
/// It first tries the `i128` evaluator ([`crate::eval`]), much faster because it allocates no
/// memory. It has the same semantics and never gives an incorrect value: it returns the exact
/// value, or a mathematical error (the same one here), or gives up with `Overflow`. Only in that
/// last case is the computation repeated with big integers.
pub fn eval(a: &Arena, id: Id, env: &mut ExactEnv) -> Result<BigQ, Error> {
    if env.n_wide == 0 {
        env.fast
            .set_budget(env.steps.min(crate::eval::DEFAULT_BUDGET));
        match crate::eval::eval(a, id, &mut env.fast) {
            Ok(q) => return Ok(BigQ::from_q(q)),
            Err(e) if e.is_math() => return Err(e),
            Err(_) => {}
        }
    }
    eval_big(a, id, env)
}

fn eval_big(a: &Arena, id: Id, env: &mut ExactEnv) -> Result<BigQ, Error> {
    let r = match a.get(id) {
        Node::Num(n, d) => BigQ::new(Int::from_i128(n as i128), Nat::from_u128(d as u128))?,
        Node::Var(v) => env.vals[v as usize].clone().ok_or(Error::Unbound)?,
        Node::Neg(x) => eval_big(a, x, env)?.neg(),
        Node::Add(x, y) => {
            let p = eval_big(a, x, env)?;
            p.add(&eval_big(a, y, env)?)
        }
        Node::Sub(x, y) => {
            let p = eval_big(a, x, env)?;
            p.sub(&eval_big(a, y, env)?)
        }
        Node::Mul(x, y) => {
            let p = eval_big(a, x, env)?;
            p.mul(&eval_big(a, y, env)?)
        }
        Node::Div(x, y) => {
            let p = eval_big(a, x, env)?;
            p.div(&eval_big(a, y, env)?)?
        }
        Node::Pow(b, e) => {
            let base = eval_big(a, b, env)?;
            let ev = eval_big(a, e, env)?;
            if !ev.is_int() {
                return Err(Error::Domain);
            }
            match ev.num().to_i128() {
                Some(k) => base.pow(k, env.lim.max_bits)?,
                // exponent outside i128 (e.g. 40!): exact only with base 0, 1 or −1, which
                // depend on the sign or the parity of the exponent
                None => match base.unit_sign() {
                    Some(false) => BigQ::one(),
                    Some(true) if ev.num().is_odd() => base,
                    Some(true) => BigQ::one(),
                    None if base.is_zero() && ev.num().is_negative() => {
                        return Err(Error::DivZero);
                    }
                    None if base.is_zero() => BigQ::zero(),
                    None => return Err(Error::Overflow),
                },
            }
        }
        Node::Fact(x) => {
            let k = int_arg(&eval_big(a, x, env)?)?;
            if k < 0 {
                return Err(Error::Domain);
            }
            if k > env.lim.max_fact {
                return Err(Error::Overflow);
            }
            env.spend(k as u128)?;
            let mut acc = Nat::one();
            for i in 2..=k as u32 {
                acc = acc.mul_small(i);
            }
            BigQ::from_nat(acc)
        }
        Node::Fib(x) => {
            let k = int_arg(&eval_big(a, x, env)?)?;
            let m = k.unsigned_abs();
            if m > env.lim.max_fib as u128 {
                return Err(Error::Overflow);
            }
            env.spend(m)?;
            let q = BigQ::from_nat(Nat::fib(m));
            if k < 0 && m.is_multiple_of(2) {
                q.neg()
            } else {
                q
            }
        }
        Node::Binom(n, k) => {
            let n = int_arg(&eval_big(a, n, env)?)?;
            let k = int_arg(&eval_big(a, k, env)?)?;
            if k < 0 || (n >= 0 && k > n) {
                return Ok(BigQ::zero());
            }
            // C(−m, k) = (−1)^k C(m + k − 1, m − 1): with a small m and a large k, the short product
            let (top, sign) = if n >= 0 {
                (n, false)
            } else {
                let t = k.checked_sub(n).and_then(|t| t.checked_sub(1));
                (t.ok_or(Error::Overflow)?, k % 2 == 1)
            };
            let k = k.min(top - k);
            if k > env.lim.max_binom_k {
                return Err(Error::Overflow);
            }
            env.spend(k as u128)?;
            let mut acc = BigQ::one();
            for i in 0..k {
                let f = BigQ::from_i128(top.checked_sub(i).ok_or(Error::Overflow)?);
                acc = acc.mul(&f).div(&BigQ::from_i128(i + 1))?;
            }
            if sign { acc.neg() } else { acc }
        }
        Node::Sum { var, lo, hi, body } => {
            let lo = int_arg(&eval_big(a, lo, env)?)?;
            let hi = int_arg(&eval_big(a, hi, env)?)?;
            if hi < lo {
                return Ok(BigQ::zero());
            }
            let terms = hi
                .checked_sub(lo)
                .and_then(|t| t.checked_add(1))
                .ok_or(Error::Overflow)?;
            env.spend(terms as u128)?;
            let saved = env.vals[var as usize].take();
            let mut acc = BigQ::zero();
            let mut i = lo;
            let res = loop {
                env.vals[var as usize] = Some(BigQ::from_i128(i));
                match eval_big(a, body, env) {
                    Ok(v) => acc = acc.add(&v),
                    Err(e) => break Err(e),
                }
                if i == hi {
                    break Ok(acc);
                }
                i += 1;
            };
            env.vals[var as usize] = saved;
            res?
        }
    };
    env.check(r)
}
