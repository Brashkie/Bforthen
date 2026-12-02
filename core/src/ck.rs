// SPDX-License-Identifier: GPL-3.0-or-later
//! Enlace con la biblioteca C de algoritmos clásicos (`kernels/c`, prefijo `ck_`).
//!
//! La biblioteca se compila con `zig cc` desde `build.rs` y se enlaza de forma estática.
//! La frontera es mínima: identificadores enteros, cadenas C de solo lectura y un búfer
//! de texto donde C escribe los términos en decimal (sin estructuras compartidas).

use std::ffi::{CStr, c_char, c_int};

use crate::bigint::Int;

unsafe extern "C" {
    fn ck_count() -> c_int;
    fn ck_name(id: c_int) -> *const c_char;
    fn ck_family(id: c_int) -> *const c_char;
    fn ck_desc(id: c_int) -> *const c_char;
    fn ck_order(id: c_int) -> c_int;
    fn ck_order_start(id: c_int) -> c_int;
    fn ck_precursive(id: c_int) -> *const c_char;
    fn ck_terms(id: c_int, count: c_int, buf: *mut c_char, cap: usize) -> c_int;
}

/// Una sucesión del catálogo C.
#[derive(Clone, Debug)]
pub struct Seq {
    pub id: i32,
    pub name: String,
    pub family: String,
    pub desc: String,
    /// Recurrencia lineal declarada por el algoritmo: (orden, desde n).
    pub order: Option<(u64, i64)>,
}

fn text(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    // SAFETY: la biblioteca devuelve punteros a literales estáticos terminados en '\0'.
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

/// Catálogo completo, en el orden de la biblioteca.
pub fn catalog() -> Vec<Seq> {
    // SAFETY: funciones sin estado que solo leen la tabla estática del catálogo.
    let n = unsafe { ck_count() };
    (0..n)
        .map(|id| unsafe {
            let r = ck_order(id);
            Seq {
                id,
                name: text(ck_name(id)),
                family: text(ck_family(id)),
                desc: text(ck_desc(id)),
                order: (r > 0).then(|| (r as u64, ck_order_start(id) as i64)),
            }
        })
        .collect()
}

/// Busca una sucesión por nombre.
pub fn find(name: &str) -> Option<Seq> {
    catalog().into_iter().find(|s| s.name == name)
}

/// Términos a(0), …, a(count − 1) calculados por el algoritmo C (pueden ser menos si un
/// valor excede la aritmética interna de la biblioteca, ~1000 cifras).
pub fn terms(id: i32, count: usize) -> Result<Vec<Int>, String> {
    let count = count.min(10_000);
    let mut cap = 4096 + count * 64;
    loop {
        let mut buf = vec![0u8; cap];
        // SAFETY: `buf` tiene `cap` bytes escribibles; C no escribe más allá de `cap`
        // y termina el texto con '\0'.
        let got = unsafe { ck_terms(id, count as c_int, buf.as_mut_ptr().cast(), cap) };
        if got < 0 {
            return Err(format!("sucesión {id} inexistente"));
        }
        let end = buf.iter().position(|&b| b == 0).unwrap_or(cap);
        let body = std::str::from_utf8(&buf[..end]).map_err(|e| e.to_string())?;
        let vals: Vec<Int> = body
            .lines()
            .map(|l| Int::from_decimal(l).ok_or_else(|| format!("término no válido: {l}")))
            .collect::<Result<_, _>>()?;
        if vals.len() != got as usize {
            return Err(format!("{} términos leídos, {got} anunciados", vals.len()));
        }
        // Si se quedó corto por falta de búfer, se repite con más sitio.
        if (got as usize) < count && end + 1100 >= cap && cap < (64 << 20) {
            cap *= 4;
            continue;
        }
        return Ok(vals);
    }
}

/// Recurrencia P-recursiva declarada por el algoritmo: coeficientes de p_0, …, p_r
/// (cada uno de grado 0 en adelante), con Σ_j p_j(n)·a(n+j) = 0 para todo n ≥ 0.
pub fn precursive(id: i32) -> Option<Vec<Vec<i64>>> {
    // SAFETY: función sin estado que devuelve un literal estático o NULL.
    let p = unsafe { ck_precursive(id) };
    if p.is_null() {
        return None;
    }
    text(p)
        .split(';')
        .map(|poly| {
            poly.split(',')
                .map(|c| c.trim().parse::<i64>().ok())
                .collect::<Option<Vec<i64>>>()
        })
        .collect()
}
