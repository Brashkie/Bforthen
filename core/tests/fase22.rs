// SPDX-License-Identifier: GPL-3.0-or-later
//! Kernel Zig de enteros grandes (`kernels/zig/bignum.zig`): el producto (limbs u64, Karatsuba)
//! se compara con el escolar de Rust, y la división de Knuth se comprueba con q·d + r = u, r < d.

use bforthen::bigint::Nat;
use bforthen::rng::Rng;

/// Natural con los limbs u32 dados (little endian).
fn from_limbs(l: &[u32]) -> Nat {
    l.iter().rev().fold(Nat::zero(), |acc, &x| {
        acc.shl(32).add(&Nat::from_u128(x as u128))
    })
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
    let sizes = [
        1, 2, 7, 8, 9, 15, 16, 17, 47, 48, 49, 50, 97, 200, 333, 512, 700,
    ];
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
    check(
        &from_limbs(&[u32::MAX, u32::MAX, u32::MAX, 0x7FFF_FFFF]),
        &d,
    );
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

/// Bolas a gran precisión: π y ln 2 por la serie con divisiones entre m², y exp/sen/cos con la
/// reducción adaptativa (s ≈ √wp por encima de 4096 bits) deben contener los valores de baja
/// precisión (ruta de siempre) y quedar estrechas.
#[test]
fn bolas_a_gran_precision_contienen_las_de_siempre() {
    use bforthen::bola::Real;
    let lo = 1024;
    let hi = 20000;
    let overlap = |a: &Real, b: &Real| a.sub(b, hi).contains_zero();
    let (pl, ph) = (Real::pi(lo), Real::pi(hi));
    assert!(overlap(&pl, &ph));
    assert!(ph.rad().top() < -(hi as i64) + 8);
    assert!(overlap(&Real::ln2(lo), &Real::ln2(hi)));
    // contra caminos independientes: π = 4·atan(1) (serie genérica) y ln 2 = ln(3/2) + ln(4/3)
    // (ln con exponente binario 0, sin usar la constante ln 2)
    let one = Real::from_i64(1);
    assert!(overlap(&ph, &one.atan(hi).unwrap().mul_pow2(2)));
    let q = |a: i64, b: i64| Real::from_i64(a).div(&Real::from_i64(b), hi).unwrap();
    let l2 = q(3, 2).ln(hi).unwrap().add(&q(4, 3).ln(hi).unwrap(), hi);
    assert!(overlap(&Real::ln2(hi), &l2));
    // argumento grande, como en A198683 (e^349750 ≈ 2^504588)
    for x in [Real::from_i64(3), Real::from_i64(349_750)] {
        let (el, eh) = (x.exp(lo).unwrap(), x.exp(hi).unwrap());
        assert!(overlap(&el, &eh));
        let (sl, cl) = x.sin_cos(lo).unwrap();
        let (sh, ch) = x.sin_cos(hi).unwrap();
        assert!(overlap(&sl, &sh) && overlap(&cl, &ch));
        // sen² + cos² = 1 y radio estrecho
        let one = sh
            .mul(&sh, hi)
            .add(&ch.mul(&ch, hi), hi)
            .sub(&Real::from_i64(1), hi);
        assert!(one.contains_zero());
        assert!(sh.rad().top() < -(hi as i64) + 64);
    }
    // división: cociente con la precisión pedida y q·d dentro de la bola del dividendo
    let a = Real::from_i64(1).div(&Real::from_i64(3), hi).unwrap();
    let q = a.div(&ph, hi).unwrap();
    assert!(overlap(&q.mul(&ph, hi), &a));
    assert!(q.rad().top() < -(hi as i64) + 8);
}

/// Producto por NTT (`kernels/zig/ntt.zig`) contra Karatsuba y contra identidades exactas. Se
/// fuerzan los dos algoritmos para cubrir longitudes 2^k y 3·2^k, operandos desequilibrados y
/// el caso a·a (una transformada menos).
#[test]
fn producto_ntt_igual_a_karatsuba() {
    use bforthen::bigint::Alg::{Auto, Karatsuba, Ntt};
    let mut r = Rng::new(2218);
    for na in [1, 2, 3, 5, 8, 11, 31, 64, 100, 257, 1000, 3001] {
        for nb in [1, 2, 4, 7, 16, 33, 96, 500, 2048, 5000] {
            let a = from_limbs(&limbs(&mut r, na));
            let b = from_limbs(&limbs(&mut r, nb));
            let k = a.mul_zig(&b, Karatsuba);
            assert_eq!(a.mul_zig(&b, Ntt), k, "na = {na}, nb = {nb}");
            assert_eq!(a.mul_zig(&b, Auto), k, "auto, na = {na}, nb = {nb}");
        }
        let a = from_limbs(&limbs(&mut r, na));
        assert_eq!(
            a.mul_zig(&a, Ntt),
            a.mul_zig(&a, Karatsuba),
            "a², na = {na}"
        );
        assert_eq!(
            a.mul_zig(&a, Ntt),
            a.mul_zig(&a.clone(), Ntt),
            "a², na = {na}"
        );
    }
    // (2^k − 1)² con todo unos: coeficientes máximos. 2^20·24 bits obliga a dígitos más cortos.
    for k in [1000u64, 65_536, 700_001, 1_572_864, 1_572_865, 6_500_000] {
        let m = Nat::one().shl(k).sub(&Nat::one());
        let esperado = Nat::one()
            .shl(2 * k)
            .sub(&Nat::one().shl(k + 1))
            .add(&Nat::one());
        assert_eq!(m.mul_zig(&m, Ntt), esperado, "k = {k}");
        assert_eq!(
            m.mul_zig(&m.clone(), Ntt),
            esperado,
            "k = {k}, dos transformadas"
        );
    }
}

/// El bucle ASM del producto escolar (`bf_addmul_1`, BMI2 + ADX) da lo mismo que el de Zig y que el
/// escolar de Rust; también con todo unos (acarreos máximos en las dos cadenas) y longitudes que no
/// son múltiplo de 4 (el resto del bucle desenrollado).
#[test]
fn producto_asm_igual_al_zig() {
    use bforthen::bigint::{Alg, usar_asm};
    let mut r = Rng::new(2223);
    for na in [1, 2, 3, 4, 5, 7, 8, 9, 47, 48, 49, 50, 97, 333] {
        for nb in [1, 3, 4, 6, 48, 51, 200] {
            let a = from_limbs(&limbs(&mut r, na));
            let b = from_limbs(&limbs(&mut r, nb));
            usar_asm(true);
            let x = a.mul_zig(&b, Alg::Karatsuba);
            usar_asm(false);
            let y = a.mul_zig(&b, Alg::Karatsuba);
            usar_asm(true);
            assert_eq!(x, y, "na = {na}, nb = {nb}");
            assert_eq!(x, a.mul_school(&b), "na = {na}, nb = {nb}");
        }
    }
    for n in [1u64, 5, 31, 32, 33, 100, 1000] {
        let u = Nat::one().shl(64 * n).sub(&Nat::one());
        let esperado = Nat::one()
            .shl(128 * n)
            .sub(&Nat::one().shl(64 * n + 1))
            .add(&Nat::one());
        assert_eq!(u.mul_zig(&u, Alg::Karatsuba), esperado, "unos, n = {n}");
    }
}
