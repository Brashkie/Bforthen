// SPDX-License-Identifier: GPL-3.0-or-later
//! Aritmética en el cuerpo finito 𝔽ₚ con p = 2⁶¹ − 1 (primo de Mersenne).
//!
//! La multiplicación usa el kernel ASM de [`crate::arch`]. [`mulmod_ref`] es la
//! referencia portable con la que se comprueba.

use crate::rational::Q;

/// p = 2⁶¹ − 1.
pub const P: u64 = (1 << 61) - 1;

/// Referencia portable: (a·b) mod p con aritmética de 128 bits.
pub fn mulmod_ref(a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % P as u128) as u64
}

/// (a·b) mod p, para a, b < p. Kernel ASM en x86-64.
#[inline(always)]
pub fn mul(a: u64, b: u64) -> u64 {
    crate::arch::mulmod61(a, b)
}

#[inline(always)]
pub fn add(a: u64, b: u64) -> u64 {
    let s = a + b; // a, b < 2⁶¹: no se desborda
    if s >= P { s - P } else { s }
}

#[inline(always)]
pub fn sub(a: u64, b: u64) -> u64 {
    if a >= b { a - b } else { a + P - b }
}

#[inline(always)]
pub fn neg(a: u64) -> u64 {
    if a == 0 { 0 } else { P - a }
}

/// bᵉ mod p con exponente natural.
pub fn pow(mut b: u64, mut e: u128) -> u64 {
    let mut acc = 1;
    while e > 0 {
        if e & 1 == 1 {
            acc = mul(acc, b);
        }
        b = mul(b, b);
        e >>= 1;
    }
    acc
}

/// Inverso multiplicativo (pequeño teorema de Fermat). `None` si a = 0.
pub fn inv(a: u64) -> Option<u64> {
    (a != 0).then(|| pow(a, (P - 2) as u128))
}

/// Residuo de un entero cualquiera.
pub fn from_i128(x: i128) -> u64 {
    x.rem_euclid(P as i128) as u64
}

/// Residuo de un racional. `None` si el denominador es múltiplo de p.
pub fn from_q(q: Q) -> Option<u64> {
    let n = from_i128(q.num());
    inv(from_i128(q.den())).map(|di| mul(n, di))
}

/// F(k) mod p para cualquier entero k (duplicación rápida; F(−k) = (−1)^(k+1) F(k)).
pub fn fib(k: i128) -> u64 {
    let m = k.unsigned_abs();
    // (F(j), F(j+1)) recorriendo los bits de m de mayor a menor.
    let (mut f0, mut f1) = (0u64, 1u64);
    for bit in (0..128 - m.leading_zeros()).rev() {
        // F(2j) = F(j)·(2F(j+1) − F(j));  F(2j+1) = F(j)² + F(j+1)²
        let t = sub(add(f1, f1), f0);
        let a = mul(f0, t);
        let b = add(mul(f0, f0), mul(f1, f1));
        if (m >> bit) & 1 == 1 {
            f0 = b;
            f1 = add(a, b);
        } else {
            f0 = a;
            f1 = b;
        }
    }
    if k < 0 && m.is_multiple_of(2) {
        neg(f0)
    } else {
        f0
    }
}
