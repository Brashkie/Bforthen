// SPDX-License-Identifier: GPL-3.0-or-later
//! Kernel Zig de enteros grandes (`kernels/zig/bignum.zig`): el producto (limbs u64, Karatsuba)
//! se compara con el escolar de Rust, y la división de Knuth se comprueba con q·d + r = u, r < d.

use bforthen::bigint::Nat;
use bforthen::rng::Rng;

/// Natural con los limbs u32 dados (little endian).
fn from_limbs(l: &[u32]) -> Nat {
    l.iter()
        .rev()
        .fold(Nat::zero(), |acc, &x| acc.shl(32).add(&Nat::from_u128(x as u128)))
}

/// Limbs aleatorios con valores extremos frecuentes (todo unos, cero, bit alto).
fn limbs(r: &mut Rng, n: usize) -> Vec<u32> {
    let mut v: Vec<u32> = (0..n)
        .map(|_| match r.below(6) {
            0 => u32::MAX,
            1 => 0,
            2 => 0x8000_0000,
            _ => r.next_u64() as u32,
        })
        .collect();
    if let Some(top) = v.last_mut()
        && *top == 0
    {
        *top = 1;
    }
    v
}

#[test]
fn producto_zig_igual_al_escolar() {
    let mut r = Rng::new(22);
    let sizes = [1, 2, 7, 8, 9, 15, 16, 17, 47, 48, 49, 50, 97, 200, 333, 512, 700];
    for &na in &sizes {
        for &nb in &sizes {
            let a = from_limbs(&limbs(&mut r, na));
            let b = from_limbs(&limbs(&mut r, nb));
            assert_eq!(a.mul(&b), a.mul_school(&b), "na = {na}, nb = {nb}");
        }
    }
    // todo unos: el peor caso de acarreos
    for n in [8, 24, 48, 49, 96, 300, 1024] {
        let a = from_limbs(&vec![u32::MAX; n]);
        assert_eq!(a.mul(&a), a.mul_school(&a), "unos, n = {n}");
    }
    // (2^k − 1)² = 2^2k − 2^(k+1) + 1
    for k in [256u64, 1000, 4096, 16384, 50000] {
        let m = Nat::one().shl(k).sub(&Nat::one());
        let esperado = Nat::one()
            .shl(2 * k)
            .sub(&Nat::one().shl(k + 1))
            .add(&Nat::one());
        assert_eq!(m.mul(&m), esperado, "k = {k}");
    }
}

/// Tercera vía de A198683 en Fortran complex(16): coincide con OEIS hasta n = 11 sin dudosos y
/// con las clases bien separadas (la tolerancia es 1e-24).
#[test]
fn a198683_en_fortran_hasta_11() {
    let Some((t, gap, dudosos)) = bforthen::fortran::torres(11) else {
        eprintln!("sin gfortran: se omite la tercera vía");
        return;
    };
    assert_eq!(t, [1, 1, 2, 3, 7, 15, 34, 77, 187, 462, 1152]);
    assert_eq!(dudosos, 0);
    assert!(gap > 1e-20, "separación mínima {gap}");
}

#[test]
fn division_knuth_cumple_la_identidad() {
    let mut r = Rng::new(2022);
    let check = |u: &Nat, d: &Nat| {
        let (q, rem) = u.divrem(d);
        assert_eq!(q.mul(d).add(&rem), *u, "u = q·d + r");
        assert_eq!(rem.cmp_nat(d), std::cmp::Ordering::Less, "r < d");
    };
    for _ in 0..3000 {
        let nd = 2 + r.below(40) as usize;
        let nu = nd + r.below(60) as usize;
        let u = from_limbs(&limbs(&mut r, nu));
        let d = from_limbs(&limbs(&mut r, nd));
        check(&u, &d);
    }
    // casos frontera de la corrección de q̂ (divisor normalizado, dividendos de todo unos)
    let d = from_limbs(&[0, 0x8000_0000]);
    check(&from_limbs(&[u32::MAX, u32::MAX, u32::MAX, 0x7FFF_FFFF]), &d);
    let d = from_limbs(&[u32::MAX, u32::MAX]);
    check(&from_limbs(&[u32::MAX; 6]), &d);
    let d = from_limbs(&[1, 0, 0x8000_0000]);
    check(&from_limbs(&[0, 0, 0x8000_0000, 0x7FFF_FFFF]), &d);
    let d = from_limbs(&[3, 0, 0x8000_0000]);
    check(&from_limbs(&[0, 0, 0x8000_0000]), &d);
    // grandes: 2^30000 entre un primo de Mersenne
    let p = Nat::one().shl(607).sub(&Nat::one());
    let (_, rem) = Nat::one().shl(30000).divrem(&p);
    assert_eq!(rem, Nat::one().shl(30000 % 607));
}
