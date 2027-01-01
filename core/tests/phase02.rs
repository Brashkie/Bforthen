// SPDX-License-Identifier: GPL-3.0-or-later
//! Pruebas de la fase 0.2: kernel ASM, aritmética módulo p y huellas.

use bforthen::canon::canon;
use bforthen::expr::Arena;
use bforthen::fingerprint::{Point, Space, fingerprint, trace};
use bforthen::modp::{self, P};
use bforthen::parse::parse;
use bforthen::rng::Rng;
use bforthen::selftest_fp;

// ---- kernel y cuerpo finito --------------------------------------------------------

#[test]
fn kernel_asm_igual_a_referencia_en_casos_limite() {
    let e = selftest_fp::edge_values();
    for &a in &e {
        for &b in &e {
            assert_eq!(modp::mul(a, b), modp::mulmod_ref(a, b), "{a} · {b}");
        }
    }
}

#[test]
fn kernel_asm_igual_a_referencia_aleatorio() {
    let r = selftest_fp::run_mulmod(2_000_000, 11, 4);
    assert_eq!(r.mismatches, 0, "{:?}", r.examples);
}

#[test]
fn inverso_y_potencia() {
    let mut rng = Rng::new(5);
    for _ in 0..10_000 {
        let a = 1 + rng.below(P - 1);
        assert_eq!(modp::mul(a, modp::inv(a).unwrap()), 1);
        assert_eq!(modp::pow(a, (P - 1) as u128), 1, "Fermat");
    }
    assert_eq!(modp::inv(0), None);
    assert_eq!(modp::from_i128(-1), P - 1);
}

#[test]
fn fibonacci_modular_coincide_con_el_exacto() {
    for k in -150i128..=180 {
        let exact = bforthen::eval::fib(k).unwrap();
        assert_eq!(modp::fib(k), modp::from_q(exact).unwrap(), "F({k})");
    }
}

// ---- huellas ---------------------------------------------------------------------------

fn same(x: &str, y: &str) -> bool {
    let mut a = Arena::new();
    let n = a.var_index("n").unwrap();
    let sp = Space::new(n, 1);
    let (ex, ey) = (parse(&mut a, x).unwrap(), parse(&mut a, y).unwrap());
    fingerprint(&a, ex, &sp) == fingerprint(&a, ey, &sp)
}

#[test]
fn identidades_clasicas_tienen_la_misma_huella() {
    let pares = [
        ("(n+1)^2", "n^2 + 2*n + 1"),
        ("sum(k, 1, n, k)", "n*(n+1)/2"),
        ("sum(k, 1, n, k^3)", "(n*(n+1)/2)^2"),
        ("sum(k, 1, n, 2*k - 1)", "n^2"),
        ("sum(k, 0, n, C(n, k))", "2^n"),
        ("sum(k, 0, n, C(n, k)^2)", "C(2*n, n)"),
        ("sum(k, 0, n, fib(k))", "fib(n + 2) - 1"),
        ("fib(n+1)*fib(n-1) - fib(n)^2", "(-1)^n"),
        ("C(n, 2)", "n*(n-1)/2"),
        ("(n+1)!/n!", "n + 1"),
    ];
    for (x, y) in pares {
        assert!(same(x, y), "{x}  ≟  {y}");
    }
}

#[test]
fn expresiones_distintas_tienen_huella_distinta() {
    let pares = [
        ("n^2", "n^3"),
        ("1/n - 1/n", "0"), // indefinido en n = 0
        ("fib(n)", "fib(n+1)"),
        ("2^n", "n^2"), // coinciden en n = 2 y n = 4, no en el resto
        (
            "C(2*n, n)/(n+1)",
            "sum(k, 0, n-1, (C(2*k,k)/(k+1))*(C(2*(n-1-k),n-1-k)/(n-k)))",
        ), // falla en n = 0
    ];
    for (x, y) in pares {
        assert!(!same(x, y), "{x}  ≠  {y}");
    }
}

#[test]
fn la_huella_llega_donde_el_exacto_se_desborda() {
    let mut a = Arena::new();
    let n = a.var_index("n").unwrap();
    let sp = Space::new(n, 1);
    // (n!)^5 se desborda en i128 desde n = 9; su residuo módulo p sigue siendo exacto.
    let e = parse(&mut a, "(n!)^5").unwrap();
    let t = trace(&a, e, &sp);
    assert!(t.iter().all(|p| matches!(p, Point::Val(_))));
    let mut f = 1u64;
    for (k, p) in t.iter().enumerate() {
        if k > 0 {
            f = modp::mul(f, k as u64);
        }
        assert_eq!(*p, Point::Val(modp::pow(f, 5)), "n = {k}");
    }
}

#[test]
fn la_forma_canonica_conserva_la_huella() {
    let mut a = Arena::new();
    let n = a.var_index("n").unwrap();
    let sp = Space::new(n, 3);
    for src in [
        "(n+1)*2 - 2*n",
        "sum(j, 1, n, j) + sum(i, 1, n, i)",
        "3*(n-1) - 2*(n-1) + 1/n - 1/n",
        "(2*n/3)^-2 * n!",
    ] {
        let e = parse(&mut a, src).unwrap();
        let c = canon(&mut a, e);
        assert_eq!(trace(&a, e, &sp), trace(&a, c, &sp), "{src}");
    }
}

#[test]
fn selftest_huellas_corto() {
    let r = selftest_fp::run_fingerprints(30_000, 9, 4);
    assert_eq!(r.failures(), 0, "{:#?}", r.examples);
    assert!(r.exact_value > r.points / 2);
}
