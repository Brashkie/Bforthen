// SPDX-License-Identifier: GPL-3.0-or-later
//! Búsqueda de fracciones ampliada (2027-01): la constante de Catalan (Zig y Fortran con fórmulas
//! distintas), la familia publicada de Naccache y Yifrach-Stav reconocida como conocida, y la
//! notación sin ambigüedad de los denominadores («1/(2G)», no «1/2G»).

use bforthen::cf::{self, Cf, Mobius};
use bforthen::zk;

const G: f64 = 0.915_965_594_177_219_015_054_603_514_932_384_110_774;

#[test]
fn catalan_en_f64_y_en_f128() {
    let c = cf::constants();
    let g = c
        .iter()
        .find(|c| c.name == "catalan")
        .expect("G en la tabla");
    assert_eq!(g.symbol, "G");
    assert!((g.value - G).abs() < 1e-15, "{}", g.value);
    // 1/(2G) con a(n) = 3n² + 3n + 1, b(n) = −2n⁴, en f128: más de 28 cifras
    let z = zk::cf_f128_check(&[1, 3, 3], &[0, 0, 0, 0, -2], g.id, [1, 0, 0, 2]).unwrap();
    assert!(z.digits >= 28.0, "{} cifras", z.digits);
}

#[test]
fn catalan_confirmada_por_fortran() {
    if cf::fortran_path().is_none() {
        eprintln!("verificador Fortran no disponible: se omite");
        return;
    }
    let f = Cf::new(vec![1, 3, 3], vec![0, 0, 0, 0, -2]);
    let m = Mobius {
        p: 1,
        q: 0,
        r: 0,
        s: 2,
    };
    let d = cf::fortran_verify(&[(f, "catalan".into(), m)], 1);
    assert!(d[0].is_some_and(|d| d >= 28.0), "{d:?}");
}

#[test]
fn familia_de_catalan_publicada() {
    // κ = 0, c = 0 y c = 1; κ = 1, c = 0; y una cola desplazada de la primera
    for (a, b) in [
        (vec![1, 3, 3], vec![0, 0, 0, 0, -2]),
        (vec![1, 3, 3], vec![0, 0, 0, -2, -2]),
        (vec![3, 7, 3], vec![0, 0, 0, -4, -2]),
    ] {
        let f = Cf::new(a.clone(), b.clone());
        assert!(
            cf::known(&f).is_some_and(|k| k.contains("2210.15669")),
            "{a:?} {b:?}"
        );
    }
    // fuera de la familia: a₀ distinto
    assert_eq!(
        cf::known(&Cf::new(vec![2, 3, 3], vec![0, 0, 0, 0, -2])),
        None
    );
}

#[test]
fn denominadores_sin_ambiguedad() {
    let m = |p, q, r, s| Mobius { p, q, r, s };
    assert_eq!(m(1, 0, 0, 2).show("G"), "1/(2G)");
    assert_eq!(m(4, 0, 0, 3).show("ζ(2)"), "4/(3ζ(2))");
    assert_eq!(m(1, 0, 0, 1).show("G"), "1/G");
    assert_eq!(m(2, 0, -1, 2).show("G"), "2/(2G − 1)");
    assert_eq!(m(0, 1, 2, 0).show("π"), "π/2");
}

#[test]
fn ln3_y_zeta5_en_f64_y_en_fortran() {
    let c = cf::constants();
    let ln3 = c.iter().find(|c| c.name == "ln3").unwrap();
    let z5 = c.iter().find(|c| c.name == "zeta5").unwrap();
    assert!((ln3.value - 3f64.ln()).abs() < 1e-15);
    assert!((z5.value - 1.036_927_755_143_37).abs() < 1e-15);
    // Euler: 1/ζ(5) con a(n) = n⁵ + (n+1)⁵, b(n) = −n¹⁰
    let a = vec![1, 5, 10, 10, 5, 2];
    let mut b = vec![0; 11];
    b[10] = -1;
    let z = zk::cf_f128_check(&a, &b, z5.id, [1, 0, 0, 1]).unwrap();
    assert!(z.digits >= 24.0, "{} cifras", z.digits);
    let f = Cf::new(a, b);
    assert!(cf::known(&f).is_some_and(|k| k.contains("Euler")));
    assert_eq!(cf::show_poly(&f.b), "−n¹⁰");
    if cf::fortran_path().is_some() {
        let m = Mobius {
            p: 1,
            q: 0,
            r: 0,
            s: 1,
        };
        let d = cf::fortran_verify(&[(f, "zeta5".into(), m)], 1);
        assert!(d[0].is_some_and(|d| d >= 24.0), "{d:?}");
    }
}

#[test]
fn equivalentes_a_una_mas_sencilla() {
    // (2n+1)(n+1) y n³(n+1) es 2n+1 y n² multiplicada por c(n) = n + 1 (valor 4/π en las dos)
    let f = Cf::new(vec![1, 3, 2], vec![0, 0, 0, 1, 1]);
    assert_eq!(
        f.reductions(),
        vec![(Cf::new(vec![1, 2], vec![0, 0, 1]), 1)]
    );
    // 3(n+1)² y −2n³(n+1) se reduce a 3n + 3 y −2n²
    let f = Cf::new(vec![3, 6, 3], vec![0, 0, 0, -2, -2]);
    assert_eq!(f.reductions()[0].0, Cf::new(vec![3, 3], vec![0, 0, -2]));
    // 2n² + 3n + 2 no tiene raíz entera: no se reduce
    assert!(
        Cf::new(vec![2, 3, 2], vec![0, 0, 0, -1, -1])
            .reductions()
            .is_empty()
    );
}
