// SPDX-License-Identifier: GPL-3.0-or-later
//! Low-level kernels by architecture.
//!
//! On x86-64 our own assembly is used: `mulmod61` is inlined in Rust (`asm!`, so it fits into
//! the loops with no call cost) and the rest lives in `kernels/asm/*.S`, assembled by rustc with
//! `global_asm!`. On other architectures the portable references of this module are used; they
//! are also what the ASM is checked against.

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

/// Portable reference of the GCD (Stein's binary algorithm).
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

/// Name of the active kernels, for the reports.
pub const KERNEL: &str = if cfg!(target_arch = "x86_64") {
    "x86-64 ASM (mulmod61: mul + shrd + cmov; gcd: Stein with bsf + cmov)"
} else {
    "portable reference (u128)"
};
