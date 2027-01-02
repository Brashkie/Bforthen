// SPDX-License-Identifier: GPL-3.0-or-later
//! Aritmética de bolas: reales y complejos de precisión arbitraria con cota de error demostrada.
//!
//! Un [`Real`] es una bola `[m·2^e − r, m·2^e + r]`: centro diádico exacto (`m` entero propio de
//! [`crate::bigint`]) y radio `r` ([`Rad`], cota superior redondeada hacia arriba). Cada operación
//! devuelve una bola que contiene el resultado exacto para cualquier punto de las bolas de entrada.
//! Si algo no se puede decidir (signo de una bola que contiene el 0, argumento en el corte de
//! rama), se devuelve `None` en lugar de un valor dudoso: quien llama sube la precisión.
//!
//! Funciones: suma, producto, división, raíz, exp, ln, seno y coseno, atan2, π y ln 2.
//! Para exp, seno y coseno se evalúa en el centro (serie de Taylor con cota del resto) y se suma
//! la constante de Lipschitz por el radio, que da bolas más estrechas.

// `add`, `mul`… reciben la precisión: no encajan en los traits de `std::ops`.
#![allow(clippy::should_implement_trait)]

use std::cell::RefCell;
use std::cmp::Ordering;

use crate::bigint::{Int, Nat};

// ---- radio ------------------------------------------------------------------------------

/// Cota superior `m·2^e` con `m < 2^32` (redondeada hacia arriba).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rad {
    m: u64,
    e: i64,
}

const RB: u32 = 32;

impl Rad {
    pub const ZERO: Rad = Rad { m: 0, e: 0 };

    fn new(m: u128, e: i64) -> Rad {
        if m == 0 {
            return Rad::ZERO;
        }
        let b = 128 - m.leading_zeros();
        if b <= RB {
            return Rad { m: m as u64, e };
        }
        let s = b - RB;
        let q = (m >> s) + 1; // ≤ 2^32
        if q >> RB != 0 {
            Rad {
                m: (q >> 1) as u64,
                e: e + s as i64 + 1,
            }
        } else {
            Rad {
                m: q as u64,
                e: e + s as i64,
            }
        }
    }

    pub fn pow2(e: i64) -> Rad {
        Rad { m: 1, e }
    }

    pub fn is_zero(self) -> bool {
        self.m == 0
    }

    /// `log₂` por arriba: el radio es `< 2^top`. Para cero, `i64::MIN`.
    pub fn top(self) -> i64 {
        if self.m == 0 {
            i64::MIN
        } else {
            self.e + (64 - self.m.leading_zeros()) as i64
        }
    }

    pub fn add(self, o: Rad) -> Rad {
        if self.m == 0 {
            return o;
        }
        if o.m == 0 {
            return self;
        }
        let (a, b) = if self.e >= o.e { (self, o) } else { (o, self) };
        let gap = a.e - b.e;
        if gap > 88 {
            // b < 2^(b.e + 32) ≤ 2^a.e: una unidad de a lo cubre
            return Rad::new(a.m as u128 + 1, a.e);
        }
        Rad::new(((a.m as u128) << gap) + b.m as u128, b.e)
    }

    pub fn mul(self, o: Rad) -> Rad {
        if self.m == 0 || o.m == 0 {
            return Rad::ZERO;
        }
        Rad::new(self.m as u128 * o.m as u128, self.e + o.e)
    }

    /// `self / d` por arriba, con `d` una cota INFERIOR positiva.
    fn div_low(self, d: Low) -> Rad {
        if self.m == 0 {
            return Rad::ZERO;
        }
        Rad::new(
            (((self.m as u128) << 64) / d.m as u128) + 1,
            self.e - d.e - 64,
        )
    }

    /// Cota superior de `n·2^e`.
    fn from_nat(n: &Nat, e: i64) -> Rad {
        let b = n.bits();
        if b == 0 {
            return Rad::ZERO;
        }
        if b <= 64 {
            return Rad::new(n.to_u128().unwrap_or(0), e);
        }
        let s = b - 64;
        Rad::new(n.shr(s).to_u128().unwrap_or(0) + 1, e + s as i64)
    }

    /// Aproximación (solo para mostrar).
    pub fn to_f64(self) -> f64 {
        self.m as f64 * 2f64.powi(self.e.clamp(-1100, 1100) as i32)
    }
}

/// Cota inferior positiva `m·2^e` (`m > 0`).
#[derive(Clone, Copy, Debug)]
struct Low {
    m: u64,
    e: i64,
}

// ---- real -------------------------------------------------------------------------------

/// Bola real `[m·2^e − r, m·2^e + r]`.
#[derive(Clone, Debug)]
pub struct Real {
    m: Int,
    e: i64,
    r: Rad,
}

fn ishl(m: &Int, k: u64) -> Int {
    let mag = Int::from_nat(m.mag().shl(k));
    if m.is_neg() { mag.neg() } else { mag }
}

fn ishr(m: &Int, k: u64) -> Int {
    let mag = Int::from_nat(m.mag().shr(k));
    if m.is_neg() { mag.neg() } else { mag }
}

/// Raíz cuadrada entera (por defecto) con Newton.
fn isqrt(n: &Nat) -> Nat {
    if n.is_zero() {
        return Nat::zero();
    }
    let mut x = Nat::one().shl(n.bits().div_ceil(2));
    loop {
        let (q, _) = n.divrem(&x);
        let y = x.add(&q).shr(1);
        if y.cmp_nat(&x) != Ordering::Less {
            return x;
        }
        x = y;
    }
}

impl Real {
    pub fn zero() -> Real {
        Real {
            m: Int::zero(),
            e: 0,
            r: Rad::ZERO,
        }
    }
    pub fn from_int(m: Int) -> Real {
        Real {
            m,
            e: 0,
            r: Rad::ZERO,
        }
    }
    pub fn from_i64(x: i64) -> Real {
        Real::from_int(Int::from_i128(x as i128))
    }
    /// `m·2^e` exacto.
    pub fn dyadic(m: i64, e: i64) -> Real {
        Real {
            m: Int::from_i128(m as i128),
            e,
            r: Rad::ZERO,
        }
    }
    /// Añade `r` al radio.
    pub fn widen(mut self, r: Rad) -> Real {
        self.r = self.r.add(r);
        self
    }
    pub fn rad(&self) -> Rad {
        self.r
    }
    /// Centro sin radio.
    pub fn mid(&self) -> Real {
        Real {
            m: self.m.clone(),
            e: self.e,
            r: Rad::ZERO,
        }
    }
    pub fn is_exact(&self) -> bool {
        self.r.is_zero()
    }

    fn round(mut self, p: u64) -> Real {
        let b = self.m.mag().bits();
        if b > p {
            let s = b - p;
            self.m = ishr(&self.m, s);
            self.e += s as i64;
            self.r = self.r.add(Rad::pow2(self.e));
        }
        self
    }

    /// Cota superior de |centro|.
    fn mid_upper(&self) -> Rad {
        Rad::from_nat(self.m.mag(), self.e)
    }
    /// Cota superior de |x| en toda la bola.
    pub fn mag_upper(&self) -> Rad {
        self.mid_upper().add(self.r)
    }
    /// |x| > 2 en toda la bola.
    pub fn mag_lower_gt(&self, k: i64) -> bool {
        self.abs_lower_gt(&Real::from_i64(k))
    }

    /// |x| > 2^e en toda la bola.
    pub fn mag_lower_gt_pow2(&self, e: i64) -> bool {
        self.abs_lower_gt(&Real::dyadic(1, e))
    }

    fn abs_lower_gt(&self, t: &Real) -> bool {
        let a = if self.m.is_neg() {
            self.neg()
        } else {
            self.clone()
        };
        a.sub(t, 64).sign() == Some(Ordering::Greater)
    }

    /// Cota inferior positiva de |x| en la bola; `None` si la bola contiene el 0.
    fn mag_lower(&self) -> Option<Low> {
        let b = self.m.mag().bits();
        if b == 0 {
            return None;
        }
        // mantisa normalizada a 62 bits (desplazando a la izquierda si tiene menos)
        let (a, el) = if b >= 62 {
            let s = b - 62;
            (self.m.mag().shr(s).to_u128()? as u64, self.e + s as i64)
        } else {
            let s = 62 - b;
            ((self.m.mag().to_u128()? as u64) << s, self.e - s as i64)
        };
        let rr: u64 = if self.r.m == 0 {
            0
        } else if self.r.e >= el {
            let sh = self.r.e - el;
            if sh > 62 {
                return None;
            }
            let v = (self.r.m as u128) << sh;
            if v >= a as u128 {
                return None;
            }
            v as u64
        } else {
            let sh = el - self.r.e;
            if sh >= 64 {
                1
            } else {
                ((self.r.m as u128 + (1u128 << sh) - 1) >> sh) as u64
            }
        };
        if a > rr {
            Some(Low { m: a - rr, e: el })
        } else {
            None
        }
    }
    /// `log₂` aproximado de |centro| (posición del bit alto); `None` si el centro es 0.
    pub fn top(&self) -> Option<i64> {
        let b = self.m.mag().bits();
        (b > 0).then(|| self.e + b as i64)
    }
    /// Signo demostrado; `None` si la bola contiene el 0.
    pub fn sign(&self) -> Option<Ordering> {
        self.mag_lower()?;
        Some(if self.m.is_neg() {
            Ordering::Less
        } else {
            Ordering::Greater
        })
    }
    /// `true` si el 0 está dentro de la bola.
    pub fn contains_zero(&self) -> bool {
        self.mag_lower().is_none()
    }

    pub fn neg(&self) -> Real {
        Real {
            m: self.m.neg(),
            e: self.e,
            r: self.r,
        }
    }
    /// Multiplica por 2^k (exacto).
    pub fn mul_pow2(&self, k: i64) -> Real {
        Real {
            m: self.m.clone(),
            e: self.e + k,
            r: Rad {
                m: self.r.m,
                e: self.r.e + k,
            },
        }
    }

    pub fn add(&self, o: &Real, p: u64) -> Real {
        let (t1, t2) = (self.top(), o.top());
        let r = self.r.add(o.r);
        match (t1, t2) {
            (None, _) => {
                return Real {
                    m: o.m.clone(),
                    e: o.e,
                    r,
                }
                .round(p);
            }
            (_, None) => {
                return Real {
                    m: self.m.clone(),
                    e: self.e,
                    r,
                }
                .round(p);
            }
            (Some(a), Some(b)) => {
                if a > b + p as i64 + 8 {
                    return Real {
                        m: self.m.clone(),
                        e: self.e,
                        r: r.add(o.mid_upper()),
                    }
                    .round(p);
                }
                if b > a + p as i64 + 8 {
                    return Real {
                        m: o.m.clone(),
                        e: o.e,
                        r: r.add(self.mid_upper()),
                    }
                    .round(p);
                }
            }
        }
        let e = self.e.min(o.e);
        let a = ishl(&self.m, (self.e - e) as u64);
        let b = ishl(&o.m, (o.e - e) as u64);
        Real { m: a.add(&b), e, r }.round(p)
    }
    pub fn sub(&self, o: &Real, p: u64) -> Real {
        self.add(&o.neg(), p)
    }

    pub fn mul(&self, o: &Real, p: u64) -> Real {
        let r = self
            .mid_upper()
            .mul(o.r)
            .add(o.mid_upper().mul(self.r))
            .add(self.r.mul(o.r));
        Real {
            m: self.m.mul(&o.m),
            e: self.e + o.e,
            r,
        }
        .round(p)
    }
    pub fn mul_i64(&self, k: i64, p: u64) -> Real {
        self.mul(&Real::from_i64(k), p)
    }

    /// `self / o`; `None` si la bola de `o` contiene el 0.
    pub fn div(&self, o: &Real, p: u64) -> Option<Real> {
        let low = o.mag_lower()?;
        // desplazamiento justo para que el cociente tenga p + 2 bits: si el dividendo ya los
        // tiene, no hace falta duplicarlo (en las series con divisor pequeño, la mitad de trabajo)
        let k = (p + o.m.mag().bits() + 2).saturating_sub(self.m.mag().bits());
        let (q, _) = self.m.mag().shl(k).divrem(o.m.mag());
        let e = self.e - k as i64 - o.e;
        let neg = self.m.is_neg() != o.m.is_neg();
        let ulp = Rad::pow2(e);
        let qup = Rad::from_nat(&q, e).add(ulp);
        let r = self.r.add(qup.mul(o.r)).div_low(low).add(ulp);
        let mut m = Int::from_nat(q);
        if neg {
            m = m.neg();
        }
        Some(Real { m, e, r }.round(p))
    }

    /// Raíz cuadrada de una bola positiva (`None` si puede ser ≤ 0).
    pub fn sqrt(&self, p: u64) -> Option<Real> {
        if self.sign()? != Ordering::Greater {
            return None;
        }
        let b = self.m.mag().bits();
        let want = 2 * p + 8;
        let mut sh = want.saturating_sub(b) as i64;
        if (self.e - sh).rem_euclid(2) != 0 {
            sh += 1;
        }
        let n = self.m.mag().shl(sh as u64);
        let q = isqrt(&n);
        let e = (self.e - sh) / 2;
        let mid = Real {
            m: Int::from_nat(q),
            e,
            r: Rad::pow2(e),
        };
        // |√x − √c| ≤ r / √c, y √c ≥ q·2^e
        let low = mid.mag_lower()?;
        Some(mid.widen(self.r.div_low(low)).round(p))
    }

    /// Entero más cercano al centro (para reducir argumentos). `None` si el centro es enorme (más
    /// de 2^24 bits: desplazar la mantisa pediría una memoria desorbitada).
    pub fn round_mid_to_int(&self) -> Option<Int> {
        if self.e >= 0 {
            if self.e > 1 << 24 {
                return None;
            }
            return Some(ishl(&self.m, self.e as u64));
        }
        let s = (-self.e) as u64;
        if s > self.m.mag().bits() + 1 {
            return Some(Int::zero()); // |x| < 1/2
        }
        let half = Int::from_nat(Nat::one().shl(s - 1));
        let shifted = if self.m.is_neg() {
            self.m.sub(&half)
        } else {
            self.m.add(&half)
        };
        Some(ishr(&shifted, s))
    }

    /// Cota de lo que se pierde al truncar una serie: `|term|` por arriba.
    fn tail(term: &Real) -> Rad {
        term.mag_upper()
    }

    /// atan(x) = Σ (−1)^j x^(2j+1)/(2j+1) para |x| ≤ 1/2 (bola).
    fn atan_series(x: &Real, p: u64) -> Real {
        let wp = p + 16;
        let x2 = x.mul(x, wp);
        let mut pw = x.clone();
        let mut sum = Real::zero();
        let target = x.top().unwrap_or(0) - wp as i64;
        let mut j: i64 = 0;
        loop {
            let term = pw
                .div(&Real::from_i64(2 * j + 1), wp)
                .expect("divisor no nulo");
            if term.mag_upper().top() < target {
                // serie alterna decreciente: el resto está acotado por el término
                return sum.widen(Real::tail(&term)).round(p);
            }
            sum = if j % 2 == 0 {
                sum.add(&term, wp)
            } else {
                sum.sub(&term, wp)
            };
            pw = pw.mul(&x2, wp);
            j += 1;
        }
    }

    /// atanh(x) = Σ x^(2j+1)/(2j+1) para |x| ≤ 1/3.
    fn atanh_series(x: &Real, p: u64) -> Real {
        let wp = p + 16;
        let x2 = x.mul(x, wp);
        let mut pw = x.clone();
        let mut sum = Real::zero();
        let target = x.top().unwrap_or(0) - wp as i64;
        let mut j: i64 = 0;
        loop {
            let term = pw
                .div(&Real::from_i64(2 * j + 1), wp)
                .expect("divisor no nulo");
            if term.mag_upper().top() < target {
                // resto ≤ término·(1 + x² + x⁴ + …) ≤ término·9/8 < 2·término
                let t = Real::tail(&term);
                return sum.widen(t.add(t)).round(p);
            }
            sum = sum.add(&term, wp);
            pw = pw.mul(&x2, wp);
            j += 1;
        }
    }

    /// atan(1/m) (o atanh(1/m) si `hyp`) para un entero m ≥ 3, por *binary splitting*.
    ///
    /// Los N primeros términos Σ ±1/((2j+1)·m^(2j+1)) se suman de forma exacta como un único
    /// cociente de enteros T/(B·Q), combinando mitades con productos grandes (Karatsuba en Zig):
    /// O(M(n)·log n) en lugar de N divisiones de n bits (cuadrático). Con q₀ = m y qⱼ = ∓m²
    /// (el signo de atan va en q), bⱼ = 2j + 1:
    /// hoja j → (Q, B, T) = (qⱼ, bⱼ, 1); unión → Q = Qᵢ·Q_d, B = Bᵢ·B_d, T = B_d·Q_d·Tᵢ + Bᵢ·T_d.
    /// Resto tras N términos: ≤ 1/m^(2N+1) (atan, alterna) o ≤ 2/m^(2N+1) (atanh, x ≤ 1/3).
    fn atan_inv(m: i64, p: u64, hyp: bool) -> Real {
        fn split(a: u64, b: u64, m: i64, q: i64) -> (Int, Int, Int) {
            if b - a == 1 {
                let qj = if a == 0 { m } else { q };
                return (
                    Int::from_i128(qj as i128),
                    Int::from_i128(2 * a as i128 + 1),
                    Int::from_i128(1),
                );
            }
            let mid = (a + b) / 2;
            let (ql, bl, tl) = split(a, mid, m, q);
            let (qr, br, tr) = split(mid, b, m, q);
            let t = br.mul(&qr).mul(&tl).add(&bl.mul(&tr));
            (ql.mul(&qr), bl.mul(&br), t)
        }
        let wp = p + 16;
        // ⌊log₂ m⌋ ≥ 1; con (2N + 1)·⌊log₂ m⌋ ≥ wp + 2, el resto es ≤ 2^−(wp+1)
        let lg = 63 - (m as u64).leading_zeros() as u64;
        let n = (wp + 2).div_ceil(2 * lg) + 1;
        let q = if hyp { m * m } else { -(m * m) };
        let (qq, bb, t) = split(0, n, m, q);
        // B·Q tiene varias veces más bits que wp (B crece como N·log N): redondear antes de dividir
        // ahorra casi toda la división, y el error va al radio
        let gp = wp + 8;
        let s = Real::from_int(t)
            .round(gp)
            .div(&Real::from_int(bb.mul(&qq)).round(gp), wp)
            .expect("B·Q ≠ 0");
        s.widen(Rad::pow2(-(wp as i64))).round(p)
    }

    /// π (Machin: 16·atan(1/5) − 4·atan(1/239)).
    pub fn pi(p: u64) -> Real {
        cached(&PI_CACHE, p, |wp| {
            let a = Real::atan_inv(5, wp, false);
            let b = Real::atan_inv(239, wp, false);
            a.mul_pow2(4).sub(&b.mul_pow2(2), wp)
        })
    }

    /// ln 2 = 2·atanh(1/3).
    pub fn ln2(p: u64) -> Real {
        cached(&LN2_CACHE, p, |wp| Real::atan_inv(3, wp, true).mul_pow2(1))
    }

    /// Reducción para las series de exp y sen/cos: el argumento se divide entre 2^s. A precisión
    /// normal s fijo (12 o 10, los valores de siempre); a partir de 4096 bits, s ≈ √wp (Brent):
    /// ~√wp términos y ~√wp cuadrados en lugar de ~wp/s términos.
    fn reduction(base: i64, p: u64) -> i64 {
        if p <= 4096 {
            base
        } else {
            base.max((p as f64).sqrt() as i64 / 2)
        }
    }

    /// Precisión con la que hace falta el siguiente término de una serie con suma ≈ 1 si el actual es
    /// `term`: los bits por debajo de 2^−(wp + 32) no influyen. Solo con la reducción adaptativa; a
    /// precisión normal, wp como siempre.
    fn term_prec(term: &Real, wp: u64, adaptive: bool) -> u64 {
        if !adaptive {
            return wp;
        }
        let small = (-term.mag_upper().top()).max(0) as u64;
        (wp + 32).saturating_sub(small).clamp(64, wp)
    }

    /// exp(x). `None` si |x| ≥ 2^60 (el resultado no cabe con exponente de 64 bits) o r ≥ 1.
    pub fn exp(&self, p: u64) -> Option<Real> {
        if self.r.top() > 0 {
            return None;
        }
        let top = self.top().unwrap_or(i64::MIN);
        if top >= 60 {
            return None;
        }
        let c = self.mid();
        // cada cuadrado dobla el error relativo: s bits de más
        let s = Real::reduction(12, p + top.max(0) as u64);
        let wp = p + s as u64 + 40 + top.max(0) as u64;
        let ln2 = Real::ln2(wp);
        let n = c
            .div(&ln2, 64.max(top.max(0) as u64 + 8))?
            .round_mid_to_int()?;
        let nn = n.to_i128()? as i64;
        let t = c.sub(&ln2.mul(&Real::from_int(n), wp), wp); // |t| ≲ 0.35
        let u = t.mul_pow2(-s);
        // Taylor: Σ u^k/k!; |u| < 2^-12, cada término < la mitad del anterior
        let mut sum = Real::from_i64(1);
        let mut term = Real::from_i64(1);
        let mut k: i64 = 1;
        loop {
            let q = Real::term_prec(&term, wp, s > 12);
            term = term
                .round(q)
                .mul(&u.clone().round(q), q)
                .div(&Real::from_i64(k), q)?;
            if term.mag_upper().top() < -(wp as i64) {
                let tl = Real::tail(&term);
                sum = sum.widen(tl.add(tl));
                break;
            }
            sum = sum.add(&term, wp);
            k += 1;
        }
        for _ in 0..s {
            sum = sum.mul(&sum, wp);
        }
        let y = sum.mul_pow2(nn);
        // |exp(x) − exp(c)| ≤ exp(c)·(e^r − 1) ≤ exp(c)·2r para r < 1
        let lip = y.mag_upper().mul(self.r);
        Some(y.widen(lip.add(lip)).round(p))
    }

    /// (sen x, cos x).
    pub fn sin_cos(&self, p: u64) -> Option<(Real, Real)> {
        let c = self.mid();
        let top = c.top().unwrap_or(-10).max(0) as u64;
        // con incertidumbre ≥ π la fase es desconocida; y un argumento de más de 2^20 bits pediría
        // reducir módulo 2π con otros tantos bits (memoria desorbitada): en ambos casos, `None`
        if self.r.top() >= 2 || top > 1 << 20 {
            return None;
        }
        // el ángulo doble puede multiplicar el error hasta por 4: 2s bits de más (con el s fijo de
        // siempre, s + 40 ya bastaba y se deja igual)
        let s = Real::reduction(10, p + top);
        let extra = if s > 10 { s as u64 } else { 0 };
        let wp = p + top + s as u64 + 40 + extra;
        let two_pi = Real::pi(wp).mul_pow2(1);
        let k = c.div(&two_pi, top + 16)?.round_mid_to_int()?;
        let t = c.sub(&two_pi.mul(&Real::from_int(k), wp), wp); // |t| ≲ π
        let u = t.mul_pow2(-s);
        let u2 = u.mul(&u, wp);
        // sen u = Σ (−1)^j u^(2j+1)/(2j+1)!, cos u = Σ (−1)^j u^(2j)/(2j)!
        let mut sn = u.clone();
        let mut cs = Real::from_i64(1);
        let mut ts = u.clone();
        let mut tc = Real::from_i64(1);
        let mut j: i64 = 1;
        loop {
            let q = Real::term_prec(&tc, wp, s > 10);
            let v = u2.clone().round(q);
            tc = tc
                .round(q)
                .mul(&v, q)
                .div(&Real::from_i64((2 * j - 1) * (2 * j)), q)?
                .neg();
            ts = ts
                .round(q)
                .mul(&v, q)
                .div(&Real::from_i64((2 * j) * (2 * j + 1)), q)?
                .neg();
            let small = -(wp as i64);
            if tc.mag_upper().top() < small && ts.mag_upper().top() < small {
                sn = sn.widen(Real::tail(&ts));
                cs = cs.widen(Real::tail(&tc));
                break;
            }
            sn = sn.add(&ts, wp);
            cs = cs.add(&tc, wp);
            j += 1;
        }
        for _ in 0..s {
            let s2 = sn.mul(&cs, wp).mul_pow2(1);
            let c2 = Real::from_i64(1).sub(&sn.mul(&sn, wp).mul_pow2(1), wp);
            sn = s2;
            cs = c2;
        }
        // Lipschitz 1
        Some((sn.widen(self.r).round(p), cs.widen(self.r).round(p)))
    }

    /// ln x para x > 0 (`None` si la bola puede contener valores ≤ 0).
    pub fn ln(&self, p: u64) -> Option<Real> {
        if self.sign()? != Ordering::Greater {
            return None;
        }
        let low = self.mag_lower()?;
        let b = self.m.mag().bits() as i64;
        let k = self.e + b - 1; // x = y·2^k con y ∈ [1, 2)
        let wp = p + 64 + 16;
        let y = Real {
            m: self.m.clone(),
            e: 1 - b,
            r: Rad::ZERO,
        };
        let one = Real::from_i64(1);
        let u = y.sub(&one, wp).div(&y.add(&one, wp), wp)?; // [0, 1/3)
        let lny = Real::atanh_series(&u, wp).mul_pow2(1);
        let res = Real::ln2(wp).mul(&Real::from_i64(k), wp).add(&lny, wp);
        // |ln x − ln c| ≤ r / x_min
        Some(res.widen(self.r.div_low(low)).round(p))
    }

    /// atan(x) para cualquier x: 4 reducciones x ← x/(1 + √(1 + x²)) y serie.
    pub fn atan(&self, p: u64) -> Option<Real> {
        let wp = p + 24;
        let one = Real::from_i64(1);
        let mut x = self.clone();
        for _ in 0..4 {
            let d = one.add(&one.add(&x.mul(&x, wp), wp).sqrt(wp)?, wp);
            x = x.div(&d, wp)?;
        }
        Some(Real::atan_series(&x, wp).mul_pow2(4).round(p))
    }

    /// Argumento principal de (x, y) en (−π, π]. `None` si no se puede decidir el cuadrante
    /// (punto cerca de 0 o del corte de rama x < 0, y = 0 sin ser exactamente 0).
    pub fn atan2(y: &Real, x: &Real, p: u64) -> Option<Real> {
        let wp = p + 16;
        let pi = Real::pi(wp);
        let exact_zero = |v: &Real| v.m.is_zero() && v.r.is_zero();
        match x.sign() {
            Some(Ordering::Greater) => Some(y.div(x, wp)?.atan(wp)?.round(p)),
            Some(_) => {
                let a = y.div(x, wp)?.atan(wp)?;
                if exact_zero(y) {
                    return Some(pi.round(p));
                }
                match y.sign()? {
                    Ordering::Less => Some(a.sub(&pi, wp).round(p)),
                    _ => Some(a.add(&pi, wp).round(p)),
                }
            }
            None => {
                let a = x.div(y, wp)?.atan(wp)?;
                let half = pi.mul_pow2(-1);
                match y.sign()? {
                    Ordering::Less => Some(half.neg().sub(&a, wp).round(p)),
                    _ => Some(half.sub(&a, wp).round(p)),
                }
            }
        }
    }

    /// Aproximación del centro (solo para mostrar).
    pub fn to_f64(&self) -> f64 {
        let b = self.m.mag().bits();
        let s = b.saturating_sub(60);
        let v = self.m.mag().shr(s).to_u128().unwrap_or(0) as f64;
        if v == 0.0 {
            return 0.0;
        }
        let e = self.e + s as i64;
        let v = v * 2f64.powi(e.clamp(-1100, 1100) as i32);
        if self.m.is_neg() { -v } else { v }
    }

    /// `⌊|centro|·10^d⌋` en decimal (para comprobar dígitos en las pruebas).
    pub fn digits(&self, d: u32) -> String {
        let n = self.m.mag().mul(&Nat::from_u128(10).pow(d as u128));
        let v = if self.e >= 0 {
            n.shl(self.e as u64)
        } else {
            n.shr((-self.e) as u64)
        };
        v.to_string()
    }
}

thread_local! {
    static PI_CACHE: RefCell<Option<(u64, Real)>> = const { RefCell::new(None) };
    static LN2_CACHE: RefCell<Option<(u64, Real)>> = const { RefCell::new(None) };
}

/// Constante con caché: se calcula a la mayor precisión pedida hasta ahora y se redondea.
fn cached(
    cell: &'static std::thread::LocalKey<RefCell<Option<(u64, Real)>>>,
    p: u64,
    f: impl Fn(u64) -> Real,
) -> Real {
    cell.with(|c| {
        if let Some((q, v)) = &*c.borrow()
            && *q >= p
        {
            return v.clone().round(p);
        }
        // margen proporcional: las peticiones llegan con precisiones ligeramente crecientes
        // (p + s + 40 + top) y con un margen fijo cada una recalculaba la constante entera
        let wp = p + 32 + p / 16;
        let v = f(wp);
        *c.borrow_mut() = Some((wp, v.clone()));
        v.round(p)
    })
}

// ---- complejo ---------------------------------------------------------------------------

/// Bola compleja rectangular: parte real e imaginaria, cada una con su radio.
#[derive(Clone, Debug)]
pub struct Complex {
    pub re: Real,
    pub im: Real,
}

impl Complex {
    pub fn new(re: Real, im: Real) -> Complex {
        Complex { re, im }
    }
    pub fn zero() -> Complex {
        Complex::new(Real::zero(), Real::zero())
    }
    pub fn from_i64(a: i64, b: i64) -> Complex {
        Complex::new(Real::from_i64(a), Real::from_i64(b))
    }
    pub fn add(&self, o: &Complex, p: u64) -> Complex {
        Complex::new(self.re.add(&o.re, p), self.im.add(&o.im, p))
    }
    pub fn sub(&self, o: &Complex, p: u64) -> Complex {
        Complex::new(self.re.sub(&o.re, p), self.im.sub(&o.im, p))
    }
    pub fn neg(&self) -> Complex {
        Complex::new(self.re.neg(), self.im.neg())
    }
    pub fn mul(&self, o: &Complex, p: u64) -> Complex {
        let wp = p + 8;
        let re = self.re.mul(&o.re, wp).sub(&self.im.mul(&o.im, wp), p);
        let im = self.re.mul(&o.im, wp).add(&self.im.mul(&o.re, wp), p);
        Complex::new(re, im)
    }
    pub fn mul_real(&self, k: &Real, p: u64) -> Complex {
        Complex::new(self.re.mul(k, p), self.im.mul(k, p))
    }
    /// Multiplica por i.
    pub fn mul_i(&self) -> Complex {
        Complex::new(self.im.neg(), self.re.clone())
    }
    /// e^z.
    pub fn exp(&self, p: u64) -> Option<Complex> {
        let wp = p + 8;
        let m = self.re.exp(wp)?;
        let (s, c) = self.im.sin_cos(wp)?;
        Some(Complex::new(m.mul(&c, p), m.mul(&s, p)))
    }
    /// Logaritmo principal: ln|z| + i·arg z, arg ∈ (−π, π]. `None` si z puede ser 0 o está en
    /// el corte de rama sin poder decidir el lado.
    pub fn ln(&self, p: u64) -> Option<Complex> {
        let wp = p + 16;
        let n = self
            .re
            .mul(&self.re, wp)
            .add(&self.im.mul(&self.im, wp), wp);
        let lm = n.ln(wp)?.mul_pow2(-1);
        let arg = Real::atan2(&self.im, &self.re, wp)?;
        Some(Complex::new(lm.round(p), arg.round(p)))
    }
}

impl crate::checkpoint::Bin for Rad {
    fn put(&self, w: &mut Vec<u8>) {
        self.m.put(w);
        self.e.put(w);
    }
    fn get(r: &mut crate::checkpoint::Reader) -> Option<Self> {
        Some(Rad {
            m: u64::get(r)?,
            e: i64::get(r)?,
        })
    }
}

impl crate::checkpoint::Bin for Real {
    fn put(&self, w: &mut Vec<u8>) {
        self.m.put(w);
        self.e.put(w);
        self.r.put(w);
    }
    fn get(r: &mut crate::checkpoint::Reader) -> Option<Self> {
        Some(Real {
            m: Int::get(r)?,
            e: i64::get(r)?,
            r: Rad::get(r)?,
        })
    }
}

impl crate::checkpoint::Bin for Complex {
    fn put(&self, w: &mut Vec<u8>) {
        self.re.put(w);
        self.im.put(w);
    }
    fn get(r: &mut crate::checkpoint::Reader) -> Option<Self> {
        Some(Complex {
            re: Real::get(r)?,
            im: Real::get(r)?,
        })
    }
}
