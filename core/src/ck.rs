// SPDX-License-Identifier: GPL-3.0-or-later
//! Binding to the C library of classic algorithms (`kernels/c`, prefix `ck_`).
//!
//! The library is compiled with `zig cc` from `build.rs` and linked statically. The boundary is
//! minimal: integer identifiers, read-only C strings and a text buffer where C writes the terms in
//! decimal (no shared structures).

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

/// A sequence of the C catalog.
#[derive(Clone, Debug)]
pub struct Seq {
    pub id: i32,
    pub name: String,
    pub family: String,
    pub desc: String,
    /// Linear recurrence declared by the algorithm: (order, from n).
    pub order: Option<(u64, i64)>,
}

fn text(p: *const c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    // SAFETY: the library returns pointers to static literals terminated by '\0'.
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

/// The full catalog, in the library's order.
pub fn catalog() -> Vec<Seq> {
    // SAFETY: stateless functions that only read the catalog's static table.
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

/// Looks for a sequence by name.
pub fn find(name: &str) -> Option<Seq> {
    catalog().into_iter().find(|s| s.name == name)
}

/// Terms a(0), …, a(count − 1) computed by the C algorithm (there may be fewer if a value exceeds
/// the library's internal arithmetic, ~1000 digits).
pub fn terms(id: i32, count: usize) -> Result<Vec<Int>, String> {
    let count = count.min(10_000);
    let mut cap = 4096 + count * 64;
    loop {
        let mut buf = vec![0u8; cap];
        // SAFETY: `buf` has `cap` writable bytes; C does not write beyond `cap` and ends the text
        // with '\0'.
        let got = unsafe { ck_terms(id, count as c_int, buf.as_mut_ptr().cast(), cap) };
        if got < 0 {
            return Err(format!("sequence {id} does not exist"));
        }
        let end = buf.iter().position(|&b| b == 0).unwrap_or(cap);
        let body = std::str::from_utf8(&buf[..end]).map_err(|e| e.to_string())?;
        let vals: Vec<Int> = body
            .lines()
            .map(|l| Int::from_decimal(l).ok_or_else(|| format!("invalid term: {l}")))
            .collect::<Result<_, _>>()?;
        if vals.len() != got as usize {
            return Err(format!("{} terms read, {got} announced", vals.len()));
        }
        // If it fell short for lack of buffer, it is repeated with more room.
        if (got as usize) < count && end + 1100 >= cap && cap < (64 << 20) {
            cap *= 4;
            continue;
        }
        return Ok(vals);
    }
}

/// P-recursive recurrence declared by the algorithm: coefficients of p_0, …, p_r (each from degree
/// 0 upwards), with Σ_j p_j(n)·a(n+j) = 0 for every n ≥ 0.
pub fn precursive(id: i32) -> Option<Vec<Vec<i64>>> {
    // SAFETY: a stateless function that returns a static literal or NULL.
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
