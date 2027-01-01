// SPDX-License-Identifier: GPL-3.0-or-later
//! Fase 0.8: descubrimiento de algoritmos (multiplicación de matrices y redes de ordenación).

use bforthen::rng::Rng;
use bforthen::sortnet::{self, OPTIMAL_SIZE};
use bforthen::tensor::{self, Scheme};

#[test]
fn algoritmo_trivial_y_brent() {
    let s = Scheme::standard(2, 2, 2);
    assert_eq!(s.rank(), 8);
    assert_eq!(s.brent(), (64, 64));
    // estropear un coeficiente rompe alguna ecuación
    let mut bad = s.clone();
    bad.terms[3][2][0] = 1;
    assert!(!bad.is_correct());
}

#[test]
fn strassen_rango_7() {
    let r = tensor::walk(2, 2, 2, 7, 0xB4_0808, 1_000_000, 200_000);
    let s = r.best;
    assert_eq!(s.rank(), 7, "no se alcanzó el rango 7");
    assert!(s.is_correct());
    assert!(
        s.terms
            .iter()
            .all(|t| t.iter().flatten().all(|c| (-1..=1).contains(c)))
    );
    // también multiplica bien matrices concretas
    let mut rng = Rng::new(5);
    for _ in 0..200 {
        let a: Vec<i64> = (0..4).map(|_| rng.range(-99, 99)).collect();
        let b: Vec<i64> = (0..4).map(|_| rng.range(-99, 99)).collect();
        let c = [
            a[0] * b[0] + a[1] * b[2],
            a[0] * b[1] + a[1] * b[3],
            a[2] * b[0] + a[3] * b[2],
            a[2] * b[1] + a[3] * b[3],
        ];
        assert_eq!(s.multiply(&a, &b), c);
    }
}

#[test]
fn rango_optimo_2x2x3() {
    let r = tensor::walk(2, 2, 3, 11, 1, 3_000_000, 200_000);
    assert_eq!(r.best.rank(), 11);
    assert!(r.best.is_correct());
}

#[test]
fn normalizacion_conserva_el_algoritmo() {
    let mut s = tensor::walk(2, 2, 2, 7, 3, 1_000_000, 200_000).best;
    s.normalize();
    assert!(s.is_correct());
    for t in &s.terms {
        for f in &t[..2] {
            assert!(*f.iter().find(|&&c| c != 0).unwrap() > 0);
        }
    }
    assert_eq!(s.show().len(), 7 + 4);
}

#[test]
fn principio_0_1_y_profundidad() {
    // red de Batcher para n = 4 (5 comparadores, 3 capas)
    let net = vec![(0, 1), (2, 3), (0, 2), (1, 3), (1, 2)];
    assert!(sortnet::sorts_all(4, &net));
    assert_eq!(sortnet::depth(4, &net), 3);
    assert!(!sortnet::sorts_all(4, &net[..4]));
    // y ordena valores cualesquiera
    let mut rng = Rng::new(9);
    for _ in 0..1000 {
        let mut v: Vec<i64> = (0..4).map(|_| rng.range(-5, 5)).collect();
        let mut w = v.clone();
        sortnet::apply(&net, &mut v);
        w.sort();
        assert_eq!(v, w);
    }
}

#[test]
fn redes_optimas_hasta_8() {
    let res = sortnet::search(8, 2000, 6, 4);
    for r in &res {
        assert!(r.proved, "n = {} no ordena", r.n);
        assert_eq!(r.size, OPTIMAL_SIZE[r.n], "n = {}", r.n);
    }
    // la red de 8 ordena también permutaciones concretas
    let net = &res.last().unwrap().net;
    let mut rng = Rng::new(1);
    for _ in 0..1000 {
        let mut v: Vec<u64> = (0..8).map(|_| rng.next_u64()).collect();
        let mut w = v.clone();
        sortnet::apply(net, &mut v);
        w.sort();
        assert_eq!(v, w);
    }
}

#[test]
fn poda_de_comparadores_redundantes() {
    let net = vec![(0, 1), (0, 1), (1, 2), (0, 1), (0, 2)];
    let p = sortnet::prune(3, &net);
    assert!(sortnet::sorts_all(3, &p));
    assert_eq!(p.len(), 3);
}
