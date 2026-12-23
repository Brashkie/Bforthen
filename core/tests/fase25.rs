// SPDX-License-Identifier: GPL-3.0-or-later
//! A198683: la franja de normales que se comparan con cada monstruo (`torres::franja_normales`) debe
//! contener todos los que la comparación completa no da por distintos. Con `BF_COMPROBAR_FRANJA`, el
//! cálculo lo comprueba normal a normal y se detiene si falla.

#[test]
fn franja_de_monstruos_completa_hasta_15() {
    // SAFETY: este archivo de pruebas solo tiene esta función, así que ningún otro hilo lee el
    // entorno mientras se cambia
    unsafe { std::env::set_var("BF_COMPROBAR_FRANJA", "1") };
    let (t, fallo) = bforthen::torres::calcular(15, 256);
    assert!(fallo.is_none());
    // los mismos valores y cotas que con la comparación completa
    let v: Vec<(usize, usize)> = t[12..].iter().map(|x| (x.valor, x.cota)).collect();
    assert_eq!(v, [(7541, 7540), (19619, 19606), (51491, 51429)]);
}

/// Lo mismo en n = 16, donde aparece el caso que se escapó a la primera versión: un «casi» con
/// Im E₀ = 1,8·10⁻⁷⁸ ± 4·10⁻⁷⁸ frente a un normal real. Unos 4 minutos en release:
/// `cargo test --release --test fase25 -- --ignored`.
#[test]
#[ignore]
fn franja_de_monstruos_completa_hasta_16() {
    // SAFETY: como arriba (las pruebas de este archivo solo escriben el mismo valor)
    unsafe { std::env::set_var("BF_COMPROBAR_FRANJA", "1") };
    let (t, fallo) = bforthen::torres::calcular(16, 256);
    assert!(fallo.is_none());
    assert_eq!((t[15].valor, t[15].cota), (136448, 136001));
}
