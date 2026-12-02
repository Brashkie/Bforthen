// SPDX-License-Identifier: GPL-3.0-or-later
//! Notación LaTeX para fórmulas del motor, pensada para Markdown con matemáticas (GitHub, la
//! vista previa de VS Code): `$…$` y `$$…$$`. Solo texto, sin dependencias ni herramientas.
//!
//! Las fórmulas se leen con el analizador del motor y se recorren como árbol, así que los
//! paréntesis y las fracciones salen de la estructura, no de manipular cadenas.

use crate::expr::{Arena, Id, Node};
use crate::parse::parse;

// Precedencias: suma 1, producto 2, signo 3, potencia 4, factorial 5, átomo 6.
const SUM: u8 = 1;
const PROD: u8 = 2;
const NEG: u8 = 3;
const POW: u8 = 4;
const FACT: u8 = 5;
const ATOM: u8 = 6;

fn paren(s: String) -> String {
    format!("\\left({s}\\right)")
}

/// La subexpresión con paréntesis si su precedencia es menor que `min`.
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
            // entre dos números hace falta un punto; si no, basta yuxtaponer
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

/// Una expresión del árbol en LaTeX.
pub fn expr(a: &Arena, id: Id) -> String {
    render(a, id).0
}

/// Una fórmula en el texto del motor (`sum(k, 0, n, C(n, k))`) en LaTeX. Si no se puede leer,
/// el texto literal.
pub fn formula(src: &str) -> String {
    let mut a = Arena::new();
    match parse(&mut a, src) {
        Ok(id) => expr(&a, id),
        Err(_) => format!("\\text{{{}}}", src.replace(['{', '}', '$', '\\'], "")),
    }
}

/// Texto matemático con notación de los registros (`4n − 2`, `ζ(3)`, `ln 2`, `2n²`) en LaTeX.
/// Una fracción en el nivel superior (`(−3 − e)/(1 + e)`) se escribe con `\frac`.
pub fn plain(s: &str) -> String {
    let s = s.trim();
    // suma o resta de primer nivel (liga menos que la fracción): término a término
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
    // fracción de primer nivel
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
    s.replace('−', "-")
        .replace('²', "^2")
        .replace('³', "^3")
        .replace('⁴', "^4")
        .replace('⁵', "^5")
        .replace('⁶', "^6")
        .replace('⁷', "^7")
        .replace('⁸', "^8")
        .replace('π', "\\pi ")
        .replace('ζ', "\\zeta")
        .replace('φ', "\\varphi ")
        .replace('√', "\\sqrt")
        .replace("ln ", "\\ln ")
        .replace('·', "\\,")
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

/// Racional en texto (`-3/4`) como LaTeX.
pub fn rational(s: &str) -> String {
    match s.split_once('/') {
        Some((n, d)) => match n.strip_prefix('-') {
            Some(m) => format!("-\\frac{{{m}}}{{{d}}}"),
            None => format!("\\frac{{{n}}}{{{d}}}"),
        },
        None => s.to_string(),
    }
}
