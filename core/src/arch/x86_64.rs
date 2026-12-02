// SPDX-License-Identifier: GPL-3.0-or-later
//! Ensamblador x86-64: multiplicación módulo p = 2⁶¹ − 1.
//!
//! Para a, b < p el producto cabe en 122 bits: `rdx:rax = a·b`.
//! Como 2⁶¹ ≡ 1 (mod p), el producto se reduce sumando sus dos mitades de 61 bits:
//!
//! ```text
//! lo  = (a·b) & p                 61 bits bajos
//! hi  = (a·b) >> 61               < 2⁶¹, porque a·b < 2¹²²
//! s   = lo + hi                   < 2p
//! res = s ≥ p ? s − p : s         una sola resta condicional, sin saltos (cmov)
//! ```

use core::arch::{asm, global_asm};

use crate::modp::P;

// Kernels en archivo aparte (`kernels/asm/bf_x86_64.S`), ensamblados por rustc.
global_asm!(include_str!("../../../kernels/asm/bf_x86_64.S"));

unsafe extern "sysv64" {
    fn bf_gcd_u64(a: u64, b: u64) -> u64;
}

/// MCD de dos `u64` (kernel ASM `bf_gcd_u64`, algoritmo binario de Stein).
#[inline]
pub fn gcd_u64(a: u64, b: u64) -> u64 {
    // SAFETY: función pura sobre registros, con la convención System V declarada.
    unsafe { bf_gcd_u64(a, b) }
}

/// (a·b) mod (2⁶¹ − 1). Requiere a, b < p.
#[inline(always)]
pub fn mulmod61(a: u64, b: u64) -> u64 {
    debug_assert!(a < P && b < P);
    let r: u64;
    // SAFETY: solo usa registros; no toca memoria ni pila. Los registros de salida
    // (`t`, rdx) se declaran como `out`, así que no comparten registro con las entradas.
    unsafe {
        asm!(
            "mul {b}",             // rdx:rax = a·b
            "mov {t}, rax",
            "and {t}, {p}",        // t = lo
            "shrd rax, rdx, 61",   // rax = hi
            "add rax, {t}",        // rax = s = lo + hi
            "mov {t}, rax",
            "sub {t}, {p}",        // t = s − p   (CF = 1 si s < p)
            "cmovae rax, {t}",     // si s ≥ p → s − p
            b = in(reg) b,
            p = in(reg) P,
            t = out(reg) _,
            inout("rax") a => r,
            out("rdx") _,
            options(pure, nomem, nostack),
        );
    }
    r
}
