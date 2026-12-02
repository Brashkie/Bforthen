// SPDX-License-Identifier: GPL-3.0-or-later
//! Kernels de bajo nivel por arquitectura.
//!
//! En x86-64 se usa ensamblador propio: `mulmod61` va incrustado en Rust (`asm!`, para que
//! se integre en los bucles sin coste de llamada) y el resto vive en `kernels/asm/*.S`,
//! ensamblado por rustc con `global_asm!`. En otras arquitecturas se usan las referencias
//! portables de este módulo, que son también contra las que se comprueba el ASM.

#[cfg(target_arch = "x86_64")]
mod x86_64;
#[cfg(target_arch = "x86_64")]
pub use x86_64::{gcd_u64, mulmod61};

#[cfg(not(target_arch = "x86_64"))]
#[inline(always)]
pub fn mulmod61(a: u64, b: u64) -> u64 {
    crate::modp::mulmod_ref(a, b)
}

#[cfg(not(target_arch = "x86_64"))]
#[inline(always)]
pub fn gcd_u64(a: u64, b: u64) -> u64 {
    gcd_u64_ref(a, b)
}

/// Referencia portable del MCD (algoritmo binario de Stein).
pub fn gcd_u64_ref(mut a: u64, mut b: u64) -> u64 {
    if a == 0 {
        return b;
    }
    if b == 0 {
        return a;
    }
    let k = (a | b).trailing_zeros();
    a >>= a.trailing_zeros();
    loop {
        b >>= b.trailing_zeros();
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        b -= a;
        if b == 0 {
            return a << k;
        }
    }
}

/// Nombre de los kernels activos, para los informes.
pub const KERNEL: &str = if cfg!(target_arch = "x86_64") {
    "ASM x86-64 (mulmod61: mul + shrd + cmov; gcd: Stein con bsf + cmov)"
} else {
    "referencia portable (u128)"
};
