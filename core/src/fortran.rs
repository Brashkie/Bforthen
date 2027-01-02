// SPDX-License-Identifier: GPL-3.0-or-later
//! Independent verifier in Fortran (`verify/fortran/cfverify.f90`): a separate process, in another
//! language, that checks what the core accepts. That way an error in Rust or in Zig cannot
//! "confirm itself".
//!
//! Today it verifies continued fractions (real(16), see [`crate::cf`]), matrix-multiplication
//! algorithms (Brent equations, see [`crate::tensor::fortran_check`]) and the terms of OEIS A198683
//! up to n = 11 ([`crate::towers`]).
//! It is optional: if `build.rs` did not find `gfortran`, everything works and these queries answer
//! `None`.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use crate::mine::parallel;

/// Path of the verifier compiled by `build.rs` (`None` if there is no gfortran).
pub fn path() -> Option<&'static str> {
    let p = env!("BFORTHEN_CFVERIFY");
    (!p.is_empty() && std::path::Path::new(p).exists()).then_some(p)
}

/// Third route for OEIS A198683, in Fortran `complex(16)` (request `TI`): a(1..=n), the smallest
/// relative separation between distinct classes and the doubtful candidates (outside the range of
/// real(16) or with |E| too large to decide Re E mod 4). `None` without gfortran. With 113 bits it
/// is conclusive up to n = 11: at n = 12 there are pairs that agree to more than 24 digits.
pub fn towers(n: usize) -> Option<(Vec<usize>, f64, usize)> {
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

/// Sends the requests (one per line) spread over `procs` processes and returns the answer to each
/// one, in order; `None` where the verifier is missing or did not answer.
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
            // write from another thread, so it does not block if the output fills its pipe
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
