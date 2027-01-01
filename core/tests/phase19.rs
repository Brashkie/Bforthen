// SPDX-License-Identifier: GPL-3.0-or-later
//! Levantamiento de Hensel completo: algoritmos con otros coeficientes (enteros como 2 o −4,
//! o racionales) cuando los signos ±1 no bastan.

use bforthen::lift::{self, Lift, QScheme};
use bforthen::tensor::{self, Scheme};

/// Un esquema 3×3×5 con 36 productos (el mejor conocido) correcto módulo 2, hallado por la
/// búsqueda mod 2: coeficientes 0/1, término a término (u, v, w).
const S335: [&str; 18] = [
    "111000000001111001001111111000101010110000000011010000100000000000000110001100",
    "010010010000001111101111001000000000000000000100100111001001111000000011000110",
    "001010010000001100001000110100000010110000100100101010000011101100000011010110",
    "001100100011010000011101100000000010110000010010000001010010100001000000000100",
    "110000110000001000000000111100000000000000010010000000000111100000010000000001",
    "000110000011110000001111000001111000000000010000011110111001111000000010000100",
    "101000000011011001001111001100000000000000010100011111101000111111100110010010",
    "100010100011111000001111111101011010110001000000011011100000101101100000010110",
    "111010010000001001001111001000000000010111100100001110000001111100000101010110",
    "000011011000000000001000000000110000000111010111000000000101111001010000100001",
    "000000110000000100001000111100000011110111010100000001001000000111100101010100",
    "000101101000000000011101001010000000011011000000001111100001111011000000000000",
    "100000100100011000010001000001011010110100001100000010000010001001011011010110",
    "000001000000010000000001001011001110110111000111000000000100000000000000100001",
    "000101000000010000001111001010001100011100100100111110000001111100001011010110",
    "000010011000000000011100001010000000101101000101000000000110001001010000000000",
    "000101100000010000011101001010011000011111111111000000000001111001010000100011",
    "000000111010000100001000000000110001100001001001000000000010000001010000010110",
];

fn fixture() -> Scheme {
    let coefs: Vec<i8> = S335.concat().bytes().map(|b| (b - b'0') as i8).collect();
    Scheme::from_coefs(3, 3, 5, &coefs)
}

#[test]
fn hensel_levanta_un_3x3x5_de_36_que_los_signos_no() {
    let s = fixture();
    assert_eq!(s.rank(), 36);
    assert!(lift::is_correct_mod2(&s));
    assert!(lift::hensel_fits(&s));
    assert!(!matches!(lift::lift(&s, 32, 1), Lift::Lifted(_)));
    let q = lift::hensel(&s, 16, 3).expect("Hensel debía levantarlo");
    assert_eq!(q.rank(), 36);
    assert!(q.is_correct());
    // el de coeficientes más simples es entero, con coeficientes fuera de {−1, 0, 1}
    let z = q.to_scheme().expect("coeficientes enteros");
    assert!(z.is_correct());
    assert!(z.terms.iter().flatten().flatten().any(|c| c.abs() > 1));
    let shown = z.show().join("; ");
    assert!(shown.contains("2·") || shown.contains("4·"), "{shown}");
    let l = tensor::log_line("F", &z);
    assert!(
        l.contains("matrices 3x3x5  36 productos (trivial 45)"),
        "{l}"
    );
    if bforthen::fortran::path().is_some() {
        assert_eq!(tensor::fortran_check(&z), Some(true));
    }
    if bforthen::fortran::path().is_some() {
        assert_eq!(tensor::fortran_check_q(&q), Some(true));
    }
    let l = tensor::log_line_q("F", &q);
    assert!(
        l.contains("matrices 3x3x5  36 productos (trivial 45, coeficientes racionales)"),
        "{l}"
    );
    assert!(
        l.contains("[ecuaciones de Brent 2025/2025 en los racionales"),
        "{l}"
    );
}

#[test]
fn un_coeficiente_racional_roto_lo_detectan_rust_y_fortran() {
    let q = lift::hensel(&fixture(), 16, 3).unwrap();
    let mut bad = q.clone();
    let j = bad.terms[5][2].iter().position(|c| c.num() != 0).unwrap();
    let one = bforthen::rational::Q::int(1);
    bad.terms[5][2][j] = bad.terms[5][2][j].add(one).unwrap();
    assert!(!bad.is_correct());
    if bforthen::fortran::path().is_some() {
        assert_eq!(tensor::fortran_check_q(&bad), Some(false));
    }
}

#[test]
fn la_escala_entera_cumple_brent_por_d() {
    let q = lift::hensel(&fixture(), 16, 3).unwrap();
    let (c, d) = q.scaled().unwrap();
    let (n, m, p) = (3, 3, 5);
    let per = n * m + m * p + n * p;
    for a in 0..n * m {
        for b in 0..m * p {
            for cc in 0..n * p {
                let s: i128 = (0..q.rank())
                    .map(|t| {
                        let o = t * per;
                        c[o + a] as i128
                            * c[o + n * m + b] as i128
                            * c[o + n * m + m * p + cc] as i128
                    })
                    .sum();
                let (i, k) = (a / m, a % m);
                let (k2, j) = (b / p, b % p);
                let want = if k == k2 && cc == i * p + j {
                    d as i128
                } else {
                    0
                };
                assert_eq!(s, want);
            }
        }
    }
}

#[test]
fn hensel_da_strassen_con_enteros() {
    let s = tensor::walk_gf2(2, 2, 2, 7, 3, 1_000_000, 200_000).best;
    assert_eq!(s.rank(), 7);
    let q: QScheme = lift::hensel(&s, 16, 1).expect("Strassen se levanta");
    let z = q.to_scheme().expect("coeficientes enteros");
    assert!(z.is_correct());
}

#[test]
fn el_limite_de_tamano_deja_fuera_5x5x5() {
    assert!(lift::hensel_fits(&Scheme::standard(4, 4, 4)));
    assert!(!lift::hensel_fits(
        &tensor::seed_scheme(5, 5, 5, 7, 4).unwrap()
    ));
}
#[test]
fn el_texto_del_registro_se_lee_de_vuelta() {
    let q = lift::hensel(&fixture(), 16, 3).unwrap();
    let back = lift::parse_show(3, 3, 5, &q.show().join("; ")).expect("se lee");
    assert_eq!(back, q);
    // con fracciones de verdad: el mismo algoritmo con un término escalado (u·3, w/3)
    let mut r = q.clone();
    let three = bforthen::rational::Q::int(3);
    for c in r.terms[0][0].iter_mut() {
        *c = c.mul(three).unwrap();
    }
    for c in r.terms[0][2].iter_mut() {
        *c = c.div(three).unwrap();
    }
    assert!(r.is_correct());
    assert!(r.to_scheme().is_none());
    assert_eq!(
        lift::parse_show(3, 3, 5, &r.show().join("; ")),
        Some(r.clone())
    );
    // y su reducción módulo 2 (denominadores impares) vuelve a ser correcta mod 2
    assert!(lift::is_correct_mod2(&r.mod2().unwrap()));
    // un Scheme entero (Strassen) también
    let s = tensor::walk(2, 2, 2, 7, 3, 1_000_000, 200_000).best;
    let p = lift::parse_show(2, 2, 2, &s.show().join("; ")).unwrap();
    assert_eq!(p.to_scheme(), Some(s));
}

#[test]
fn simplificar_da_la_version_entera() {
    let s = fixture();
    let q = lift::hensel_simplest(
        &s,
        8,
        3,
        std::time::Instant::now() + std::time::Duration::from_secs(60),
    )
    .unwrap();
    assert!(q.is_correct());
    assert!(q.to_scheme().is_some_and(|z| z.is_correct()));
}
