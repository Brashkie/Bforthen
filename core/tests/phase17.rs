// SPDX-License-Identifier: GPL-3.0-or-later
//! Búsqueda de algoritmos de matrices módulo 2 y levantamiento a los enteros.

use std::time::{Duration, Instant};

use bforthen::lift::{self, Lift};
use bforthen::tensor::{self, Scheme};

/// El esquema con los coeficientes reducidos módulo 2 (−1 → 1).
fn mod2(s: &Scheme) -> Scheme {
    let mut z = s.clone();
    for t in &mut z.terms {
        for f in t.iter_mut() {
            for c in f.iter_mut() {
                *c = c.abs();
            }
        }
    }
    z
}

#[test]
fn correccion_modulo_2() {
    let s = tensor::walk(2, 2, 2, 7, 3, 1_000_000, 200_000).best;
    assert!(s.is_correct() && lift::is_correct_mod2(&s));
    // reducido mod 2 ya no vale en los enteros, pero sí mod 2
    let m = mod2(&s);
    assert!(!m.is_correct() && lift::is_correct_mod2(&m));
    // un coeficiente cambiado rompe también la corrección mod 2
    let mut bad = m.clone();
    bad.terms[0][0][0] ^= 1;
    assert!(!lift::is_correct_mod2(&bad));
}

#[test]
fn strassen_y_strassen_al_cuadrado_se_levantan() {
    let s = tensor::walk(2, 2, 2, 7, 3, 1_000_000, 200_000).best;
    for base in [s.clone(), s.kron(&s)] {
        match lift::lift(&mod2(&base), 16, 1) {
            Lift::Lifted(z) => {
                assert_eq!(z.rank(), base.rank());
                assert!(z.is_correct());
            }
            other => panic!("{}x{}x{}: {other:?}", base.n, base.m, base.p),
        }
    }
}

#[test]
fn busqueda_modulo_2_llega_al_optimo_3x3x3() {
    let r = tensor::search_gf2(
        3,
        3,
        3,
        23,
        5,
        Instant::now() + Duration::from_secs(30),
        Duration::from_secs(5),
        4,
        None,
    );
    let s = r.best.expect("algún esquema levantado");
    assert_eq!(s.rank(), 23);
    assert!(s.is_correct());
}
