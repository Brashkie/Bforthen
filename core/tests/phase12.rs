// SPDX-License-Identifier: GPL-3.0-or-later
//! Demostrador de Zeilberger: identidades verdaderas demostradas, falsas rechazadas, y
//! contraste independiente de toda demostración.

use bforthen::bigint::BigQ;
use bforthen::{ck, zeil};

#[test]
fn identidades_clasicas() {
    for (rhs, sum) in [
        ("2^n", "sum(k, 0, n, C(n, k))"),
        ("C(2*n, n)", "sum(k, 0, n, C(n, k)^2)"),
        ("3^n", "sum(k, 0, n, 2^k*C(n, k))"),
        ("n*2^(n - 1)", "sum(k, 0, n, k*C(n, k))"),
        ("4^n", "sum(k, 0, n, C(2*n + 1, k))"),
    ] {
        let p = zeil::prove_closed(sum, rhs).unwrap_or_else(|e| panic!("{sum} = {rhs}: {e}"));
        assert!(p.points > 0);
        assert!(zeil::agrees(sum, rhs, 50));
    }
}

#[test]
fn formulas_de_la_busqueda_evolutiva() {
    for (name, sum) in [
        ("motzkin", "sum(k, 0, n, C(n, 2*k)*(2*k)!/((k + 1)!*k!))"),
        ("involuciones", "sum(k, 0, n, C(n, 2*k)*(2*k)!/(2^k*k!))"),
        (
            "desarreglos",
            "sum(k, 0, n, C(-(k + 1), n - k)*(n - k)!/(-1)^n)",
        ),
        ("pell", "sum(k, 1, n, 2^(k - 1)*C(n, n + 1 - 2*k))"),
        ("jacobsthal", "sum(k, 0, n, C(n, 2*n - (3*k + 2)))"),
        ("jacobsthal", "sum(k, 1, n, C(k - 1, n - k)*2^(n - k))"),
    ] {
        zeil::prove_sequence(name, sum).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(zeil::agrees(sum, name, 100));
    }
}

#[test]
fn afirmaciones_falsas_rechazadas() {
    for (rhs, sum) in [
        ("2^n", "sum(k, 0, n, C(n, k)^2)"),
        ("C(2*n, n)", "sum(k, 1, n, C(n, k)^2)"),
        // misma recurrencia que la verdadera: solo la descartan los valores iniciales
        ("n*2^n", "sum(k, 0, n, k*C(n, k))"),
        ("3^n", "sum(k, 0, n, 2^k*C(n + 1, k))"),
        // F(n) = Σ C(n−k−1, k) falla en n = 0, porque C(−1, 0) = 1
        ("fibonacci", "sum(k, 0, n, C(n - k - 1, k))"),
        ("motzkin", "sum(k, 0, n, C(n, 2*k)*(2*k)!/(2^k*k!))"),
        (
            "involuciones",
            "sum(k, 0, n, C(n, 2*k)*(2*k)!/((k + 1)!*k!))",
        ),
    ] {
        assert!(
            zeil::prove_any(rhs, sum).is_err(),
            "{sum} = {rhs} no debería demostrarse"
        );
    }
}

#[test]
fn recurrencias_declaradas_por_los_algoritmos() {
    for name in [
        "motzkin",
        "desarreglos",
        "involuciones",
        "factorial",
        "pell",
        "jacobsthal",
    ] {
        let s = ck::find(name).unwrap();
        let rec = ck::precursive(s.id).unwrap_or_else(|| panic!("{name} sin recurrencia"));
        let polys: Vec<zeil::Poly1> = rec.iter().map(|c| zeil::Poly1::from_ints(c)).collect();
        let t: Vec<BigQ> = ck::terms(s.id, 80)
            .unwrap()
            .into_iter()
            .map(BigQ::int)
            .collect();
        let r = polys.len() - 1;
        for n in 0..t.len() - r {
            let x = BigQ::from_i128(n as i128);
            let sum = (0..=r).fold(BigQ::zero(), |acc, j| {
                acc.add(&polys[j].eval(&x).mul(&t[n + j]))
            });
            assert!(sum.is_zero(), "{name} en n = {n}");
        }
    }
    assert!(ck::precursive(ck::find("primos").map_or(0, |s| s.id)).is_none());
}

#[test]
fn solidez_con_afirmaciones_aleatorias() {
    let r = zeil::soundness(240, 7);
    assert_eq!(r.wrong, 0, "{:?}", r.examples);
    assert!(r.proved >= 60, "demasiado pocas demostradas: {}", r.proved);
}
