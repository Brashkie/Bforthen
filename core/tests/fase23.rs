// SPDX-License-Identifier: GPL-3.0-or-later
//! Contraste de los monstruos de OEIS A198683 en Ada (`verify/ada/bforthen_torres.adb`): otra
//! aritmética y otras reglas. Sin GNAT se omite.

use bforthen::ada;

/// Todas las torres de n letras (sin quitar repetidos), en notación prefija.
fn torres(n: usize) -> Vec<Vec<String>> {
    let mut t: Vec<Vec<String>> = vec![vec![], vec!["i".into()]];
    for m in 2..=n {
        let v = (1..m)
            .flat_map(|k| {
                t[k].iter()
                    .flat_map(|z| t[m - k].iter().map(move |w| format!("^{z}{w}")))
                    .collect::<Vec<_>>()
            })
            .collect();
        t.push(v);
    }
    t
}

/// Ada, sin ayuda de Rust, reproduce los términos publicados agrupando todas las torres por su
/// valor numérico (Catalan(8) = 1430 torres en n = 9).
#[test]
fn ada_reproduce_oeis_hasta_9() {
    if ada::path().is_none() {
        eprintln!("sin GNAT: se omite");
        return;
    }
    let oeis = [1, 1, 2, 3, 7, 15, 34, 77, 187];
    for (n, t) in torres(9).iter().enumerate().skip(1) {
        let mut c: Vec<usize> = ada::clasificar(t)
            .unwrap()
            .into_iter()
            .map(|x| x.1)
            .collect();
        c.sort_unstable();
        c.dedup();
        assert_eq!(c.len(), oeis[n - 1], "n = {n}");
    }
}

#[test]
fn ada_da_la_misma_particion_de_monstruos_hasta_14() {
    if ada::path().is_none() {
        eprintln!("sin GNAT: se omite");
        return;
    }
    let (mut t, _) = bforthen::torres::calcular(14, 256);
    let c = ada::contrastar(&t).unwrap();
    assert_eq!(
        c.iter().map(|x| x.clases_ada).collect::<Vec<_>>(),
        [1, 5, 31]
    );
    assert!(c.iter().all(|x| x.coincide()), "{c:?}");
    // ((i^i)^B)^i = ((i^B)^i)^i con B incalculable: confirmada sustituyendo B al azar
    assert_eq!(c[2].por_sustitucion, 1);
    // control: (i^i)^B = (i^B)^i no vale para todo B
    let b = "^i^i^i^^^iii^i^^ii^ii";
    let r = ada::clasificar(&[format!("? ^^ii{b} ^^i{b}i")]).unwrap();
    assert_eq!(r[0].0, "distintos");
    // el repetido que se escapó, (i^W)^i = (i^i)^W: si Rust no lo fusiona, Ada lo señala
    for (i, x) in t[13].candidatos_monstruo.iter_mut().enumerate() {
        x.1 = i;
    }
    let c = ada::contrastar(&t).unwrap();
    assert_eq!(c[2].solo_ada.len(), 1);
    // y al revés: una fusión falsa la señala como «solo Rust»
    for x in &mut t[12].candidatos_monstruo {
        x.1 = 0;
    }
    let c = ada::contrastar(&t).unwrap();
    assert_eq!(c[1].solo_rust.len(), 4);
}
