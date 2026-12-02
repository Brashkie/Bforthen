// SPDX-License-Identifier: GPL-3.0-or-later
//! Generación aleatoria de expresiones para las pruebas masivas.
//!
//! - [`random_expr`]: expresión cruda aleatoria (no canónica).
//! - [`variant`]: otra expresión cruda **equivalente por construcción**: reordena
//!   sumas y productos, reasocia, cambia `a-b` por `a+(-b)`, `a/b` por `a*b^-1`
//!   y renombra variables ligadas. Su forma canónica debe coincidir con la original.

use crate::expr::{Arena, Id, Node};
use crate::rational::Q;
pub use crate::rng::Rng;

/// Índices de variable que usa el generador para las sumas (siempre < 128).
const SUM_VAR: u8 = 100;
/// Índices que usa [`variant`] para renombrar variables ligadas.
const RENAME_VAR: u8 = 110;

/// Expresión aleatoria con la variable libre `free` y profundidad máxima `depth`.
pub fn random_expr(a: &mut Arena, rng: &mut Rng, free: u8, depth: u32) -> Id {
    build(a, rng, depth, &mut vec![free], 0)
}

fn leaf(a: &mut Arena, rng: &mut Rng, vars: &[u8]) -> Id {
    match rng.below(10) {
        0..=3 => {
            let v = vars[rng.below(vars.len() as u64) as usize];
            a.var(v)
        }
        4 => {
            let q = Q::new(rng.range(-3, 3) as i128, rng.range(2, 4) as i128).unwrap();
            a.num_q(q).unwrap()
        }
        _ => a.int(rng.range(-3, 5)),
    }
}

fn build(a: &mut Arena, rng: &mut Rng, depth: u32, vars: &mut Vec<u8>, sums: u8) -> Id {
    if depth == 0 || rng.below(4) == 0 {
        return leaf(a, rng, vars);
    }
    let d = depth - 1;
    let node = match rng.below(20) {
        0..=3 => Node::Add(build(a, rng, d, vars, sums), build(a, rng, d, vars, sums)),
        4..=6 => Node::Sub(build(a, rng, d, vars, sums), build(a, rng, d, vars, sums)),
        7..=10 => Node::Mul(build(a, rng, d, vars, sums), build(a, rng, d, vars, sums)),
        11 => Node::Div(build(a, rng, d, vars, sums), build(a, rng, d, vars, sums)),
        12 => Node::Neg(build(a, rng, d, vars, sums)),
        13..=15 => {
            let b = build(a, rng, d, vars, sums);
            let e = if rng.below(5) == 0 {
                build(a, rng, d.min(1), vars, sums)
            } else {
                a.int(rng.range(-2, 4))
            };
            Node::Pow(b, e)
        }
        16 => Node::Fact(build(a, rng, d.min(1), vars, sums)),
        17 => Node::Fib(build(a, rng, d.min(2), vars, sums)),
        18 => Node::Binom(
            build(a, rng, d.min(2), vars, sums),
            build(a, rng, d.min(1), vars, sums),
        ),
        _ if sums < 2 => {
            let var = SUM_VAR + sums;
            let lo = a.int(rng.range(0, 2));
            let hi = if rng.below(2) == 0 {
                let v = vars[rng.below(vars.len() as u64) as usize];
                a.var(v)
            } else {
                a.int(rng.range(0, 6))
            };
            vars.push(var);
            let body = build(a, rng, d, vars, sums + 1);
            vars.pop();
            Node::Sum { var, lo, hi, body }
        }
        _ => Node::Add(build(a, rng, d, vars, sums), build(a, rng, d, vars, sums)),
    };
    a.intern(node)
}

/// Expresión cruda equivalente a `id` (ver el comentario del módulo).
pub fn variant(a: &mut Arena, rng: &mut Rng, id: Id) -> Id {
    var_rec(a, rng, id, 0)
}

fn var_rec(a: &mut Arena, rng: &mut Rng, id: Id, level: u8) -> Id {
    let n = match a.get(id) {
        Node::Num(..) | Node::Var(_) => return id,
        Node::Add(x, y) => {
            let (vx, vy) = (var_rec(a, rng, x, level), var_rec(a, rng, y, level));
            match (rng.below(3), a.get(vx)) {
                (0, _) => Node::Add(vy, vx),
                (1, Node::Add(p, q)) => {
                    let r = a.intern(Node::Add(q, vy));
                    Node::Add(p, r)
                }
                _ => Node::Add(vx, vy),
            }
        }
        Node::Mul(x, y) => {
            let (vx, vy) = (var_rec(a, rng, x, level), var_rec(a, rng, y, level));
            match (rng.below(3), a.get(vx)) {
                (0, _) => Node::Mul(vy, vx),
                (1, Node::Mul(p, q)) => {
                    let r = a.intern(Node::Mul(q, vy));
                    Node::Mul(p, r)
                }
                _ => Node::Mul(vx, vy),
            }
        }
        Node::Sub(x, y) => {
            let (vx, vy) = (var_rec(a, rng, x, level), var_rec(a, rng, y, level));
            if rng.below(2) == 0 {
                let ny = a.intern(Node::Neg(vy));
                Node::Add(vx, ny)
            } else {
                Node::Sub(vx, vy)
            }
        }
        Node::Div(x, y) => {
            let (vx, vy) = (var_rec(a, rng, x, level), var_rec(a, rng, y, level));
            if rng.below(2) == 0 {
                let m1 = a.int(-1);
                let inv = a.intern(Node::Pow(vy, m1));
                Node::Mul(vx, inv)
            } else {
                Node::Div(vx, vy)
            }
        }
        Node::Neg(x) => {
            let vx = var_rec(a, rng, x, level);
            match rng.below(3) {
                0 => Node::Mul(a.int(-1), vx),
                1 => Node::Sub(a.int(0), vx),
                _ => Node::Neg(vx),
            }
        }
        Node::Sum { var, lo, hi, body } => {
            // Nombre nuevo distinto en cada nivel de anidamiento: nunca captura variables externas.
            let nv = RENAME_VAR + level * 2 + rng.below(2) as u8;
            let nvid = a.var(nv);
            let body = a.subst(body, var, nvid);
            let (vl, vh) = (var_rec(a, rng, lo, level), var_rec(a, rng, hi, level));
            let vb = var_rec(a, rng, body, level + 1);
            Node::Sum {
                var: nv,
                lo: vl,
                hi: vh,
                body: vb,
            }
        }
        other => other.map(|c| var_rec(a, rng, c, level)),
    };
    a.intern(n)
}
