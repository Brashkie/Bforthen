// SPDX-License-Identifier: GPL-3.0-or-later
//! Valores distintos de a^a^…^a con base entera a ≥ 2 y todos los paréntesis:
//! OEIS A002845 (a = 2), A003018 (a = 3), A003019 (a = 4).
//!
//! A diferencia de las torres de i ([`crate::torres`]), aquí la base es un real positivo, así que
//! (xʸ)ᶻ = x^(yz) vale siempre y no hay cortes de rama. Eso permite decidir la igualdad **sin
//! números**, de forma exacta:
//!
//! Si v = a^(E) y se escribe E = a^S, la recursión es
//! - S(a) = 0,
//! - S(z^w) = S(z) + a^(S(w)),
//!
//! porque z^w = (a^(E_z))^w = a^(E_z·w) y w = a^(E_w). Así cada S es una suma finita de potencias
//! a^(Sⱼ), es decir **un número en base a** cuyas «posiciones» son a su vez S. La forma canónica se
//! obtiene llevando las acarreos: a copias de a^S se convierten en una de a^(S+1). Dos valores son
//! iguales si y solo si sus formas canónicas coinciden, y eso es una demostración.
//!
//! Las formas se internan, así que comparar es comparar números enteros.

use std::collections::{BTreeMap, HashMap};

/// Número en base `a`: pares (posición, dígito) con dígito en 1..a−1, ordenados por el número de
/// la posición. El vector vacío es el 0.
type Num = Vec<(u32, u8)>;

/// Tabla de formas canónicas para una base fija.
pub struct Base {
    a: u8,
    nums: Vec<Num>,
    map: HashMap<Num, u32>,
    /// 0 y 1 = a^0.
    cero: u32,
    uno: u32,
    sum: HashMap<(u32, u32), u32>,
    suc: HashMap<u32, u32>,
}

impl Base {
    /// `a` ≥ 2.
    pub fn new(a: u8) -> Base {
        let mut b = Base {
            a,
            nums: vec![],
            map: HashMap::new(),
            cero: 0,
            uno: 0,
            sum: HashMap::new(),
            suc: HashMap::new(),
        };
        b.cero = b.intern(vec![]);
        b.uno = b.intern(vec![(b.cero, 1)]);
        b
    }

    pub fn cero(&self) -> u32 {
        self.cero
    }
    pub fn formas(&self) -> usize {
        self.nums.len()
    }

    fn intern(&mut self, n: Num) -> u32 {
        if let Some(&id) = self.map.get(&n) {
            return id;
        }
        let id = self.nums.len() as u32;
        self.nums.push(n.clone());
        self.map.insert(n, id);
        id
    }

    /// a^e como número de un solo dígito.
    pub fn mono(&mut self, e: u32) -> u32 {
        self.intern(vec![(e, 1)])
    }

    /// e + 1.
    fn suc(&mut self, e: u32) -> u32 {
        if let Some(&s) = self.suc.get(&e) {
            return s;
        }
        let s = self.add(e, self.uno);
        self.suc.insert(e, s);
        s
    }

    /// x + y, con los acarreos llevados (a·a^e = a^(e+1)).
    pub fn add(&mut self, x: u32, y: u32) -> u32 {
        let (x, y) = if x <= y { (x, y) } else { (y, x) };
        if x == self.cero {
            return y;
        }
        if let Some(&s) = self.sum.get(&(x, y)) {
            return s;
        }
        let mut d: BTreeMap<u32, u32> = BTreeMap::new();
        for (e, c) in self.nums[x as usize].iter().chain(&self.nums[y as usize]) {
            *d.entry(*e).or_insert(0) += *c as u32;
        }
        // cada acarreo baja la suma de dígitos en a − 1 ≥ 1, así que el bucle termina
        let a = self.a as u32;
        while let Some((&e, _)) = d.iter().find(|&(_, &c)| c >= a) {
            *d.get_mut(&e).unwrap() -= a;
            let s = self.suc(e);
            *d.entry(s).or_insert(0) += 1;
        }
        let n: Num = d
            .into_iter()
            .filter(|&(_, c)| c > 0)
            .map(|(e, c)| (e, c as u8))
            .collect();
        let id = self.intern(n);
        self.sum.insert((x, y), id);
        id
    }

    /// S(z^w) = S(z) + a^(S(w)).
    pub fn power(&mut self, sz: u32, sw: u32) -> u32 {
        let m = self.mono(sw);
        self.add(sz, m)
    }

    /// Texto legible de una forma.
    pub fn show(&self, id: u32) -> String {
        let n = &self.nums[id as usize];
        if n.is_empty() {
            return "0".into();
        }
        n.iter()
            .rev()
            .map(|&(e, c)| {
                let p = if e == self.cero {
                    "1".to_string()
                } else if e == self.uno {
                    format!("{}", self.a)
                } else {
                    format!("{}^({})", self.a, self.show(e))
                };
                if c == 1 { p } else { format!("{c}·{p}") }
            })
            .collect::<Vec<_>>()
            .join(" + ")
    }
}

/// Un término: a(n), candidatos generados y formas internadas acumuladas.
#[derive(Clone, Copy, Debug)]
pub struct Termino {
    pub n: usize,
    pub valor: usize,
    pub candidatos: usize,
    pub formas: usize,
}

/// a(1..=nmax) para la base `a`. Si `max_formas` se supera, para ahí (límite de memoria).
pub fn calcular(a: u8, nmax: usize, max_formas: usize) -> (Vec<Termino>, Option<String>) {
    let mut b = Base::new(a);
    let mut sets: Vec<Vec<u32>> = vec![vec![], vec![b.cero()]];
    let mut out = vec![Termino {
        n: 1,
        valor: 1,
        candidatos: 1,
        formas: b.formas(),
    }];
    for n in 2..=nmax {
        let mut vistos: std::collections::HashSet<u32> = std::collections::HashSet::new();
        let mut cand = 0usize;
        for k in 1..n {
            for &z in &sets[k] {
                for &w in &sets[n - k] {
                    vistos.insert(b.power(z, w));
                    cand += 1;
                }
            }
        }
        let mut v: Vec<u32> = vistos.into_iter().collect();
        v.sort_unstable();
        out.push(Termino {
            n,
            valor: v.len(),
            candidatos: cand,
            formas: b.formas(),
        });
        sets.push(v);
        if b.formas() > max_formas {
            return (
                out,
                Some(format!(
                    "límite de memoria: {} formas internadas (máximo {max_formas})",
                    b.formas()
                )),
            );
        }
    }
    (out, None)
}

/// Términos publicados en OEIS (a = 2: A002845, a = 3: A003018, a = 4: A003019).
pub fn conocidos(a: u8) -> &'static [u64] {
    match a {
        2 => &[
            1, 1, 1, 2, 4, 8, 17, 36, 78, 171, 379, 851, 1928, 4396, 10087, 23273, 53948, 125608,
            293543, 688366, 1619087, 3818818, 9029719, 21400706, 50828664, 120963298, 288405081,
            688821573, 1647853491, 3948189131, 9473431479,
        ],
        3 => &[
            1, 1, 2, 4, 9, 20, 47, 111, 270, 664, 1659, 4184, 10662, 27367, 70747, 183925, 480656,
            1261630, 3324772, 8792592, 23327249, 62067785, 165586565,
        ],
        4 => &[
            1, 1, 2, 4, 9, 20, 48, 114, 282, 703, 1787, 4583, 11900, 31131, 82117, 217954, 581970,
            1561704, 4210263, 11396488, 30963024, 84402984, 230779071, 632762424, 1739387089,
        ],
        5 => &[
            1, 1, 2, 4, 9, 20, 48, 115, 285, 715, 1826, 4711, 12303, 32387, 85964, 229662, 617300,
            1667787, 4527290, 12340688, 33766612, 92707834, 255329106,
        ],
        6 => &[
            1, 1, 2, 4, 9, 20, 48, 115, 286, 718, 1838, 4750, 12431, 32790, 87225, 233534, 629123,
            1703586, 4635181, 12664335, 34734322, 95592704, 263909594,
        ],
        7 => &[
            1, 1, 2, 4, 9, 20, 48, 115, 286, 719, 1841, 4762, 12470, 32918, 87628, 234795, 633000,
            1715435, 4671098, 12772707, 35059815, 96567161, 266818396, 739344427,
        ],
        8 => &[
            1, 1, 2, 4, 9, 20, 48, 115, 286, 719, 1842, 4765, 12482, 32957, 87756, 235198, 634261,
            1719312, 4682952, 12808650, 35168306, 96893138, 267794711, 742260014, 2062792103,
        ],
        9 => &[
            1, 1, 2, 4, 9, 20, 48, 115, 286, 719, 1842, 4766, 12485, 32969, 87795, 235326, 634664,
            1720573, 4686829, 12820504, 35204254, 97001655, 268120807, 743236814, 2065709551,
            5755253457,
        ],
        _ => &[],
    }
}
