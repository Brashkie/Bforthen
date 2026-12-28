//! Fase 26: el cálculo de A198683 se puede cortar en cualquier punto y retomar desde lo guardado,
//! con exactamente el mismo resultado que sin cortes.

use bforthen::torres::{Guardado, Termino, calcular, calcular_guardando};
use std::time::Duration;

/// El término sin los tiempos (lo único que cambia de una ejecución a otra).
fn huella(t: &[Termino]) -> Vec<String> {
    t.iter()
        .map(|x| {
            let mut x = x.clone();
            x.segundos = [0.0; 3];
            format!("{x:?}")
        })
        .collect()
}

/// Corta el cálculo cada `paso` guardados (guardando tras cada candidato) hasta que acaba.
fn con_cortes(nmax: usize, p: u64, paso: usize, nombre: &str) -> (Vec<Termino>, usize) {
    let ruta =
        std::env::temp_dir().join(format!("bforthen-{nombre}-{}.estado", std::process::id()));
    let _ = std::fs::remove_file(&ruta);
    let g = Guardado {
        ruta: ruta.clone(),
        cada: Duration::ZERO,
        parar_tras: Some(paso),
    };
    let mut cortes = 0;
    let t = loop {
        match calcular_guardando(nmax, p, 16384, Some(&g)) {
            Ok((t, None)) => break t,
            Ok((_, Some(e))) => panic!("fallo: {e}"),
            Err(e) => {
                assert_eq!(e, "interrumpido (prueba)");
                cortes += 1;
            }
        }
    };
    let _ = std::fs::remove_file(&ruta);
    (t, cortes)
}

#[test]
fn cortes_en_cualquier_punto_dan_lo_mismo() {
    let (sin, _) = calcular(10, 256);
    // pasos primos distintos: los cortes caen en la generación, entre normales, entre monstruos y
    // al cerrar cada nivel
    for (paso, nombre) in [(1, "uno"), (7, "siete"), (97, "noventa")] {
        let (con, cortes) = con_cortes(10, 256, paso, nombre);
        assert!(cortes > 5, "paso {paso}: solo {cortes} cortes");
        assert_eq!(huella(&con), huella(&sin), "paso {paso}: {cortes} cortes");
    }
}

#[test]
fn retomar_un_calculo_acabado_y_seguir_mas_alla() {
    let ruta = std::env::temp_dir().join(format!("bforthen-seguir-{}.estado", std::process::id()));
    let _ = std::fs::remove_file(&ruta);
    let g = Guardado {
        ruta: ruta.clone(),
        cada: Duration::from_secs(3600),
        parar_tras: None,
    };
    let (a, _) = calcular_guardando(9, 256, 16384, Some(&g)).unwrap();
    // acabado: retomarlo devuelve lo mismo sin recalcular; y se puede seguir hasta n = 11
    let (b, _) = calcular_guardando(9, 256, 16384, Some(&g)).unwrap();
    assert_eq!(huella(&a), huella(&b));
    let (c, _) = calcular_guardando(11, 256, 16384, Some(&g)).unwrap();
    let (sin, _) = calcular(11, 256);
    assert_eq!(huella(&c), huella(&sin));
    // con otra precisión, el estado no vale
    let e = calcular_guardando(11, 512, 16384, Some(&g)).err().unwrap();
    assert!(e.contains("256 bits"), "{e}");
    // ni si está estropeado
    std::fs::write(&ruta, b"basura").unwrap();
    assert!(calcular_guardando(11, 256, 16384, Some(&g)).is_err());
    let _ = std::fs::remove_file(&ruta);
}

/// En n = 12 hay más de 1000 pares por nivel: los cortes caen también con las muestras ya sorteadas.
#[test]
fn cortes_por_tiempo_hasta_12() {
    let (sin, _) = calcular(12, 256);
    assert!(sin[11].muestras.vecinas.len() == 1000 && sin[11].valor > 2000);
    let ruta = std::env::temp_dir().join(format!("bforthen-doce-{}.estado", std::process::id()));
    let _ = std::fs::remove_file(&ruta);
    let g = Guardado {
        ruta: ruta.clone(),
        cada: Duration::from_millis(150),
        parar_tras: Some(2),
    };
    let mut cortes = 0;
    let con = loop {
        match calcular_guardando(12, 256, 16384, Some(&g)) {
            Ok((t, _)) => break t,
            Err(_) => cortes += 1,
        }
    };
    let _ = std::fs::remove_file(&ruta);
    assert!(cortes > 5, "solo {cortes} cortes");
    assert_eq!(huella(&con), huella(&sin), "{cortes} cortes");
}
