// SPDX-License-Identifier: GPL-3.0-or-later
//! Catálogo de hallazgos en Markdown con notación matemática (LaTeX de GitHub).

use bforthen::{catalogo, latex};

#[test]
fn formulas_en_latex() {
    for (src, want) in [
        ("C(n, k)", r"\binom{n}{k}"),
        ("2*k", "2k"),
        ("(n + 1)!", r"\left(n + 1\right)!"),
        ("n!/(k!*(n - k)!)", r"\frac{n!}{k!\,\left(n - k\right)!}"),
        ("fib(n + 2)", "F_{n + 2}"),
        ("2^(k - 1)", "2^{k - 1}"),
        ("sum(k, 0, n, C(n, k))", r"\sum_{k=0}^{n} \binom{n}{k}"),
        ("n - (k + 1)", r"n - \left(k + 1\right)"),
        ("-(n*n)", r"-n\,n"),
        ("(n + 1)^2", r"\left(n + 1\right)^{2}"),
    ] {
        assert_eq!(latex::formula(src), want, "{src}");
    }
}

#[test]
fn texto_de_los_registros() {
    assert_eq!(latex::plain("1 + 4/π"), r"1 + \frac{4}{\pi }");
    assert_eq!(latex::plain("(−3 − e)/(1 + e)"), r"\frac{-3 - e}{1 + e}");
    assert_eq!(latex::plain("6/ζ(3)"), r"\frac{6}{\zeta(3)}");
    assert_eq!(latex::plain("−n⁶"), "-n^6");
    assert_eq!(latex::rational("-3/4"), r"-\frac{3}{4}");
}

#[test]
fn catalogo_completo_y_bien_formado() {
    let md = catalogo::build("2026-01-01T00:00:00Z");
    for sec in [
        "## Resumen",
        "## Teoremas",
        "## Fórmulas para sucesiones",
        "## Identidades",
        "## Fracciones continuas",
        "## Algoritmos",
    ] {
        assert!(md.contains(sec), "falta {sec}");
    }
    // los cinco teoremas de la búsqueda evolutiva, con su certificado
    for name in [
        "motzkin",
        "involuciones",
        "desarreglos",
        "pell",
        "jacobsthal",
    ] {
        assert!(
            md.contains(&format!("· {name}\n")),
            "falta el teorema de {name}"
        );
    }
    assert!(md.contains("G(n,k) = -"));
    // cada línea abre y cierra sus fórmulas
    for (i, l) in md.lines().enumerate() {
        if l.starts_with("```") || l.starts_with('M') || l.starts_with('C') || l.contains("(0,") {
            continue;
        }
        assert_eq!(l.matches('$').count() % 2, 0, "línea {}: {l}", i + 1);
    }
}
