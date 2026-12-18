// SPDX-License-Identifier: GPL-3.0-or-later
//! Formas exactas de los exponentes de las torres i^i^…^i (ver [`crate::torres`]).
//!
//! Un exponente E se escribe como `c₀ + Σ cⱼ·X(Fⱼ)`, con X(F) = exp(iπ/2·F), coeficientes enteros
//! gaussianos y cada Fⱼ a su vez una forma. Las formas se internan (cada una tiene un número), así
//! que las subexpresiones se comparten y comparar dos formas es comparar números.
//!
//! Reglas exactas que se aplican:
//! - X(a + F) = iᵃ·X(F) para a entero (porque exp(iπ/2·a) = iᵃ): la constante real de F se saca
//!   fuera, y dentro de X solo queda constante imaginaria.
//! - X(F)·X(G) = X(F + G).
//! - E(z^w) = X(E_w)·(E_z − 4k), con k el entero que deja la parte real en (−2, 2] (lo decide la
//!   aritmética de bolas, que sí es rigurosa).
//!
//! Dos valores son iguales si sus exponentes difieren en un múltiplo de 4; con formas, basta que
//! tengan los mismos términos y la misma constante salvo un múltiplo de 4 en la parte real. Eso
//! es una DEMOSTRACIÓN de igualdad. Formas distintas no demuestran que los valores sean distintos
//! (podría haber identidades más profundas): eso lo deciden las bolas.

use std::collections::HashMap;

use crate::bigint::{Int, Nat};

/// Entero gaussiano a + bi (enteros grandes: en n = 13 hay exponentes de 10⁶⁰).
pub type G = (Int, Int);

fn gadd(a: &G, b: &G) -> G {
    (a.0.add(&b.0), a.1.add(&b.1))
}

fn gzero(a: &G) -> bool {
    a.0.is_zero() && a.1.is_zero()
}

/// a mod 4 en {0, 1, 2, 3}.
pub fn mod4(a: &Int) -> u64 {
    let r = a.mag().rem_u64(4);
    if a.is_neg() && r != 0 { 4 - r } else { r }
}

/// a·iᵏ
fn gmul_ipow(a: &G, k: &Int) -> G {
    match mod4(k) {
        0 => a.clone(),
        1 => (a.1.neg(), a.0.clone()),
        2 => (a.0.neg(), a.1.neg()),
        _ => (a.1.clone(), a.0.neg()),
    }
}

/// `c₀ + Σ c·X(F)`, términos ordenados por el número de F y sin coeficientes nulos.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Form {
    pub c0: G,
    pub t: Vec<(u32, G)>,
}

impl Form {
    pub fn constant(c: (i128, i128)) -> Form {
        Form {
            c0: (Int::from_i128(c.0), Int::from_i128(c.1)),
            t: vec![],
        }
    }
}

/// Tabla de formas internadas.
#[derive(Default)]
pub struct Formas {
    forms: Vec<Form>,
    map: HashMap<Form, u32>,
    simbolos: u128,
}

impl Formas {
    pub fn new() -> Formas {
        Formas::default()
    }

    pub fn len(&self) -> usize {
        self.forms.len()
    }
    pub fn is_empty(&self) -> bool {
        self.forms.is_empty()
    }

    pub fn get(&self, id: u32) -> &Form {
        &self.forms[id as usize]
    }

    pub fn intern(&mut self, f: Form) -> u32 {
        if let Some(&id) = self.map.get(&f) {
            return id;
        }
        let id = self.forms.len() as u32;
        self.forms.push(f.clone());
        self.map.insert(f, id);
        id
    }

    /// Un símbolo nuevo S, distinto de todo lo anterior: el exponente E de un valor del que no se
    /// conoce la forma exacta. Es una letra libre: solo se cancela consigo misma, así que una
    /// igualdad de formas con símbolos vale sea cual sea su valor. Se escribe X(X(i·N)) con N > 2^4000
    /// único (los coeficientes reales rondan 10^60) y ninguna evaluación numérica lo admite.
    pub fn simbolo(&mut self) -> u32 {
        self.simbolos += 1;
        let n = Int::from_nat(Nat::one().shl(4000).add(&Nat::from_u128(self.simbolos)));
        let uno = || (Int::from_i128(1), Int::zero());
        let mut id = self.intern(Form {
            c0: (Int::zero(), n),
            t: vec![],
        });
        for _ in 0..2 {
            id = self.intern(Form {
                c0: (Int::zero(), Int::zero()),
                t: vec![(id, uno())],
            });
        }
        id
    }

    /// a + b (sin internar).
    pub fn add(&self, a: &Form, b: &Form) -> Form {
        let c0 = gadd(&a.c0, &b.c0);
        let mut t: Vec<(u32, G)> = Vec::with_capacity(a.t.len() + b.t.len());
        let (mut i, mut j) = (0, 0);
        while i < a.t.len() || j < b.t.len() {
            let take_a = j >= b.t.len() || (i < a.t.len() && a.t[i].0 < b.t[j].0);
            let take_b = i >= a.t.len() || (j < b.t.len() && b.t[j].0 < a.t[i].0);
            if take_a {
                t.push(a.t[i].clone());
                i += 1;
            } else if take_b {
                t.push(b.t[j].clone());
                j += 1;
            } else {
                let c = gadd(&a.t[i].1, &b.t[j].1);
                if !gzero(&c) {
                    t.push((a.t[i].0, c));
                }
                i += 1;
                j += 1;
            }
        }
        Form { c0, t }
    }

    /// c·X(H): saca la constante real de H (X(a + H') = iᵃ·X(H')) y devuelve (número de H', c·iᵃ).
    fn x_term(&mut self, c: &G, h: Form) -> (u32, G) {
        let k = gmul_ipow(c, &h.c0.0);
        let hn = Form {
            c0: (Int::zero(), h.c0.1),
            t: h.t,
        };
        (self.intern(hn), k)
    }

    /// X(F_w)·λ, con λ = c₀ + Σ cⱼ·X(Fⱼ): c₀·X(F_w) + Σ cⱼ·X(F_w + Fⱼ).
    pub fn times_x(&mut self, fw: u32, lam: &Form) -> Form {
        let w = self.get(fw).clone();
        let mut acc: Vec<(u32, G)> = vec![];
        let mut c0: G = (Int::zero(), Int::zero());
        let mut push = |s: &mut Formas, c: &G, h: Form| {
            // X(entero) = i^entero: el término es una constante
            if h.t.is_empty() && h.c0.1.is_zero() {
                c0 = gadd(&c0, &gmul_ipow(c, &h.c0.0));
            } else {
                acc.push(s.x_term(c, h));
            }
        };
        if !gzero(&lam.c0) {
            push(self, &lam.c0, w.clone());
        }
        for (f, c) in &lam.t {
            let h = self.add(&w, &self.get(*f).clone());
            push(self, c, h);
        }
        acc.sort_by_key(|x| x.0);
        let mut t: Vec<(u32, G)> = vec![];
        for (id, c) in acc {
            match t.last_mut() {
                Some(last) if last.0 == id => last.1 = gadd(&last.1, &c),
                _ => t.push((id, c)),
            }
        }
        t.retain(|x| !gzero(&x.1));
        Form { c0, t }
    }

    /// E − 4k.
    pub fn minus_4k(&self, e: &Form, k: &Int) -> Form {
        let mut f = e.clone();
        f.c0.0 = f.c0.0.sub(&k.mul(&Int::from_i128(4)));
        f
    }

    /// Clave de igualdad de valores: la forma con la parte real de la constante reducida mod 4.
    /// Dos valores con la misma clave son iguales (demostrado).
    pub fn value_key(&mut self, e: u32) -> u32 {
        let mut f = self.get(e).clone();
        f.c0.0 = Int::from_i128(mod4(&f.c0.0) as i128);
        self.intern(f)
    }

    /// Texto legible de una forma (X(F) = exp(iπ/2·F)).
    pub fn show(&self, id: u32) -> String {
        let g = |c: &G| -> String {
            match (c.0.is_zero(), c.1.is_zero()) {
                (_, true) => c.0.to_string(),
                (true, false) => format!("{}i", c.1),
                _ => format!("({} + {}i)", c.0, c.1),
            }
        };
        let f = self.get(id);
        let mut parts: Vec<String> = vec![];
        if !gzero(&f.c0) || f.t.is_empty() {
            parts.push(g(&f.c0));
        }
        let one = (Int::from_i128(1), Int::zero());
        for (h, c) in &f.t {
            let x = format!("X({})", self.show(*h));
            parts.push(if *c == one {
                x
            } else {
                format!("{}·{x}", g(c))
            });
        }
        parts.join(" + ")
    }
}
