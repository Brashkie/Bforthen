// SPDX-License-Identifier: GPL-3.0-or-later
//! Fase 1.0: ejecución autónoma (estado reanudable, registros, récords y tareas con límite).
//!
//! Estas pruebas no escriben en `discoveries/`: la ejecución completa se comprueba con
//! `bforthen autonomous <horas>`.

use std::time::{Duration, Instant};

use bforthen::autonomous::State;
use bforthen::{ck, fit, registry, sortnet, tensor};

#[test]
fn estado_reanudable() {
    let text = "inicio=2026-12-01T20:00:00Z\nfin_unix=1796000000\nciclo=7\nsemilla=42\nhoras=24\n";
    let s = State::parse(text).unwrap();
    assert_eq!(s.cycle, 7);
    assert_eq!(s.seed, 42);
    assert_eq!(s.end_unix, 1_796_000_000);
    assert_eq!(s.hours, 24.0);
    assert!(State::parse("ciclo=1\n").is_none());
}

#[test]
fn claves_de_registro() {
    let a = "2026-12-01T10:00:00Z  CONJECTURE  evolutionary  pell  a(n) = x  [size 16]";
    let b = "2026-12-02T11:11:11Z  CONJECTURE  evolutionary  pell  a(n) = x  [size 16; other]";
    assert_eq!(registry::key(a), registry::key(b));
    let c = "2026-12-01T10:00:00Z  CONJECTURE  evolutionary  pell  a(n) = y  [size 16]";
    assert_ne!(registry::key(a), registry::key(c));
    // the padding of the shorter states does not create empty fields
    let d = "2026-12-01T10:00:00Z  PROVED      evolutionary  pell  a(n) = x  [size 16]";
    assert_eq!(
        registry::fields(d),
        [
            "2026-12-01T10:00:00Z",
            "PROVED",
            "evolutionary",
            "pell",
            "a(n) = x",
            "[size 16]"
        ]
    );
    assert_eq!(registry::binary_fingerprint().len(), 16);
}

#[test]
fn mejores_conocidos_y_lineas() {
    assert_eq!(tensor::best_known(2, 2, 2), Some(7));
    assert_eq!(tensor::best_known(4, 3, 3), Some(29)); // simétrico
    assert_eq!(tensor::best_known(5, 5, 5), Some(93));
    assert_eq!(tensor::best_known(5, 4, 4), Some(61)); // simétrico
    assert_eq!(tensor::best_known(6, 6, 6), None);
    // contrastado con el catálogo de Sedoglavic: AlphaEvolve bajó 4×4·4×4 a 48
    assert_eq!(tensor::best_known(4, 4, 4), Some(48));
    assert_eq!(tensor::best_known(5, 4, 3), Some(47)); // simétrico
    let s = tensor::walk(2, 2, 2, 7, 1, 1_000_000, 200_000).best;
    let l = tensor::log_line("F", &s);
    assert!(
        l.starts_with("F  PROVED      matrices 2x2x2  7 products"),
        "{l}"
    );
    assert!(l.contains("[Brent equations 64/64"));
    let net = vec![(0, 1), (2, 3), (0, 2), (1, 3), (1, 2)];
    let r = sortnet::NetResult {
        n: 4,
        size: 5,
        depth: 3,
        proved: true,
        net,
        tries: 1,
        elapsed: Duration::ZERO,
    };
    let l = sortnet::log_line("F", &r);
    assert!(
        l.starts_with("F  PROVED      sorting-network n=4  5 comparators"),
        "{l}"
    );
}

#[test]
fn paseo_con_limite_de_tiempo() {
    // 3×3 con objetivo inalcanzable (1): debe parar por tiempo
    let t = Instant::now();
    let r = tensor::walk_until(
        3,
        3,
        3,
        1,
        5,
        u64::MAX / 64,
        200_000,
        Some(Instant::now() + Duration::from_secs(2)),
        2,
    );
    assert!(t.elapsed() < Duration::from_secs(10), "{:?}", t.elapsed());
    assert!(r.best.is_correct());
    assert!(r.best.rank() <= 27);
}

#[test]
fn paso_evolutivo_completo() {
    let seq = ck::find("jacobsthal").unwrap();
    let terms = ck::terms(seq.id, fit::DEFAULT_TERMS).unwrap();
    let r = fit::evolve_sequence(&seq, &terms, 60, 7, 4).unwrap();
    assert!(
        r.outcome.solved(),
        "{}/{}",
        r.outcome.hits,
        r.outcome.points
    );
    let v = r.verdict.as_ref().unwrap();
    assert_ne!(v.tag(), "REFUTED");
    let line = fit::evo_log_line("F", &seq, &r).unwrap();
    assert!(line.contains("evolutionary  jacobsthal  a(n) = "), "{line}");
}
