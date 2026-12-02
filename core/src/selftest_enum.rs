// SPDX-License-Identifier: GPL-3.0-or-later
//! Validación cruzada del enumerador (fase 0.3).
//!
//! El enumerador calcula las trazas **componiendo** las de los hijos. Aquí se toma una
//! muestra de clases, se reconstruye su expresión y se evalúa con el evaluador
//! independiente de la fase 0.2 ([`crate::fingerprint::trace_full`]), que recorre el
//! árbol entero con aritmética exacta en `i128`. Ambas trazas deben coincidir punto a punto.

use crate::enumerate::{Classes, NP, Report, Tables};
use crate::expr::Arena;
use crate::fingerprint::{Point, Space};
use crate::modp::P;
use crate::rng::Rng;

#[derive(Default, Debug)]
pub struct Validation {
    pub classes: u64,
    pub points: u64,
    pub unknown_ref: u64,
    pub mismatches: u64,
    pub examples: Vec<String>,
}

pub fn validate(rep: &Report, samples: u64, seed: u64) -> Validation {
    let cl: &Classes = &rep.classes;
    let tables = Tables::new();
    let mut rng = Rng::new(seed);
    let mut v = Validation::default();
    if cl.is_empty() {
        return v;
    }
    // Todas las clases si son pocas; si no, una muestra uniforme más todas las de tamaño ≤ 3.
    let ids: Vec<u32> = if (cl.len() as u64) <= samples {
        (0..cl.len() as u32).collect()
    } else {
        let small = cl.by_size.get(3).map_or(0, |r| r.end);
        (0..small)
            .chain((0..samples).map(|_| rng.below(cl.len() as u64) as u32))
            .collect()
    };
    // Cada clase se comprueba por separado, en paralelo; el resultado se combina en orden,
    // así que es determinista.
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let per_class = crate::mine::parallel(ids.len(), threads, |k| {
        let id = ids[k];
        let mut a = Arena::new();
        let n = a.var_index("n").unwrap();
        let nv = a.var(n);
        let e = cl.build(&mut a, id, nv, 0);
        let sp = Space::new(n, 1);
        assert_eq!(sp.points.len(), NP);
        let reference = crate::fingerprint::trace_full(&a, e, &sp);
        let mine = cl.trace(&tables, id);
        let mut c = Validation {
            classes: 1,
            ..Validation::default()
        };
        for i in 0..NP {
            c.points += 1;
            let ok = match (&reference[i], mine.r[i]) {
                (Err(Point::Unknown), _) => {
                    c.unknown_ref += 1;
                    true
                }
                (Ok(d), r) => r != P && d.r == r,
                (Err(Point::Undef), r) => r == P,
                _ => false,
            };
            if !ok {
                c.mismatches += 1;
                if c.examples.len() < 5 {
                    c.examples.push(format!(
                        "{} en n = {i}: referencia {:?}, enumerador {}",
                        a.show(e),
                        reference[i],
                        if mine.r[i] == P {
                            "indefinido".to_string()
                        } else {
                            mine.r[i].to_string()
                        }
                    ));
                }
            }
        }
        c
    });
    for c in per_class {
        v.classes += c.classes;
        v.points += c.points;
        v.unknown_ref += c.unknown_ref;
        v.mismatches += c.mismatches;
        for ex in c.examples {
            if v.examples.len() < 5 {
                v.examples.push(ex);
            }
        }
    }
    v
}
