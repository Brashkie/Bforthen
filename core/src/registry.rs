// SPDX-License-Identifier: GPL-3.0-or-later
//! Logs of findings (`discoveries/*.log`): lines are only appended, never rewritten.
//!
//! Common format of a line: `date  STATE  kind  …  [evidence]`, with fields separated by two
//! spaces. Two lines are the same finding if they agree without the date and the evidence.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;

/// Looks for the `discoveries/` folder in the current directory or in its parents.
pub fn discoveries_dir() -> Option<PathBuf> {
    let mut d = std::env::current_dir().ok()?;
    loop {
        let c = d.join("discoveries");
        if c.is_dir() {
            return Some(c);
        }
        if !d.pop() {
            return None;
        }
    }
}

/// Fields of a line: separated by two or more spaces (the state is padded to 10 characters, so
/// a plain `split("  ")` would give empty fields after the shorter states).
pub fn fields(line: &str) -> Vec<&str> {
    line.split("  ")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

/// Key of a line: without the date (first field) and the evidence (from `  [`).
pub fn key(line: &str) -> &str {
    let rest = line.split_once("  ").map_or(line, |x| x.1);
    rest.split("  [").next().unwrap_or(rest)
}

/// Appends to the log `name` the lines that are not there yet (by [`key`]). Returns how many.
pub fn append_unique(name: &str, lines: &[String]) -> Result<usize, String> {
    let Some(dir) = discoveries_dir() else {
        return Ok(0);
    };
    let path = dir.join(name);
    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    let mut seen: std::collections::HashSet<String> =
        existing.lines().map(|l| key(l).to_string()).collect();
    let mut text = String::new();
    let mut added = 0;
    for l in lines {
        if seen.insert(key(l).to_string()) {
            text.push_str(l);
            text.push('\n');
            added += 1;
        }
    }
    if added > 0 {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .and_then(|mut f| f.write_all(text.as_bytes()))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(added)
}

/// Appends a line without checking for duplicates (event logs).
pub fn append_raw(name: &str, line: &str) -> Result<(), String> {
    let Some(dir) = discoveries_dir() else {
        return Ok(());
    };
    let path = dir.join(name);
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| writeln!(f, "{line}"))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Lines of a log.
pub fn read_lines(name: &str) -> Vec<String> {
    discoveries_dir()
        .and_then(|d| std::fs::read_to_string(d.join(name)).ok())
        .map(|s| s.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

/// Count by state (second field) of a log.
pub fn count_tags(name: &str) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for l in read_lines(name) {
        if let Some(tag) = l.split_whitespace().nth(1) {
            *m.entry(tag.to_string()).or_insert(0) += 1;
        }
    }
    m
}

/// Fingerprint (64-bit FNV-1a) of the running executable: it identifies the exact version of the
/// engine that produced each finding.
pub fn binary_fingerprint() -> String {
    let bytes = std::env::current_exe()
        .ok()
        .and_then(|p| std::fs::read(p).ok())
        .unwrap_or_default();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
    }
    format!("{h:016x}")
}

pub use crate::mine::utc_now;
