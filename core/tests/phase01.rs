// SPDX-License-Identifier: GPL-3.0-or-later
//! Pruebas de la fase 0.1: evaluador exacto y forma canónica.

use bforthen::canon::canon;
use bforthen::eval::{Env, eval};
use bforthen::expr::Arena;
use bforthen::parse::parse;
use bforthen::rational::{Error, Q, R};
use bforthen::selftest;

fn ev(src: &str, n: i128) -> R<Q> {
    let mut a = Arena::new();
    let e = parse(&mut a, src).unwrap();
    let mut env = Env::new();
    if let Some(i) = a.var_index("n") {
        env.set(i, Q::int(n));
    }
    eval(&a, e, &mut env)
}

fn int(n: i128) -> R<Q> {
    Ok(Q::int(n))
}

fn canon_str(src: &str) -> String {
    let mut a = Arena::new();
    let e = parse(&mut a, src).unwrap();
    let c = canon(&mut a, e);
    a.show(c)
}

fn same_canon(x: &str, y: &str) -> bool {
    let mut a = Arena::new();
    let ex = parse(&mut a, x).unwrap();
    let ey = parse(&mut a, y).unwrap();
    canon(&mut a, ex) == canon(&mut a, ey)
}

// ---- evaluador ------------------------------------------------------------------

#[test]
fn identidades_clasicas_en_valores_concretos() {
    for n in 0..30 {
        assert_eq!(
            ev("sum(k, 1, n, k^3)", n),
            ev("(n*(n+1)/2)^2", n),
            "Σk³ en n={n}"
        );
        assert_eq!(
            ev("sum(k, 0, n, C(n, k))", n),
            ev("2^n", n),
            "Σ C(n,k) en n={n}"
        );
        assert_eq!(
            ev("fib(n+1)*fib(n-1) - fib(n)^2", n),
            ev("(-1)^n", n),
            "Cassini en n={n}"
        );
    }
}

#[test]
fn funciones_basicas() {
    assert_eq!(ev("5!", 0), int(120));
    assert_eq!(ev("0!", 0), int(1));
    assert_eq!(ev("fib(10)", 0), int(55));
    assert_eq!(ev("fib(-1)", 0), int(1));
    assert_eq!(ev("fib(-2)", 0), int(-1));
    assert_eq!(ev("C(5, 2)", 0), int(10));
    assert_eq!(ev("C(5, 7)", 0), int(0));
    assert_eq!(ev("C(-1, 3)", 0), int(-1));
    assert_eq!(ev("C(-2, 2)", 0), int(3));
    assert_eq!(ev("2^-2", 0), Q::new(1, 4));
    assert_eq!(ev("0^0", 0), int(1));
    assert_eq!(ev("-2^2", 0), int(-4));
    assert_eq!(ev("2^3^2", 0), int(512));
    assert_eq!(ev("sum(k, 5, 1, k)", 0), int(0));
}

#[test]
fn errores_exactos() {
    assert_eq!(ev("1/0", 0), Err(Error::DivZero));
    assert_eq!(ev("0^-1", 0), Err(Error::DivZero));
    assert_eq!(ev("(-3)!", 0), Err(Error::Domain));
    assert_eq!(ev("(1/2)!", 0), Err(Error::Domain));
    assert_eq!(ev("2^(1/2)", 0), Err(Error::Domain));
    assert_eq!(ev("40!", 0), Err(Error::Overflow));
    assert_eq!(ev("33!", 0), int(8683317618811886495518194401280000000));
}

// ---- forma canónica ---------------------------------------------------------------

#[test]
fn conmutatividad_y_asociatividad() {
    assert!(same_canon("n + 1", "1 + n"));
    assert!(same_canon("(a + b) + c", "c + (b + a)"));
    assert!(same_canon("a*b*c", "c*(a*b)"));
    assert!(same_canon("a - b", "a + (-b)"));
    assert!(same_canon("a/b", "a*b^-1"));
    assert!(same_canon("-(-a)", "a"));
}

#[test]
fn variables_ligadas_se_renombran() {
    assert!(same_canon("sum(j, 1, n, j^2)", "sum(k, 1, n, k^2)"));
    assert!(same_canon(
        "sum(a, 0, n, sum(b, 0, a, a*b))",
        "sum(x, 0, n, sum(y, 0, x, y*x))"
    ));
}

#[test]
fn simplificaciones() {
    assert_eq!(canon_str("n - n"), "0");
    assert_eq!(canon_str("a*b - b*a"), "0");
    assert_eq!(canon_str("2*n + 3*n"), "5*n");
    assert_eq!(canon_str("x*x*x"), "x^3");
    assert_eq!(canon_str("(x^2)^3"), "x^6");
    assert_eq!(canon_str("x^1"), "x");
    assert_eq!(canon_str("x^0"), "1");
    assert_eq!(canon_str("0*x"), "0");
    assert_eq!(canon_str("sum(k, 1, 10, k)"), "55");
    assert_eq!(canon_str("C(6, 3) + fib(7)"), "33");
    assert_eq!(canon_str("1 + 2/4"), "3/2");
}

#[test]
fn nunca_pierde_un_error() {
    // 1/n - 1/n falla en n = 0: no puede convertirse en 0.
    assert_ne!(canon_str("1/n - 1/n"), "0");
    assert_eq!(ev(&canon_str("1/n - 1/n"), 0), Err(Error::DivZero));
    // x^0 con x = 1/n tampoco puede ser 1.
    assert_ne!(canon_str("(1/n)^0"), "1");
    // 0 * n! no puede ser 0: n! falla con n negativo.
    assert_ne!(canon_str("0 * n!"), "0");
    // x * x^-1 no se junta en x^0.
    assert_ne!(canon_str("x * x^-1"), "1");
}

#[test]
fn la_impresion_se_puede_volver_a_leer() {
    for src in [
        "sum(k, 1, n, k^3) - (n*(n+1)/2)^2",
        "-n/2 + 3*n^-2 - fib(n)!",
        "C(n, 2)*2^n/(n + 1)",
    ] {
        let mut a = Arena::new();
        let e = parse(&mut a, src).unwrap();
        let c = canon(&mut a, e);
        let printed = a.show(c);
        let back = parse(&mut a, &printed).unwrap();
        assert_eq!(canon(&mut a, back), c, "«{printed}» no se relee igual");
    }
}

// ---- comprobación masiva (versión corta; la completa es `bforthen selftest`) -------

#[test]
fn selftest_corto_sin_discrepancias() {
    let r = selftest::run(40_000, 7, 4);
    assert_eq!(r.failures(), 0, "ejemplos: {:#?}", r.examples);
    assert!(
        r.same_value > r.evals / 3,
        "demasiadas pocas comparaciones con valor"
    );
}
