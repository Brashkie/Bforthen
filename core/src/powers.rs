// SPDX-License-Identifier: GPL-3.0-or-later
//! Distinct values of a^a^…^a with an integer base a ≥ 2 and every parenthesisation:
//! OEIS A002845 (a = 2), A003018 (a = 3), A003019 (a = 4) and the rest of the family up to a = 9.
//!
//! Unlike the towers of i ([`crate::towers`]), here the base is a positive real, so (xʸ)ᶻ = x^(yz)
//! always holds and there are no branch cuts. That makes it possible to decide equality **without
//! numbers**, exactly:
//!
//! If v = a^(E) and E is written as a^S, the recursion is
//! - S(a) = 0,
//! - S(z^w) = S(z) + a^(S(w)),
//!
//! because z^w = (a^(E_z))^w = a^(E_z·w) and w = a^(E_w). So each S is a finite sum of powers
//! a^(Sⱼ), that is, **a number in base a** whose "positions" are S's in turn. The canonical form is
//! obtained by carrying: a copies of a^S become one of a^(S+1). Two values are equal if and only if
//! their canonical forms agree, and that is a proof.
//!
//! The forms are interned, so comparing is comparing integers.

use std::collections::{BTreeMap, HashMap};

/// A number in base `a`: (position, digit) pairs with the digit in 1..a−1, sorted by the number of
/// the position. The empty vector is 0.
type Num = Vec<(u32, u8)>;

/// Table of canonical forms for a fixed base.
pub struct Base {
    a: u8,
    nums: Vec<Num>,
    map: HashMap<Num, u32>,
    /// 0 and 1 = a^0.
    zero: u32,
    one: u32,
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
            zero: 0,
            one: 0,
            sum: HashMap::new(),
            suc: HashMap::new(),
        };
        b.zero = b.intern(vec![]);
        b.one = b.intern(vec![(b.zero, 1)]);
        b
    }

    pub fn zero(&self) -> u32 {
        self.zero
    }
    pub fn forms(&self) -> usize {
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

    /// a^e as a single-digit number.
    pub fn mono(&mut self, e: u32) -> u32 {
        self.intern(vec![(e, 1)])
    }

    /// e + 1.
    fn suc(&mut self, e: u32) -> u32 {
        if let Some(&s) = self.suc.get(&e) {
            return s;
        }
        let s = self.add(e, self.one);
        self.suc.insert(e, s);
        s
    }

    /// x + y, with the carries done (a·a^e = a^(e+1)).
    pub fn add(&mut self, x: u32, y: u32) -> u32 {
        let (x, y) = if x <= y { (x, y) } else { (y, x) };
        if x == self.zero {
            return y;
        }
        if let Some(&s) = self.sum.get(&(x, y)) {
            return s;
        }
        let mut d: BTreeMap<u32, u32> = BTreeMap::new();
        for (e, c) in self.nums[x as usize].iter().chain(&self.nums[y as usize]) {
            *d.entry(*e).or_insert(0) += *c as u32;
        }
        // each carry lowers the sum of digits by a − 1 ≥ 1, so the loop ends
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

    /// Readable text of a form.
    pub fn show(&self, id: u32) -> String {
        let n = &self.nums[id as usize];
        if n.is_empty() {
            return "0".into();
        }
        n.iter()
            .rev()
            .map(|&(e, c)| {
                let p = if e == self.zero {
                    "1".to_string()
                } else if e == self.one {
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

/// A term: a(n), candidates generated and interned forms accumulated.
#[derive(Clone, Copy, Debug)]
pub struct Term {
    pub n: usize,
    pub value: usize,
    pub candidates: usize,
    pub forms: usize,
}

/// a(1..=nmax) for the base `a`. If `max_forms` is exceeded, it stops there (memory limit).
pub fn compute(a: u8, nmax: usize, max_forms: usize) -> (Vec<Term>, Option<String>) {
    let mut b = Base::new(a);
    let mut sets: Vec<Vec<u32>> = vec![vec![], vec![b.zero()]];
    let mut out = vec![Term {
        n: 1,
        value: 1,
        candidates: 1,
        forms: b.forms(),
    }];
    for n in 2..=nmax {
        let mut seen: std::collections::HashSet<u32> = std::collections::HashSet::new();
        let mut cand = 0usize;
        for k in 1..n {
            for &z in &sets[k] {
                for &w in &sets[n - k] {
                    seen.insert(b.power(z, w));
                    cand += 1;
                }
            }
        }
        let mut v: Vec<u32> = seen.into_iter().collect();
        v.sort_unstable();
        out.push(Term {
            n,
            value: v.len(),
            candidates: cand,
            forms: b.forms(),
        });
        sets.push(v);
        if b.forms() > max_forms {
            return (
                out,
                Some(format!(
                    "memory limit: {} interned forms (maximum {max_forms})",
                    b.forms()
                )),
            );
        }
    }
    (out, None)
}

/// Terms published in OEIS (a = 2: A002845, a = 3: A003018, a = 4: A003019, …, a = 9: A145549).
pub fn known(a: u8) -> &'static [u64] {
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
