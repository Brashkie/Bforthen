// SPDX-License-Identifier: GPL-3.0-or-later
//! x86-64 assembly: multiplication modulo p = 2⁶¹ − 1, and the binding to `kernels/asm`.
//!
//! For a, b < p the product fits in 122 bits: `rdx:rax = a·b`.
//! Since 2⁶¹ ≡ 1 (mod p), the product is reduced by adding its two 61-bit halves:
//!
//! ```text
//! lo  = (a·b) & p                 low 61 bits
//! hi  = (a·b) >> 61               < 2⁶¹, because a·b < 2¹²²
//! s   = lo + hi                   < 2p
//! res = s ≥ p ? s − p : s         a single conditional subtraction, no branches (cmov)
//! ```

use core::arch::{asm, global_asm};

use crate::modp::P;

// Kernels in a separate file (`kernels/asm/bf_x86_64.S`), assembled by rustc.
global_asm!(include_str!("../../../kernels/asm/bf_x86_64.S"));

unsafe extern "sysv64" {
    fn bf_gcd_u64(a: u64, b: u64) -> u64;
}

/// GCD of two `u64` (ASM kernel `bf_gcd_u64`, Stein's binary algorithm).
#[inline]
pub fn gcd_u64(a: u64, b: u64) -> u64 {
    // SAFETY: a pure function on registers, with the declared System V convention.
    unsafe { bf_gcd_u64(a, b) }
}

/// (a·b) mod (2⁶¹ − 1). Requires a, b < p.
#[inline(always)]
pub fn mulmod61(a: u64, b: u64) -> u64 {
    debug_assert!(a < P && b < P);
    let r: u64;
    // SAFETY: it only uses registers; it touches neither memory nor the stack. The output
    // registers (`t`, rdx) are declared `out`, so they do not share a register with the inputs.
    unsafe {
        asm!(
            "mul {b}",             // rdx:rax = a·b
            "mov {t}, rax",
            "and {t}, {p}",        // t = lo
            "shrd rax, rdx, 61",   // rax = hi
            "add rax, {t}",        // rax = s = lo + hi
            "mov {t}, rax",
            "sub {t}, {p}",        // t = s − p   (CF = 1 if s < p)
            "cmovae rax, {t}",     // if s ≥ p → s − p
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
