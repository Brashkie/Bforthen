// SPDX-License-Identifier: GPL-3.0-or-later
//! Formas exactas de los exponentes de las torres i^i^…^i (ver [`crate::towers`]).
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

use crate::checkpoint::Bin;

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
    /// Símbolos K (ver [`Formas::lambda_simbolico`]).
    enteros: std::collections::HashSet<u32>,
    /// Parte real (doble) de un exponente → su símbolo K.
    ks: HashMap<u32, u32>,
    conjugados: HashMap<u32, Form>,
    /// Símbolos K de los que se sabe K ≠ 0 (|Re E| > 2 demostrado).
    no_nulos: std::collections::HashSet<u32>,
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

    /// El símbolo K número `n`: un entero desconocido. Se escribe X(i·N) = e^(−πN/2) con N > 2^20000
    /// único, de modo que es formalmente real y los productos K·X(F) = X(i·N + F) salen de las reglas
    /// de siempre. Ninguna evaluación numérica lo admite (exp se sale de rango). N = 2^20000 + n·2^10000:
    /// un solo K más un entero b (|b| < 2^9999) se decodifica sin ambigüedad, y una suma de varios K
    /// pasa de 2·2^20000.
    fn entero(&mut self, n: usize) -> u32 {
        let n = Int::from_nat(
            Nat::one()
                .shl(20_000)
                .add(&Nat::from_u128(n as u128 + 1).shl(10_000)),
        );
        let id = self.intern(Form {
            c0: (Int::zero(), n),
            t: vec![],
        });
        self.enteros.insert(id);
        id
    }

    /// Conjugado formal: conj(X(F)) = exp(−iπ/2·conj F) = X(−conj F).
    fn conj(&mut self, id: u32) -> Form {
        if let Some(f) = self.conjugados.get(&id) {
            return f.clone();
        }
        let f = self.get(id).clone();
        let mut items = vec![];
        for (h, c) in &f.t {
            let mut g = self.conj(*h);
            g.c0 = (g.c0.0.neg(), g.c0.1.neg());
            for x in &mut g.t {
                x.1 = (x.1.0.neg(), x.1.1.neg());
            }
            items.push(((c.0.clone(), c.1.neg()), g));
        }
        let mut r = self.suma_x(items);
        r.c0 = gadd(&r.c0, &(f.c0.0.clone(), f.c0.1.neg()));
        self.conjugados.insert(id, r.clone());
        r
    }

    /// ¿Es seguro que la forma F no es múltiplo de 4? Vale si F es un polinomio (de Laurent) en
    /// r = e^(−π/2) = i^i con coeficientes enteros gaussianos y enteros de rama K, y algún coeficiente
    /// de r^b con b ≠ 0 es seguro que no se anula (una constante, o c·K con K ≠ 0). Como r es
    /// trascendente (Gelfond–Schneider), un polinomio así solo es entero si todos esos coeficientes
    /// valen 0. Los términos de F deben ser c·X(i·b) o c·K·X(i·b).
    pub fn no_multiplo_4(&self, f: &Form) -> bool {
        let base = Int::from_nat(Nat::one().shl(20_000));
        // exponente b → (constante, términos c·K)
        let mut coef: HashMap<Int, (G, Vec<(u32, G)>)> = HashMap::new();
        for (h, c) in &f.t {
            let hf = self.get(*h);
            if !hf.t.is_empty() || !hf.c0.0.is_zero() {
                return false;
            }
            let m = &hf.c0.1;
            if m.mag().bits() <= 64 {
                let e = coef.entry(m.clone()).or_default();
                e.0 = gadd(&e.0, c);
                continue;
            }
            // un solo K: m = 2^20000 + (n + 1)·2^10000 + b, con |b| < 2^9999
            let resto = m.sub(&base);
            if resto.is_neg() || resto.mag().bits() > 20_000 {
                return false;
            }
            let media = Int::from_nat(Nat::one().shl(9_999));
            let n1 = Int::from_nat(resto.add(&media).mag().shr(10_000));
            let nk = base.add(&Int::from_nat(n1.mag().shl(10_000)));
            let Some(&k) = self.map.get(&Form {
                c0: (Int::zero(), nk.clone()),
                t: vec![],
            }) else {
                return false;
            };
            if !self.enteros.contains(&k) {
                return false;
            }
            let b = m.sub(&nk);
            let k = &k;
            coef.entry(b).or_default().1.push((*k, c.clone()));
        }
        coef.iter().any(|(b, (c, ks))| {
            !b.is_zero()
                && match ks.as_slice() {
                    [] => !gzero(c),
                    [(k, x)] => gzero(c) && !gzero(x) && self.no_nulos.contains(k),
                    _ => false,
                }
        })
    }

    /// ¿Son distintos los valores de las formas a y b por un entero de rama? Con D = a − b:
    /// - D no es múltiplo de 4 ([`Formas::no_multiplo_4`]);
    /// - o `cerca` (|E₁ − E₂| < 4 consta) y D = d + c·(X(H₁) − X(H₂)) con H₁ − H₂ no múltiplo de 4:
    ///   entonces X(H₁) ≠ X(H₂), así que D ≠ 0 y, al ser pequeño, tampoco es otro múltiplo de 4.
    pub fn distintos_por_rama(&mut self, a: u32, b: u32, cerca: bool) -> bool {
        let neg = |f: &Form| {
            let mut g = f.clone();
            g.c0 = (g.c0.0.neg(), g.c0.1.neg());
            for x in &mut g.t {
                x.1 = (x.1.0.neg(), x.1.1.neg());
            }
            g
        };
        let d = self.add(self.get(a), &neg(self.get(b)));
        if self.no_multiplo_4(&d) {
            return true;
        }
        let [(h1, c1), (h2, c2)] = d.t.as_slice() else {
            return false;
        };
        if !cerca || gadd(c1, c2) != (Int::zero(), Int::zero()) {
            return false;
        }
        let dh = self.add(self.get(*h1), &neg(self.get(*h2)));
        self.no_multiplo_4(&dh)
    }

    /// ¿Es E formalmente real (conj E = E)?
    pub fn es_real(&mut self, id: u32) -> bool {
        self.conj(id) == *self.get(id)
    }

    /// ¿Es E formalmente imaginario puro (conj E = −E)?
    pub fn es_imaginario(&mut self, id: u32) -> bool {
        let suma = self.conj(id);
        let suma = self.add(&suma, self.get(id));
        suma.t.is_empty() && gzero(&suma.c0)
    }

    /// Parte entera de e módulo 4: e = e' + 4·q, con q entero (constante o combinación de símbolos K).
    fn reduce4(&self, e: &Form) -> (Form, Form) {
        let parte = |a: &Int| {
            let r = Int::from_i128(mod4(a) as i128);
            let d = a.sub(&r); // múltiplo de 4
            let q = Int::from_nat(d.mag().divrem_small(4).0);
            (r, if d.is_neg() { q.neg() } else { q })
        };
        let (r, q) = parte(&e.c0.0);
        let mut red = Form {
            c0: (r, e.c0.1.clone()),
            t: vec![],
        };
        let mut coc = Form {
            c0: (q, Int::zero()),
            t: vec![],
        };
        for (h, c) in &e.t {
            if !self.enteros.contains(h) {
                red.t.push((*h, c.clone()));
                continue;
            }
            let (r, q) = parte(&c.0);
            for (f, x) in [(&mut red, (r, c.1.clone())), (&mut coc, (q, Int::zero()))] {
                if !gzero(&x) {
                    f.t.push((*h, x));
                }
            }
        }
        (red, coc)
    }

    /// Λ = E − 4k con Re Λ ∈ (−2, 2] cuando k no se puede calcular: k es un símbolo entero que solo
    /// depende de Re E. Dos exponentes con la misma parte real formal, (E + conj E)/2, comparten k; si
    /// difieren en 4q, sus k difieren en q. Por ejemplo, ((i^i)^B)^i = ((i^B)^i)^i para todo B.
    pub fn lambda_simbolico(&mut self, e: u32, no_nulo: bool) -> Form {
        let (red, q) = self.reduce4(&self.get(e).clone());
        let id = self.intern(red.clone());
        let c = self.conj(id);
        let real2 = self.add(&red, &c);
        if real2.t.is_empty()
            && let Some(r2) = real2.c0.0.to_i128()
        {
            // Re E' = r2/2 exacto: k = ⌈(Re E' − 2)/4⌉
            let k = Int::from_i128((r2 - 4).div_euclid(8) + i128::from((r2 - 4).rem_euclid(8) > 0));
            return self.minus_4k(&red, &k);
        }
        let clave = self.intern(real2);
        let k = match self.ks.get(&clave) {
            Some(&k) => k,
            None => {
                let k = self.entero(self.ks.len());
                self.ks.insert(clave, k);
                k
            }
        };
        if no_nulo {
            self.no_nulos.insert(k);
        }
        let _ = q; // Λ no cambia con q: (E' + 4q) − 4(k' + q) = E' − 4k'
        let menos4k = Form {
            c0: (Int::zero(), Int::zero()),
            t: vec![(k, (Int::from_i128(-4), Int::zero()))],
        };
        self.add(&red, &menos4k)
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
        let mut items = vec![];
        if !gzero(&lam.c0) {
            items.push((lam.c0.clone(), w.clone()));
        }
        for (f, c) in &lam.t {
            items.push((c.clone(), self.add(&w, self.get(*f))));
        }
        self.suma_x(items)
    }

    /// Σ c·X(F), normalizada.
    fn suma_x(&mut self, items: Vec<(G, Form)>) -> Form {
        let mut acc: Vec<(u32, G)> = vec![];
        let mut c0: G = (Int::zero(), Int::zero());
        for (c, h) in items {
            // X(F + 4q) = X(F), también con q simbólico
            let h = if self.enteros.is_empty() {
                h
            } else {
                self.reduce4(&h).0
            };
            // X(entero) = i^entero: el término es una constante
            if h.t.is_empty() && h.c0.1.is_zero() {
                c0 = gadd(&c0, &gmul_ipow(&c, &h.c0.0));
            } else {
                let x = self.x_term(&c, h);
                acc.push(x);
            }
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

    /// Clave de igualdad de valores: la forma con su parte entera (constante y símbolos K) reducida mod 4.
    /// Dos valores con la misma clave son iguales (demostrado).
    pub fn value_key(&mut self, e: u32) -> u32 {
        let f = self.reduce4(self.get(e)).0;
        self.intern(f)
    }

    /// Texto legible de una forma (X(F) = exp(iπ/2·F)).
    pub fn show(&self, id: u32) -> String {
        if self.enteros.contains(&id) {
            return format!("k{id}");
        }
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

impl crate::checkpoint::Bin for Form {
    fn put(&self, w: &mut Vec<u8>) {
        self.c0.put(w);
        self.t.put(w);
    }
    fn get(r: &mut crate::checkpoint::Reader) -> Option<Self> {
        Some(Form {
            c0: G::get(r)?,
            t: Vec::<(u32, G)>::get(r)?,
        })
    }
}

/// Se guardan las formas, en orden (sus números no cambian), y los símbolos K; el índice de
/// búsqueda se reconstruye al leer y la caché de conjugados se recalcula cuando haga falta.
impl Formas {
    /// Como `Bin::put`, por partes.
    pub fn volcar<W: std::io::Write>(
        &self,
        v: &mut crate::checkpoint::Chunked<W>,
    ) -> std::io::Result<()> {
        v.put_vec(&self.forms)?;
        v.put(&self.enteros)?;
        v.put(&self.ks)?;
        v.put(&self.no_nulos)
    }
}

impl crate::checkpoint::Bin for Formas {
    fn put(&self, w: &mut Vec<u8>) {
        self.forms.put(w);
        self.enteros.put(w);
        self.ks.put(w);
        self.no_nulos.put(w);
    }
    fn get(r: &mut crate::checkpoint::Reader) -> Option<Self> {
        let forms = Vec::<Form>::get(r)?;
        let map = forms
            .iter()
            .enumerate()
            .map(|(i, f)| (f.clone(), i as u32))
            .collect();
        Some(Formas {
            forms,
            map,
            enteros: Bin::get(r)?,
            ks: Bin::get(r)?,
            conjugados: HashMap::new(),
            no_nulos: Bin::get(r)?,
        })
    }
}
