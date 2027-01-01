// SPDX-License-Identifier: GPL-3.0-or-later
//! Pruebas de la fase 0.4: enteros grandes, evaluación exacta, demostración y minería.

use bforthen::bigint::{BigQ, Int, Nat};
use bforthen::eval::{self, Env};
use bforthen::exact::{self, ExactEnv, Limits};
use bforthen::expr::Arena;
use bforthen::mine;
use bforthen::parse::parse;
use bforthen::prove::{self, Verdict};
use bforthen::rational::Q;
use bforthen::rng::Rng;
use bforthen::testgen::random_expr;

// ---- enteros grandes ---------------------------------------------------------------------

#[test]
fn nat_coincide_con_u128() {
    let mut rng = Rng::new(1);
    for _ in 0..20_000 {
        let a = rng.next_u64() as u128 * (1 + rng.below(1 << 20) as u128);
        let b = (rng.next_u64() as u128 >> rng.below(60)) + 1;
        let (na, nb) = (Nat::from_u128(a), Nat::from_u128(b));
        assert_eq!(na.add(&nb).to_u128(), a.checked_add(b));
        if a >= b {
            assert_eq!(na.sub(&nb).to_u128(), Some(a - b));
        }
        let (q, r) = na.divrem(&nb);
        assert_eq!(
            (q.to_u128(), r.to_u128()),
            (Some(a / b), Some(a % b)),
            "{a} / {b}"
        );
        let g = Nat::gcd(&na, &nb).to_u128().unwrap();
        assert!(a.is_multiple_of(g) && b.is_multiple_of(g));
        assert_eq!(
            Nat::gcd(&Nat::from_u128(a / g), &Nat::from_u128(b / g)).to_u128(),
            Some(1)
        );
        let (x, y) = (rng.next_u64() as u128, rng.next_u64() as u128);
        assert_eq!(
            Nat::from_u128(x).mul(&Nat::from_u128(y)).to_u128(),
            Some(x * y)
        );
    }
}

#[test]
fn nat_numeros_grandes() {
    let two128 = Nat::from_u128(1).shl(128);
    assert_eq!(
        two128.to_string(),
        "340282366920938463463374607431768211456"
    );
    let mut f = Nat::one();
    for i in 2..=30 {
        f = f.mul_small(i);
    }
    assert_eq!(f.to_string(), "265252859812191058636308480000000");
    // (a·b)/b = a y (a·b) mod b = 0 con números de cientos de bits
    let mut rng = Rng::new(2);
    for _ in 0..200 {
        let a = (0..8).fold(Nat::one(), |acc, _| {
            acc.mul(&Nat::from_u128(rng.next_u64() as u128 | 1))
        });
        let b = (0..5).fold(Nat::one(), |acc, _| {
            acc.mul(&Nat::from_u128(rng.next_u64() as u128 | 1))
        });
        let (q, r) = a.mul(&b).divrem(&b);
        assert_eq!(q, a);
        assert!(r.is_zero());
    }
}

#[test]
fn racionales_grandes() {
    let third = BigQ::new(Int::from_i128(1), Nat::from_u128(3)).unwrap();
    assert_eq!(third.add(&third).add(&third), BigQ::one());
    assert_eq!(
        BigQ::from_i128(-6)
            .div(&BigQ::from_i128(4))
            .unwrap()
            .to_string(),
        "-3/2"
    );
    assert_eq!(BigQ::from_i128(2).pow(-3, 1000).unwrap().to_string(), "1/8");
    assert_eq!(
        BigQ::from_i128(2).pow(200, 1000).unwrap().to_string(),
        "1606938044258990275541962092341162602522202993782792835301376"
    );
}

// ---- evaluador exacto ------------------------------------------------------------------------

#[test]
fn exacto_coincide_con_eval_i128() {
    let mut rng = Rng::new(3);
    let mut compared = 0;
    for _ in 0..3_000 {
        let mut a = Arena::new();
        let n = a.var_index("n").unwrap();
        let e = random_expr(&mut a, &mut rng, n, 5);
        for nv in [0, 1, 2, 5, 7] {
            let mut env = Env::new();
            env.set(n, Q::int(nv));
            let mut xe = ExactEnv::new(Limits::default());
            xe.set(n, BigQ::from_i128(nv));
            match (eval::eval(&a, e, &mut env), exact::eval(&a, e, &mut xe)) {
                (Ok(q), Ok(b)) => {
                    assert_eq!(BigQ::from_q(q), b, "{} en n = {nv}", a.show(e));
                    compared += 1;
                }
                (Err(x), Err(y)) if x.is_math() && y.is_math() => {}
                (Err(x), _) if !x.is_math() => {} // i128 se desborda; el exacto no
                (r1, r2) => panic!("{} en n = {nv}: {r1:?} frente a {r2:?}", a.show(e)),
            }
        }
    }
    assert!(compared > 5_000);
}

// ---- demostración --------------------------------------------------------------------------

fn verdict(l: &str, r: &str) -> Verdict {
    mine::verify_text(l, r).unwrap()
}

#[test]
fn identidades_de_control() {
    for (l, r) in [
        ("sum(k, 0, n, k)", "n*(n+1)/2"),
        ("sum(k, 0, n, k^2)", "n*(n+1)*(2*n+1)/6"),
        ("sum(k, 0, n, k^3)", "sum(k, 0, n, k)^2"),
        ("sum(k, 0, n, fib(k))", "fib(n+2) - 1"),
        ("fib(n+1)*fib(n-1) - fib(n)^2", "(-1)^n"),
        ("C(C(n,2),2)", "sum(k, 0, n, 3*C(k,3))"),
        ("1 - 3^(-n)", "sum(k, 1, n, 2/3^k)"),
        ("fib(2*n)", "fib(n)*(2*fib(n+1) - fib(n))"),
    ] {
        assert!(
            matches!(verdict(l, r), Verdict::Proved { .. }),
            "{l} = {r}: {}",
            verdict(l, r)
        );
    }
    for (l, r) in [
        ("sum(k, 0, n, C(n, k))", "2^n"),
        ("sum(k, 0, n, C(n, k)^2)", "C(2*n, n)"),
        ("n!/n", "(n-1)!"),
    ] {
        assert!(
            matches!(verdict(l, r), Verdict::Conjecture { .. }),
            "{l} = {r}: {}",
            verdict(l, r)
        );
    }
}

#[test]
fn refuta_lo_falso_con_contraejemplo_exacto() {
    assert!(matches!(
        verdict("sum(k, 1, n, k^3)", "n^3"),
        Verdict::Refuted { n: 2, .. }
    ));
    assert!(matches!(
        verdict("2^n", "n^2 + 1"),
        Verdict::Refuted { n: 2, .. }
    ));
    // Coincide en n = 0..23 (la huella no lo distingue) y falla en n = 24.
    assert!(matches!(
        verdict("fib(-C(n, 20))", "fib(C(n, 20))"),
        Verdict::Refuted { n: 24, .. }
    ));
}

#[test]
fn las_reglas_c_finitas_son_conservadoras() {
    let mut a = Arena::new();
    let n = a.var_index("n").unwrap();
    for (src, c_finite) in [
        ("fib(3*n + 1)", true),
        ("C(fib(n), 2)", true),
        ("2^n / 3^n", true),
        ("C(n/2, 2)", false), // n/2 no siempre es entero
        ("1/n", false),
        ("n!", false),
        ("fib(n^2)", false),
        ("sum(k, 0, n, C(n, k))", false), // el cuerpo depende de n
    ] {
        let e = parse(&mut a, src).unwrap();
        assert_eq!(prove::order(&a, e, n).is_some(), c_finite, "{src}");
    }
}

// ---- minería -------------------------------------------------------------------------------

#[test]
fn la_mineria_redescubre_y_demuestra() {
    let r = mine::mine(6, 4, 1 << 30, 7, 10_000, |_| {});
    let proved = |l: &str, rr: &str| {
        r.identities.iter().any(|i| {
            ((i.lhs == l && i.rhs == rr) || (i.lhs == rr && i.rhs == l))
                && i.verdict.tag() == "DEMOSTRADO"
        })
    };
    assert!(proved("sum(k, 0, n, k)^2", "sum(k, 0, n, k^3)"), "Nicómaco");
    assert!(proved("1 + sum(k, 0, n, fib(k))", "fib(n + 2)"), "Σ fib");
    assert!(proved("C(-n, 2)", "sum(k, 0, n, k)"), "Σk");
    assert!(r.identities.iter().all(|i| i.verdict.tag() != "DESCARTADO"));
    let names: Vec<_> = r
        .controls
        .iter()
        .filter(|c| c.rediscovered.is_some())
        .map(|c| c.name)
        .collect();
    assert!(names.len() >= 3, "{names:?}");
}

#[test]
fn la_mineria_es_determinista() {
    let a = mine::mine(6, 2, 1 << 30, 7, 10_000, |_| {});
    let b = mine::mine(6, 12, 1 << 30, 7, 10_000, |_| {});
    let key = |r: &mine::MineReport| {
        r.identities
            .iter()
            .map(|i| format!("{}={}", i.lhs, i.rhs))
            .collect::<Vec<_>>()
    };
    assert_eq!(key(&a), key(&b));
}
