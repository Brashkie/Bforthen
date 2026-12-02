// SPDX-License-Identifier: GPL-3.0-or-later
//! Enlace con los kernels Zig (`kernels/zig/zk.zig`, prefijo `zk_`).
//!
//! Zig evalúa fracciones continuas polinómicas con aceleración de convergencia, en `f64`
//! (búsqueda) y en `f128` (confirmación, ~34 cifras), y calcula las constantes de
//! referencia en `f128`. La frontera solo usa enteros, `f64` y búferes de texto.

use std::ffi::{CStr, c_char, c_int};

unsafe extern "C" {
    fn zk_const_count() -> c_int;
    fn zk_const_name(id: c_int) -> *const c_char;
    fn zk_const_f64(id: c_int) -> f64;
    fn zk_cf_f64(
        a: *const i64,
        na: usize,
        b: *const i64,
        nb: usize,
        out: *mut f64,
        rel_err: *mut f64,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn zk_cf_f128_check(
        a: *const i64,
        na: usize,
        b: *const i64,
        nb: usize,
        const_id: c_int,
        p: i64,
        q: i64,
        r: i64,
        s: i64,
        digits: *mut f64,
        conv: *mut f64,
        buf: *mut c_char,
        cap: usize,
    ) -> c_int;
}

/// Constantes de referencia del kernel: (id, nombre, valor en f64).
pub fn constants() -> Vec<(i32, String, f64)> {
    // SAFETY: funciones puras; los nombres son literales estáticos terminados en '\0'.
    unsafe {
        (0..zk_const_count())
            .map(|id| {
                let name = CStr::from_ptr(zk_const_name(id))
                    .to_string_lossy()
                    .into_owned();
                (id, name, zk_const_f64(id))
            })
            .collect()
    }
}

/// Resultado de la evaluación rápida en f64.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fast {
    /// Valor acelerado y error relativo estimado (≤ 10⁻¹⁰).
    Converged(f64, f64),
    /// Algún convergente no es finito (denominador nulo, desbordamiento).
    Diverged,
    /// No converge lo bastante con la profundidad de búsqueda.
    Slow(f64, f64),
}

fn nonempty(c: &[i64]) -> bool {
    !c.is_empty() && c.len() <= 16
}

/// Evalúa la fracción en f64. `a` y `b`: coeficientes en orden ascendente.
pub fn cf_f64(a: &[i64], b: &[i64]) -> Fast {
    assert!(nonempty(a) && nonempty(b));
    let (mut v, mut e) = (0.0, 0.0);
    // SAFETY: punteros válidos durante la llamada, con sus longitudes; la función no los guarda.
    let st = unsafe { zk_cf_f64(a.as_ptr(), a.len(), b.as_ptr(), b.len(), &mut v, &mut e) };
    match st {
        0 => Fast::Converged(v, e),
        1 => Fast::Diverged,
        _ => Fast::Slow(v, e),
    }
}

/// Confirmación en f128 de `fracción = (p + q·c) / (r + s·c)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Check128 {
    /// Cifras de coincidencia con la constante transformada.
    pub digits: f64,
    /// Cifras de convergencia de la propia fracción (estimación del error de aceleración).
    pub convergence: f64,
    /// Valor de la fracción en f128, 34 cifras.
    pub value: String,
}

pub fn cf_f128_check(a: &[i64], b: &[i64], const_id: i32, m: [i64; 4]) -> Option<Check128> {
    assert!(nonempty(a) && nonempty(b));
    let (mut d, mut c) = (0.0, 0.0);
    let mut buf = [0u8; 80];
    // SAFETY: punteros válidos durante la llamada; `buf` tiene `buf.len()` bytes y Zig
    // escribe como mucho `cap − 1` más el '\0'.
    let st = unsafe {
        zk_cf_f128_check(
            a.as_ptr(),
            a.len(),
            b.as_ptr(),
            b.len(),
            const_id,
            m[0],
            m[1],
            m[2],
            m[3],
            &mut d,
            &mut c,
            buf.as_mut_ptr().cast(),
            buf.len(),
        )
    };
    if st != 0 {
        return None;
    }
    let end = buf.iter().position(|&x| x == 0).unwrap_or(buf.len());
    Some(Check128 {
        digits: d,
        convergence: c,
        value: String::from_utf8_lossy(&buf[..end]).into_owned(),
    })
}
