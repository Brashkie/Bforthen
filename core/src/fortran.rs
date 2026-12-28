// SPDX-License-Identifier: GPL-3.0-or-later
//! Verificador independiente en Fortran (`verify/fortran/cfverify.f90`): un proceso aparte,
//! en otro lenguaje, que comprueba lo que el núcleo da por bueno. Así un error en Rust o en
//! Zig no puede «confirmarse a sí mismo».
//!
//! Hoy verifica fracciones continuas (real(16), ver [`crate::cf`]), algoritmos de
//! multiplicación de matrices (ecuaciones de Brent, ver [`crate::tensor::fortran_check`]) y
//! los términos de OEIS A198683 hasta n = 11 ([`torres`]).
//! Es opcional: si `build.rs` no encontró `gfortran`, todo funciona y estas consultas
//! responden `None`.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use crate::mine::parallel;

/// Ruta del verificador compilado por `build.rs` (`None` si no hay gfortran).
pub fn path() -> Option<&'static str> {
    let p = env!("BFORTHEN_CFVERIFY");
    (!p.is_empty() && std::path::Path::new(p).exists()).then_some(p)
}

/// Tercera vía para OEIS A198683, en Fortran `complex(16)` (petición `TI`): a(1..=n), la menor
/// separación relativa entre clases distintas y los candidatos dudosos (fuera del rango de
/// real(16) o con |E| demasiado grande para decidir Re E mód 4). `None` sin gfortran. Con
/// 113 bits es concluyente hasta n = 11: en n = 12 hay pares que coinciden en más de 24 cifras.
pub fn torres(n: usize) -> Option<(Vec<usize>, f64, usize)> {
    let r = query(&[format!("TI {n}")], 1).pop()??;
    let mut it = r.split_whitespace();
    if it.next()? != "OK" {
        return None;
    }
    let v: Vec<&str> = it.collect();
    if v.len() != n + 2 {
        return None;
    }
    let terms = v[..n]
        .iter()
        .map(|x| x.parse().ok())
        .collect::<Option<Vec<usize>>>()?;
    Some((terms, v[n].parse().ok()?, v[n + 1].parse().ok()?))
}

/// Envía las peticiones (una por línea) repartidas entre `procs` procesos y devuelve la
/// respuesta de cada una, en orden; `None` donde el verificador no está o no respondió.
pub fn query(reqs: &[String], procs: usize) -> Vec<Option<String>> {
    let Some(exe) = path() else {
        return vec![None; reqs.len()];
    };
    let procs = procs.clamp(1, 16).min(reqs.len().max(1));
    let chunk = reqs.len().div_ceil(procs);
    let parts: Vec<Vec<Option<String>>> = parallel(procs, procs, |i| {
        let slice = &reqs[(i * chunk).min(reqs.len())..((i + 1) * chunk).min(reqs.len())];
        if slice.is_empty() {
            return vec![];
        }
        let run = || -> Option<Vec<Option<String>>> {
            let mut child = Command::new(exe)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .ok()?;
            let mut input = String::new();
            for r in slice {
                input.push_str(r);
                input.push('\n');
            }
            let mut stdin = child.stdin.take()?;
            // escritura en otro hilo: así no se bloquea si la salida llena su tubería
            let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
            let out = BufReader::new(child.stdout.take()?);
            let res: Vec<Option<String>> = out.lines().map(Result::ok).collect();
            let _ = writer.join();
            let _ = child.wait();
            Some(res)
        };
        let mut r = run().unwrap_or_default();
        r.resize(slice.len(), None);
        r
    });
    parts.into_iter().flatten().collect()
}
