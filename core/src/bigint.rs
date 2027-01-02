// SPDX-License-Identifier: GPL-3.0-or-later
//! Enteros y racionales de precisión arbitraria, propios (sin dependencias).
//!
//! - [`Nat`]: natural en base 2³² (palabras de 32 bits, orden little-endian, sin ceros a la izquierda).
//! - [`Int`]: entero con signo.
//! - [`BigQ`]: racional reducido con denominador positivo.
//!
//! El producto de números grandes y la división con divisor de más de un limb van al kernel Zig
//! (`kernels/zig/bignum.zig`: limbs u64 con Karatsuba, NTT en los muy grandes, y algoritmo D de
//! Knuth). El MCD es binario
//! (solo desplazamientos y restas).

use std::cmp::Ordering;
use std::fmt;

use crate::rational::{Error, Q};

unsafe extern "C" {
    fn zk_nat_mul_scratch(na: usize, nb: usize, alg: u32) -> usize;
    fn zk_bignum_asm(on: u32);
    fn zk_nat_mul(
        a: *const u32,
        na: usize,
        b: *const u32,
        nb: usize,
        r: *mut u32,
        w: *mut u64,
        nw: usize,
        alg: u32,
    );
    fn zk_nat_divrem(
        u: *const u32,
        m: usize,
        v: *const u32,
        n: usize,
        q: *mut u32,
        r: *mut u32,
        w: *mut u32,
    );
}

/// Usa (o no) el bucle ASM del producto escolar (`bf_addmul_1`: BMI2 + ADX). Por defecto se activa
/// solo si la CPU tiene las dos extensiones; desactivarlo sirve para medir y comparar.
pub fn usar_asm(on: bool) {
    #[cfg(target_arch = "x86_64")]
    let on = on
        && std::arch::is_x86_feature_detected!("bmi2")
        && std::arch::is_x86_feature_detected!("adx");
    #[cfg(not(target_arch = "x86_64"))]
    let on = false;
    // SAFETY: solo cambia una variable global del kernel; los productos en curso en otros hilos
    // usan una u otra versión, y las dos dan el mismo resultado
    unsafe { zk_bignum_asm(u32::from(on)) };
}

/// Activa el bucle ASM la primera vez que se multiplica (si la CPU lo admite).
fn asm_por_defecto() {
    static INICIO: std::sync::Once = std::sync::Once::new();
    // `BF_NO_ASM` lo desactiva (para medir el kernel Zig solo)
    INICIO.call_once(|| usar_asm(std::env::var_os("BF_NO_ASM").is_none()));
}

/// Algoritmo del producto en el kernel Zig.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Alg {
    /// El que convenga por tamaño.
    Auto = 0,
    /// Escolar o Karatsuba.
    Karatsuba = 1,
    /// Transformada numérica módulo 2⁶⁴ − 2³² + 1.
    Ntt = 2,
}

/// Limbs u32 (del operando más corto) desde los que el producto va al kernel Zig.
const MUL_ZIG: usize = 8;

thread_local! {
    /// Memoria de trabajo del producto, reutilizada entre llamadas (sin reservar cada vez).
    static MUL_SCRATCH: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) };
}

// ---- naturales -------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct Nat(Vec<u32>);

impl Nat {
    pub fn zero() -> Nat {
        Nat(Vec::new())
    }
    pub fn one() -> Nat {
        Nat(vec![1])
    }
    pub fn from_u128(mut x: u128) -> Nat {
        let mut v = Vec::new();
        while x > 0 {
            v.push(x as u32);
            x >>= 32;
        }
        Nat(v)
    }
    fn trim(mut self) -> Nat {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
        self
    }
    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    pub fn is_one(&self) -> bool {
        self.0 == [1]
    }
    /// Lee un natural en decimal (solo cifras). `None` si el texto no es válido.
    pub fn from_decimal(s: &str) -> Option<Nat> {
        if s.is_empty() || !s.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        // bloques de 9 cifras: n = n·10^k + v en el mismo vector (una sola reserva)
        let mut limbs: Vec<u32> = Vec::with_capacity(s.len() / 9 + 2);
        for chunk in s.as_bytes().chunks(9) {
            let v = chunk
                .iter()
                .fold(0u32, |v, &c| v * 10 + u32::from(c - b'0'));
            let mul = 10u64.pow(chunk.len() as u32);
            let mut carry = v as u64;
            for d in limbs.iter_mut() {
                // d < 2^32, mul ≤ 10^9 < 2^30: x < 2^62 + 2^32
                let x = *d as u64 * mul + carry;
                *d = x as u32;
                carry = x >> 32;
            }
            if carry != 0 {
                limbs.push(carry as u32);
            }
        }
        Some(Nat(limbs).trim())
    }
    /// Resto de la división entre `m` (m > 0).
    pub fn rem_u64(&self, m: u64) -> u64 {
        let mut r: u128 = 0;
        for &d in self.0.iter().rev() {
            r = ((r << 32) | d as u128) % m as u128;
        }
        r as u64
    }
    pub fn bits(&self) -> u64 {
        match self.0.last() {
            None => 0,
            Some(&top) => self.0.len() as u64 * 32 - top.leading_zeros() as u64,
        }
    }
    pub fn to_u128(&self) -> Option<u128> {
        if self.0.len() > 4 {
            return None;
        }
        Some(
            self.0
                .iter()
                .rev()
                .fold(0u128, |acc, &w| (acc << 32) | w as u128),
        )
    }

    pub fn cmp_nat(&self, o: &Nat) -> Ordering {
        self.0
            .len()
            .cmp(&o.0.len())
            .then_with(|| self.0.iter().rev().cmp(o.0.iter().rev()))
    }

    pub fn add(&self, o: &Nat) -> Nat {
        let (a, b) = if self.0.len() >= o.0.len() {
            (self, o)
        } else {
            (o, self)
        };
        let mut r = Vec::with_capacity(a.0.len() + 1);
        let mut carry = 0u64;
        for (i, &x) in a.0.iter().enumerate() {
            let s = x as u64 + *b.0.get(i).unwrap_or(&0) as u64 + carry;
            r.push(s as u32);
            carry = s >> 32;
        }
        if carry > 0 {
            r.push(carry as u32);
        }
        Nat(r)
    }

    /// `self − o`; requiere `self ≥ o`.
    pub fn sub(&self, o: &Nat) -> Nat {
        debug_assert!(self.cmp_nat(o) != Ordering::Less);
        let mut r = self.0.clone();
        sub_in_place(&mut r, &o.0);
        Nat(r).trim()
    }

    pub fn mul(&self, o: &Nat) -> Nat {
        if self.0.len().min(o.0.len()) >= MUL_ZIG {
            return self.mul_zig(o, Alg::Auto);
        }
        self.mul_school(o)
    }

    /// Producto en el kernel Zig: limbs u64 con productos u128, Karatsuba o NTT según el tamaño
    /// (o el algoritmo forzado, para las pruebas y las medidas).
    pub fn mul_zig(&self, o: &Nat, alg: Alg) -> Nat {
        asm_por_defecto();
        if self.is_zero() || o.is_zero() {
            return Nat::zero();
        }
        let (na, nb) = (self.0.len(), o.0.len());
        let mut r = vec![0u32; na + nb];
        MUL_SCRATCH.with(|w| {
            let mut w = w.borrow_mut();
            // SAFETY: tamaños según el contrato de zk_nat_mul; r y w no se solapan con nada (a y b
            // solo se leen y pueden coincidir); el kernel escribe toda la memoria de trabajo antes
            // de leerla
            unsafe {
                let nw = zk_nat_mul_scratch(na, nb, alg as u32);
                if w.len() < nw {
                    w.resize(nw, 0);
                }
                zk_nat_mul(
                    self.0.as_ptr(),
                    na,
                    o.0.as_ptr(),
                    nb,
                    r.as_mut_ptr(),
                    w.as_mut_ptr(),
                    nw,
                    alg as u32,
                );
            }
        });
        Nat(r).trim()
    }

    /// Producto escolar en Rust (operandos pequeños, y referencia para las pruebas del kernel).
    pub fn mul_school(&self, o: &Nat) -> Nat {
        if self.is_zero() || o.is_zero() {
            return Nat::zero();
        }
        let mut r = vec![0u32; self.0.len() + o.0.len()];
        for (i, &x) in self.0.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &y) in o.0.iter().enumerate() {
                let t = r[i + j] as u64 + x as u64 * y as u64 + carry;
                r[i + j] = t as u32;
                carry = t >> 32;
            }
            r[i + o.0.len()] = carry as u32;
        }
        Nat(r).trim()
    }

    /// Fibonacci F(m) por duplicación rápida (O(log m) productos):
    /// F(2j) = F(j)·(2F(j+1) − F(j)),  F(2j+1) = F(j)² + F(j+1)².
    pub fn fib(m: u128) -> Nat {
        let (mut f0, mut f1) = (Nat::zero(), Nat::one()); // (F(j), F(j+1)), j = 0
        for bit in (0..128 - m.leading_zeros()).rev() {
            let t = f1.add(&f1).sub(&f0); // 2F(j+1) − F(j) ≥ 0
            let a = f0.mul(&t); // F(2j)
            let b = f0.mul(&f0).add(&f1.mul(&f1)); // F(2j+1)
            if (m >> bit) & 1 == 1 {
                f1 = a.add(&b);
                f0 = b;
            } else {
                f0 = a;
                f1 = b;
            }
        }
        f0
    }

    /// `selfᵉ` por cuadrados sucesivos.
    pub fn pow(&self, mut e: u128) -> Nat {
        let (mut base, mut acc) = (self.clone(), Nat::one());
        while e > 0 {
            if e & 1 == 1 {
                acc = acc.mul(&base);
            }
            e >>= 1;
            if e > 0 {
                base = base.mul(&base);
            }
        }
        acc
    }

    pub fn mul_small(&self, m: u32) -> Nat {
        let mut r = Vec::with_capacity(self.0.len() + 1);
        let mut carry = 0u64;
        for &x in &self.0 {
            let t = x as u64 * m as u64 + carry;
            r.push(t as u32);
            carry = t >> 32;
        }
        r.push(carry as u32);
        Nat(r).trim()
    }

    pub fn divrem_small(&self, d: u32) -> (Nat, u32) {
        assert!(d != 0);
        let mut q = vec![0u32; self.0.len()];
        let mut rem = 0u64;
        for i in (0..self.0.len()).rev() {
            let cur = (rem << 32) | self.0[i] as u64;
            q[i] = (cur / d as u64) as u32;
            rem = cur % d as u64;
        }
        (Nat(q).trim(), rem as u32)
    }

    /// (cociente, resto). Divisor de un limb: en Rust; si no, algoritmo D de Knuth en Zig.
    pub fn divrem(&self, d: &Nat) -> (Nat, Nat) {
        assert!(!d.is_zero(), "división entre cero");
        if self.cmp_nat(d) == Ordering::Less {
            return (Nat::zero(), self.clone());
        }
        if d.0.len() == 1 {
            let (q, r) = self.divrem_small(d.0[0]);
            return (q, Nat::from_u128(r as u128));
        }
        let (m, n) = (self.0.len(), d.0.len());
        let mut q = vec![0u32; m - n + 1];
        let mut r = vec![0u32; n];
        let mut w = vec![0u32; m + n + 1];
        // SAFETY: m ≥ n ≥ 2, limb alto de d ≠ 0 (Nat recortado); tamaños según el contrato
        unsafe {
            zk_nat_divrem(
                self.0.as_ptr(),
                m,
                d.0.as_ptr(),
                n,
                q.as_mut_ptr(),
                r.as_mut_ptr(),
                w.as_mut_ptr(),
            );
        }
        (Nat(q).trim(), Nat(r).trim())
    }

    /// MCD binario (Stein): solo desplazamientos y restas.
    pub fn gcd(a: &Nat, b: &Nat) -> Nat {
        if a.is_zero() {
            return b.clone();
        }
        if b.is_zero() {
            return a.clone();
        }
        if a.is_one() || b.is_one() {
            return Nat::one();
        }
        // Si uno cabe en 64 bits: un resto lineal (rem_u64) y el kernel ASM `bf_gcd_u64`.
        // Sin esto, Stein con operandos de tamaños muy distintos da una vuelta por bit del
        // grande, cada una de coste lineal: cuadrático.
        for (small, big) in [(a, b), (b, a)] {
            if let Some(s) = small.to_u128().filter(|&s| s <= u64::MAX as u128) {
                let r = big.rem_u64(s as u64);
                return Nat::from_u128(crate::arch::gcd_u64(s as u64, r) as u128);
            }
        }
        let (mut u, mut v) = (a.0.clone(), b.0.clone());
        let tz = |x: &[u32]| -> u64 {
            let mut i = 0;
            while x[i] == 0 {
                i += 1;
            }
            i as u64 * 32 + x[i].trailing_zeros() as u64
        };
        let shift = tz(&u).min(tz(&v));
        let tu = tz(&u);
        shr_in_place(&mut u, tu);
        loop {
            let tv = tz(&v);
            shr_in_place(&mut v, tv);
            if cmp_slices(&u, &v) == Ordering::Greater {
                std::mem::swap(&mut u, &mut v);
            }
            sub_in_place(&mut v, &u);
            while v.last() == Some(&0) {
                v.pop();
            }
            if v.is_empty() {
                break;
            }
        }
        Nat(u).shl(shift)
    }

    /// Desplazamiento a la derecha (división entera entre 2^k, truncando).
    pub fn shr(&self, k: u64) -> Nat {
        let mut v = self.0.clone();
        shr_in_place(&mut v, k);
        Nat(v)
    }

    pub fn shl(&self, k: u64) -> Nat {
        if self.is_zero() {
            return Nat::zero();
        }
        let (words, bits) = ((k / 32) as usize, (k % 32) as u32);
        let mut r = vec![0u32; words];
        if bits == 0 {
            r.extend_from_slice(&self.0);
        } else {
            let mut carry = 0u32;
            for &x in &self.0 {
                r.push((x << bits) | carry);
                carry = x >> (32 - bits);
            }
            r.push(carry);
        }
        Nat(r).trim()
    }
}

fn cmp_slices(a: &[u32], b: &[u32]) -> Ordering {
    let la = a.iter().rposition(|&x| x != 0).map_or(0, |i| i + 1);
    let lb = b.iter().rposition(|&x| x != 0).map_or(0, |i| i + 1);
    la.cmp(&lb)
        .then_with(|| a[..la].iter().rev().cmp(b[..lb].iter().rev()))
}

/// `a −= b` (requiere a ≥ b).
fn sub_in_place(a: &mut [u32], b: &[u32]) {
    let mut borrow = 0i64;
    for (i, x) in a.iter_mut().enumerate() {
        let t = *x as i64 - *b.get(i).unwrap_or(&0) as i64 - borrow;
        if t < 0 {
            *x = (t + (1i64 << 32)) as u32;
            borrow = 1;
        } else {
            *x = t as u32;
            borrow = 0;
        }
    }
    debug_assert_eq!(borrow, 0);
}

fn shr_in_place(a: &mut Vec<u32>, k: u64) {
    let (words, bits) = ((k / 32) as usize, (k % 32) as u32);
    a.drain(..words.min(a.len()));
    if bits > 0 {
        for i in 0..a.len() {
            let hi = if i + 1 < a.len() {
                a[i + 1] << (32 - bits)
            } else {
                0
            };
            a[i] = (a[i] >> bits) | hi;
        }
    }
    while a.last() == Some(&0) {
        a.pop();
    }
}

impl fmt::Display for Nat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_zero() {
            return f.write_str("0");
        }
        let mut parts = Vec::new();
        let mut x = self.clone();
        while !x.is_zero() {
            let (q, r) = x.divrem_small(1_000_000_000);
            parts.push(r);
            x = q;
        }
        write!(f, "{}", parts.pop().unwrap())?;
        for p in parts.iter().rev() {
            write!(f, "{p:09}")?;
        }
        Ok(())
    }
}

// ---- enteros -------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq, Hash, Default)]
pub struct Int {
    neg: bool,
    mag: Nat,
}

impl Int {
    pub fn zero() -> Int {
        Int::default()
    }
    pub fn from_i128(x: i128) -> Int {
        Int {
            neg: x < 0,
            mag: Nat::from_u128(x.unsigned_abs()),
        }
    }
    pub fn from_nat(mag: Nat) -> Int {
        Int { neg: false, mag }
    }
    pub fn is_negative(&self) -> bool {
        self.neg
    }
    pub fn is_odd(&self) -> bool {
        self.mag.rem_u64(2) == 1
    }
    /// Lee un entero en decimal, con `-` opcional.
    pub fn from_decimal(s: &str) -> Option<Int> {
        match s.strip_prefix('-') {
            Some(rest) => Some(Int::make(true, Nat::from_decimal(rest)?)),
            None => Some(Int::from_nat(Nat::from_decimal(s)?)),
        }
    }
    fn make(neg: bool, mag: Nat) -> Int {
        Int {
            neg: neg && !mag.is_zero(),
            mag,
        }
    }
    pub fn is_zero(&self) -> bool {
        self.mag.is_zero()
    }
    pub fn is_neg(&self) -> bool {
        self.neg
    }
    pub fn mag(&self) -> &Nat {
        &self.mag
    }
    pub fn to_i128(&self) -> Option<i128> {
        let m = self.mag.to_u128()?;
        if self.neg {
            if m <= i128::MAX as u128 + 1 {
                Some((m as i128).wrapping_neg())
            } else {
                None
            }
        } else {
            i128::try_from(m).ok()
        }
    }
    pub fn neg(&self) -> Int {
        Int::make(!self.neg, self.mag.clone())
    }
    pub fn add(&self, o: &Int) -> Int {
        if self.neg == o.neg {
            return Int::make(self.neg, self.mag.add(&o.mag));
        }
        match self.mag.cmp_nat(&o.mag) {
            Ordering::Less => Int::make(o.neg, o.mag.sub(&self.mag)),
            _ => Int::make(self.neg, self.mag.sub(&o.mag)),
        }
    }
    pub fn sub(&self, o: &Int) -> Int {
        self.add(&o.neg())
    }
    pub fn mul(&self, o: &Int) -> Int {
        Int::make(self.neg != o.neg, self.mag.mul(&o.mag))
    }
}

impl fmt::Display for Int {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.neg {
            f.write_str("-")?;
        }
        write!(f, "{}", self.mag)
    }
}

// ---- racionales ---------------------------------------------------------------------------

/// Racional `n/d` reducido con `d > 0`. La igualdad estructural es igualdad matemática.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BigQ {
    n: Int,
    d: Nat,
}

impl BigQ {
    pub fn zero() -> BigQ {
        BigQ {
            n: Int::zero(),
            d: Nat::one(),
        }
    }
    pub fn one() -> BigQ {
        BigQ::int(Int::from_i128(1))
    }
    pub fn int(n: Int) -> BigQ {
        BigQ { n, d: Nat::one() }
    }
    pub fn from_i128(x: i128) -> BigQ {
        BigQ::int(Int::from_i128(x))
    }
    pub fn from_nat(n: Nat) -> BigQ {
        BigQ::int(Int::from_nat(n))
    }
    pub fn from_q(q: Q) -> BigQ {
        BigQ::new(Int::from_i128(q.num()), Nat::from_u128(q.den() as u128)).expect("den > 0")
    }
    pub fn new(n: Int, d: Nat) -> Result<BigQ, Error> {
        if d.is_zero() {
            return Err(Error::DivZero);
        }
        if d.is_one() || n.is_zero() {
            return Ok(BigQ {
                d: if n.is_zero() { Nat::one() } else { d },
                n,
            });
        }
        let g = Nat::gcd(&n.mag, &d);
        if g.is_one() {
            return Ok(BigQ { n, d });
        }
        let nm = n.mag.divrem(&g).0;
        Ok(BigQ {
            n: Int::make(n.neg, nm),
            d: d.divrem(&g).0,
        })
    }
    pub fn num(&self) -> &Int {
        &self.n
    }
    pub fn den(&self) -> &Nat {
        &self.d
    }
    /// `Some(false)` si vale 1, `Some(true)` si vale −1; `None` en otro caso.
    pub fn unit_sign(&self) -> Option<bool> {
        (self.is_int() && self.n.mag.is_one()).then_some(self.n.neg)
    }
    pub fn is_int(&self) -> bool {
        self.d.is_one()
    }
    pub fn is_zero(&self) -> bool {
        self.n.is_zero()
    }
    pub fn to_i128(&self) -> Option<i128> {
        if self.is_int() {
            self.n.to_i128()
        } else {
            None
        }
    }
    /// Tamaño aproximado en bits (numerador + denominador).
    pub fn bits(&self) -> u64 {
        self.n.mag.bits() + self.d.bits()
    }
    pub fn neg(&self) -> BigQ {
        BigQ {
            n: self.n.neg(),
            d: self.d.clone(),
        }
    }
    pub fn add(&self, o: &BigQ) -> BigQ {
        if self.is_int() && o.is_int() {
            return BigQ::int(self.n.add(&o.n));
        }
        let n = self
            .n
            .mul(&Int::make(false, o.d.clone()))
            .add(&o.n.mul(&Int::make(false, self.d.clone())));
        BigQ::new(n, self.d.mul(&o.d)).expect("den > 0")
    }
    pub fn sub(&self, o: &BigQ) -> BigQ {
        self.add(&o.neg())
    }
    pub fn mul(&self, o: &BigQ) -> BigQ {
        if self.is_int() && o.is_int() {
            return BigQ::int(self.n.mul(&o.n));
        }
        // Reducción cruzada: (a/b)(c/d) = (a/g₁ · c/g₂) / (b/g₂ · d/g₁) con g₁ = mcd(a, d),
        // g₂ = mcd(c, b). Como a/b y c/d ya están reducidos, el resultado también lo está, y
        // los MCD son de los factores (más pequeños), no del producto.
        let g1 = Nat::gcd(&self.n.mag, &o.d);
        let g2 = Nat::gcd(&o.n.mag, &self.d);
        let div = |x: &Nat, g: &Nat| if g.is_one() { x.clone() } else { x.divrem(g).0 };
        let n = div(&self.n.mag, &g1).mul(&div(&o.n.mag, &g2));
        let d = div(&self.d, &g2).mul(&div(&o.d, &g1));
        if n.is_zero() {
            return BigQ::zero();
        }
        BigQ {
            n: Int::make(self.n.neg != o.n.neg, n),
            d,
        }
    }
    pub fn recip(&self) -> Result<BigQ, Error> {
        if self.n.is_zero() {
            return Err(Error::DivZero);
        }
        Ok(BigQ {
            n: Int::make(self.n.neg, self.d.clone()),
            d: self.n.mag.clone(),
        })
    }
    pub fn div(&self, o: &BigQ) -> Result<BigQ, Error> {
        Ok(self.mul(&o.recip()?))
    }
    /// Potencia entera; `0^0 = 1`, `0^k` con k < 0 es división entre cero.
    /// Devuelve `Overflow` si el resultado superaría `max_bits`.
    pub fn pow(&self, e: i128, max_bits: u64) -> Result<BigQ, Error> {
        if e < 0 {
            return self
                .recip()?
                .pow(e.checked_neg().ok_or(Error::Overflow)?, max_bits);
        }
        if e == 0 {
            return Ok(BigQ::one());
        }
        if self.is_zero() {
            return Ok(BigQ::zero());
        }
        let unit = self.is_int() && self.n.mag.is_one();
        if unit {
            return Ok(if self.n.neg && e % 2 == 1 {
                self.clone()
            } else {
                BigQ::one()
            });
        }
        if (self.bits().saturating_sub(1) as u128).saturating_mul(e as u128) > max_bits as u128 {
            return Err(Error::Overflow);
        }
        // (n/d)ᵉ = nᵉ/dᵉ, ya reducido: mcd(n, d) = 1 ⇒ mcd(nᵉ, dᵉ) = 1. Sin ningún MCD.
        let e = e as u128;
        Ok(BigQ {
            n: Int::make(self.n.neg && e % 2 == 1, self.n.mag.pow(e)),
            d: self.d.pow(e),
        })
    }
}

impl fmt::Display for BigQ {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_int() {
            write!(f, "{}", self.n)
        } else {
            write!(f, "{}/{}", self.n, self.d)
        }
    }
}

impl crate::checkpoint::Bin for Nat {
    fn put(&self, w: &mut Vec<u8>) {
        self.0.put(w);
    }
    fn get(r: &mut crate::checkpoint::Reader) -> Option<Self> {
        Some(Nat(Vec::<u32>::get(r)?).trim())
    }
}

impl crate::checkpoint::Bin for Int {
    fn put(&self, w: &mut Vec<u8>) {
        self.neg.put(w);
        self.mag.put(w);
    }
    fn get(r: &mut crate::checkpoint::Reader) -> Option<Self> {
        let neg = bool::get(r)?;
        Some(Int::make(neg, Nat::get(r)?))
    }
}
