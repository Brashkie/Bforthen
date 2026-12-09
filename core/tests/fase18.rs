// SPDX-License-Identifier: GPL-3.0-or-later
//! Verificador independiente en Fortran para los algoritmos de matrices: coincide con las
//! ecuaciones de Brent de Rust en algoritmos correctos y rechaza los rotos.

use bforthen::rng::Rng;
use bforthen::tensor::{self, Scheme};

fn fortran_available() -> bool {
    let ok = bforthen::fortran::path().is_some();
    if !ok {
        eprintln!("sin gfortran: se omite la comprobación Fortran");
    }
    ok
}

#[test]
fn fortran_acepta_algoritmos_correctos() {
    if !fortran_available() {
        return;
    }
    let strassen = tensor::walk(2, 2, 2, 7, 3, 1_000_000, 200_000).best;
    assert_eq!(strassen.rank(), 7);
    let schemes = [
        Scheme::standard(1, 1, 1),
        Scheme::standard(2, 3, 4),
        strassen.kron(&strassen),
        tensor::seed_scheme(5, 5, 5, 7, 4).unwrap(),
        tensor::walk(2, 3, 4, 20, 5, 3_000_000, 200_000).best,
        strassen,
    ];
    for s in &schemes {
        assert!(s.is_correct());
        assert_eq!(
            tensor::fortran_check(s),
            Some(true),
            "{}x{}x{}",
            s.n,
            s.m,
            s.p
        );
    }
}

#[test]
fn fortran_rechaza_algoritmos_rotos_igual_que_rust() {
    if !fortran_available() {
        return;
    }
    let mut rng = Rng::new(18);
    let base = [
        tensor::walk(2, 2, 2, 7, 3, 1_000_000, 200_000).best,
        tensor::walk(3, 3, 3, 1, 9, 50_000, 200_000).best,
        tensor::seed_scheme(4, 4, 5, 3, 4).unwrap(),
    ];
    let mut broken = 0;
    for i in 0..300 {
        let mut s = base[i % base.len()].clone();
        // un coeficiente cambiado, o un término quitado
        if rng.below(4) == 0 {
            let t = rng.below(s.rank() as u64) as usize;
            s.terms.remove(t);
        } else {
            let t = rng.below(s.rank() as u64) as usize;
            let f = rng.below(3) as usize;
            let j = rng.below(s.terms[t][f].len() as u64) as usize;
            let old = s.terms[t][f][j];
            s.terms[t][f][j] = [-1, 0, 1, 2][(rng.below(3) as usize + 1 + (old + 1) as usize) % 4];
        }
        let rust = s.is_correct();
        broken += usize::from(!rust);
        assert_eq!(tensor::fortran_check(&s), Some(rust), "caso {i}");
    }
    assert!(broken > 250, "solo {broken} rotos");
}

#[test]
fn la_linea_del_registro_dice_que_fortran_comprobo() {
    if !fortran_available() {
        return;
    }
    let s = tensor::walk(2, 2, 2, 7, 1, 1_000_000, 200_000).best;
    let l = tensor::log_line("F", &s);
    assert!(
        l.contains("[ecuaciones de Brent 64/64; Fortran: todas]"),
        "{l}"
    );
}
