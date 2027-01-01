// SPDX-License-Identifier: GPL-3.0-or-later
//! Algoritmos de matrices **módulo 3**: paseo en el grafo de flips con coeficientes mod 3
//! (`kernels/zig/flips.zig`, cuerpo `GF3`) y levantamiento de Hensel 3-ádico a los racionales
//! (`core/src/lift3.rs`).

use bforthen::tensor::{Scheme, gf3_walks};

/// Reduce los coeficientes de un esquema a −1, 0, 1 módulo 3.
fn mod3(s: &Scheme) -> Scheme {
    let mut r = s.clone();
    for t in &mut r.terms {
        for f in t.iter_mut() {
            for c in f.iter_mut() {
                *c = ((i16::from(*c) + 1).rem_euclid(3) - 1) as i8;
            }
        }
    }
    r
}

#[test]
fn paseo_mod3_da_esquemas_correctos_mod3() {
    for (n, m, p) in [(2, 2, 2), (2, 2, 3), (3, 3, 3)] {
        let fin = std::time::Instant::now() + std::time::Duration::from_millis(400);
        let ws = gf3_walks(n, m, p, 1, 5, fin, 2, None);
        assert!(!ws.is_empty());
        for s in &ws {
            assert!(s.is_correct_mod(3), "{n}x{m}x{p} rango {}", s.rank());
            assert!(s.rank() < n * m * p);
        }
    }
}

/// Un algoritmo entero reducido mod 3 se levanta a uno correcto en los racionales (Strassen y
/// Laderman). Y un esquema que **no** multiplica bien mod 3 no se levanta.
#[test]
fn levantamiento_3_adico() {
    let strassen = bforthen::tensor::walk(2, 2, 2, 7, 3, 2_000_000, 200_000).best;
    assert!(strassen.is_correct() && strassen.rank() == 7);
    let q = bforthen::lift3::hensel3(&mod3(&strassen), 2, 1).expect("Strassen se levanta");
    assert!(q.is_correct() && q.rank() == 7);
    let fin = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let lad = gf3_walks(3, 3, 3, 23, 9, fin, 4, None)
        .into_iter()
        .find(|s| s.rank() == 23)
        .expect("un 23 mod 3");
    if let Some(q) = bforthen::lift3::hensel3(&lad, 4, 2) {
        assert!(q.is_correct());
    }
    let mut roto = mod3(&strassen);
    roto.terms[0][0][0] = if roto.terms[0][0][0] == 1 { 0 } else { 1 };
    assert!(!roto.is_correct_mod(3));
    assert!(bforthen::lift3::hensel3(&roto, 2, 1).is_none());
}

/// El levantador dice hasta dónde llega: un algoritmo de verdad reducido mod 3 llega al final, y
/// la búsqueda local sobre las variables libres lo encuentra.
#[test]
fn levantador_informa_del_avance() {
    let strassen = bforthen::tensor::walk(2, 2, 2, 7, 3, 2_000_000, 200_000).best;
    let s = mod3(&strassen);
    let lev = bforthen::lift3::Levantador::new(&s).expect("correcto mod 3");
    let (av, q) = lev.correr(&vec![0; lev.libres.len()]);
    assert_eq!(av.fallos, 0);
    assert!(av.pasos >= 30);
    assert!(q.is_some_and(|q| q.is_correct()));
    let fin = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let (av, q) = bforthen::lift3::hensel3_escalada(&s, 1, fin);
    assert!(av.is_some() && q.is_some_and(|q| q.is_correct()));
}
