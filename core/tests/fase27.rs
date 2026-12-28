//! Fase 27: la pausa (Ctrl+C) guarda el avance y el cálculo sigue después con el mismo resultado.
//! Va aparte porque la pausa es global al proceso.

use bforthen::torres::{Guardado, PAUSA, PAUSADO, calcular, calcular_guardando};
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

#[test]
fn pausar_y_seguir_da_lo_mismo() {
    let (sin, _) = calcular(12, 256);
    let ruta = std::env::temp_dir().join(format!("bforthen-pausa-{}.estado", std::process::id()));
    let _ = std::fs::remove_file(&ruta);
    let g = Guardado {
        ruta: ruta.clone(),
        cada: Duration::from_secs(3600),
        parar_tras: None,
    };
    let mut pausas = 0;
    let con = loop {
        // pausa cada vez más tarde: la generación de un nivel no se guarda a medias, así que pausar
        // siempre antes de que acabe no avanzaría
        let espera = Duration::from_millis(100 + 100 * pausas);
        let h = std::thread::spawn(move || {
            std::thread::sleep(espera);
            PAUSA.store(true, Relaxed);
        });
        let r = calcular_guardando(12, 256, 16384, Some(&g));
        h.join().unwrap();
        PAUSA.store(false, Relaxed);
        match r {
            Ok((t, _)) => break t,
            Err(e) => {
                assert_eq!(e, PAUSADO);
                pausas += 1;
                assert!(pausas < 200, "no avanza");
            }
        }
    };
    let _ = std::fs::remove_file(&ruta);
    assert!(pausas >= 3, "solo {pausas} pausas");
    let huella = |t: &[bforthen::torres::Termino]| {
        t.iter()
            .map(|x| {
                let mut x = x.clone();
                x.segundos = [0.0; 3];
                format!("{x:?}")
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(huella(&con), huella(&sin), "{pausas} pausas");
}
