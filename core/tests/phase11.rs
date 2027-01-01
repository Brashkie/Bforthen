// SPDX-License-Identifier: GPL-3.0-or-later
//! Optimización: kernels de `kernels/asm/` y caminos rápidos de la aritmética exacta.
//!
//! Cada atajo se compara con la definición directa (más lenta) que sustituye.

use bforthen::bigint::{BigQ, Int, Nat};
use bforthen::expr::Arena;
use bforthen::parse::parse;
use bforthen::rational::Q;
use bforthen::rng::Rng;
use bforthen::{arch, eval, exact, selftest_asm};

#[test]
fn gcd_asm_igual_a_euclides() {
    let r = selftest_asm::check(300_000, 11);
    assert_eq!(r.mismatches, 0, "{:?}", r.failures);
    for (a, b) in [
        (0, 0),
        (0, 7),
        (7, 0),
        (1, u64::MAX),
        (u64::MAX, u64::MAX),
        (1 << 63, 1 << 62),
        (48, 18),
        (u64::MAX - 1, (u64::MAX - 1) / 2),
    ] {
        assert_eq!(
            arch::gcd_u64(a, b),
            selftest_asm::gcd_euclid(a, b),
            "gcd({a}, {b})"
        );
    }
}

/// Racional aleatorio pequeño o grande (hasta ~300 bits), ya reducido.
fn rand_q(rng: &mut Rng) -> BigQ {
    let nat = |rng: &mut Rng, words: u64| {
        let mut n = Nat::zero();
        for _ in 0..words {
            n = n
                .mul(&Nat::from_u128(1 << 64))
                .add(&Nat::from_u128(rng.next_u64() as u128));
        }
        n
    };
    let (wn, wd) = (rng.below(5) + 1, rng.below(5));
    let n = nat(rng, wn);
    let d = if wd == 0 {
        Nat::one()
    } else {
        nat(rng, wd).add(&Nat::one())
    };
    let neg = rng.below(2) == 1;
    let n = if neg {
        Int::from_nat(n).neg()
    } else {
        Int::from_nat(n)
    };
    BigQ::new(n, d).unwrap()
}

#[test]
fn producto_con_reduccion_cruzada() {
    let mut rng = Rng::new(5);
    for _ in 0..400 {
        let (x, y) = (rand_q(&mut rng), rand_q(&mut rng));
        // definición: producto de numeradores y denominadores, y reducción completa
        let want = BigQ::new(x.num().mul(y.num()), x.den().mul(y.den())).unwrap();
        assert_eq!(x.mul(&y), want);
        // con factores comunes forzados
        let z = x.mul(&y.recip().unwrap_or_else(|_| BigQ::one()));
        let want = BigQ::new(z.num().mul(y.num()), z.den().mul(y.den())).unwrap();
        assert_eq!(z.mul(&y), want);
    }
}

#[test]
fn potencia_sin_mcd() {
    let mut rng = Rng::new(9);
    for _ in 0..150 {
        let x = rand_q(&mut rng);
        let e = rng.range(-6, 6) as i128;
        let Ok(got) = x.pow(e, 1 << 20) else {
            assert!(x.is_zero() && e < 0);
            continue;
        };
        // definición: productos sucesivos de racionales (con reducción en cada paso)
        let base = if e < 0 { x.recip().unwrap() } else { x.clone() };
        let mut want = BigQ::one();
        for _ in 0..e.unsigned_abs() {
            want = BigQ::new(want.num().mul(base.num()), want.den().mul(base.den())).unwrap();
        }
        assert_eq!(got, want, "({x})^{e}");
    }
}

#[test]
fn fibonacci_por_duplicacion() {
    let (mut f0, mut f1) = (Nat::zero(), Nat::one());
    for m in 0..=1500u128 {
        assert_eq!(Nat::fib(m), f0, "F({m})");
        let f2 = f0.add(&f1);
        f0 = f1;
        f1 = f2;
    }
}

#[test]
fn mcd_de_naturales_con_atajos() {
    let mut rng = Rng::new(21);
    for _ in 0..300 {
        let g = Nat::from_u128(rng.next_u64() as u128 | 1);
        let mut big = Nat::from_u128(rng.next_u64() as u128);
        for _ in 0..rng.below(6) {
            big = big.mul(&Nat::from_u128(rng.next_u64() as u128 | 1));
        }
        let big = big.mul(&g);
        let small = Nat::from_u128(rng.below(1 << 40) as u128 + 1).mul(&g);
        // atajo (uno cabe en 64 bits) contra Stein general: mismo resultado
        let h = Nat::gcd(&small, &big);
        assert_eq!(h, Nat::gcd(&big, &small));
        assert!(small.divrem(&h).1.is_zero() && big.divrem(&h).1.is_zero());
        assert!(h.divrem(&g).1.is_zero());
        // los cofactores son coprimos
        let (a, b) = (small.divrem(&h).0, big.divrem(&h).0);
        assert!(Nat::gcd(&a, &b).is_one());
    }
}

#[test]
fn atajos_de_q_iguales_a_la_definicion() {
    let mut rng = Rng::new(3);
    for _ in 0..20_000 {
        let a = rng.range(-1_000_000, 1_000_000) as i128;
        let b = rng.range(-1_000_000, 1_000_000) as i128;
        let d = rng.range(1, 50) as i128;
        let (x, y) = (Q::int(a), Q::int(b));
        assert_eq!(x.add(y).unwrap(), Q::new(a + b, 1).unwrap());
        assert_eq!(x.mul(y).unwrap(), Q::new(a * b, 1).unwrap());
        let r = Q::new(a, d).unwrap();
        assert_eq!(r.add(y).unwrap(), Q::new(a + b * d, d).unwrap());
        assert_eq!(r.mul(y).unwrap(), Q::new(a * b, d).unwrap());
    }
    assert!(Q::int(i128::MAX).add(Q::ONE).is_err());
    assert!(Q::int(i128::MAX).mul(Q::int(2)).is_err());
}

/// El camino rápido de `exact::eval` (i128) da lo mismo que el evaluador `i128` cuando este
/// tiene valor, y sigue dando el valor exacto cuando el rápido se desborda.
#[test]
fn evaluacion_exacta_con_camino_rapido() {
    let cases = [
        ("sum(k, 0, n, k^3)", 30),
        ("fib(n)^2 - fib(n+1)*fib(n-1)", 40),
        ("n!/(n-1)!", 50),
        ("(1/fib(n))^n", 25),
        ("C(2*n, n)", 120),
        ("fib(n^3)", 12),
    ];
    for (src, upto) in cases {
        let mut a = Arena::new();
        let v = a.var_index("n").unwrap();
        let e = parse(&mut a, src).unwrap();
        let mut env = exact::ExactEnv::new(exact::Limits::default());
        let mut small = eval::Env::new();
        for n in 1..=upto {
            env.set(v, BigQ::from_i128(n));
            env.reset_steps();
            small.set(v, Q::int(n));
            small.reset_budget();
            let got = exact::eval(&a, e, &mut env).unwrap();
            if let Ok(q) = eval::eval(&a, e, &mut small) {
                assert_eq!(got, BigQ::from_q(q), "{src} en n = {n}");
            }
        }
    }
    // valores grandes: comparación con una fórmula cerrada en enteros grandes
    let mut a = Arena::new();
    let v = a.var_index("n").unwrap();
    let e = parse(&mut a, "2^(n*n) * 3^n").unwrap();
    let mut env = exact::ExactEnv::new(exact::Limits::default());
    env.set(v, BigQ::from_i128(20));
    let want = Nat::from_u128(2).pow(400).mul(&Nat::from_u128(3).pow(20));
    assert_eq!(exact::eval(&a, e, &mut env).unwrap(), BigQ::from_nat(want));
}
