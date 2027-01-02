// SPDX-License-Identifier: GPL-3.0-or-later
//! Euler continued fractions: polynomial continued fractions that are a series in disguise, and
//! their proofs.
//!
//! **Theorem** (Euler, 1748, in the form used by the Ramanujan Machine papers). Let
//! x = a(0) + b(1)/(a(1) + b(2)/(a(2) + …)) with polynomials a and b such that
//!
//! ```text
//! b(n) = −h₁(n)·h₂(n),   a(n) = h₁(n) + h₂(n + 1)
//! ```
//!
//! for polynomials h₁, h₂ with h₂(j) ≠ 0 for every j ≥ 1. Then Hₙ = h₂(1)⋯h₂(n+1) solves the
//! recurrence yₙ = a(n)·yₙ₋₁ + b(n)·yₙ₋₂ of the convergents (H₋₁ = 1), the numerators are
//! pₙ = Hₙ + h₁(0)·qₙ, and the Casoratian of H and q gives exactly
//!
//! ```text
//! qₙ/Hₙ = Σ_{k=0..n} Tₖ,   Tₖ = h₁(1)⋯h₁(k) / (h₂(1)⋯h₂(k+1)),
//! ```
//!
//! so pₙ/qₙ = h₁(0) + 1/Sₙ with Sₙ the partial sums. If the series converges to S ≠ 0, the
//! fraction converges to **x = h₁(0) + 1/S**. That part is exact algebra.
//!
//! **Summing the series.** When the roots of h₁ and h₂ pair up with integer differences,
//! Tₖ = T₀·ρᵏ·R(k) with ρ = lc(h₁)/lc(h₂) and R a rational function. Partial fractions (exact, in
//! big rationals) split it into Σ ρᵏ·kᵐ, which is rational for |ρ| < 1, and Σ ρᵏ/(k + c)ʲ, which
//! reduces to ζ(j), η(j), β(j) (π, G), Liⱼ(ρ) or logarithms plus a rational correction. The value
//! is then compared with the fraction evaluated numerically: that is a check of the code, not part
//! of the proof.

use crate::bigint::{BigQ, Nat};
use crate::zk;

/// Polynomial with rational coefficients, ascending (c₀ + c₁n + …), without trailing zeros.
pub type Poly = Vec<BigQ>;

fn q(x: i128) -> BigQ {
    BigQ::from_i128(x)
}

fn frac(n: i128, d: i128) -> BigQ {
    q(n).div(&q(d)).expect("nonzero denominator")
}

fn trim(mut p: Poly) -> Poly {
    while p.len() > 1 && p.last().is_some_and(BigQ::is_zero) {
        p.pop();
    }
    if p.is_empty() {
        p.push(BigQ::zero());
    }
    p
}

fn degree(p: &Poly) -> usize {
    p.len() - 1
}

fn is_zero_poly(p: &Poly) -> bool {
    p.len() == 1 && p[0].is_zero()
}

fn from_i64(c: &[i64]) -> Poly {
    trim(c.iter().map(|&x| q(x as i128)).collect())
}

fn eval(p: &Poly, x: &BigQ) -> BigQ {
    p.iter()
        .rev()
        .fold(BigQ::zero(), |acc, c| acc.mul(x).add(c))
}

fn padd(a: &Poly, b: &Poly) -> Poly {
    let n = a.len().max(b.len());
    let z = BigQ::zero();
    trim(
        (0..n)
            .map(|i| a.get(i).unwrap_or(&z).add(b.get(i).unwrap_or(&z)))
            .collect(),
    )
}

fn pmul(a: &Poly, b: &Poly) -> Poly {
    let mut out = vec![BigQ::zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        if x.is_zero() {
            continue;
        }
        for (j, y) in b.iter().enumerate() {
            out[i + j] = out[i + j].add(&x.mul(y));
        }
    }
    trim(out)
}

fn pscale(p: &Poly, c: &BigQ) -> Poly {
    trim(p.iter().map(|x| x.mul(c)).collect())
}

/// n − r.
fn linear(r: &BigQ) -> Poly {
    vec![r.neg(), BigQ::one()]
}

/// p(n + t).
fn shift(p: &Poly, t: &BigQ) -> Poly {
    let lin = vec![t.clone(), BigQ::one()];
    let mut acc: Poly = vec![BigQ::zero()];
    for c in p.iter().rev() {
        acc = padd(&pmul(&acc, &lin), &vec![c.clone()]);
    }
    trim(acc)
}

/// p(n)/(n − r) if the division is exact.
fn divide_linear(p: &Poly, r: &BigQ) -> Option<Poly> {
    if degree(p) == 0 {
        return None;
    }
    let mut out = vec![BigQ::zero(); p.len() - 1];
    let mut acc = BigQ::zero();
    for k in (1..p.len()).rev() {
        acc = acc.mul(r).add(&p[k]);
        out[k - 1] = acc.clone();
    }
    acc.mul(r).add(&p[0]).is_zero().then(|| trim(out))
}

/// Quotient of the division of `n` by `d` (d ≠ 0).
fn pdiv(n: &Poly, d: &Poly) -> Poly {
    let dd = degree(d);
    if degree(n) < dd {
        return vec![BigQ::zero()];
    }
    let mut r = n.clone();
    let mut quot = vec![BigQ::zero(); degree(n) - dd + 1];
    let lead = d[dd].clone();
    for k in (0..quot.len()).rev() {
        let c = r[k + dd].div(&lead).expect("nonzero leading coefficient");
        for (i, di) in d.iter().enumerate() {
            r[k + i] = r[k + i].sub(&c.mul(di));
        }
        quot[k] = c;
    }
    trim(quot)
}

fn to_f64(x: &BigQ) -> f64 {
    fn nat(n: &Nat) -> f64 {
        let b = n.bits();
        if b <= 100 {
            n.to_u128().unwrap_or(0) as f64
        } else {
            let s = b - 100;
            n.shr(s).to_u128().unwrap_or(0) as f64 * 2f64.powi(s.min(2000) as i32)
        }
    }
    let v = nat(x.num().mag()) / nat(x.den());
    if x.num().is_neg() { -v } else { v }
}

fn divisors(m: i64) -> Vec<i64> {
    let m = m.unsigned_abs();
    if m == 0 || m > 1_000_000_000_000 {
        return Vec::new();
    }
    let mut v = Vec::new();
    let mut i = 1u64;
    while i * i <= m {
        if m.is_multiple_of(i) {
            v.push(i as i64);
            if i * i != m {
                v.push((m / i) as i64);
            }
        }
        i += 1;
    }
    v
}

/// Rational roots of an integer polynomial, with multiplicity, and the factor that is left
/// (rational coefficients, same leading coefficient, no rational roots).
fn rational_roots(c: &[i64]) -> (Vec<(BigQ, usize)>, Poly) {
    let mut p = from_i64(c);
    let mut roots = Vec::new();
    let mut zero = 0;
    while degree(&p) > 0 && p[0].is_zero() {
        p.remove(0);
        zero += 1;
    }
    if zero > 0 {
        roots.push((BigQ::zero(), zero));
    }
    if degree(&p) == 0 {
        return (roots, p);
    }
    let low = c.iter().copied().find(|&x| x != 0).unwrap_or(1);
    let high = *c.iter().rev().find(|&&x| x != 0).unwrap_or(&1);
    let mut seen: Vec<BigQ> = Vec::new();
    for u in divisors(low) {
        for v in divisors(high) {
            for sign in [1i128, -1] {
                let r = frac(sign * u as i128, v as i128);
                if seen.contains(&r) {
                    continue;
                }
                seen.push(r.clone());
                let mut mult = 0;
                while let Some(quot) = divide_linear(&p, &r) {
                    p = quot;
                    mult += 1;
                }
                if mult > 0 {
                    roots.push((r, mult));
                }
            }
        }
    }
    (roots, p)
}

/// A split b(n) = −h₁(n)·h₂(n) with a(n) = h₁(n) + h₂(n + 1).
#[derive(Clone, Debug)]
pub struct Split {
    pub h1: Poly,
    pub h2: Poly,
    /// Rational roots of h₁ and of h₂, with repetition.
    roots1: Vec<BigQ>,
    roots2: Vec<BigQ>,
    /// Whether a factor without rational roots is left in h₁ or h₂ (then the series is not summed).
    irreducible: bool,
}

fn is_positive_integer(r: &BigQ) -> bool {
    r.is_int() && !r.num().is_neg() && !r.is_zero()
}

/// Every Euler split of the fraction (a, b).
pub fn splits(a: &[i64], b: &[i64]) -> Vec<Split> {
    let minus_b: Vec<i64> = b.iter().map(|x| x.saturating_neg()).collect();
    if minus_b.iter().all(|&x| x == 0) {
        return Vec::new();
    }
    let lc_i = *minus_b.iter().rev().find(|&&x| x != 0).expect("nonzero");
    let lc = q(lc_i as i128);
    let (roots, rest) = rational_roots(&minus_b);
    let rest_monic = pscale(&rest, &lc.recip().expect("nonzero"));
    let has_rest = degree(&rest) > 0;
    let a_poly = from_i64(a);
    let mut choices: usize = roots.iter().map(|(_, m)| m + 1).product();
    if has_rest {
        choices *= 2;
    }
    if choices > 20_000 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for mut idx in 0..choices {
        let (mut m1, mut m2) = (vec![BigQ::one()], vec![BigQ::one()]);
        let (mut r1, mut r2) = (Vec::new(), Vec::new());
        for (r, m) in &roots {
            let e = idx % (m + 1);
            idx /= m + 1;
            for _ in 0..e {
                m1 = pmul(&m1, &linear(r));
                r1.push(r.clone());
            }
            for _ in e..*m {
                m2 = pmul(&m2, &linear(r));
                r2.push(r.clone());
            }
        }
        if has_rest {
            if idx % 2 == 0 {
                m1 = pmul(&m1, &rest_monic);
            } else {
                m2 = pmul(&m2, &rest_monic);
            }
        }
        let big_m2 = shift(&m2, &BigQ::one());
        let (d1, d2) = (degree(&m1), degree(&big_m2));
        let coef = |k: usize| a_poly.get(k).cloned().unwrap_or_else(BigQ::zero);
        // leading coefficients: m₁ and m₂ are monic, so X·1 (+ lc/X·1) must give a's coefficient
        let mut xs: Vec<BigQ> = Vec::new();
        if d1 > d2 {
            xs.push(coef(d1));
        } else if d2 > d1 {
            if let Ok(x) = lc.div(&coef(d2)) {
                xs.push(x);
            }
        } else if let Some(ad) = coef(d1).to_i128() {
            // X² − a_d·X + lc = 0
            let disc = ad * ad - 4 * lc_i as i128;
            if disc >= 0 {
                let s = (disc as f64).sqrt().round() as i128;
                for s in [s - 1, s, s + 1] {
                    if s >= 0 && s * s == disc {
                        xs.push(frac(ad + s, 2));
                        xs.push(frac(ad - s, 2));
                    }
                }
            }
        }
        xs.dedup();
        for x in xs {
            if x.is_zero() {
                continue;
            }
            let h1 = pscale(&m1, &x);
            let h2 = pscale(&m2, &lc.div(&x).expect("nonzero"));
            if padd(&h1, &shift(&h2, &BigQ::one())) != a_poly {
                continue;
            }
            // Hₙ must not vanish; a root of h₁ at a positive integer ends the series early
            if r2.iter().any(is_positive_integer) || r1.iter().any(is_positive_integer) {
                continue;
            }
            out.push(Split {
                h1,
                h2,
                roots1: r1.clone(),
                roots2: r2.clone(),
                irreducible: has_rest,
            });
        }
    }
    out
}

/// Tₖ = t0 · ρᵏ · num(k) / Π (k + c).
#[derive(Clone, Debug)]
pub struct Series {
    pub t0: BigQ,
    pub rho: BigQ,
    pub num: Poly,
    pub poles: Vec<BigQ>,
}

/// The terms of the series as a rational function times ρᵏ, if the roots pair up.
pub fn series(s: &Split) -> Option<Series> {
    if s.irreducible || s.roots1.len() != s.roots2.len() {
        return None;
    }
    let rho = s.h1.last()?.div(s.h2.last()?).ok()?;
    let mut t0 = eval(&s.h2, &BigQ::one()).recip().ok()?;
    let mut num: Poly = vec![BigQ::one()];
    let mut poles = Vec::new();
    let mut free: Vec<BigQ> = s.roots2.clone();
    for alpha in &s.roots1 {
        let i = free.iter().position(|b| b.sub(alpha).is_int())?;
        let beta = free.swap_remove(i);
        // Π_{j=1..k} (j − α)/(j − α + s), s = 1 − (β − α)
        let shift_s = 1 - beta.sub(alpha).to_i128()?;
        if shift_s >= 1 {
            for i in 1..=shift_s {
                let c = q(i).sub(alpha);
                t0 = t0.mul(&c);
                poles.push(c);
            }
        } else if shift_s <= -1 {
            let t = -shift_s;
            for i in 0..t {
                // (k − i − α)
                num = pmul(&num, &linear(&q(i).add(alpha)));
            }
            for j in (1 - t)..=0 {
                t0 = t0.div(&q(j).sub(alpha)).ok()?;
            }
        }
    }
    Some(Series {
        t0,
        rho,
        num,
        poles,
    })
}

/// Constants in which sums are expressed.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Atom {
    Zeta(u32),
    /// ln p, p prime.
    Ln(u64),
    Pi,
    PiCubed,
    Catalan,
    /// Dirichlet beta, j ≥ 4.
    Beta(u32),
    /// Liⱼ(ρ), j ≥ 2, 0 < |ρ| < 1.
    Li(u32, BigQ),
    Ln2Squared,
    /// Σ 1/(k + 1) + γ: it must cancel out in a convergent series.
    Divergent,
}

fn subscript(n: u32) -> String {
    n.to_string()
        .chars()
        .map(|c| char::from_u32(0x2080 + c.to_digit(10).unwrap_or(0)).unwrap_or(c))
        .collect()
}

impl Atom {
    pub fn show(&self) -> String {
        match self {
            Atom::Zeta(j) => format!("ζ({j})"),
            Atom::Ln(p) => format!("ln {p}"),
            Atom::Pi => "π".into(),
            Atom::PiCubed => "π³".into(),
            Atom::Catalan => "G".into(),
            Atom::Beta(j) => format!("β({j})"),
            Atom::Li(j, r) => format!("Li{}({r})", subscript(*j)),
            Atom::Ln2Squared => "(ln 2)²".into(),
            Atom::Divergent => "∞".into(),
        }
    }

    fn value(&self) -> f64 {
        use std::f64::consts::PI;
        match self {
            Atom::Zeta(j) => zeta(*j),
            Atom::Ln(p) => (*p as f64).ln(),
            Atom::Pi => PI,
            Atom::PiCubed => PI * PI * PI,
            Atom::Catalan => 0.915_965_594_177_219,
            Atom::Beta(j) => (0..4000)
                .rev()
                .map(|k| {
                    let s = if k % 2 == 0 { 1.0 } else { -1.0 };
                    s / ((2 * k + 1) as f64).powi(*j as i32)
                })
                .sum(),
            Atom::Li(j, r) => {
                let r = to_f64(r);
                let (mut sum, mut p) = (0.0, 1.0);
                for k in 1..200_000 {
                    p *= r;
                    let t = p / (k as f64).powi(*j as i32);
                    sum += t;
                    if t.abs() < 1e-19 * sum.abs() {
                        break;
                    }
                }
                sum
            }
            Atom::Ln2Squared => std::f64::consts::LN_2 * std::f64::consts::LN_2,
            Atom::Divergent => f64::NAN,
        }
    }

    /// Order in which terms are written.
    fn rank(&self) -> (u32, u32) {
        match self {
            Atom::Zeta(j) => (0, *j),
            Atom::Pi => (1, 1),
            Atom::PiCubed => (1, 3),
            Atom::Catalan => (2, 0),
            Atom::Beta(j) => (3, *j),
            Atom::Ln(p) => (4, *p as u32),
            Atom::Ln2Squared => (5, 0),
            Atom::Li(j, _) => (6, *j),
            Atom::Divergent => (9, 0),
        }
    }
}

fn zeta(s: u32) -> f64 {
    use std::f64::consts::PI;
    match s {
        2 => PI * PI / 6.0,
        3 => 1.202_056_903_159_594_3,
        4 => PI.powi(4) / 90.0,
        5 => 1.036_927_755_143_37,
        6 => PI.powi(6) / 945.0,
        _ => (1..2000).rev().map(|k| (k as f64).powi(-(s as i32))).sum(),
    }
}

/// rational + Σ coefficient · atom.
#[derive(Clone, Debug, PartialEq)]
pub struct Value {
    pub rational: BigQ,
    pub terms: Vec<(Atom, BigQ)>,
}

impl Value {
    fn zero() -> Value {
        Value {
            rational: BigQ::zero(),
            terms: Vec::new(),
        }
    }
    fn atom(a: Atom, c: BigQ) -> Value {
        let mut v = Value::zero();
        v.add_atom(a, c);
        v
    }
    fn add_atom(&mut self, a: Atom, c: BigQ) {
        if let Some(t) = self.terms.iter_mut().find(|t| t.0 == a) {
            t.1 = t.1.add(&c);
        } else {
            self.terms.push((a, c));
        }
        self.terms.retain(|t| !t.1.is_zero());
    }
    fn add(&mut self, o: &Value) {
        self.rational = self.rational.add(&o.rational);
        for (a, c) in &o.terms {
            self.add_atom(a.clone(), c.clone());
        }
    }
    fn scale(&mut self, c: &BigQ) {
        self.rational = self.rational.mul(c);
        for t in &mut self.terms {
            t.1 = t.1.mul(c);
        }
        self.terms.retain(|t| !t.1.is_zero());
    }
    pub fn to_f64(&self) -> f64 {
        to_f64(&self.rational)
            + self
                .terms
                .iter()
                .map(|(a, c)| to_f64(c) * a.value())
                .sum::<f64>()
    }
    /// Coefficient of an atom (0 if absent).
    pub fn coefficient(&self, a: &Atom) -> BigQ {
        self.terms
            .iter()
            .find(|t| &t.0 == a)
            .map_or_else(BigQ::zero, |t| t.1.clone())
    }
    /// For example `ζ(2) − 5/4` or `7ζ(3)/8 − (ln 2)²/2`.
    pub fn show(&self) -> String {
        let mut terms = self.terms.clone();
        terms.sort_by_key(|t| t.0.rank());
        let mut parts: Vec<(bool, String)> = Vec::new();
        for (a, c) in &terms {
            let neg = c.num().is_neg();
            let mag = if neg { c.neg() } else { c.clone() };
            let (n, d) = (mag.num().to_string(), mag.den().to_string());
            let name = a.show();
            let body = match (n.as_str(), d.as_str()) {
                ("1", "1") => name,
                (_, "1") => format!("{n}{name}"),
                ("1", _) => format!("{name}/{d}"),
                _ => format!("{n}{name}/{d}"),
            };
            parts.push((neg, body));
        }
        if !self.rational.is_zero() || parts.is_empty() {
            let r = &self.rational;
            let neg = r.num().is_neg();
            parts.push((neg, if neg { r.neg() } else { r.clone() }.to_string()));
        }
        let mut s = String::new();
        for (i, (neg, body)) in parts.iter().enumerate() {
            match (i, neg) {
                (0, true) => s.push('−'),
                (0, false) => {}
                (_, true) => s.push_str(" − "),
                (_, false) => s.push_str(" + "),
            }
            s.push_str(body);
        }
        s
    }
}

fn factor_ln(n: &Nat) -> Option<Vec<(u64, i128)>> {
    let mut m = n.to_u128()?;
    let mut out = Vec::new();
    let mut p = 2u128;
    while p * p <= m {
        let mut e = 0;
        while m % p == 0 {
            m /= p;
            e += 1;
        }
        if e > 0 {
            out.push((p as u64, e));
        }
        p += 1;
        if p > 1_000_000 {
            return None;
        }
    }
    if m > 1 {
        out.push((u64::try_from(m).ok()?, 1));
    }
    Some(out)
}

/// |ρ| < 1, = 1 or > 1.
fn magnitude(rho: &BigQ) -> std::cmp::Ordering {
    rho.num().mag().cmp_nat(rho.den())
}

/// Σ_{k≥0} ρᵏ/(k + c₀)ʲ for c₀ ∈ {1, 1/2}.
fn base(rho: &BigQ, j: u32, c0_is_one: bool) -> Option<Value> {
    let two_j = q(1i128 << j.min(120));
    let one = BigQ::one();
    if *rho == one {
        return Some(match (c0_is_one, j) {
            (true, 1) => Value::atom(Atom::Divergent, one),
            (true, _) => Value::atom(Atom::Zeta(j), one),
            (false, 1) => {
                let mut v = Value::atom(Atom::Divergent, one);
                v.add_atom(Atom::Ln(2), q(2));
                v
            }
            (false, _) => Value::atom(Atom::Zeta(j), two_j.sub(&one)),
        });
    }
    if *rho == one.neg() {
        return Some(match (c0_is_one, j) {
            (true, 1) => Value::atom(Atom::Ln(2), one),
            (true, _) => Value::atom(Atom::Zeta(j), one.sub(&q(2).div(&two_j).ok()?)),
            (false, 1) => Value::atom(Atom::Pi, frac(1, 2)),
            (false, 2) => Value::atom(Atom::Catalan, q(4)),
            (false, 3) => Value::atom(Atom::PiCubed, frac(1, 4)),
            (false, _) => Value::atom(Atom::Beta(j), two_j),
        });
    }
    if magnitude(rho) != std::cmp::Ordering::Less || rho.is_zero() || !c0_is_one {
        return None;
    }
    let inv = rho.recip().ok()?;
    if j == 1 {
        // −ln(1 − ρ)/ρ
        let w = one.sub(rho);
        let mut v = Value::zero();
        for (p, e) in factor_ln(w.num().mag())? {
            v.add_atom(Atom::Ln(p), q(e));
        }
        for (p, e) in factor_ln(w.den())? {
            v.add_atom(Atom::Ln(p), q(-e));
        }
        v.scale(&inv.neg());
        return Some(v);
    }
    if j == 2 && *rho == frac(1, 2) {
        // Li₂(1/2) = ζ(2)/2 − (ln 2)²/2
        let mut v = Value::atom(Atom::Zeta(2), frac(1, 2));
        v.add_atom(Atom::Ln2Squared, frac(-1, 2));
        v.scale(&inv);
        return Some(v);
    }
    Some(Value::atom(Atom::Li(j, rho.clone()), inv))
}

/// Σ_{k≥0} ρᵏ/(k + c)ʲ.
fn phi(rho: &BigQ, j: u32, c: &BigQ) -> Option<Value> {
    let (c0, c0_is_one) = if c.is_int() {
        (BigQ::one(), true)
    } else if c.den().to_u128() == Some(2) {
        (frac(1, 2), false)
    } else {
        return None;
    };
    let t = c.sub(&c0).to_i128()?;
    if t.abs() > 10_000 {
        return None;
    }
    let mut v = base(rho, j, c0_is_one)?;
    let term = |m: i128| -> Option<BigQ> {
        let mc = q(m).add(&c0);
        rho.pow(m, 1 << 20)
            .ok()?
            .div(&mc.pow(j as i128, 1 << 20).ok()?)
            .ok()
    };
    if t >= 0 {
        for m in 0..t {
            v.rational = v.rational.sub(&term(m)?);
        }
    } else {
        for m in t..0 {
            v.rational = v.rational.add(&term(m)?);
        }
    }
    v.scale(&rho.pow(-t, 1 << 20).ok()?);
    Some(v)
}

/// Stirling numbers of the second kind S(m, i), 0 ≤ i ≤ m.
fn stirling2(m: usize) -> Vec<BigQ> {
    let mut row = vec![BigQ::one()];
    for n in 1..=m {
        let mut next = vec![BigQ::zero(); n + 1];
        for i in 1..=n {
            let a = row.get(i).cloned().unwrap_or_else(BigQ::zero);
            next[i] = q(i as i128).mul(&a).add(&row[i - 1]);
        }
        row = next;
    }
    row
}

/// Σ_{k≥0} Tₖ in closed form.
pub fn sum(s: &Series) -> Option<Value> {
    let rho = &s.rho;
    let mut poles: Vec<(BigQ, usize)> = Vec::new();
    for c in &s.poles {
        match poles.iter_mut().find(|p| &p.0 == c) {
            Some(p) => p.1 += 1,
            None => poles.push((c.clone(), 1)),
        }
    }
    let den = s
        .poles
        .iter()
        .fold(vec![BigQ::one()], |acc, c| pmul(&acc, &linear(&c.neg())));
    let mut v = Value::zero();
    // polynomial part
    let poly = pdiv(&s.num, &den);
    if !is_zero_poly(&poly) {
        if magnitude(rho) != std::cmp::Ordering::Less {
            return None;
        }
        let one = BigQ::one();
        let w = one.sub(rho);
        for (m, pm) in poly.iter().enumerate() {
            if pm.is_zero() {
                continue;
            }
            // Σ kᵐ ρᵏ = Σ_i S(m, i)·i!·ρⁱ/(1 − ρ)^{i+1}
            let st = stirling2(m);
            let mut fact = BigQ::one();
            for (i, sm) in st.iter().enumerate() {
                if i > 0 {
                    fact = fact.mul(&q(i as i128));
                }
                let t = sm
                    .mul(&fact)
                    .mul(&rho.pow(i as i128, 1 << 20).ok()?)
                    .div(&w.pow(i as i128 + 1, 1 << 20).ok()?)
                    .ok()?;
                v.rational = v.rational.add(&pm.mul(&t));
            }
        }
    }
    // principal parts at each pole k = −c
    for (c, m) in &poles {
        let others = poles
            .iter()
            .filter(|p| &p.0 != c)
            .fold(vec![BigQ::one()], |acc, (c2, m2)| {
                (0..*m2).fold(acc, |acc, _| pmul(&acc, &linear(&c2.neg())))
            });
        let ns = shift(&s.num, &c.neg());
        let qs = shift(&others, &c.neg());
        let mut e: Vec<BigQ> = Vec::with_capacity(*m);
        for t in 0..*m {
            let mut x = ns.get(t).cloned().unwrap_or_else(BigQ::zero);
            for i in 1..=t {
                if let Some(qi) = qs.get(i) {
                    x = x.sub(&qi.mul(&e[t - i]));
                }
            }
            e.push(x.div(&qs[0]).ok()?);
        }
        for (t, coef) in e.iter().enumerate() {
            if coef.is_zero() {
                continue;
            }
            let j = (*m - t) as u32;
            let mut part = phi(rho, j, c)?;
            part.scale(coef);
            v.add(&part);
        }
    }
    if !v.coefficient(&Atom::Divergent).is_zero() {
        return None;
    }
    v.terms.retain(|t| t.0 != Atom::Divergent);
    v.scale(&s.t0);
    Some(v)
}

/// What the theorem gives for a fraction.
#[derive(Clone, Debug)]
pub struct Proof {
    pub h1: Poly,
    pub h2: Poly,
    /// Σ Tₖ in closed form (`None`: the fraction is of Euler type but the series is not summed).
    pub sum: Option<Value>,
    /// The closed form agrees with the fraction evaluated numerically (a check of the code).
    pub checked: bool,
}

/// Readable polynomial with rational coefficients: `n(n + 2)` is shown expanded, `n² + 2n`.
pub fn show_poly(p: &Poly) -> String {
    let mut parts: Vec<(bool, String)> = Vec::new();
    for (k, c) in p.iter().enumerate().rev() {
        if c.is_zero() {
            continue;
        }
        let neg = c.num().is_neg();
        let mag = if neg { c.neg() } else { c.clone() };
        let var = match k {
            0 => String::new(),
            1 => "n".into(),
            _ => format!(
                "n{}",
                k.to_string()
                    .chars()
                    .map(|d| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹']
                        [d as usize - '0' as usize])
                    .collect::<String>()
            ),
        };
        let coef = if mag == BigQ::one() && k > 0 {
            String::new()
        } else {
            mag.to_string()
        };
        parts.push((neg, format!("{coef}{var}")));
    }
    if parts.is_empty() {
        return "0".into();
    }
    let mut s = String::new();
    for (i, (neg, body)) in parts.iter().enumerate() {
        match (i, neg) {
            (0, true) => s.push('−'),
            (0, false) => {}
            (_, true) => s.push_str(" − "),
            (_, false) => s.push_str(" + "),
        }
        s.push_str(body);
    }
    s
}

impl Proof {
    pub fn h1_at_zero(&self) -> BigQ {
        self.h1[0].clone()
    }

    /// Value of the fraction from the closed form.
    pub fn value(&self) -> Option<f64> {
        let s = self.sum.as_ref()?.to_f64();
        (s != 0.0).then(|| to_f64(&self.h1_at_zero()) + 1.0 / s)
    }

    /// `x = 1/(ζ(2) − 1)`, or `x = 2 + 1/(…)`.
    pub fn closed_form(&self) -> Option<String> {
        let v = self.sum.as_ref()?;
        let s = v.show();
        let h0 = self.h1_at_zero();
        // without parentheses only a single atom with coefficient 1, or an integer
        let bare = match (v.terms.as_slice(), v.rational.is_zero()) {
            ([(_, c)], true) => *c == BigQ::one(),
            ([], _) => v.rational.is_int(),
            _ => false,
        };
        let inner = if bare {
            format!("1/{s}")
        } else {
            format!("1/({s})")
        };
        Some(if h0.is_zero() {
            inner
        } else {
            format!("{h0} + {inner}")
        })
    }

    /// Short text for the logs.
    pub fn describe(&self) -> String {
        let head = format!(
            "Euler fraction h₁ = {}, h₂ = {}",
            show_poly(&self.h1),
            show_poly(&self.h2)
        );
        match (&self.sum, self.closed_form()) {
            (Some(s), Some(x)) => format!(
                "{head}: x = h₁(0) + 1/S, S = Σ h₁(1)⋯h₁(k)/(h₂(1)⋯h₂(k+1)) = {}, so x = {x}",
                s.show()
            ),
            _ => format!("{head}: x = h₁(0) + 1/Σ h₁(1)⋯h₁(k)/(h₂(1)⋯h₂(k+1)), series not summed"),
        }
    }

    /// Is the proved value exactly x = (p + q·c)/(r + s·c) for the constant `name`?
    pub fn matches(&self, name: &str, m: [i64; 4]) -> bool {
        let atom = match name {
            "zeta2" => Atom::Zeta(2),
            "zeta3" => Atom::Zeta(3),
            "zeta5" => Atom::Zeta(5),
            "pi" => Atom::Pi,
            "ln2" => Atom::Ln(2),
            "ln3" => Atom::Ln(3),
            "catalan" => Atom::Catalan,
            _ => return false,
        };
        let Some(s) = &self.sum else {
            return false;
        };
        if s.terms.iter().any(|t| t.0 != atom) {
            return false;
        }
        // x = h0 + 1/(s0 + s1·c) = (A + B·c)/(s0 + s1·c), A = h0·s0 + 1, B = h0·s1
        let (s0, s1) = (s.rational.clone(), s.coefficient(&atom));
        let h0 = self.h1_at_zero();
        let (a, b) = (h0.mul(&s0).add(&BigQ::one()), h0.mul(&s1));
        let [p, qq, r, ss] = m.map(|x| q(x as i128));
        // (A + B c)(r + s c) = (p + q c)(s0 + s1 c) as polynomials in c
        a.mul(&r) == p.mul(&s0)
            && a.mul(&ss).add(&b.mul(&r)) == p.mul(&s1).add(&qq.mul(&s0))
            && b.mul(&ss) == qq.mul(&s1)
    }
}

/// Looks for an Euler split of the fraction and sums its series. Among several splits, the first
/// whose series sums and agrees with the fraction evaluated numerically.
pub fn prove(a: &[i64], b: &[i64]) -> Option<Proof> {
    let all = splits(a, b);
    let first = all.first()?.clone();
    let numeric = match zk::cf_f64(a, b) {
        zk::Fast::Converged(x, _) => Some(x),
        _ => None,
    };
    for s in &all {
        let Some(sum) = series(s).and_then(|ser| self::sum(&ser)) else {
            continue;
        };
        let mut p = Proof {
            h1: s.h1.clone(),
            h2: s.h2.clone(),
            sum: Some(sum),
            checked: false,
        };
        let Some(x) = p.value() else {
            continue;
        };
        p.checked = numeric.is_some_and(|y| (x - y).abs() <= 1e-8 * x.abs().max(1.0));
        if p.checked || numeric.is_none() {
            return Some(p);
        }
    }
    Some(Proof {
        h1: first.h1,
        h2: first.h2,
        sum: None,
        checked: false,
    })
}
