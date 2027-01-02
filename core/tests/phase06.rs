// SPDX-License-Identifier: GPL-3.0-or-later
//! Fase 0.6: fracciones continuas polinómicas para constantes (Zig + Fortran).

use bforthen::cf::{self, Cf, Mobius};
use bforthen::zk::{self, Fast};

fn cf(a: &[i64], b: &[i64]) -> Cf {
    Cf::new(a.to_vec(), b.to_vec())
}

#[test]
fn constantes_del_kernel_zig() {
    let c = cf::constants();
    let get = |n: &str| c.iter().find(|x| x.name == n).unwrap().value;
    assert_eq!(get("e"), std::f64::consts::E);
    assert_eq!(get("pi"), std::f64::consts::PI);
    assert_eq!(get("ln2"), std::f64::consts::LN_2);
    assert!((get("zeta2") - std::f64::consts::PI.powi(2) / 6.0).abs() < 1e-15);
    assert!((get("zeta3") - 1.202_056_903_159_594_2).abs() < 1e-15);
}

#[test]
fn evaluacion_rapida_f64() {
    // e − 2 = 1/(1 + 1/(2 + 2/(3 + …)))  ⇒  x = 1/(e − 2)
    match zk::cf_f64(&[1, 1], &[0, 1]) {
        Fast::Converged(x, _) => assert!((x - 1.0 / (std::f64::consts::E - 2.0)).abs() < 1e-14),
        f => panic!("{f:?}"),
    }
    // Brouncker converge como 1/n: sin aceleración no se identificaría
    match zk::cf_f64(&[2], &[1, -4, 4]) {
        Fast::Converged(x, _) => {
            assert!(
                (x - (1.0 + 4.0 / std::f64::consts::PI)).abs() < 1e-12,
                "{x}"
            )
        }
        f => panic!("{f:?}"),
    }
}

#[test]
fn confirmacion_f128_de_las_clasicas() {
    for (name, a, b) in cf::KNOWN {
        let (fast, f) = cf::identify(&cf(a, b), 4);
        assert!(matches!(fast, Fast::Converged(..)), "{name}");
        let f = f.unwrap_or_else(|| panic!("{name} no identificada"));
        let z = f.zig.as_ref().unwrap();
        assert!(z.digits >= 25.0, "{name}: {} cifras", z.digits);
        // Brouncker's fraction is an Euler fraction (Leibniz's series): proved
        let want = if name.starts_with("Brouncker") {
            "PROVED"
        } else {
            "CONJECTURE"
        };
        assert_eq!(f.tag(), want, "{name}");
        assert_eq!(f.known, Some(name));
    }
    // una transformación falsa no coincide en f128
    let z = zk::cf_f128_check(&[1, 1], &[0, 1], 0, [1, 0, -2, 2]).unwrap();
    assert!(z.digits < 2.0);
}

#[test]
fn verificador_fortran_independiente() {
    if cf::fortran_path().is_none() {
        eprintln!("verificador Fortran no disponible: se omite");
        return;
    }
    let pi = "pi".to_string();
    let reqs = vec![
        (
            cf(&[2], &[1, -4, 4]),
            pi.clone(),
            Mobius {
                p: 4,
                q: 1,
                r: 0,
                s: 1,
            },
        ),
        (
            cf(&[2], &[1, -4, 4]),
            pi,
            Mobius {
                p: 4,
                q: 1,
                r: 0,
                s: 2,
            },
        ),
        (
            cf(&[5, 27, 51, 34], &[0, 0, 0, 0, 0, 0, -1]),
            "zeta3".into(),
            Mobius {
                p: 6,
                q: 0,
                r: 0,
                s: 1,
            },
        ),
    ];
    let r = cf::fortran_verify(&reqs, 2);
    assert_eq!(r.len(), 3);
    assert!(r[0].unwrap() >= 25.0, "{r:?}");
    assert!(r[1].unwrap() < 2.0, "{r:?}");
    assert!(r[2].unwrap() >= 28.0, "{r:?}");
}

#[test]
fn polinomios_desde_expresiones() {
    assert_eq!(
        cf::poly_coeffs("34*n^3+51*n^2+27*n+5").unwrap(),
        [5, 27, 51, 34]
    );
    assert_eq!(cf::poly_coeffs("(2*n-1)^2").unwrap(), [1, -4, 4]);
    assert_eq!(cf::poly_coeffs("-n^6").unwrap(), [0, 0, 0, 0, 0, 0, -1]);
    assert_eq!(cf::poly_coeffs("7").unwrap(), [7]);
    assert!(cf::poly_coeffs("n/2").is_err());
    assert!(cf::poly_coeffs("2^n").is_err());
    assert_eq!(cf::show_poly(&[5, 27, 51, 34]), "34n³ + 51n² + 27n + 5");
    assert_eq!(cf::show_poly(&[1, -4, 4]), "4n² − 4n + 1");
    assert_eq!(cf::show_poly(&[0, 0, 0, 0, 0, 0, -1]), "−n⁶");
}

#[test]
fn colas_y_transformaciones() {
    // la cola de la fracción de e (a = n + 1) es la de a = n + 2, b = n + 1
    let c = cf(&[2, 1], &[1, 1]);
    assert_eq!(c.shifted_back(), cf(&[1, 1], &[0, 1]));
    assert_eq!(cf::known(&c), Some(cf::KNOWN[0].0));
    let m = Mobius {
        p: 1,
        q: 0,
        r: -2,
        s: 1,
    };
    assert_eq!(m.show("e"), "1/(e − 2)");
    assert_eq!(
        Mobius {
            p: 4,
            q: 1,
            r: 0,
            s: 1
        }
        .show("π"),
        "(4 + π)/π"
    );
    // la tabla encuentra la transformación más sencilla
    let consts = cf::constants();
    let t = cf::Table::new(&consts, 4);
    let (ci, m) = t.lookup(1.0 / (std::f64::consts::E - 2.0), 1e-12).unwrap();
    assert_eq!(
        (consts[ci].name.as_str(), m),
        (
            "e",
            Mobius {
                p: 1,
                q: 0,
                r: -2,
                s: 1
            }
        )
    );
    assert!(t.lookup(1.234_567_890_123, 1e-12).is_none());
}

#[test]
fn la_busqueda_redescubre_las_clasicas() {
    let r = cf::search(5, 8);
    for (name, a, b) in cf::KNOWN {
        let f = r
            .findings
            .iter()
            .find(|f| f.cf.a == a && f.cf.b == b)
            .unwrap_or_else(|| panic!("{name} no redescubierta"));
        let want = if name.starts_with("Brouncker") {
            "PROVED"
        } else {
            "CONJECTURE"
        };
        assert_eq!(f.tag(), want, "{name}");
        assert!(f.digits() >= cf::MIN_DIGITS);
    }
    assert!(r.findings.iter().all(|f| f.primary));
    assert!(r.findings.iter().all(|f| f.tag() != "REFUTED"));
    let line = cf::log_line("2026-12-01T00:00:00Z", &r.findings[0]);
    assert!(line.contains("fraction") && line.contains("→"));
}
