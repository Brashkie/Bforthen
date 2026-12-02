// SPDX-License-Identifier: GPL-3.0-or-later
//! Árbol de expresiones en arena con *hash-consing*.
//!
//! Cada nodo distinto se guarda una sola vez y se identifica con un [`Id`] (`u32`).
//! Por tanto, dos subárboles estructuralmente iguales tienen el mismo `Id`:
//! la comparación es O(1) y no hay punteros.

use std::collections::HashMap;

use crate::rational::Q;

pub type Id = u32;

/// Las variables ligadas por `sum` en forma canónica usan índices `>= BOUND_BASE`.
/// Las variables escritas por el usuario usan índices `< BOUND_BASE`.
pub const BOUND_BASE: u8 = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Node {
    /// Racional `n/d`, reducido, `d > 0`.
    Num(i64, i64),
    Var(u8),
    Neg(Id),
    Add(Id, Id),
    Sub(Id, Id),
    Mul(Id, Id),
    Div(Id, Id),
    Pow(Id, Id),
    Fact(Id),
    Fib(Id),
    Binom(Id, Id),
    /// `sum(var, lo, hi, body)` = Σ_{var=lo..hi} body. Vacía (`hi < lo`) vale 0.
    Sum {
        var: u8,
        lo: Id,
        hi: Id,
        body: Id,
    },
}

impl Node {
    /// Hijos del nodo, en orden.
    pub fn kids(self) -> ([Id; 3], usize) {
        match self {
            Node::Num(..) | Node::Var(_) => ([0; 3], 0),
            Node::Neg(x) | Node::Fact(x) | Node::Fib(x) => ([x, 0, 0], 1),
            Node::Add(x, y)
            | Node::Sub(x, y)
            | Node::Mul(x, y)
            | Node::Div(x, y)
            | Node::Pow(x, y)
            | Node::Binom(x, y) => ([x, y, 0], 2),
            Node::Sum { lo, hi, body, .. } => ([lo, hi, body], 3),
        }
    }

    /// Mismo nodo con cada hijo transformado por `f`.
    pub fn map(self, mut f: impl FnMut(Id) -> Id) -> Node {
        match self {
            Node::Num(..) | Node::Var(_) => self,
            Node::Neg(x) => Node::Neg(f(x)),
            Node::Fact(x) => Node::Fact(f(x)),
            Node::Fib(x) => Node::Fib(f(x)),
            Node::Add(x, y) => Node::Add(f(x), f(y)),
            Node::Sub(x, y) => Node::Sub(f(x), f(y)),
            Node::Mul(x, y) => Node::Mul(f(x), f(y)),
            Node::Div(x, y) => Node::Div(f(x), f(y)),
            Node::Pow(x, y) => Node::Pow(f(x), f(y)),
            Node::Binom(x, y) => Node::Binom(f(x), f(y)),
            Node::Sum { var, lo, hi, body } => Node::Sum {
                var,
                lo: f(lo),
                hi: f(hi),
                body: f(body),
            },
        }
    }
}

#[derive(Default)]
pub struct Arena {
    nodes: Vec<Node>,
    index: HashMap<Node, Id>,
    names: Vec<String>,
    /// Memoria de `canon`: (id, profundidad) → (resultado, ¿salió de rango?).
    pub(crate) canon_memo: HashMap<(Id, u8), (Id, bool)>,
    /// Se activa durante `canon` si alguna constante no cupo en `i64`.
    pub(crate) out_of_range: bool,
}

impl Arena {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn intern(&mut self, n: Node) -> Id {
        if let Some(&id) = self.index.get(&n) {
            return id;
        }
        let id = Id::try_from(self.nodes.len()).expect("arena llena (más de 2^32 nodos)");
        self.nodes.push(n);
        self.index.insert(n, id);
        id
    }

    pub fn get(&self, id: Id) -> Node {
        self.nodes[id as usize]
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    // ---- variables ---------------------------------------------------------

    /// Índice de la variable de usuario `name`, creándola si no existe.
    pub fn var_index(&mut self, name: &str) -> Option<u8> {
        if let Some(i) = self.names.iter().position(|s| s == name) {
            return Some(i as u8);
        }
        if self.names.len() >= BOUND_BASE as usize {
            return None;
        }
        self.names.push(name.to_string());
        Some((self.names.len() - 1) as u8)
    }

    pub fn var_name(&self, v: u8) -> String {
        if v < BOUND_BASE {
            return self
                .names
                .get(v as usize)
                .cloned()
                .unwrap_or_else(|| format!("x{v}"));
        }
        const BOUND: [&str; 6] = ["k", "j", "i", "m", "p", "q"];
        let d = (v - BOUND_BASE) as usize;
        BOUND
            .get(d)
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("k{d}"))
    }

    // ---- constructores -----------------------------------------------------

    pub fn int(&mut self, n: i64) -> Id {
        self.intern(Node::Num(n, 1))
    }

    /// Constante racional, si cabe en `i64/i64`.
    pub fn num_q(&mut self, q: Q) -> Option<Id> {
        let n = i64::try_from(q.num()).ok()?;
        let d = i64::try_from(q.den()).ok()?;
        Some(self.intern(Node::Num(n, d)))
    }

    pub fn var(&mut self, v: u8) -> Id {
        self.intern(Node::Var(v))
    }

    // ---- análisis ----------------------------------------------------------

    /// Número de nodos del árbol (contando repeticiones).
    pub fn size(&self, id: Id) -> usize {
        let (k, n) = self.get(id).kids();
        1 + k[..n].iter().map(|&c| self.size(c)).sum::<usize>()
    }

    /// `true` si la expresión no puede fallar por motivos matemáticos
    /// (solo puede desbordarse): polinomios con exponentes naturales constantes.
    pub fn is_total(&self, id: Id) -> bool {
        match self.get(id) {
            Node::Num(..) | Node::Var(_) => true,
            Node::Neg(x) => self.is_total(x),
            Node::Add(x, y) | Node::Sub(x, y) | Node::Mul(x, y) => {
                self.is_total(x) && self.is_total(y)
            }
            Node::Pow(b, e) => matches!(self.get(e), Node::Num(k, 1) if k >= 0) && self.is_total(b),
            _ => false,
        }
    }

    /// `true` si no tiene variables libres.
    pub fn is_closed(&self, id: Id) -> bool {
        !self.has_free(id, &mut Vec::new())
    }

    fn has_free(&self, id: Id, bound: &mut Vec<u8>) -> bool {
        match self.get(id) {
            Node::Num(..) => false,
            Node::Var(v) => !bound.contains(&v),
            Node::Sum { var, lo, hi, body } => {
                if self.has_free(lo, bound) || self.has_free(hi, bound) {
                    return true;
                }
                bound.push(var);
                let r = self.has_free(body, bound);
                bound.pop();
                r
            }
            n => {
                let (k, c) = n.kids();
                k[..c].iter().any(|&x| self.has_free(x, bound))
            }
        }
    }

    /// Sustituye las apariciones libres de la variable `v` por la expresión `with`.
    pub fn subst(&mut self, id: Id, v: u8, with: Id) -> Id {
        let mut memo = HashMap::new();
        self.subst_rec(id, v, with, &mut memo)
    }

    fn subst_rec(&mut self, id: Id, v: u8, with: Id, memo: &mut HashMap<Id, Id>) -> Id {
        if let Some(&r) = memo.get(&id) {
            return r;
        }
        let r = match self.get(id) {
            Node::Var(x) if x == v => with,
            Node::Num(..) | Node::Var(_) => id,
            Node::Sum { var, lo, hi, body } => {
                let lo = self.subst_rec(lo, v, with, memo);
                let hi = self.subst_rec(hi, v, with, memo);
                // Si la suma vuelve a ligar `v`, su cuerpo queda protegido.
                let body = if var == v {
                    body
                } else {
                    self.subst_rec(body, v, with, memo)
                };
                self.intern(Node::Sum { var, lo, hi, body })
            }
            n => {
                let n2 = n.map(|c| self.subst_rec(c, v, with, memo));
                self.intern(n2)
            }
        };
        memo.insert(id, r);
        r
    }

    // ---- impresión ---------------------------------------------------------

    /// Texto legible y re-analizable por [`crate::parse::parse`].
    pub fn show(&self, id: Id) -> String {
        self.fmt_p(id, 0)
    }

    // Precedencias: 0 tope · 1 suma · 2 producto · 3 unario · 4 exponente · 5 base de potencia · 6 postfijo
    fn fmt_p(&self, id: Id, p: u8) -> String {
        let wrap = |s: String, cond: bool| if cond { format!("({s})") } else { s };
        match self.get(id) {
            Node::Num(n, d) => {
                let s = if d == 1 {
                    n.to_string()
                } else {
                    format!("{n}/{d}")
                };
                wrap(s, p >= 2 && (n < 0 || d != 1))
            }
            Node::Var(v) => self.var_name(v),
            Node::Add(..) => {
                let mut terms = Vec::new();
                self.flatten(id, false, &mut terms);
                let mut s = String::new();
                for (i, &t) in terms.iter().enumerate() {
                    let (neg, body) = self.signed(t);
                    match (i, neg) {
                        (0, true) => s.push('-'),
                        (0, false) => {}
                        (_, true) => s.push_str(" - "),
                        (_, false) => s.push_str(" + "),
                    }
                    s.push_str(&body);
                }
                wrap(s, p >= 2)
            }
            Node::Sub(x, y) => wrap(
                format!("{} - {}", self.fmt_p(x, 1), self.fmt_p(y, 2)),
                p >= 2,
            ),
            Node::Mul(..) => {
                let (neg, body) = self.mul_parts(id);
                let s = if neg { format!("-{body}") } else { body };
                wrap(s, p >= 3 || (neg && p >= 2))
            }
            Node::Div(x, y) => wrap(format!("{}/{}", self.fmt_p(x, 2), self.fmt_p(y, 3)), p >= 3),
            Node::Neg(x) => wrap(format!("-{}", self.fmt_p(x, 3)), p >= 2),
            Node::Pow(b, e) => wrap(format!("{}^{}", self.fmt_p(b, 5), self.fmt_p(e, 4)), p >= 5),
            Node::Fact(x) => format!("{}!", self.fmt_p(x, 6)),
            Node::Fib(x) => format!("fib({})", self.fmt_p(x, 0)),
            Node::Binom(n, k) => format!("C({}, {})", self.fmt_p(n, 0), self.fmt_p(k, 0)),
            Node::Sum { var, lo, hi, body } => format!(
                "sum({}, {}, {}, {})",
                self.var_name(var),
                self.fmt_p(lo, 0),
                self.fmt_p(hi, 0),
                self.fmt_p(body, 0)
            ),
        }
    }

    /// Término de una suma como (¿negativo?, texto del valor absoluto).
    fn signed(&self, t: Id) -> (bool, String) {
        match self.get(t) {
            Node::Num(n, d) if n < 0 => {
                let a = n.unsigned_abs();
                (
                    true,
                    if d == 1 {
                        a.to_string()
                    } else {
                        format!("{a}/{d}")
                    },
                )
            }
            Node::Mul(..) => self.mul_parts(t),
            Node::Neg(x) => (true, self.fmt_p(x, 2)),
            _ => (false, self.fmt_p(t, 1)),
        }
    }

    /// Producto como (¿negativo?, "numerador/denominador").
    fn mul_parts(&self, id: Id) -> (bool, String) {
        let mut fs = Vec::new();
        self.flatten(id, true, &mut fs);
        let (mut neg, mut num, mut den) = (false, Vec::new(), Vec::new());
        for f in fs {
            match self.get(f) {
                Node::Num(n, d) => {
                    neg ^= n < 0;
                    let a = n.unsigned_abs();
                    if a != 1 {
                        num.push(a.to_string());
                    }
                    if d != 1 {
                        den.push(d.to_string());
                    }
                }
                Node::Pow(b, e) if matches!(self.get(e), Node::Num(k, 1) if k < 0) => {
                    let Node::Num(k, _) = self.get(e) else {
                        unreachable!()
                    };
                    let k = k.unsigned_abs();
                    den.push(if k == 1 {
                        self.fmt_p(b, 3)
                    } else {
                        format!("{}^{k}", self.fmt_p(b, 5))
                    });
                }
                Node::Neg(x) => {
                    neg = !neg;
                    num.push(self.fmt_p(x, 2));
                }
                _ => num.push(self.fmt_p(f, 2)),
            }
        }
        let n = if num.is_empty() {
            "1".to_string()
        } else {
            num.join("*")
        };
        let s = match den.len() {
            0 => n,
            1 => format!("{n}/{}", den[0]),
            _ => format!("{n}/({})", den.join("*")),
        };
        (neg, s)
    }

    /// Aplana una cadena de `Mul` (si `mul`) o de `Add` en sus operandos.
    pub fn flatten(&self, id: Id, mul: bool, out: &mut Vec<Id>) {
        match self.get(id) {
            Node::Mul(x, y) if mul => {
                self.flatten(x, mul, out);
                self.flatten(y, mul, out);
            }
            Node::Add(x, y) if !mul => {
                self.flatten(x, mul, out);
                self.flatten(y, mul, out);
            }
            _ => out.push(id),
        }
    }
}
