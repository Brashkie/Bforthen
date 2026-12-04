// SPDX-License-Identifier: GPL-3.0-or-later
//! Evaluador exacto con exponentes enormes y binomiales C(−m, k) con k grande: casos que antes
//! agotaban los límites y dejaban fórmulas falsas como «INDECIDIDO».

use bforthen::bigint::BigQ;
use bforthen::exact::{self, ExactEnv, Limits};
use bforthen::expr::Arena;
use bforthen::parse::parse;
use bforthen::prove::Verdict;
use bforthen::{ck, fit};

fn value(src: &str) -> String {
    let mut a = Arena::new();
    let e = parse(&mut a, src).unwrap();
    let mut env = ExactEnv::new(Limits::default());
    match exact::eval(&a, e, &mut env) {
        Ok(q) => q.to_string(),
        Err(err) => format!("{err:?}"),
    }
}

#[test]
fn potencias_de_uno_con_exponente_enorme() {
    // 40! no cabe en i128: solo importa su paridad
    assert_eq!(value("(-1)^(40!)"), "1");
    assert_eq!(value("(-1)^(40! + 1)"), "-1");
    assert_eq!(value("1^(50!)"), "1");
    assert_eq!(value("0^(40!)"), "0");
    assert_eq!(value("0^(-(40!))"), "DivZero");
    // con otra base no se puede: el resultado tendría ~10⁴⁸ cifras
    assert_eq!(value("2^(40!)"), "Overflow");
}

#[test]
fn binomial_de_negativo_con_k_grande() {
    // C(−1, k) = (−1)^k y C(−2, k) = (−1)^k (k + 1), con k mucho mayor que el límite de pasos
    assert_eq!(value("C(-1, fib(25))"), "-1"); // F(25) = 75025, impar
    assert_eq!(value("C(-1, fib(24))"), "1"); // F(24) = 46368, par
    assert_eq!(value("C(-2, 100000)"), "100001");
    assert_eq!(value("C(-3, 4)"), "15"); // (−1)^4 C(6, 2)
    let _ = BigQ::one();
}

#[test]
fn la_formula_de_los_primos_queda_refutada() {
    // hallada en la sesión autónoma 2: acertaba π(n) en n = 0…24, pero vale n/3 + O(1)
    let f = "1 - C(((-(-1)^fact(n))^n)^sum(k, 0, n, fib(k)), fib(n)) \
             + (C((-1)^fib(sum(k, 0, n, 2)), -(-1)^fib(n)) + n)/3";
    let seq = ck::find("primos").unwrap();
    let terms = ck::terms(seq.id, fit::DEFAULT_TERMS).unwrap();
    match fit::verify_formula(&seq, &terms, f).unwrap() {
        Verdict::Refuted { n, lhs, rhs } => {
            eprintln!("refutada en n = {n}: π(n) = {lhs}, fórmula = {rhs}");
            assert!(n >= 25, "n = {n}");
        }
        v => panic!("debía quedar refutada: {v:?}"),
    }
}
