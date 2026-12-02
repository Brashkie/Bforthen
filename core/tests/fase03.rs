// SPDX-License-Identifier: GPL-3.0-or-later
//! Pruebas de la fase 0.3: enumerador con equivalencia observacional.

use std::collections::HashSet;

use bforthen::enumerate::{self, Tables};
use bforthen::selftest_enum;

fn run(max: u8, threads: usize) -> enumerate::Report {
    enumerate::run(max, threads, 1 << 30, 7, |_| {})
}

#[test]
fn determinista_con_cualquier_numero_de_hilos() {
    let (a, b) = (run(6, 1), run(6, 12));
    assert_eq!(a.classes.len(), b.classes.len());
    assert_eq!(a.classes.op, b.classes.op);
    assert_eq!(a.classes.a, b.classes.a);
    assert_eq!(a.classes.b, b.classes.b);
}

#[test]
fn no_depende_de_la_semilla_del_hash() {
    let a = enumerate::run(6, 4, 1 << 30, 1, |_| {});
    let b = enumerate::run(6, 4, 1 << 30, 999, |_| {});
    assert_eq!(a.classes.op, b.classes.op);
    assert_eq!(a.classes.a, b.classes.a);
    assert_eq!(a.classes.b, b.classes.b);
}

#[test]
fn recuento_de_clases_por_tamano() {
    let r = run(6, 4);
    let counts: Vec<u64> = r.sizes.iter().map(|s| s.new_classes).collect();
    assert_eq!(counts, vec![4, 13, 73, 447, 2890, 19069]);
}

#[test]
fn todas_las_clases_tienen_trazas_distintas() {
    let r = run(6, 4);
    let t = Tables::new();
    let mut seen = HashSet::new();
    for id in 0..r.classes.len() as u32 {
        let tr = r.classes.trace(&t, id);
        assert!(
            seen.insert(tr.r),
            "clase repetida: {}",
            enumerate::show_class(&r.classes, id)
        );
    }
}

#[test]
fn coincide_con_el_evaluador_independiente() {
    let r = run(6, 4);
    let v = selftest_enum::validate(&r, u64::MAX, 3); // todas las clases
    assert_eq!(v.classes as usize, r.classes.len());
    assert_eq!(v.mismatches, 0, "{:#?}", v.examples);
}

#[test]
fn el_representante_es_la_forma_mas_pequena() {
    // Σ_{k=0}^{n} k (tamaño 3) aparece antes que n(n+1)/2 (tamaño 7): esta última nunca es clase nueva.
    let r = run(7, 4);
    let shown: Vec<String> = (0..r.classes.len() as u32)
        .map(|id| enumerate::show_class(&r.classes, id))
        .collect();
    assert!(shown.iter().any(|s| s == "sum(k, 0, n, k)"));
    assert!(
        !shown
            .iter()
            .any(|s| s == "n*(n + 1)/2" || s == "(n + 1)*n/2")
    );
}

#[test]
fn se_detiene_si_no_cabe_en_memoria() {
    let r = enumerate::run(8, 4, 2 << 20, 7, |_| {}); // 2 MB
    assert!(r.stopped.is_some());
    assert!(r.classes.by_size.len() - 1 < 8);
}
