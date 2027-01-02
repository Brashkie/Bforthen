// SPDX-License-Identifier: GPL-3.0-or-later
//! LaTeX notation for the engine's formulas, meant for Markdown with math (GitHub, the VS Code
//! preview): `$…$` and `$$…$$`. Text only, with no dependencies or tools.
//!
//! The formulas are read with the engine's parser and walked as a tree, so parentheses and
//! fractions come from the structure, not from manipulating strings.

use crate::expr::{Arena, Id, Node};
use crate::parse::parse;

// Precedences: sum 1, product 2, sign 3, power 4, factorial 5, atom 6.
const SUM: u8 = 1;
const PROD: u8 = 2;
const NEG: u8 = 3;
const POW: u8 = 4;
const FACT: u8 = 5;
const ATOM: u8 = 6;

fn paren(s: String) -> String {
    format!("\\left({s}\\right)")
}

/// The subexpression in parentheses if its precedence is lower than `min`.
fn wrap(a: &Arena, id: Id, min: u8) -> String {
    let (s, p) = render(a, id);
    if p < min { paren(s) } else { s }
}

fn render(a: &Arena, id: Id) -> (String, u8) {
    match a.get(id) {
        Node::Num(p, 1) => (p.to_string(), if p < 0 { NEG } else { ATOM }),
        Node::Num(p, q) => {
            let s = format!("\\frac{{{}}}{{{q}}}", p.unsigned_abs());
            if p < 0 {
                (format!("-{s}"), NEG)
            } else {
                (s, ATOM)
            }
        }
        Node::Var(v) => (a.var_name(v), ATOM),
        Node::Neg(x) => (format!("-{}", wrap(a, x, PROD)), NEG),
        Node::Add(x, y) => {
            let left = wrap(a, x, SUM);
            match a.get(y) {
                Node::Neg(z) => (format!("{left} - {}", wrap(a, z, PROD)), SUM),
                Node::Num(p, _) if p < 0 => {
                    let (r, _) = render(a, y);
                    (format!("{left} - {}", &r[1..]), SUM)
                }
                _ => (format!("{left} + {}", wrap(a, y, SUM)), SUM),
            }
        }
        Node::Sub(x, y) => (format!("{} - {}", wrap(a, x, SUM), wrap(a, y, PROD)), SUM),
        Node::Mul(x, y) => {
            let (l, r) = (wrap(a, x, PROD), wrap(a, y, PROD));
            // between two numbers a dot is needed; otherwise juxtaposing is enough
            let sep = if r.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
                " \\cdot "
            } else if l.chars().all(|c| c.is_ascii_digit())
                && r.starts_with(|c: char| c.is_ascii_alphabetic())
            {
                "" // 2k, 3n
            } else {
                "\\,"
            };
            (format!("{l}{sep}{r}"), PROD)
        }
        Node::Div(x, y) => {
            let (n, _) = render(a, x);
            let (d, _) = render(a, y);
            (format!("\\frac{{{n}}}{{{d}}}"), ATOM)
        }
        Node::Pow(b, e) => {
            let (ex, _) = render(a, e);
            (format!("{}^{{{ex}}}", wrap(a, b, ATOM)), POW)
        }
        Node::Fact(x) => (format!("{}!", wrap(a, x, ATOM)), FACT),
        Node::Fib(x) => (format!("F_{{{}}}", render(a, x).0), ATOM),
        Node::Binom(n, k) => (
            format!("\\binom{{{}}}{{{}}}", render(a, n).0, render(a, k).0),
            ATOM,
        ),
        Node::Sum { var, lo, hi, body } => (
            format!(
                "\\sum_{{{}={}}}^{{{}}} {}",
                a.var_name(var),
                render(a, lo).0,
                render(a, hi).0,
                wrap(a, body, PROD)
            ),
            PROD,
        ),
    }
}

/// An expression of the tree in LaTeX.
pub fn expr(a: &Arena, id: Id) -> String {
    render(a, id).0
}

/// A formula in the engine's text (`sum(k, 0, n, C(n, k))`) in LaTeX. If it cannot be read, the
/// literal text.
pub fn formula(src: &str) -> String {
    let mut a = Arena::new();
    match parse(&mut a, src) {
        Ok(id) => expr(&a, id),
        Err(_) => format!("\\text{{{}}}", src.replace(['{', '}', '$', '\\'], "")),
    }
}

/// Mathematical text in the notation of the logs (`4n − 2`, `ζ(3)`, `ln 2`, `2n²`) in LaTeX.
/// A fraction at the top level (`(−3 − e)/(1 + e)`) is written with `\frac`.
pub fn plain(s: &str) -> String {
    let s = s.trim();
    // top-level sum or difference (it binds less than the fraction): term by term
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            '+' | '-' | '−' if depth == 0 && i > 0 && s[..i].ends_with(' ') => {
                let op = if c == '+' { "+" } else { "-" };
                return format!("{} {op} {}", plain(&s[..i]), plain(&s[i + c.len_utf8()..]));
            }
            _ => {}
        }
    }
    // top-level fraction
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            '/' if depth == 0 => {
                let strip = |x: &str| {
                    let x = x.trim();
                    if x.starts_with('(') && x.ends_with(')') && balanced(&x[1..x.len() - 1]) {
                        x[1..x.len() - 1].to_string()
                    } else {
                        x.to_string()
                    }
                };
                return format!(
                    "\\frac{{{}}}{{{}}}",
                    plain(&strip(&s[..i])),
                    plain(&strip(&s[i + 1..]))
                );
            }
            _ => {}
        }
    }
    superscripts(s)
        .replace('−', "-")
        .replace('π', "\\pi ")
        .replace('ζ', "\\zeta")
        .replace('φ', "\\varphi ")
        .replace('√', "\\sqrt")
        .replace("ln ", "\\ln ")
        .replace('·', "\\,")
}

/// Runs of superscript digits as exponents: `n²` → `n^2`, `n¹⁰` → `n^{10}`.
fn superscripts(s: &str) -> String {
    const SUP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let mut out = String::new();
    let mut run = String::new();
    let flush = |run: &mut String, out: &mut String| {
        match run.len() {
            0 => {}
            1 => out.push_str(&format!("^{run}")),
            _ => out.push_str(&format!("^{{{run}}}")),
        }
        run.clear();
    };
    for c in s.chars() {
        match SUP.iter().position(|&d| d == c) {
            Some(d) => run.push(char::from(b'0' + d as u8)),
            None => {
                flush(&mut run, &mut out);
                out.push(c);
            }
        }
    }
    flush(&mut run, &mut out);
    out
}

fn balanced(s: &str) -> bool {
    let mut d = 0i32;
    for c in s.chars() {
        match c {
            '(' => d += 1,
            ')' => {
                d -= 1;
                if d < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    d == 0
}

/// A rational in text (`-3/4`) as LaTeX.
pub fn rational(s: &str) -> String {
    match s.split_once('/') {
        Some((n, d)) => match n.strip_prefix('-') {
            Some(m) => format!("-\\frac{{{m}}}{{{d}}}"),
            None => format!("\\frac{{{n}}}{{{d}}}"),
        },
        None => s.to_string(),
    }
}
