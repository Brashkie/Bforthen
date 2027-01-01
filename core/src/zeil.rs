// SPDX-License-Identifier: GPL-3.0-or-later
//! Demostrador de Zeilberger (*creative telescoping*) para sumas hipergeométricas.
//!
//! Demuestra `S(n) = Σ_{k=lo}^{αn+β} F(n, k)  =  a(n)  para todo n ≥ 0`, donde `a` cumple una
//! recurrencia `Σ_j p_j(n)·a(n+j) = 0` (la declara el algoritmo C, o se deduce de un término
//! cerrado en `n`).
//!
//! # Método (todo exacto, sin pasos numéricos aproximados)
//!
//! 1. `F` se convierte en un producto de factoriales de formas afines `(an + bk + c)!^{±1}`,
//!    potencias `x^{an+bk+c}` y factores lineales. Con el convenio `1/m! = 0` para `m < 0`, que
//!    coincide con el del coeficiente binomial, la conversión es exacta allí donde los
//!    factoriales del **numerador** tienen argumento ≥ 0. Esa condición se comprueba de forma
//!    simbólica: una forma afín es ≥ 0 en toda la región `n ≥ n₀, lo ≤ k ≤ αn+β` si lo es en
//!    los dos bordes `k = lo` y `k = αn+β`, que son formas afines en `n`. De ahí sale `n₀`.
//! 2. **Certificado**: `G(n,k) = Q(n,k)·C(n,k)`, con `Q` un polinomio y `C` un término de la misma
//!    forma que `F`, tal que `Σ_j p_j(n)·F(n+j,k) = G(n,k+1) − G(n,k)`.
//!    Dividiendo entre un término base común `B(n,k)` (por factorial, el menor desplazamiento del
//!    numerador y el mayor del denominador), cada término es `polinomio × B`: la identidad se
//!    reduce a una **identidad de polinomios en (n, k)**. `Q` se obtiene resolviendo un sistema
//!    lineal exacto; la identidad se **demuestra** evaluándola en una rejilla de
//!    `(grado_n + 1) × (grado_k + 1)` puntos (un polinomio que se anula en esa rejilla es nulo).
//! 3. Sumando en `k`: `Σ_j p_j(n)·S(n+j) = G(n, αn+β+1) − G(n, lo) + Σ_j p_j(n)·Σ_{k=αn+β+1}^{α(n+j)+β} F(n+j, k)`.
//!    Esos **términos de frontera** son términos en `n` solo; se agrupan, se dividen entre su base
//!    y su suma es una identidad de polinomios en `n` que se demuestra igual.
//! 4. `S` y `a` cumplen la misma recurrencia para `n ≥ n₀`, su coeficiente principal no se anula
//!    para `n ≥ n₀` (se buscan sus raíces enteras) y coinciden en `n = 0 … n₀ + r − 1`:
//!    por inducción, `S(n) = a(n)` para todo `n ≥ 0`.

use std::fmt::Write as _;

use crate::bigint::{BigQ, Int};
use crate::expr::{Arena, Id, Node};
use crate::parse::parse;
use crate::rational::Q;

/// Grado máximo del polinomio `Q` del certificado.
pub const MAX_CERT_DEGREE: u32 = 6;

// ---- formas afines --------------------------------------------------------------------------

/// `a·n + b·k + c`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Lin {
    pub a: i64,
    pub b: i64,
    pub c: i64,
}

impl Lin {
    const fn new(a: i64, b: i64, c: i64) -> Lin {
        Lin { a, b, c }
    }
    /// `L(n + s, k + t)`.
    fn shift(self, s: i64, t: i64) -> Lin {
        Lin {
            c: self.c + self.a * s + self.b * t,
            ..self
        }
    }
    /// `L(n, αn + β)`: forma en `n` solo.
    fn subst(self, al: i64, be: i64) -> Lin {
        Lin::new(self.a + self.b * al, 0, self.c + self.b * be)
    }
    fn plus(self, d: i64) -> Lin {
        Lin {
            c: self.c + d,
            ..self
        }
    }
    fn neg(self) -> Lin {
        Lin::new(-self.a, -self.b, -self.c)
    }
    fn sub(self, o: Lin) -> Lin {
        Lin::new(self.a - o.a, self.b - o.b, self.c - o.c)
    }
    fn at(self, n: i64, k: i64) -> i128 {
        self.a as i128 * n as i128 + self.b as i128 * k as i128 + self.c as i128
    }
    fn is_const(self) -> bool {
        self.a == 0 && self.b == 0
    }
    /// Texto legible: `2n - k + 1`.
    pub fn show(self) -> String {
        let mut s = String::new();
        for (coef, name) in [(self.a, "n"), (self.b, "k"), (self.c, "")] {
            if coef == 0 {
                continue;
            }
            let mag = coef.unsigned_abs();
            if s.is_empty() {
                if coef < 0 {
                    s.push('-');
                }
            } else {
                s.push_str(if coef < 0 { " - " } else { " + " });
            }
            if name.is_empty() || mag != 1 {
                let _ = write!(s, "{mag}");
            }
            s.push_str(name);
        }
        if s.is_empty() { "0".into() } else { s }
    }
}

// ---- condiciones sobre n₀ ---------------------------------------------------------------------

/// Menor `n₀` tal que `p·n + q ≥ bound` para todo `n ≥ n₀` (`i64::MIN` = siempre; `None` = nunca).
fn need_univ(p: i64, q: i64, bound: i64) -> Option<i64> {
    match p.cmp(&0) {
        std::cmp::Ordering::Greater => {
            Some((bound - q).div_euclid(p) + i64::from((bound - q).rem_euclid(p) != 0))
        }
        std::cmp::Ordering::Equal => (q >= bound).then_some(i64::MIN),
        std::cmp::Ordering::Less => None,
    }
}

fn mx(a: Option<i64>, b: Option<i64>) -> Option<i64> {
    Some(a?.max(b?))
}

/// Región de la suma: `lo ≤ k ≤ αn + β`.
#[derive(Clone, Copy, Debug)]
struct Region {
    lo: i64,
    al: i64,
    be: i64,
}

impl Region {
    /// `L ≥ bound` en toda la región para `n ≥ n₀`: basta con los dos bordes en `k`.
    fn need(self, l: Lin, bound: i64) -> Option<i64> {
        mx(
            need_univ(l.a, l.c + l.b * self.lo, bound),
            need_univ(l.a + l.b * self.al, l.c + l.b * self.be, bound),
        )
    }
}

/// `L ≠ 0` (de signo constante) en un conjunto descrito por `need`.
fn need_nonzero(need: impl Fn(Lin, i64) -> Option<i64>, l: Lin) -> Option<i64> {
    match (need(l, 1), need(l.neg(), 1)) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    }
}

/// Acumula las condiciones `n ≥ n₀` que necesita la demostración.
struct Req {
    n0: i64,
    failed: Option<String>,
}

impl Req {
    fn add(&mut self, r: Option<i64>, what: impl FnOnce() -> String) {
        match r {
            Some(x) => self.n0 = self.n0.max(x),
            None => {
                if self.failed.is_none() {
                    self.failed = Some(what());
                }
            }
        }
    }
}

// ---- términos hipergeométricos ------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Fact,
    Poly,
}

#[derive(Clone, Copy, Debug)]
struct Slot {
    kind: Kind,
    /// En el numerador.
    num: bool,
    /// Factorial escrito en la fórmula: el evaluador exige argumento ≥ 0 también en el
    /// denominador (los que salen de un binomial siguen el convenio `1/m! = 0`).
    strict: bool,
    lin: Lin,
}

/// `coef · Π base^{forma} · Π factorial^{±1} · Π lineal^{±1}`.
#[derive(Clone, Debug)]
struct Term {
    coef: Q,
    pows: Vec<(Q, Lin)>,
    slots: Vec<Slot>,
}

struct Raw {
    term: Term,
    /// Binomiales pendientes de orientar: (arriba, abajo).
    binoms: Vec<(Lin, Lin)>,
}

fn lin_of(a: &Arena, id: Id, vn: u8, vk: Option<u8>) -> Option<Lin> {
    match a.get(id) {
        Node::Num(p, 1) => Some(Lin::new(0, 0, p)),
        Node::Var(v) if v == vn => Some(Lin::new(1, 0, 0)),
        Node::Var(v) if Some(v) == vk => Some(Lin::new(0, 1, 0)),
        Node::Neg(x) => Some(lin_of(a, x, vn, vk)?.neg()),
        Node::Add(x, y) => {
            let (p, q) = (lin_of(a, x, vn, vk)?, lin_of(a, y, vn, vk)?);
            Some(Lin::new(p.a + q.a, p.b + q.b, p.c + q.c))
        }
        Node::Sub(x, y) => Some(lin_of(a, x, vn, vk)?.sub(lin_of(a, y, vn, vk)?)),
        Node::Mul(x, y) => {
            let (p, q) = (lin_of(a, x, vn, vk)?, lin_of(a, y, vn, vk)?);
            let (s, l) = if p.is_const() {
                (p.c, q)
            } else if q.is_const() {
                (q.c, p)
            } else {
                return None;
            };
            Some(Lin::new(s * l.a, s * l.b, s * l.c))
        }
        _ => None,
    }
}

/// Valor constante (sin variables) de una subexpresión.
fn const_of(a: &Arena, id: Id) -> Option<Q> {
    crate::eval::eval(a, id, &mut crate::eval::Env::new()).ok()
}

fn raw_add(
    a: &Arena,
    id: Id,
    vn: u8,
    vk: Option<u8>,
    num: bool,
    raw: &mut Raw,
) -> Result<(), String> {
    if let Some(q) = const_of(a, id) {
        if q == Q::ZERO {
            return Err("factor constante nulo".into());
        }
        let c = raw.term.coef;
        raw.term.coef = if num { c.mul(q) } else { c.div(q) }.map_err(|e| e.to_string())?;
        return Ok(());
    }
    if let Some(l) = lin_of(a, id, vn, vk) {
        raw.term.slots.push(Slot {
            kind: Kind::Poly,
            num,
            strict: false,
            lin: l,
        });
        return Ok(());
    }
    match a.get(id) {
        Node::Mul(x, y) => {
            raw_add(a, x, vn, vk, num, raw)?;
            raw_add(a, y, vn, vk, num, raw)
        }
        Node::Div(x, y) => {
            raw_add(a, x, vn, vk, num, raw)?;
            raw_add(a, y, vn, vk, !num, raw)
        }
        Node::Neg(x) => {
            raw.term.coef = raw.term.coef.neg().map_err(|e| e.to_string())?;
            raw_add(a, x, vn, vk, num, raw)
        }
        Node::Fact(x) => {
            let l = lin_of(a, x, vn, vk).ok_or("factorial de algo que no es afín")?;
            raw.term.slots.push(Slot {
                kind: Kind::Fact,
                num,
                strict: true,
                lin: l,
            });
            Ok(())
        }
        Node::Binom(x, y) => {
            if !num {
                return Err("binomial en el denominador".into());
            }
            let top = lin_of(a, x, vn, vk).ok_or("binomial con argumento no afín")?;
            let bot = lin_of(a, y, vn, vk).ok_or("binomial con argumento no afín")?;
            raw.binoms.push((top, bot));
            Ok(())
        }
        Node::Pow(b, e) => {
            if let Some(base) = const_of(a, b) {
                if base == Q::ZERO {
                    return Err("potencia de base 0".into());
                }
                let l = lin_of(a, e, vn, vk).ok_or("exponente no afín")?;
                raw.term.pows.push((base, if num { l } else { l.neg() }));
                return Ok(());
            }
            let m = const_of(a, e)
                .and_then(|q| q.to_int())
                .filter(|m| (0..=24).contains(m))
                .ok_or("potencia no hipergeométrica")?;
            for _ in 0..m {
                raw_add(a, b, vn, vk, num, raw)?;
            }
            Ok(())
        }
        _ => Err(format!("factor no hipergeométrico: {}", a.show(id))),
    }
}

/// Orienta los binomiales: `C(A, B) = A!/(B!(A−B)!)` si `A ≥ 0` en todos los puntos usados, o
/// `C(A, B) = (−1)^B · (B−A−1)!/(B!(−A−1)!)` si `A ≤ −1` en todos (reflexión, válida para todo
/// entero `B`, con `C(·, B) = 0` si `B < 0`).
fn resolve(raw: Raw, need: impl Fn(Lin, i64) -> Option<i64>, req: &mut Req) -> Term {
    let mut t = raw.term;
    for (top, bot) in raw.binoms {
        let std = need(top, 0);
        let refl = need(top.neg().plus(-1), 0);
        let use_std = match (std, refl) {
            (Some(x), Some(y)) => x <= y,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => {
                req.add(None, || {
                    format!(
                        "C({}, {}): la parte de arriba cambia de signo",
                        top.show(),
                        bot.show()
                    )
                });
                true
            }
        };
        let fact = |lin: Lin, num: bool| Slot {
            kind: Kind::Fact,
            num,
            strict: false,
            lin,
        };
        if use_std {
            req.add(std, String::new);
            t.slots.push(fact(top, true));
            t.slots.push(fact(bot, false));
            t.slots.push(fact(top.sub(bot), false));
        } else {
            req.add(refl, String::new);
            t.pows.push((Q::int(-1), bot));
            t.slots.push(fact(bot.sub(top).plus(-1), true));
            t.slots.push(fact(bot, false));
            t.slots.push(fact(top.neg().plus(-1), false));
        }
    }
    t
}

/// Cancela los pares `x!` (numerador) / `x!` (denominador) con el mismo argumento. Es exacto
/// en todos los puntos donde se usa el término, porque allí el factorial del numerador ya
/// tiene que tener argumento ≥ 0 (condición que se exige antes de llamar a esta función).
fn cancel_pairs(t: &mut Term) {
    while let Some((i, j)) = t.slots.iter().enumerate().find_map(|(i, s)| {
        (s.kind == Kind::Fact && s.num)
            .then(|| {
                t.slots
                    .iter()
                    .position(|d| d.kind == Kind::Fact && !d.num && d.lin == s.lin)
                    .map(|j| (i, j))
            })
            .flatten()
    }) {
        let (a, b) = (i.max(j), i.min(j));
        t.slots.remove(a);
        t.slots.remove(b);
    }
}

fn show_term(t: &Term) -> String {
    let mut num = Vec::new();
    let mut den = Vec::new();
    if t.coef.num() != 1 || t.coef.den() != 1 {
        num.push(t.coef.num().to_string());
        if t.coef.den() != 1 {
            den.push(t.coef.den().to_string());
        }
    }
    for (b, l) in &t.pows {
        num.push(format!("({b})^({})", l.show()));
    }
    for s in &t.slots {
        let x = match s.kind {
            Kind::Fact => format!("({})!", s.lin.show()),
            Kind::Poly => format!("({})", s.lin.show()),
        };
        if s.num { num.push(x) } else { den.push(x) }
    }
    let n = if num.is_empty() {
        "1".to_string()
    } else {
        num.join("·")
    };
    if den.is_empty() {
        n
    } else {
        format!("{n} / ({})", den.join("·"))
    }
}

// ---- polinomios -------------------------------------------------------------------------------

/// Polinomio en `n` con coeficientes racionales (`c0 + c1 n + …`).
#[derive(Clone, Debug, PartialEq)]
pub struct Poly1(pub Vec<BigQ>);

impl Poly1 {
    pub fn from_ints(c: &[i64]) -> Poly1 {
        Poly1(c.iter().map(|&x| BigQ::from_i128(x as i128)).collect()).trim()
    }
    fn constant(q: BigQ) -> Poly1 {
        Poly1(vec![q]).trim()
    }
    fn lin(a: i64, c: i64) -> Poly1 {
        Poly1::from_ints(&[c, a])
    }
    fn trim(mut self) -> Poly1 {
        while self.0.last().is_some_and(|c| c.is_zero()) {
            self.0.pop();
        }
        self
    }
    fn mul(&self, o: &Poly1) -> Poly1 {
        if self.0.is_empty() || o.0.is_empty() {
            return Poly1(vec![]);
        }
        let mut r = vec![BigQ::zero(); self.0.len() + o.0.len() - 1];
        for (i, x) in self.0.iter().enumerate() {
            for (j, y) in o.0.iter().enumerate() {
                r[i + j] = r[i + j].add(&x.mul(y));
            }
        }
        Poly1(r).trim()
    }
    fn add(&self, o: &Poly1) -> Poly1 {
        let mut r = vec![BigQ::zero(); self.0.len().max(o.0.len())];
        for (i, x) in self.0.iter().enumerate() {
            r[i] = r[i].add(x);
        }
        for (i, x) in o.0.iter().enumerate() {
            r[i] = r[i].add(x);
        }
        Poly1(r).trim()
    }
    pub fn eval(&self, x: &BigQ) -> BigQ {
        self.0
            .iter()
            .rev()
            .fold(BigQ::zero(), |acc, c| acc.mul(x).add(c))
    }
    fn degree(&self) -> u32 {
        self.0.len().saturating_sub(1) as u32
    }
    pub fn show(&self) -> String {
        if self.0.is_empty() {
            return "0".into();
        }
        let mut s = String::new();
        for (i, c) in self.0.iter().enumerate().rev() {
            if c.is_zero() {
                continue;
            }
            let txt = c.to_string();
            let (neg, mag) = match txt.strip_prefix('-') {
                Some(m) => (true, m.to_string()),
                None => (false, txt),
            };
            if s.is_empty() {
                if neg {
                    s.push('-');
                }
            } else {
                s.push_str(if neg { " - " } else { " + " });
            }
            let var = match i {
                0 => String::new(),
                1 => "n".into(),
                _ => format!("n^{i}"),
            };
            if var.is_empty() || mag != "1" {
                s.push_str(&mag);
            }
            s.push_str(&var);
        }
        s
    }
}

/// Polinomio en `(n, k)`: lista de monomios `c·n^u·k^v`.
#[derive(Clone, Debug)]
struct Poly2(Vec<((u32, u32), BigQ)>);

impl Poly2 {
    fn eval(&self, n: i64, k: i64) -> BigQ {
        let (n, k) = (BigQ::from_i128(n as i128), BigQ::from_i128(k as i128));
        let mut s = BigQ::zero();
        for ((u, v), c) in &self.0 {
            s = s.add(&c.mul(&powq(&n, *u)).mul(&powq(&k, *v)));
        }
        s
    }
    /// `Q(n, αn + γ)`.
    fn subst(&self, al: i64, ga: i64) -> Poly1 {
        let kpoly = Poly1::lin(al, ga);
        let mut r = Poly1(vec![]);
        for ((u, v), c) in &self.0 {
            let mut m = Poly1::constant(c.clone());
            for _ in 0..*u {
                m = m.mul(&Poly1::lin(1, 0));
            }
            for _ in 0..*v {
                m = m.mul(&kpoly);
            }
            r = r.add(&m);
        }
        r
    }
    fn show(&self) -> String {
        let terms: Vec<String> = self
            .0
            .iter()
            .filter(|(_, c)| !c.is_zero())
            .map(|((u, v), c)| {
                let mut m = String::new();
                if *u > 0 {
                    m.push_str(
                        if *u == 1 {
                            "n".into()
                        } else {
                            format!("n^{u}")
                        }
                        .as_str(),
                    );
                }
                if *v > 0 {
                    if !m.is_empty() {
                        m.push('·');
                    }
                    m.push_str(
                        if *v == 1 {
                            "k".into()
                        } else {
                            format!("k^{v}")
                        }
                        .as_str(),
                    );
                }
                if m.is_empty() {
                    format!("{c}")
                } else if c == &BigQ::one() {
                    m
                } else {
                    format!("({c})·{m}")
                }
            })
            .collect();
        if terms.is_empty() {
            "0".into()
        } else {
            terms.join(" + ")
        }
    }
}

fn powq(x: &BigQ, e: u32) -> BigQ {
    let mut r = BigQ::one();
    for _ in 0..e {
        r = r.mul(x);
    }
    r
}

// ---- instancias y base común ----------------------------------------------------------------

/// Término de frontera y, si es de G, cómo sustituir Q: `(α, γ, signo)` para `signo·Q(n, αn + γ)`.
type BndInst = (Inst, Option<(i64, i64, i64)>);

/// Multiplicador de una instancia en la identidad.
#[derive(Clone, Debug)]
enum Mult {
    /// Polinomio en `n`.
    P(Poly1),
    /// `sign · Q(n, k + shift)` (Q desconocido o ya resuelto).
    Q { shift: i64, sign: i64 },
}

/// Un término concreto (desplazado o sustituido), con los argumentos de cada factor.
#[derive(Clone, Debug)]
struct Inst {
    coef: Q,
    args: Vec<Lin>,
    pexp: Vec<Lin>,
    mult: Mult,
}

impl Inst {
    fn of(t: &Term, f: impl Fn(Lin) -> Lin, offsets: Option<&[i64]>, mult: Mult) -> Inst {
        Inst {
            coef: t.coef,
            args: t
                .slots
                .iter()
                .enumerate()
                .map(|(i, s)| f(s.lin.plus(offsets.map_or(0, |o| o[i]))))
                .collect(),
            pexp: t.pows.iter().map(|(_, l)| f(*l)).collect(),
            mult,
        }
    }
}

/// Término base común: por factor, el menor desplazamiento del numerador y el mayor del
/// denominador; por potencia, el menor exponente.
struct Base {
    fact_c: Vec<i64>,
    pow_c: Vec<i64>,
}

fn base_of(slots: &[Slot], insts: &[Inst]) -> Result<Base, String> {
    let first = insts.first().ok_or("sin términos")?;
    let mut fact_c = Vec::new();
    for (i, s) in slots.iter().enumerate() {
        let d = (first.args[i].a, first.args[i].b);
        if s.kind == Kind::Fact && insts.iter().any(|x| (x.args[i].a, x.args[i].b) != d) {
            return Err("factoriales con direcciones distintas".into());
        }
        let cs = insts.iter().map(|x| x.args[i].c);
        fact_c.push(if s.num {
            cs.min().unwrap()
        } else {
            cs.max().unwrap()
        });
    }
    let mut pow_c = Vec::new();
    for j in 0..first.pexp.len() {
        let d = (first.pexp[j].a, first.pexp[j].b);
        if insts.iter().any(|x| (x.pexp[j].a, x.pexp[j].b) != d) {
            return Err("potencias con exponentes de direcciones distintas".into());
        }
        pow_c.push(insts.iter().map(|x| x.pexp[j].c).min().unwrap());
    }
    Ok(Base { fact_c, pow_c })
}

/// `instancia / base` en el punto (n, k): producto de factores lineales (y los factores
/// lineales del denominador). `None` si se anula un denominador.
fn w_at(slots: &[Slot], pb: &[Q], base: &Base, x: &Inst, n: i64, k: i64) -> Option<BigQ> {
    let mut num = BigQ::from_q(x.coef);
    let mut den = BigQ::one();
    for (i, s) in slots.iter().enumerate() {
        let l = x.args[i];
        let v = l.at(n, k) - l.c as i128; // a·n + b·k
        match s.kind {
            Kind::Fact => {
                let (lo, hi) = if s.num {
                    (base.fact_c[i], l.c)
                } else {
                    (l.c, base.fact_c[i])
                };
                for t in lo + 1..=hi {
                    num = num.mul(&BigQ::from_i128(v + t as i128));
                }
            }
            Kind::Poly => {
                let val = BigQ::from_i128(v + l.c as i128);
                if s.num {
                    num = num.mul(&val);
                } else {
                    if val.is_zero() {
                        return None;
                    }
                    den = den.mul(&val);
                }
            }
        }
    }
    for (j, (b, _)) in pb.iter().zip(&x.pexp).enumerate() {
        let e = x.pexp[j].c - base.pow_c[j];
        num = num.mul(&powq(&BigQ::from_q(*b), e as u32));
    }
    num.div(&den).ok()
}

/// Grados (en n, en k) de `instancia / base` sin denominadores, y de los denominadores.
fn degrees(slots: &[Slot], base: &Base, x: &Inst) -> ((u32, u32), (u32, u32)) {
    let (mut dn, mut dk, mut en, mut ek) = (0, 0, 0, 0);
    for (i, s) in slots.iter().enumerate() {
        let l = x.args[i];
        let (fa, fb) = (u32::from(l.a != 0), u32::from(l.b != 0));
        match s.kind {
            Kind::Fact => {
                let cnt = (l.c - base.fact_c[i]).unsigned_abs() as u32;
                dn += cnt * fa;
                dk += cnt * fb;
            }
            Kind::Poly if s.num => {
                dn += fa;
                dk += fb;
            }
            Kind::Poly => {
                en += fa;
                ek += fb;
            }
        }
    }
    ((dn, dk), (en, ek))
}

fn mult_eval(m: &Mult, q: Option<&Poly2>, n: i64, k: i64) -> BigQ {
    match m {
        Mult::P(p) => p.eval(&BigQ::from_i128(n as i128)),
        Mult::Q { shift, sign } => {
            let v = q.expect("Q resuelto").eval(n, k + shift);
            if *sign < 0 { v.neg() } else { v }
        }
    }
}

/// Demuestra `Σ mult·instancia ≡ 0` como identidad de funciones racionales: al multiplicar
/// por el producto de denominadores queda un polinomio de grados ≤ (Dn, Dk), y se evalúa en
/// una rejilla de (Dn+1)×(Dk+1) puntos donde ningún denominador se anula.
/// Con `two_vars = false` es una identidad en `n` solo. Devuelve los puntos evaluados.
fn prove_identity(
    slots: &[Slot],
    pb: &[Q],
    insts: &[Inst],
    q: Option<(&Poly2, u32)>,
    two_vars: bool,
) -> Result<usize, String> {
    let base = base_of(slots, insts)?;
    let (mut dn, mut dk, mut en, mut ek) = (0, 0, 0, 0);
    for x in insts {
        let ((a, b), (c, d)) = degrees(slots, &base, x);
        let (mn, mk) = match &x.mult {
            Mult::P(p) => (p.degree(), 0),
            Mult::Q { .. } => {
                let d = q.map_or(0, |(_, d)| d);
                (d, d)
            }
        };
        dn = dn.max(a + mn);
        dk = dk.max(b + mk);
        en += c;
        ek += d;
    }
    let (gn, gk) = (dn + en, if two_vars { dk + ek } else { 0 });
    for attempt in 0..60i64 {
        let n0 = 211 + 13 * attempt;
        let k0 = if two_vars { 97 + 29 * attempt } else { 0 };
        let mut ok = true;
        let mut points = 0;
        'grid: for i in 0..=gn as i64 {
            for j in 0..=gk as i64 {
                let (n, k) = (n0 + i, k0 + j);
                let mut sum = BigQ::zero();
                for x in insts {
                    let Some(w) = w_at(slots, pb, &base, x, n, k) else {
                        ok = false;
                        break 'grid;
                    };
                    sum = sum.add(&mult_eval(&x.mult, q.map(|p| p.0), n, k).mul(&w));
                }
                if !sum.is_zero() {
                    return Err(format!("la identidad falla en n = {n}, k = {k}"));
                }
                points += 1;
            }
        }
        if ok {
            return Ok(points);
        }
    }
    Err("no se encontró una rejilla sin polos".into())
}

/// Resuelve un sistema lineal exacto `M·x = b` (última columna = b). Las variables libres
/// valen 0. `None` si es incompatible.
fn solve(mut m: Vec<Vec<BigQ>>, nvars: usize) -> Option<Vec<BigQ>> {
    let rows = m.len();
    let mut piv = Vec::new();
    let mut r = 0;
    for c in 0..nvars {
        let Some(p) = (r..rows).find(|&i| !m[i][c].is_zero()) else {
            continue;
        };
        m.swap(r, p);
        let inv = m[r][c].recip().ok()?;
        for x in m[r].iter_mut() {
            *x = x.mul(&inv);
        }
        let pivot_row = m[r].clone();
        for (i, row) in m.iter_mut().enumerate() {
            if i != r && !row[c].is_zero() {
                let f = row[c].clone();
                for (x, y) in row.iter_mut().zip(&pivot_row) {
                    *x = x.sub(&f.mul(y));
                }
            }
        }
        piv.push(c);
        r += 1;
    }
    if m[r..].iter().any(|row| !row[nvars].is_zero()) {
        return None;
    }
    let mut sol = vec![BigQ::zero(); nvars];
    for (i, &c) in piv.iter().enumerate() {
        sol[c] = m[i][nvars].clone();
    }
    Some(sol)
}

// ---- demostración ---------------------------------------------------------------------------

/// Resultado de una demostración.
#[derive(Clone, Debug)]
pub struct Proof {
    /// Desde qué n vale todo el razonamiento simbólico (antes, valores comprobados uno a uno).
    pub n0: i64,
    /// Recurrencia común, como texto.
    pub recurrence: String,
    /// Certificado `G(n,k) = Q(n,k)·C(n,k)`.
    pub certificate: String,
    /// Puntos evaluados en las identidades polinómicas (principal y de frontera).
    pub points: usize,
    /// Valores iniciales comprobados exactamente.
    pub initial: i64,
    /// Orden de la recurrencia.
    pub order: i64,
    /// Recurrencia en LaTeX.
    pub recurrence_tex: String,
    /// Certificado en LaTeX (`G(n,k) = …`).
    pub certificate_tex: String,
}

fn show_recurrence(rec: &[Poly1]) -> String {
    let parts: Vec<String> = rec
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.0.is_empty())
        .map(|(j, p)| {
            let a = if j == 0 {
                "a(n)".to_string()
            } else {
                format!("a(n+{j})")
            };
            format!("({})·{a}", p.show())
        })
        .collect();
    format!("{} = 0", parts.join(" + "))
}

/// Raíz entera más grande ≥ `from` de un polinomio no nulo (o `None`).
fn largest_integer_root(p: &Poly1, from: i64) -> Result<Option<i64>, String> {
    let lead = p.0.last().ok_or("coeficiente principal nulo")?;
    // cota de Cauchy: |raíz| ≤ 1 + Σ |c_i / c_lead|
    let mut bound = BigQ::one();
    for c in &p.0[..p.0.len() - 1] {
        let r = c.div(lead).map_err(|e| e.to_string())?;
        bound = bound.add(&if r.num().is_neg() { r.neg() } else { r });
    }
    let hi = bound
        .num()
        .to_i128()
        .zip(bound.den().to_u128())
        .map(|(n, d)| n / d as i128 + 1)
        .filter(|&h| h < 1_000_000)
        .ok_or("cota de raíces demasiado grande")? as i64;
    Ok((from..=hi)
        .rev()
        .find(|&x| p.eval(&BigQ::from_i128(x as i128)).is_zero()))
}

/// Suma a demostrar, ya analizada.
struct SumSpec {
    arena: Arena,
    root: Id,
    vn: u8,
    raw: Raw,
    region: Region,
}

fn parse_sum(src: &str) -> Result<SumSpec, String> {
    let mut arena = Arena::new();
    let vn = arena.var_index("n").ok_or("variable n")?;
    let root = parse(&mut arena, src)?;
    let Node::Sum { var, lo, hi, body } = arena.get(root) else {
        return Err("la fórmula no es una suma sum(k, lo, hi, …)".into());
    };
    let lo = const_of(&arena, lo)
        .and_then(|q| q.to_int())
        .ok_or("límite inferior no constante")? as i64;
    let h = lin_of(&arena, hi, vn, None).ok_or("límite superior no afín en n")?;
    if h.a < 0 {
        return Err("límite superior decreciente".into());
    }
    let mut raw = Raw {
        term: Term {
            coef: Q::ONE,
            pows: vec![],
            slots: vec![],
        },
        binoms: vec![],
    };
    raw_add(&arena, body, vn, Some(var), true, &mut raw)?;
    Ok(SumSpec {
        arena,
        root,
        vn,
        raw,
        region: Region {
            lo,
            al: h.a,
            be: h.c,
        },
    })
}

/// Valor exacto de la suma en `n`.
fn sum_value(arena: &Arena, root: Id, vn: u8, n: i64) -> Option<BigQ> {
    let mut env = crate::exact::ExactEnv::new(crate::exact::Limits::default());
    env.set(vn, BigQ::from_i128(n as i128));
    crate::exact::eval(arena, root, &mut env).ok()
}

/// Demuestra `S(n) = a(n)` para todo `n ≥ 0`, si `a` cumple `rec` para `n ≥ rec_start` y
/// `value(n)` da a(n) exactamente.
fn prove_with(
    sum_src: &str,
    rec: &[Poly1],
    rec_start: i64,
    value: impl Fn(i64) -> Option<BigQ>,
) -> Result<Proof, String> {
    let SumSpec {
        arena,
        root,
        vn,
        raw,
        region: rg,
    } = parse_sum(sum_src)?;
    let r = rec
        .len()
        .checked_sub(1)
        .filter(|&r| r >= 1)
        .ok_or("recurrencia vacía")? as i64;
    let mut req = Req {
        n0: rec_start.max(0),
        failed: None,
    };
    // la región no salta: αn + β ≥ lo − 1
    req.add(need_univ(rg.al, rg.be, rg.lo - 1), || {
        "región de suma vacía".into()
    });

    // Puntos donde se usa F: (n+j, k) con k en la región (2D) y (n+j, αn+β+t) (frontera).
    let tails: Vec<(i64, i64)> = (1..=r)
        .flat_map(|j| (1..=rg.al * j).map(move |t| (j, t)))
        .collect();
    let need_f = |l: Lin, bound: i64| -> Option<i64> {
        let mut acc = Some(i64::MIN);
        for j in 0..=r {
            acc = mx(acc, rg.need(l.shift(j, 0), bound));
        }
        for &(j, t) in &tails {
            let u = l.shift(j, 0).subst(rg.al, rg.be + t);
            acc = mx(acc, need_univ(u.a, u.c, bound));
        }
        acc
    };
    let mut f = resolve(raw, need_f, &mut req);
    for sl in &f.slots {
        if sl.kind == Kind::Fact && (sl.strict || sl.num) {
            req.add(need_f(sl.lin, 0), || {
                format!("({})! puede ser negativo", sl.lin.show())
            });
        }
        if sl.kind == Kind::Poly && !sl.num {
            req.add(need_nonzero(need_f, sl.lin), || {
                format!("el divisor {} puede anularse", sl.lin.show())
            });
        }
    }
    cancel_pairs(&mut f);

    // Dos formas de certificado: C con los factores lineales de F, o sin ellos (G no tiene por
    // qué anularse donde se anula un factor lineal de F).
    let attempt = |keep_poly: bool| -> Result<(Poly2, usize, Term, i64), String> {
        let mut req = Req {
            n0: req.n0,
            failed: req.failed.clone(),
        };
        // Término C del certificado: por factorial, el desplazamiento que hace polinómicos
        // C(n,k)/B y C(n,k+1)/B.
        let offsets: Vec<i64> = f
            .slots
            .iter()
            .map(|sl| match (sl.kind, sl.num) {
                (Kind::Fact, true) => (sl.lin.a * r).min(0) + (-sl.lin.b).max(0),
                (Kind::Fact, false) => (sl.lin.a * r).max(0) - sl.lin.b.max(0),
                _ => 0,
            })
            .collect();
        let mut c_term = f.clone();
        c_term.coef = Q::ONE;
        for (sl, o) in c_term.slots.iter_mut().zip(&offsets) {
            sl.lin = sl.lin.plus(*o);
            if !keep_poly && sl.kind == Kind::Poly {
                sl.lin = Lin::new(0, 0, 1);
            }
        }
        // instancia de C: los factores lineales, constantes 1 si no se conservan
        let c_inst = |x: Inst| -> Inst {
            let mut x = x;
            for (i, sl) in f.slots.iter().enumerate() {
                if !keep_poly && sl.kind == Kind::Poly {
                    x.args[i] = Lin::new(0, 0, 1);
                }
            }
            x
        };
        let pb: Vec<Q> = f.pows.iter().map(|p| p.0).collect();

        // Identidad principal (2D).
        let mut main: Vec<Inst> = (0..=r)
            .map(|j| {
                Inst::of(
                    &f,
                    |l| l.shift(j, 0),
                    None,
                    Mult::P(rec[j as usize].clone()),
                )
            })
            .collect();
        main.push(c_inst(Inst::of(
            &f,
            |l| l.shift(0, 1),
            Some(&offsets),
            Mult::Q { shift: 1, sign: -1 },
        )));
        main.push(c_inst(Inst::of(
            &f,
            |l| l,
            Some(&offsets),
            Mult::Q { shift: 0, sign: 1 },
        )));
        let base = base_of(&f.slots, &main)?;
        for (i, sl) in f.slots.iter().enumerate() {
            if sl.kind == Kind::Fact && sl.num {
                let l = Lin {
                    c: base.fact_c[i],
                    ..main[0].args[i]
                };
                req.add(rg.need(l, 0), || {
                    format!("({})! puede ser negativo en la región", l.show())
                });
            }
            if sl.kind == Kind::Poly && !sl.num {
                for x in &main[r as usize + 1..] {
                    req.add(need_nonzero(|l, b| rg.need(l, b), x.args[i]), || {
                        format!("el divisor {} puede anularse", x.args[i].show())
                    });
                }
            }
        }

        // Términos de frontera (en n): −G(n, lo) + G(n, αn+β+1) + Σ p_j(n) Σ_t F(n+j, αn+β+t).
        let mut bnd: Vec<BndInst> = Vec::new(); // (inst, Q(n, αn+γ)·signo)
        bnd.push((
            c_inst(Inst::of(
                &f,
                |l| l.subst(0, rg.lo),
                Some(&offsets),
                Mult::P(Poly1(vec![])),
            )),
            Some((0, rg.lo, -1)),
        ));
        bnd.push((
            c_inst(Inst::of(
                &f,
                |l| l.subst(rg.al, rg.be + 1),
                Some(&offsets),
                Mult::P(Poly1(vec![])),
            )),
            Some((rg.al, rg.be + 1, 1)),
        ));
        for &(j, t) in &tails {
            bnd.push((
                Inst::of(
                    &f,
                    |l| l.shift(j, 0).subst(rg.al, rg.be + t),
                    None,
                    Mult::P(rec[j as usize].clone()),
                ),
                None,
            ));
        }
        // Quitar los términos nulos (algún factorial del denominador siempre negativo) y agrupar
        // por direcciones de los factores.
        let mut groups: Vec<Vec<BndInst>> = Vec::new();
        'inst: for (x, qm) in bnd {
            for (i, sl) in f.slots.iter().enumerate() {
                let l = x.args[i];
                if sl.kind == Kind::Fact
                    && !sl.num
                    && let Some(z) = need_univ(-l.a, -l.c, 1)
                    && z <= req.n0.max(0) + 64
                {
                    req.add(Some(z), String::new);
                    continue 'inst;
                }
            }
            let sig = |y: &Inst| -> Vec<i64> {
                y.args
                    .iter()
                    .zip(&f.slots)
                    .filter(|(_, s)| s.kind == Kind::Fact)
                    .map(|(l, _)| l.a)
                    .chain(y.pexp.iter().map(|l| l.a))
                    .collect()
            };
            match groups.iter_mut().find(|g| sig(&g[0].0) == sig(&x)) {
                Some(g) => g.push((x, qm)),
                None => groups.push(vec![(x, qm)]),
            }
        }
        for g in &groups {
            let insts: Vec<Inst> = g.iter().map(|p| p.0.clone()).collect();
            let b = base_of(&f.slots, &insts)?;
            for (i, sl) in f.slots.iter().enumerate() {
                if sl.kind == Kind::Fact && sl.num {
                    let l = Lin {
                        c: b.fact_c[i],
                        ..insts[0].args[i]
                    };
                    req.add(need_univ(l.a, l.c, 0), || {
                        format!("({})! puede ser negativo", l.show())
                    });
                }
                if sl.kind == Kind::Poly && !sl.num {
                    for x in &insts {
                        let l = x.args[i];
                        req.add(need_nonzero(|l, b| need_univ(l.a, l.c, b), l), || {
                            format!("el divisor {} puede anularse", l.show())
                        });
                    }
                }
            }
        }
        if let Some(why) = req.failed.take() {
            return Err(format!("dominio: {why}"));
        }

        // Certificado: Q de grado creciente.
        let mut found = None;
        for dq in 0..=MAX_CERT_DEGREE {
            let mons: Vec<(u32, u32)> = (0..=dq)
                .flat_map(|t| (0..=t).map(move |v| (t - v, v)))
                .collect();
            let need_rows = 2 * mons.len() + 12;
            let mut rows = Vec::new();
            let mut rng = crate::rng::Rng::new(0x2E11 + dq as u64);
            let mut tries = 0;
            while rows.len() < need_rows && tries < 20 * need_rows {
                tries += 1;
                let n = 8 + rng.below(70) as i64;
                let k = 3 + rng.below(60) as i64;
                let ws: Option<Vec<BigQ>> = main
                    .iter()
                    .map(|x| w_at(&f.slots, &pb, &base, x, n, k))
                    .collect();
                let Some(ws) = ws else { continue };
                let mut row = Vec::with_capacity(mons.len() + 1);
                let (nq, kq, k1q) = (
                    BigQ::from_i128(n as i128),
                    BigQ::from_i128(k as i128),
                    BigQ::from_i128(k as i128 + 1),
                );
                let (wc1, wc0) = (&ws[r as usize + 1], &ws[r as usize + 2]);
                for &(u, v) in &mons {
                    let nu = powq(&nq, u);
                    let a1 = nu.mul(&powq(&k1q, v)).mul(wc1).neg();
                    let a0 = nu.mul(&powq(&kq, v)).mul(wc0);
                    row.push(a1.add(&a0));
                }
                let mut rhs = BigQ::zero();
                for (j, w) in ws.iter().take(r as usize + 1).enumerate() {
                    rhs = rhs.sub(&rec[j].eval(&nq).mul(w));
                }
                row.push(rhs);
                rows.push(row);
            }
            // Filtro rápido: si el sistema es incompatible módulo p = 2⁶¹ − 1, se salta este grado
            // (solo puede descartar intentos, nunca aceptar nada).
            if !consistent_mod_p(&rows, mons.len()) {
                continue;
            }
            let Some(sol) = solve(rows, mons.len()) else {
                continue;
            };
            let q = Poly2(mons.iter().copied().zip(sol).collect());
            let Ok(p_main) = prove_identity(&f.slots, &pb, &main, Some((&q, dq)), true) else {
                continue;
            };
            // Frontera, con Q ya conocido.
            let mut p_bnd = 0;
            let mut ok = true;
            for g in &groups {
                let insts: Vec<Inst> = g
                    .iter()
                    .map(|(x, qm)| {
                        let mut x = x.clone();
                        if let Some((al, ga, sign)) = qm {
                            let mut p = q.subst(*al, *ga);
                            if *sign < 0 {
                                p = p.mul(&Poly1::from_ints(&[-1]));
                            }
                            x.mult = Mult::P(p);
                        }
                        x
                    })
                    .collect();
                match prove_identity(&f.slots, &pb, &insts, None, false) {
                    Ok(p) => p_bnd += p,
                    Err(_) => {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                found = Some((q, p_main + p_bnd));
                break;
            }
        }
        let (q, points) = found.ok_or("no se encontró certificado de Zeilberger")?;
        Ok((q, points, c_term, req.n0))
    };
    let mut last = String::new();
    let mut got = None;
    for keep in [true, false] {
        match attempt(keep) {
            Ok(x) => {
                got = Some(x);
                break;
            }
            Err(e) => last = e,
        }
    }
    let (q, points, c_term, req_n0) = got.ok_or(last)?;

    // Coeficiente principal sin raíces enteras ≥ n₀.
    let mut n0 = req_n0.max(0);
    if let Some(root) = largest_integer_root(&rec[r as usize], n0)? {
        n0 = root + 1;
    }
    // Valores iniciales: n = 0 … n₀ + r − 1.
    let initial = n0 + r;
    for n in 0..initial {
        let (Some(x), Some(y)) = (sum_value(&arena, root, vn, n), value(n)) else {
            return Err(format!("no se pudo evaluar n = {n}"));
        };
        if x != y {
            return Err(format!("valor inicial distinto en n = {n}: {x} ≠ {y}"));
        }
    }
    Ok(Proof {
        n0,
        recurrence: show_recurrence(rec),
        certificate: if q.0.iter().all(|(_, c)| c.is_zero()) {
            "G(n,k) = 0 (la recurrencia se cumple término a término)".into()
        } else {
            format!("G(n,k) = [{}] · {}", q.show(), show_term(&c_term))
        },
        points,
        initial,
        order: r,
        recurrence_tex: tex_recurrence(rec),
        certificate_tex: tex_certificate(&q, &c_term),
    })
}

/// Demuestra una fórmula de suma para una sucesión del catálogo C, usando la recurrencia
/// P-recursiva que declara su algoritmo (contrastada antes con sus términos).
pub fn prove_sequence(name: &str, sum_src: &str) -> Result<Proof, String> {
    let seq = crate::ck::find(name).ok_or_else(|| format!("sucesión desconocida: {name}"))?;
    let coefs = crate::ck::precursive(seq.id)
        .ok_or_else(|| format!("{name} no declara una recurrencia P-recursiva"))?;
    let rec: Vec<Poly1> = coefs.iter().map(|c| Poly1::from_ints(c)).collect();
    let terms: Vec<BigQ> = crate::ck::terms(seq.id, 200)?
        .into_iter()
        .map(BigQ::int)
        .collect::<Vec<BigQ>>();
    // la declaración tiene que cumplirse en los términos del algoritmo
    let r = rec.len() - 1;
    for n in 0..terms.len().saturating_sub(r) {
        let nq = BigQ::from_i128(n as i128);
        let s = (0..=r).fold(BigQ::zero(), |acc, j| {
            acc.add(&rec[j].eval(&nq).mul(&terms[n + j]))
        });
        if !s.is_zero() {
            return Err(format!(
                "la recurrencia declarada para {name} falla en n = {n}"
            ));
        }
    }
    prove_with(sum_src, &rec, 0, |n| terms.get(n as usize).cloned())
}

/// Recurrencia de primer orden de un término hipergeométrico en `n`:
/// `d₁(n)·T(n+1) + d₀(n)·T(n) = 0` para `n ≥ n₀`.
fn term_recurrence(src: &str) -> Result<(Vec<Poly1>, i64, Arena, Id, u8), String> {
    let mut arena = Arena::new();
    let vn = arena.var_index("n").ok_or("variable n")?;
    let root = parse(&mut arena, src)?;
    let mut raw = Raw {
        term: Term {
            coef: Q::ONE,
            pows: vec![],
            slots: vec![],
        },
        binoms: vec![],
    };
    raw_add(&arena, root, vn, None, true, &mut raw)?;
    let mut req = Req {
        n0: 0,
        failed: None,
    };
    let need = |l: Lin, b: i64| mx(need_univ(l.a, l.c, b), need_univ(l.a, l.c + l.a, b));
    let t = resolve(raw, need, &mut req);
    let insts = [
        Inst::of(&t, |l| l, None, Mult::P(Poly1(vec![]))),
        Inst::of(&t, |l| l.shift(1, 0), None, Mult::P(Poly1(vec![]))),
    ];
    let base = base_of(&t.slots, &insts)?;
    // W_i = N_i / D_i como polinomios: d₁ = N₀·D₁, d₀ = −N₁·D₀.
    let mut nd = Vec::new();
    for x in &insts {
        let mut num = Poly1::constant(BigQ::from_q(x.coef));
        let mut den = Poly1::from_ints(&[1]);
        for (i, sl) in t.slots.iter().enumerate() {
            let l = x.args[i];
            match sl.kind {
                Kind::Fact => {
                    let (lo, hi) = if sl.num {
                        (base.fact_c[i], l.c)
                    } else {
                        (l.c, base.fact_c[i])
                    };
                    for c in lo + 1..=hi {
                        num = num.mul(&Poly1::lin(l.a, c));
                    }
                    if sl.num || sl.strict {
                        req.add(need_univ(l.a, l.c, 0), || {
                            format!("({})! puede ser negativo", l.show())
                        });
                    }
                }
                Kind::Poly if sl.num => num = num.mul(&Poly1::lin(l.a, l.c)),
                Kind::Poly => {
                    req.add(need_nonzero(|l, b| need_univ(l.a, l.c, b), l), || {
                        format!("el divisor {} puede anularse", l.show())
                    });
                    den = den.mul(&Poly1::lin(l.a, l.c));
                }
            }
        }
        for (j, (b, _)) in t.pows.iter().enumerate() {
            let e = x.pexp[j].c - base.pow_c[j];
            num = num.mul(&Poly1::constant(powq(&BigQ::from_q(*b), e as u32)));
        }
        nd.push((num, den));
    }
    for (i, sl) in t.slots.iter().enumerate() {
        if sl.kind == Kind::Fact && sl.num {
            let l = Lin {
                c: base.fact_c[i],
                ..insts[0].args[i]
            };
            req.add(need_univ(l.a, l.c, 0), || {
                format!("({})! puede ser negativo", l.show())
            });
        }
    }
    if let Some(why) = req.failed {
        return Err(format!("dominio del término: {why}"));
    }
    let d1 = nd[0].0.mul(&nd[1].1);
    let d0 = nd[1].0.mul(&nd[0].1).mul(&Poly1::from_ints(&[-1]));
    if d1.0.is_empty() {
        return Err("el término es nulo".into());
    }
    Ok((vec![d0, d1], req.n0, arena, root, vn))
}

/// Demuestra `Σ … = T(n)` con `T` un término hipergeométrico cerrado en `n`
/// (por ejemplo `2^n` o `C(2n, n)`).
pub fn prove_closed(sum_src: &str, rhs_src: &str) -> Result<Proof, String> {
    let (rec, start, arena, root, vn) = term_recurrence(rhs_src)?;
    prove_with(sum_src, &rec, start, |n| {
        let mut env = crate::exact::ExactEnv::new(crate::exact::Limits::default());
        env.set(vn, BigQ::from_i128(n as i128));
        crate::exact::eval(&arena, root, &mut env).ok()
    })
}

/// Comodidad para pruebas: términos como enteros grandes.
pub fn big(x: &Int) -> BigQ {
    BigQ::int(x.clone())
}

// ---- comprobación de solidez ---------------------------------------------------------------

/// Resultado de [`soundness`].
#[derive(Debug, Default)]
pub struct Soundness {
    pub tried: u64,
    pub proved: u64,
    /// Demostradas que NO coinciden numéricamente: tiene que ser 0.
    pub wrong: u64,
    pub examples: Vec<String>,
}

/// Valores exactos de un objetivo (sucesión del catálogo o término en `n`) en `0..count`.
fn target_values(target: &str, count: usize) -> Option<Vec<BigQ>> {
    if let Some(s) = crate::ck::find(target) {
        let t = crate::ck::terms(s.id, count).ok()?;
        return (t.len() == count).then(|| t.into_iter().map(BigQ::int).collect());
    }
    let mut arena = Arena::new();
    let vn = arena.var_index("n")?;
    let root = parse(&mut arena, target).ok()?;
    (0..count as i64)
        .map(|n| sum_value(&arena, root, vn, n))
        .collect()
}

/// Contraste independiente de la demostración: `S(n) = objetivo(n)` para `n < count`.
pub fn agrees(sum_src: &str, target: &str, count: usize) -> bool {
    let mut arena = Arena::new();
    let Some(vn) = arena.var_index("n") else {
        return false;
    };
    let Ok(root) = parse(&mut arena, sum_src) else {
        return false;
    };
    let Some(want) = target_values(target, count) else {
        return false;
    };
    (0..count).all(|n| sum_value(&arena, root, vn, n as i64).as_ref() == Some(&want[n]))
}

/// Intenta demostrar `suma = objetivo` con cualquiera de los dos tipos de objetivo.
pub fn prove_any(target: &str, sum_src: &str) -> Result<Proof, String> {
    if crate::ck::find(target).is_some() {
        prove_sequence(target, sum_src)
    } else {
        prove_closed(sum_src, target)
    }
}

/// Afirmaciones aleatorias (sumas de productos de binomiales, factoriales y potencias contra
/// objetivos cerrados o sucesiones del catálogo), mezcladas con identidades verdaderas
/// conocidas y versiones alteradas de ellas. Toda afirmación DEMOSTRADA se contrasta después
/// con 60 valores exactos, de forma independiente de la demostración.
pub fn soundness(cases: u64, seed: u64) -> Soundness {
    const FACTORS: [&str; 18] = [
        "C(n, k)",
        "C(n, 2*k)",
        "C(n + 1, k)",
        "C(n, k + 1)",
        "C(2*n, k)",
        "C(n - k, k)",
        "C(n + k, k)",
        "C(2*k, k)",
        "2^k",
        "(-1)^k",
        "3^k",
        "(k + 1)",
        "1/(k + 1)!",
        "k!",
        "1/k!",
        "(2*k)!/(k!*k!)",
        "C(n, n - k)",
        "C(n, k)^2",
    ];
    const TARGETS: [&str; 18] = [
        "2^n",
        "3^n",
        "4^n",
        "C(2*n, n)",
        "n!",
        "(n + 1)*2^n",
        "n*2^(n - 1)",
        "C(2*n, n)/(n + 1)",
        "2^(n - 1)",
        "(-1)^n",
        "C(2*n + 1, n)",
        "motzkin",
        "involuciones",
        "desarreglos",
        "pell",
        "jacobsthal",
        "fibonacci",
        "factorial",
    ];
    const TRUE: [(&str, &str); 9] = [
        ("2^n", "sum(k, 0, n, C(n, k))"),
        ("C(2*n, n)", "sum(k, 0, n, C(n, k)^2)"),
        ("3^n", "sum(k, 0, n, 2^k*C(n, k))"),
        ("n*2^(n - 1)", "sum(k, 0, n, k*C(n, k))"),
        ("C(2*n, n)", "sum(k, 0, n, C(n, k)*C(n, n - k))"),
        ("motzkin", "sum(k, 0, n, C(n, 2*k)*(2*k)!/((k + 1)!*k!))"),
        ("involuciones", "sum(k, 0, n, C(n, 2*k)*(2*k)!/(2^k*k!))"),
        ("pell", "sum(k, 1, n, 2^(k - 1)*C(n, n + 1 - 2*k))"),
        ("4^n", "sum(k, 0, n, C(2*n + 1, k))"),
    ];
    let mut rng = crate::rng::Rng::new(seed);
    let mut claims = Vec::with_capacity(cases as usize);
    for i in 0..cases {
        claims.push(match i % 3 {
            // identidad verdadera conocida
            0 => {
                let (t, s) = TRUE[rng.below(TRUE.len() as u64) as usize];
                (t.to_string(), s.to_string())
            }
            // identidad conocida alterada: un número cambia en ±1
            1 => {
                let (t, s) = TRUE[rng.below(TRUE.len() as u64) as usize];
                let digits: Vec<usize> = s
                    .char_indices()
                    .filter(|(_, c)| c.is_ascii_digit())
                    .map(|(i, _)| i)
                    .collect();
                let p = digits[rng.below(digits.len() as u64) as usize];
                let d = s.as_bytes()[p] - b'0';
                let nd = if d == 0 || rng.below(2) == 0 {
                    d + 1
                } else {
                    d - 1
                };
                let mut m = s.to_string();
                m.replace_range(p..p + 1, &nd.to_string());
                (t.to_string(), m)
            }
            // afirmación aleatoria
            _ => {
                let nf = 1 + rng.below(3) as usize;
                let body: Vec<&str> = (0..nf)
                    .map(|_| FACTORS[rng.below(FACTORS.len() as u64) as usize])
                    .collect();
                let lo = rng.below(2);
                (
                    TARGETS[rng.below(TARGETS.len() as u64) as usize].to_string(),
                    format!("sum(k, {lo}, n, {})", body.join("*")),
                )
            }
        });
    }
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let results = crate::mine::parallel(claims.len(), threads, |i| {
        let (target, sum) = &claims[i];
        let proved = prove_any(target, sum).is_ok();
        (proved, proved && !agrees(sum, target, 60))
    });
    let mut rep = Soundness::default();
    for ((target, sum), (proved, wrong)) in claims.iter().zip(results) {
        rep.tried += 1;
        rep.proved += u64::from(proved);
        if wrong {
            rep.wrong += 1;
            if rep.examples.len() < 5 {
                rep.examples.push(format!("{sum} = {target}"));
            }
        }
    }
    rep
}

/// Residuo de un racional módulo p = 2⁶¹ − 1 (`None` si el denominador es múltiplo de p).
fn residue(q: &BigQ) -> Option<u64> {
    use crate::modp;
    let n = q.num().mag().rem_u64(modp::P);
    let n = if q.num().is_neg() { modp::neg(n) } else { n };
    let d = q.den().rem_u64(modp::P);
    modp::inv(d).map(|di| modp::mul(n, di))
}

/// ¿Es compatible el sistema `M·x = b` módulo p? Si algún coeficiente no tiene residuo, no se
/// puede saber y se responde `true` (se hará la resolución exacta).
fn consistent_mod_p(rows: &[Vec<BigQ>], nvars: usize) -> bool {
    use crate::modp;
    let mut m: Vec<Vec<u64>> = Vec::with_capacity(rows.len());
    for row in rows {
        match row.iter().map(residue).collect::<Option<Vec<u64>>>() {
            Some(r) => m.push(r),
            None => return true,
        }
    }
    let mut r = 0;
    for c in 0..nvars {
        let Some(p) = (r..m.len()).find(|&i| m[i][c] != 0) else {
            continue;
        };
        m.swap(r, p);
        let inv = modp::inv(m[r][c]).expect("no nulo");
        for x in m[r].iter_mut() {
            *x = modp::mul(*x, inv);
        }
        let pivot = m[r].clone();
        for (i, row) in m.iter_mut().enumerate() {
            if i != r && row[c] != 0 {
                let f = row[c];
                for (x, y) in row.iter_mut().zip(&pivot) {
                    *x = modp::sub(*x, modp::mul(f, *y));
                }
            }
        }
        r += 1;
    }
    m[r..].iter().all(|row| row[nvars] == 0)
}

/// Línea de `discoveries/evolutionary.log` para una fórmula demostrada.
pub fn log_line(date: &str, name: &str, formula: &str, p: &Proof) -> String {
    format!(
        "{date}  DEMOSTRADO  evolutiva  {name}  a(n) = {formula}  [Zeilberger: {}; {}; n0 = {}, {} valores iniciales, {} puntos]",
        p.recurrence, p.certificate, p.n0, p.initial, p.points
    )
}

// ---- notación LaTeX ------------------------------------------------------------------------

/// Monomio `c·x` con el signo aparte: (negativo, texto sin signo).
fn tex_monomial(c: &BigQ, vars: &str) -> (bool, String) {
    let txt = c.to_string();
    let (neg, mag) = match txt.strip_prefix('-') {
        Some(m) => (true, m.to_string()),
        None => (false, txt),
    };
    let coef = crate::latex::rational(&mag);
    let body = if vars.is_empty() {
        coef
    } else if coef == "1" {
        vars.to_string()
    } else {
        format!("{coef}{vars}")
    };
    (neg, body)
}

fn join_signed(terms: Vec<(bool, String)>) -> String {
    let mut s = String::new();
    for (neg, t) in terms {
        if s.is_empty() {
            if neg {
                s.push('-');
            }
        } else {
            s.push_str(if neg { " - " } else { " + " });
        }
        s.push_str(&t);
    }
    if s.is_empty() { "0".into() } else { s }
}

fn tex_power(var: &str, e: u32) -> String {
    match e {
        0 => String::new(),
        1 => var.to_string(),
        _ => format!("{var}^{{{e}}}"),
    }
}

impl Poly1 {
    /// En LaTeX, de mayor a menor grado.
    pub fn tex(&self) -> String {
        join_signed(
            self.0
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, c)| !c.is_zero())
                .map(|(i, c)| tex_monomial(c, &tex_power("n", i as u32)))
                .collect(),
        )
    }
    fn terms(&self) -> usize {
        self.0.iter().filter(|c| !c.is_zero()).count()
    }
    fn neg(&self) -> Poly1 {
        Poly1(self.0.iter().map(BigQ::neg).collect())
    }
}

impl Poly2 {
    fn neg(&self) -> Poly2 {
        Poly2(self.0.iter().map(|(m, c)| (*m, c.neg())).collect())
    }
}

impl Poly2 {
    fn tex(&self) -> String {
        let mut ts: Vec<&((u32, u32), BigQ)> =
            self.0.iter().filter(|(_, c)| !c.is_zero()).collect();
        ts.sort_by_key(|((u, v), _)| std::cmp::Reverse((u + v, *u)));
        join_signed(
            ts.into_iter()
                .map(|((u, v), c)| tex_monomial(c, &(tex_power("n", *u) + &tex_power("k", *v))))
                .collect(),
        )
    }
}

/// Forma afín como argumento: sin paréntesis si es una variable o un número natural.
fn tex_arg(l: Lin) -> String {
    let s = l.show();
    if s.chars().all(|c| c.is_ascii_alphanumeric()) {
        s
    } else {
        format!("({s})")
    }
}

fn tex_term(t: &Term) -> (String, String) {
    let mut num = Vec::new();
    let mut den = Vec::new();
    for (b, l) in &t.pows {
        let base = if b.num() < 0 || b.den() != 1 {
            format!(r"\left({}\right)", crate::latex::rational(&b.to_string()))
        } else {
            b.to_string()
        };
        num.push(format!("{base}^{{{}}}", l.show()));
    }
    for s in &t.slots {
        let x = match s.kind {
            Kind::Fact => format!("{}!", tex_arg(s.lin)),
            Kind::Poly if s.lin.is_const() && s.lin.c == 1 => continue,
            Kind::Poly => tex_arg(s.lin),
        };
        if s.num { num.push(x) } else { den.push(x) }
    }
    (num.join(r"\,"), den.join(r"\,"))
}

fn tex_certificate(q: &Poly2, c: &Term) -> String {
    let nonzero: Vec<&((u32, u32), BigQ)> = q.0.iter().filter(|(_, x)| !x.is_zero()).collect();
    if nonzero.is_empty() {
        return "G(n,k) = 0".into();
    }
    let (num, den) = tex_term(c);
    let qt = q.tex();
    // Q constante: el signo delante y el número como factor
    let (sign, factor) = if nonzero.len() == 1 && nonzero[0].0 == (0, 0) {
        let (s, m) = match qt.strip_prefix('-') {
            Some(m) => ("-", m.to_string()),
            None => ("", qt.clone()),
        };
        (
            s,
            if m == "1" {
                String::new()
            } else {
                format!(r"{m}\,")
            },
        )
    } else if qt.starts_with('-') {
        ("-", format!(r"\left({}\right)", q.neg().tex()))
    } else {
        ("", format!(r"\left({qt}\right)"))
    };
    let num = if num.is_empty() { "1".to_string() } else { num };
    if den.is_empty() {
        format!("G(n,k) = {sign}{factor}{num}")
    } else {
        format!(r"G(n,k) = {sign}{factor}\frac{{{num}}}{{{den}}}")
    }
}

fn tex_recurrence(rec: &[Poly1]) -> String {
    let mut terms = Vec::new();
    for (j, p) in rec.iter().enumerate().rev() {
        if p.0.is_empty() {
            continue;
        }
        let a = if j == 0 {
            "a(n)".to_string()
        } else {
            format!("a(n+{j})")
        };
        let t = p.tex();
        let (neg, body) = if p.terms() == 1 {
            match t.strip_prefix('-') {
                Some(m) => (true, m.to_string()),
                None => (false, t),
            }
        } else if t.starts_with('-') {
            (true, format!(r"\left({}\right)", p.neg().tex()))
        } else {
            (false, format!(r"\left({t}\right)"))
        };
        let body = if body == "1" {
            a
        } else {
            format!(r"{body}\,{a}")
        };
        terms.push((neg, body));
    }
    format!("{} = 0", join_signed(terms))
}
