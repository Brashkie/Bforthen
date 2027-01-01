// SPDX-License-Identifier: GPL-3.0-or-later
//! Barra de progreso de las sesiones autónomas.

use bforthen::progress::{hms, render};

#[test]
fn formato_de_la_barra() {
    assert_eq!(hms(0), "0:00:00");
    assert_eq!(hms(3 * 3600 + 5 * 60 + 9), "3:05:09");

    // empieza vacía
    let s = render(0, 3 * 3600, 0, 24 * 3600, None);
    assert!(
        s.contains("  0% · faltan 3:00:00 de 3 h · total 0.0/24 h"),
        "{s}"
    );
    assert_eq!(s.matches('█').count(), 0);

    // a mitad de sesión, con horas ya acumuladas y una tarea en curso
    let s = render(5400, 3 * 3600, 6648, 24 * 3600, Some(("evolutiva", 250)));
    assert!(s.contains(" 50% · faltan 1:30:00 de 3 h"), "{s}");
    assert!(s.contains("total 3.3/24 h"), "{s}");
    assert!(s.ends_with("· evolutiva 4:10"), "{s}");
    assert_eq!(s.matches('█').count(), 6);

    // pasada la hora: 100 % sin desbordar, a la espera de la última tarea
    let s = render(
        3 * 3600 + 120,
        3 * 3600,
        0,
        24 * 3600,
        Some(("matrices", 599)),
    );
    assert!(s.contains("100% · terminando la última tarea"), "{s}");
    assert_eq!(s.matches('█').count(), 12);

    // cabe en una terminal de 80 columnas (una línea que se parte no se puede redibujar)
    let s = render(5400, 3 * 3600, 80000, 24 * 3600, Some(("integridad", 599)));
    assert!(s.chars().count() <= 80, "{} > 80: {s}", s.chars().count());
}
