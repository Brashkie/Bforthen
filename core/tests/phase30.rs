// SPDX-License-Identifier: GPL-3.0-or-later
//! Ruido azul para Edilpir (`azul.rs`): la copia del muestreo de `trace.zig` cumple la misma
//! propiedad que su prueba («las muestras se reparten solas»), ΔE del intercambio coincide con
//! recalcular la energía, y la búsqueda solo cambia semillas de sitio y baja la energía.

use bforthen::bluenoise::{self, uso};

/// Como `trace.zig`: las 2^k primeras muestras dejan una en cada rectángulo de área 2^−k, en
/// cualquier píxel, rebote y uso.
#[test]
fn las_muestras_se_reparten_solas() {
    for (u, x) in [(uso::FILM, 0u32), (uso::WAY, 7), (uso::SPOT, 900)] {
        let sem = bluenoise::semilla_hash(x, 3);
        for bounce in 0..4 {
            for k in [4u32, 6, 8] {
                let many = 1usize << k;
                for wide in 0..=k {
                    let columns = (1u64 << wide) as f64;
                    let rows = many as f64 / columns;
                    let mut taken = vec![false; many];
                    for s in 0..many {
                        let p =
                            bluenoise::mover(sem, bounce, u, bluenoise::punto(s as u32, bounce, u));
                        let (a, b) = (bluenoise::parte(p[0]), bluenoise::parte(p[1]));
                        let cell = ((a * columns).floor() + (b * rows).floor() * columns) as usize;
                        assert!(!taken[cell], "uso {u}, rebote {bounce}, 2^{k}, {wide}");
                        taken[cell] = true;
                    }
                }
            }
        }
    }
}

/// splitmix64 da su valor conocido, y mover dos veces con la misma semilla deja el punto igual
/// (es un XOR).
#[test]
fn valores_fijos_del_muestreo() {
    assert_eq!(bluenoise::scatter(0), 0xe220_a839_7b1d_cdaf);
    assert_eq!(bluenoise::semilla_hash(0, 0), bluenoise::scatter(u64::MAX));
    let p = bluenoise::punto(3, 1, uso::WAY);
    let sem = bluenoise::semilla_hash(5, 9);
    let q = bluenoise::mover(sem, 1, uso::WAY, p);
    assert_ne!(p, q);
    assert_eq!(bluenoise::mover(sem, 1, uso::WAY, q), p);
}

/// ΔE calculado en O(d) es la diferencia de energía de verdad, y tras muchos intercambios C sigue
/// al día. En un mosaico pequeño (16×16).
#[test]
fn delta_coincide_con_la_energia() {
    let lado = 16;
    let semillas = bluenoise::semillas_de_hoy(lado);
    let ent = bluenoise::entrenamiento(7);
    let filas = bluenoise::errores(&semillas, &ent[..20], &[1, 4], 4);
    let mut r = bluenoise::Reparto::new(lado, &filas);
    let mut rng = bforthen::rng::Rng::new(11);
    for _ in 0..40 {
        let i = rng.below((lado * lado) as u64) as usize;
        let j = rng.below((lado * lado) as u64) as usize;
        if i == j {
            continue;
        }
        let antes = r.energia();
        let dl = r.delta(i, j);
        r.cambiar(i, j);
        let despues = r.energia();
        assert!(
            ((despues - antes) - dl).abs() <= 1e-3 * (1.0 + antes.abs()),
            "ΔE {dl} frente a {}",
            despues - antes
        );
    }
    // C acumulado frente a C recalculado
    let e1 = r.energia();
    r.rehacer();
    assert!((r.energia() - e1).abs() <= 1e-3 * e1.abs());
}

/// La búsqueda baja la energía y deja una permutación de las mismas semillas.
#[test]
fn la_busqueda_solo_cambia_de_sitio() {
    let lado = 16;
    let semillas = bluenoise::semillas_de_hoy(lado);
    let ent = bluenoise::entrenamiento(3);
    let filas = bluenoise::errores(&semillas, &ent, &bluenoise::MUESTRAS_ENTRENAMIENTO, 4);
    let mut r = bluenoise::Reparto::new(lado, &filas);
    let e0 = r.energia();
    r.optimizar(60, 5, |_, _| {});
    assert!(r.energia() < 0.8 * e0, "{e0} → {}", r.energia());
    let mut p = r.perm.clone();
    p.sort_unstable();
    assert_eq!(p, (0..(lado * lado) as u32).collect::<Vec<_>>());
    // el error por píxel no cambia: misma media cuadrática antes y después
    let hoy: Vec<u32> = (0..(lado * lado) as u32).collect();
    let a = bluenoise::informe(lado, &filas, &hoy, 5);
    let b = bluenoise::informe(lado, &filas, &r.perm, 5);
    for (x, y) in a.iter().zip(&b) {
        assert!((x[0] - y[0]).abs() < 1e-12);
    }
}
