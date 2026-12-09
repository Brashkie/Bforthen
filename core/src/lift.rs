// SPDX-License-Identifier: GPL-3.0-or-later
//! Levantamiento de algoritmos de multiplicación de matrices de **módulo 2** a los **enteros**.
//!
//! La búsqueda módulo 2 (`kernels/zig/flips.zig`, cuerpo `GF2`) es más rápida y explora más:
//! cada factor es una máscara y sumar es XOR. Pero su resultado solo multiplica bien módulo 2.
//! Para un algoritmo de verdad hay que dar un **signo** a cada coeficiente no nulo, de modo que
//! las ecuaciones de Brent se cumplan en los enteros.
//!
//! Cada coeficiente no nulo vale (−1)^d con d ∈ {0, 1} desconocido. Un término r aporta a la
//! ecuación (a, b, c) el producto (−1)^(d_u + d_v + d_w) ≡ 1 + 2·(d_u + d_v + d_w) (mod 4). Si la
//! ecuación tiene `cnt` términos y debe valer T ∈ {0, 1}, exigirla **módulo 4** da
//!
//! ```text
//! Σ_r (d_u + d_v + d_w)  ≡  (T − cnt) / 2   (mod 2)
//! ```
//!
//! (T − cnt es par porque el esquema es correcto mod 2): un sistema **lineal sobre GF(2)**, que se
//! resuelve por eliminación de Gauss con filas de bits. Es el primer paso del levantamiento de
//! Hensel. Cumplirlo mod 4 no garantiza los enteros, así que cada candidato se comprueba con las
//! ecuaciones de Brent exactas. Si no se cumplen, se desciende por el espacio de soluciones
//! mod 4 (sumar una dirección de su base conserva la validez mod 4) bajando el error total en los
//! enteros, Σ |suma − objetivo|, hasta 0; si se atasca, se empieza desde otra solución. Coeficientes en {−1, 0, 1}, como el resto del motor.

use std::collections::HashMap;

use crate::rng::Rng;
use crate::tensor::Scheme;

/// ¿Multiplica bien módulo 2? (ecuaciones de Brent con la suma reducida mod 2)
pub fn is_correct_mod2(s: &Scheme) -> bool {
    let (n, m, p) = (s.n, s.m, s.p);
    for a in 0..n * m {
        for b in 0..m * p {
            for c in 0..n * p {
                let sum: i64 = s
                    .terms
                    .iter()
                    .map(|t| t[0][a] as i64 * t[1][b] as i64 * t[2][c] as i64)
                    .sum();
                let (i, k) = (a / m, a % m);
                let (k2, j) = (b / p, b % p);
                let want = i64::from(k == k2 && c == i * p + j);
                if (sum - want).rem_euclid(2) != 0 {
                    return false;
                }
            }
        }
    }
    true
}

/// Sistema lineal sobre GF(2) en forma escalonada reducida.
struct Gf2System {
    vars: usize,
    /// Filas pivote: (columna pivote, bits, término independiente).
    pivots: Vec<(usize, Vec<u64>, bool)>,
}

fn get(row: &[u64], j: usize) -> bool {
    row[j / 64] >> (j % 64) & 1 == 1
}

fn xor_into(dst: &mut [u64], src: &[u64]) {
    for (d, s) in dst.iter_mut().zip(src) {
        *d ^= s;
    }
}

impl Gf2System {
    /// Eliminación de Gauss-Jordan; `None` si el sistema es incompatible.
    fn solve(vars: usize, rows: Vec<(Vec<u64>, bool)>) -> Option<Gf2System> {
        let mut pivots: Vec<(usize, Vec<u64>, bool)> = Vec::new();
        for (mut row, mut rhs) in rows {
            // reducir con los pivotes ya encontrados
            for (c, prow, prhs) in &pivots {
                if get(&row, *c) {
                    xor_into(&mut row, prow);
                    rhs ^= prhs;
                }
            }
            let lead = row
                .iter()
                .enumerate()
                .find(|(_, w)| **w != 0)
                .map(|(i, w)| i * 64 + w.trailing_zeros() as usize);
            match lead {
                None if rhs => return None, // 0 = 1
                None => {}
                Some(c) => {
                    // forma reducida: quitar la nueva columna de los pivotes anteriores
                    for (_, prow, prhs) in &mut pivots {
                        if get(prow, c) {
                            xor_into(prow, &row);
                            *prhs ^= rhs;
                        }
                    }
                    pivots.push((c, row, rhs));
                }
            }
        }
        Some(Gf2System { vars, pivots })
    }

    /// Una solución: variables libres al azar (todas a 0 con `rng` = None), pivotes despejados.
    fn solution(&self, rng: Option<&mut Rng>) -> Vec<bool> {
        let mut x = vec![false; self.vars];
        let is_pivot = {
            let mut v = vec![false; self.vars];
            for (c, _, _) in &self.pivots {
                v[*c] = true;
            }
            v
        };
        if let Some(rng) = rng {
            for (j, xj) in x.iter_mut().enumerate() {
                if !is_pivot[j] {
                    *xj = rng.below(2) == 1;
                }
            }
        }
        // en forma reducida, cada pivote depende solo de variables libres
        for (c, row, rhs) in &self.pivots {
            let mut v = *rhs;
            for (j, &xj) in x.iter().enumerate() {
                if xj && j != *c && !is_pivot[j] && get(row, j) {
                    v ^= true;
                }
            }
            x[*c] = v;
        }
        x
    }

    /// Base del espacio de soluciones del sistema homogéneo: por cada variable libre f, las
    /// variables que cambian (f y los pivotes cuya fila tiene f). Moverse por estas direcciones
    /// conserva la validez módulo 4.
    fn null_basis(&self) -> Vec<Vec<usize>> {
        let mut is_pivot = vec![false; self.vars];
        for (c, _, _) in &self.pivots {
            is_pivot[*c] = true;
        }
        (0..self.vars)
            .filter(|&f| !is_pivot[f])
            .map(|f| {
                let mut v = vec![f];
                v.extend(
                    self.pivots
                        .iter()
                        .filter(|(_, row, _)| get(row, f))
                        .map(|(c, _, _)| *c),
                );
                v
            })
            .collect()
    }
}

/// Error de las ecuaciones de Brent en los enteros para una elección de signos, con cambios
/// incrementales: cada ecuación guarda su suma actual.
struct Signs<'a> {
    /// Por ecuación: valor buscado y aportaciones (tres variables cada una).
    eqs: &'a [(i64, Vec<[usize; 3]>)],
    /// Por variable: (ecuación, aportación) en las que aparece.
    occ: &'a [Vec<(usize, usize)>],
    x: Vec<bool>,
    sum: Vec<i64>,
    err: i64,
}

impl<'a> Signs<'a> {
    fn new(
        eqs: &'a [(i64, Vec<[usize; 3]>)],
        occ: &'a [Vec<(usize, usize)>],
        x: Vec<bool>,
    ) -> Self {
        let sum: Vec<i64> = eqs
            .iter()
            .map(|(_, cs)| cs.iter().map(|c| Self::val(&x, c)).sum())
            .collect();
        let err = eqs.iter().zip(&sum).map(|((t, _), s)| (s - t).abs()).sum();
        Signs {
            eqs,
            occ,
            x,
            sum,
            err,
        }
    }
    fn val(x: &[bool], c: &[usize; 3]) -> i64 {
        if x[c[0]] ^ x[c[1]] ^ x[c[2]] { -1 } else { 1 }
    }
    /// Cambia los signos de `vars` y devuelve el nuevo error total.
    fn toggle(&mut self, vars: &[usize]) -> i64 {
        // aportaciones afectadas un número impar de veces: cambian de signo
        let mut touched: Vec<(usize, usize)> = Vec::new();
        for &v in vars {
            touched.extend_from_slice(&self.occ[v]);
        }
        touched.sort_unstable();
        let mut i = 0;
        while i < touched.len() {
            let mut j = i;
            while j < touched.len() && touched[j] == touched[i] {
                j += 1;
            }
            if (j - i) % 2 == 1 {
                let (e, k) = touched[i];
                let old = Self::val(&self.x, &self.eqs[e].1[k]);
                let t = self.eqs[e].0;
                self.err -= (self.sum[e] - t).abs();
                self.sum[e] -= 2 * old;
                self.err += (self.sum[e] - t).abs();
            }
            i = j;
        }
        for &v in vars {
            self.x[v] ^= true;
        }
        self.err
    }
}

/// Descenso por las direcciones de `basis` (sin salir de las soluciones mod 4) hasta error 0 o
/// hasta que ninguna dirección lo baje. Devuelve los signos si llega a 0.
fn descend(s: &mut Signs, basis: &[Vec<usize>], rng: &mut Rng) -> bool {
    let mut order: Vec<usize> = (0..basis.len()).collect();
    loop {
        if s.err == 0 {
            return true;
        }
        // orden al azar en cada pasada
        for i in (1..order.len()).rev() {
            order.swap(i, rng.below(i as u64 + 1) as usize);
        }
        let mut improved = false;
        for &b in &order {
            let before = s.err;
            if s.toggle(&basis[b]) < before {
                improved = true;
                if s.err == 0 {
                    return true;
                }
            } else {
                s.toggle(&basis[b]); // deshacer
            }
        }
        if !improved {
            return false;
        }
    }
}

/// Resultado de un intento de levantamiento.
#[derive(Debug)]
pub enum Lift {
    /// Algoritmo en los enteros, comprobado con las ecuaciones de Brent.
    Lifted(Scheme),
    /// Ninguna elección de signos cumple las ecuaciones ni siquiera módulo 4.
    NoSigns,
    /// Hay signos válidos mod 4, pero ninguno de los probados vale en los enteros.
    NotExact,
}

// ---- levantamiento de Hensel completo -------------------------------------------------------
//
// Cuando no hay signos ±1 que valgan, el algoritmo en los enteros (o en los racionales) puede
// necesitar coeficientes como 2 o ½. Se levanta la solución módulo 2 a módulo 4, 8, …, 2^K:
//
//   si x cumple F(x) ≡ 0 (mod 2^k), con k ≥ 1, entonces
//   F(x + 2^k·y) ≡ F(x) + 2^k·J·y   (mod 2^(k+1))
//
// (los términos de orden 2 y 3 en y llevan 2^(2k)), con J el jacobiano de las ecuaciones de
// Brent, que módulo 2 solo depende de la solución mod 2. Así que cada paso es el sistema
// J·y ≡ F(x)/2^k (mod 2) con la **misma** matriz J: se escalona una vez guardando qué
// combinación de ecuaciones da cada fila, y cada paso solo calcula paridades.
// Las variables libres se fijan (+1, −1 o 0, según el intento) y las demás quedan
// determinadas como números 2-ádicos; con K = 40 bits, la **reconstrucción racional**
// (Euclides extendido) busca p/q pequeño con p ≡ q·x (mod 2^K). El candidato se comprueba
// con las ecuaciones de Brent exactas en los racionales.

/// Fila de la eliminación: bits de las variables y combinación de ecuaciones que la forman.
struct Tracked {
    bits: Vec<u64>,
    comb: Vec<u64>,
}

fn parity_and(a: &[u64], b: &[u64]) -> bool {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x & y).count_ones())
        .sum::<u32>()
        % 2
        == 1
}

/// Jacobiano escalonado: pivotes (columna, fila) y filas que se anularon (deben dar 0).
struct Jacobian {
    vars: usize,
    pivots: Vec<(usize, Tracked)>,
    dependent: Vec<Vec<u64>>,
}

impl Jacobian {
    fn new(vars: usize, rows: Vec<Vec<u64>>) -> Jacobian {
        let ewords = rows.len().div_ceil(64).max(1);
        let mut pivots: Vec<(usize, Tracked)> = Vec::new();
        let mut dependent = Vec::new();
        for (e, bits) in rows.into_iter().enumerate() {
            let mut row = Tracked {
                bits,
                comb: vec![0; ewords],
            };
            row.comb[e / 64] |= 1 << (e % 64);
            for (c, p) in &pivots {
                if get(&row.bits, *c) {
                    xor_into(&mut row.bits, &p.bits);
                    xor_into(&mut row.comb, &p.comb);
                }
            }
            let lead = row
                .bits
                .iter()
                .enumerate()
                .find(|(_, w)| **w != 0)
                .map(|(i, w)| i * 64 + w.trailing_zeros() as usize);
            match lead {
                None => dependent.push(row.comb),
                Some(c) => {
                    for (_, p) in &mut pivots {
                        if get(&p.bits, c) {
                            xor_into(&mut p.bits, &row.bits);
                            xor_into(&mut p.comb, &row.comb);
                        }
                    }
                    pivots.push((c, row));
                }
            }
        }
        Jacobian {
            vars,
            pivots,
            dependent,
        }
    }

    /// y con J·y ≡ b, con las variables libres a los valores de `free`; `None` si no hay.
    fn solve(&self, b: &[u64], free: &[bool]) -> Option<Vec<bool>> {
        if self.dependent.iter().any(|c| parity_and(c, b)) {
            return None;
        }
        let mut y = free.to_vec();
        for (c, _) in &self.pivots {
            y[*c] = false;
        }
        let mut out = y.clone();
        for (c, row) in &self.pivots {
            let mut v = parity_and(&row.comb, b);
            for (j, &yj) in y.iter().enumerate() {
                if yj && j != *c && get(&row.bits, j) {
                    v ^= true;
                }
            }
            out[*c] = v;
        }
        debug_assert_eq!(out.len(), self.vars);
        Some(out)
    }
}

/// p/q con p ≡ q·x (mod 2^bits), |p| y q menores que 2^((bits−1)/2), q impar (Wang).
fn rational_reconstruct(x: u64, bits: u32) -> Option<crate::rational::Q> {
    let m = 1i128 << bits;
    let bound = 1i128 << ((bits - 1) / 2);
    let (mut r0, mut r1) = (m, (x as i128) & (m - 1));
    let (mut t0, mut t1) = (0i128, 1i128);
    while r1 >= bound {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (t0, t1) = (t1, t0 - q * t1);
    }
    if t1 == 0 || t1.abs() >= bound {
        return None;
    }
    let (p, q) = if t1 < 0 { (-r1, -t1) } else { (r1, t1) };
    crate::rational::Q::new(p, q).ok()
}

/// Esquema con coeficientes racionales (resultado del levantamiento de Hensel).
pub type QTerm = [Vec<crate::rational::Q>; 3];

/// Ecuaciones de Brent exactas con coeficientes racionales.
pub fn is_correct_q(n: usize, m: usize, p: usize, terms: &[QTerm]) -> bool {
    use crate::rational::Q;
    for a in 0..n * m {
        for b in 0..m * p {
            for c in 0..n * p {
                let mut s = Q::int(0);
                for t in terms {
                    if t[0][a].num() == 0 || t[1][b].num() == 0 || t[2][c].num() == 0 {
                        continue;
                    }
                    let Ok(x) = t[0][a].mul(t[1][b]).and_then(|x| x.mul(t[2][c])) else {
                        return false;
                    };
                    let Ok(y) = s.add(x) else { return false };
                    s = y;
                }
                let (i, k) = (a / m, a % m);
                let (k2, j) = (b / p, b % p);
                let want = i128::from(k == k2 && c == i * p + j);
                if s != Q::int(want) {
                    return false;
                }
            }
        }
    }
    true
}

/// Algoritmo de multiplicación con coeficientes **racionales** (el que da Hensel cuando no
/// bastan los signos ±1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QScheme {
    pub n: usize,
    pub m: usize,
    pub p: usize,
    pub terms: Vec<QTerm>,
}

fn lcm(a: i128, b: i128) -> i128 {
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    a / x * b
}

impl QScheme {
    pub fn rank(&self) -> usize {
        self.terms.len()
    }

    /// Ecuaciones de Brent exactas en los racionales.
    pub fn is_correct(&self) -> bool {
        is_correct_q(self.n, self.m, self.p, &self.terms)
    }

    /// Complejidad de los coeficientes: Σ (|numerador| + denominador) de los no nulos.
    pub fn height(&self) -> i128 {
        self.terms
            .iter()
            .flatten()
            .flatten()
            .filter(|q| q.num() != 0)
            .map(|q| q.num().abs() + q.den())
            .sum()
    }

    /// El mismo algoritmo con coeficientes enteros en `i8`, si todos lo son.
    pub fn to_scheme(&self) -> Option<Scheme> {
        let mut terms = Vec::with_capacity(self.rank());
        for t in &self.terms {
            let mut out: [Vec<i8>; 3] = Default::default();
            for f in 0..3 {
                out[f] = t[f]
                    .iter()
                    .map(|q| q.to_int().and_then(|v| i8::try_from(v).ok()))
                    .collect::<Option<Vec<i8>>>()?;
            }
            terms.push(out);
        }
        Some(Scheme {
            n: self.n,
            m: self.m,
            p: self.p,
            terms,
        })
    }

    /// Coeficientes enteros equivalentes y escala D: cada término se multiplica por enteros
    /// (u·a, v·b, w·c) de modo que Σ u'⊗v'⊗w' = D·T, con T el tensor de la multiplicación.
    /// Así un verificador sin racionales (Fortran) comprueba el algoritmo. `None` si no cabe
    /// en i64.
    pub fn scaled(&self) -> Option<(Vec<i64>, i64)> {
        // denominador común de cada factor de cada término, y su producto
        let dens: Vec<[i128; 3]> = self
            .terms
            .iter()
            .map(|t| std::array::from_fn(|f| t[f].iter().fold(1, |l, q| lcm(l, q.den()))))
            .collect();
        let d = dens.iter().try_fold(1i128, |l, ds| {
            Some(lcm(l, ds[0].checked_mul(ds[1])?.checked_mul(ds[2])?))
        })?;
        let mut out = Vec::new();
        for (t, ds) in self.terms.iter().zip(&dens) {
            // el término queda multiplicado por ds[0]·ds[1]·ds[2]; w completa hasta D
            let extra = d / (ds[0] * ds[1] * ds[2]);
            for f in 0..3 {
                let k = if f == 2 { ds[2] * extra } else { ds[f] };
                for q in &t[f] {
                    out.push(i64::try_from(q.num().checked_mul(k / q.den())?).ok()?);
                }
            }
        }
        Some((out, i64::try_from(d).ok()?))
    }

    /// Texto del algoritmo: productos M_r y combinaciones C_ij, con coeficientes racionales.
    pub fn show(&self) -> Vec<String> {
        fn lin(names: impl Iterator<Item = (String, crate::rational::Q)>) -> String {
            let mut s = String::new();
            for (name, q) in names {
                if q.num() == 0 {
                    continue;
                }
                let neg = q.num() < 0;
                let a = crate::rational::Q::new(q.num().abs(), q.den()).unwrap_or(q);
                let mag = if a == crate::rational::Q::int(1) {
                    name
                } else {
                    format!("{a}·{name}")
                };
                if s.is_empty() {
                    s = if neg { format!("−{mag}") } else { mag };
                } else {
                    s.push_str(if neg { " − " } else { " + " });
                    s.push_str(&mag);
                }
            }
            s
        }
        let paren = |s: String| if s.contains(' ') { format!("({s})") } else { s };
        let mut out = Vec::new();
        for (r, t) in self.terms.iter().enumerate() {
            let a = lin(t[0]
                .iter()
                .enumerate()
                .map(|(i, &q)| (format!("A{}{}", i / self.m + 1, i % self.m + 1), q)));
            let b = lin(t[1]
                .iter()
                .enumerate()
                .map(|(i, &q)| (format!("B{}{}", i / self.p + 1, i % self.p + 1), q)));
            out.push(format!("M{} = {} · {}", r + 1, paren(a), paren(b)));
        }
        for i in 0..self.n {
            for j in 0..self.p {
                let c = lin(self
                    .terms
                    .iter()
                    .enumerate()
                    .map(|(r, t)| (format!("M{}", r + 1), t[2][i * self.p + j])));
                out.push(format!("C{}{} = {c}", i + 1, j + 1));
            }
        }
        out
    }
}

/// Lee un algoritmo escrito como [`QScheme::show`] o `Scheme::show` (líneas `M1 = … · …` y
/// `C11 = …`, separadas por `; ` como en el registro). `None` si el texto no encaja.
pub fn parse_show(n: usize, m: usize, p: usize, text: &str) -> Option<QScheme> {
    use crate::rational::Q;
    // combinación lineal: «−2/3·A11 + B12 − M4» → (nombre, coeficiente)
    fn lin(s: &str) -> Option<Vec<(String, Q)>> {
        let s = s.trim();
        let s = s
            .strip_prefix('(')
            .and_then(|x| x.strip_suffix(')'))
            .unwrap_or(s);
        let mut out = Vec::new();
        let mut sign = 1i128;
        let mut rest = s;
        if let Some(r) = rest.strip_prefix('−') {
            sign = -1;
            rest = r;
        }
        loop {
            let (tok, next, nsign) = match (rest.find(" + "), rest.find(" − ")) {
                (Some(a), Some(b)) if a < b => (&rest[..a], &rest[a + 3..], 1),
                (Some(a), None) => (&rest[..a], &rest[a + 3..], 1),
                (_, Some(b)) => (&rest[..b], &rest[b + " − ".len()..], -1),
                (None, None) => (rest, "", 0),
            };
            let (coef, name) = match tok.split_once('·') {
                Some((c, nm)) => {
                    let q = match c.split_once('/') {
                        Some((a, b)) => Q::new(a.parse().ok()?, b.parse().ok()?).ok()?,
                        None => Q::int(c.parse().ok()?),
                    };
                    (q, nm)
                }
                None => (Q::int(1), tok),
            };
            out.push((name.to_string(), coef.mul(Q::int(sign)).ok()?));
            if nsign == 0 {
                break;
            }
            sign = nsign;
            rest = next;
        }
        Some(out)
    }
    // índice de «A12» en una matriz de `cols` columnas
    fn at(name: &str, mat: char, cols: usize) -> Option<usize> {
        let d = name.strip_prefix(mat)?.as_bytes();
        if d.len() != 2 {
            return None;
        }
        let (i, j) = ((d[0] - b'1') as usize, (d[1] - b'1') as usize);
        Some(i * cols + j)
    }
    let zero = Q::int(0);
    let mut terms: Vec<QTerm> = Vec::new();
    for line in text.split("; ") {
        let (lhs, rhs) = line.split_once(" = ")?;
        if let Some(r) = lhs.strip_prefix('M') {
            let r: usize = r.parse().ok()?;
            if r != terms.len() + 1 {
                return None;
            }
            let (a, b) = rhs.split_once(" · ")?;
            let mut t: QTerm = [vec![zero; n * m], vec![zero; m * p], vec![zero; n * p]];
            for (name, q) in lin(a)? {
                *t[0].get_mut(at(&name, 'A', m)?)? = q;
            }
            for (name, q) in lin(b)? {
                *t[1].get_mut(at(&name, 'B', p)?)? = q;
            }
            terms.push(t);
        } else {
            let c = at(lhs, 'C', p)?;
            for (name, q) in lin(rhs)? {
                let r: usize = name.strip_prefix('M')?.parse().ok()?;
                *terms.get_mut(r.checked_sub(1)?)?[2].get_mut(c)? = q;
            }
        }
    }
    Some(QScheme { n, m, p, terms })
}

impl QScheme {
    /// El esquema módulo 2 (coeficientes 0/1); `None` si algún denominador es par.
    pub fn mod2(&self) -> Option<Scheme> {
        let mut terms = Vec::with_capacity(self.rank());
        for t in &self.terms {
            let mut out: [Vec<i8>; 3] = Default::default();
            for f in 0..3 {
                out[f] = t[f]
                    .iter()
                    .map(|q| (q.den() % 2 == 1).then(|| q.num().rem_euclid(2) as i8))
                    .collect::<Option<Vec<i8>>>()?;
            }
            terms.push(out);
        }
        Some(Scheme {
            n: self.n,
            m: self.m,
            p: self.p,
            terms,
        })
    }
}

/// Límite de tamaño para Hensel: variables × ecuaciones (la eliminación crece con ambos).
/// 3×3×5 ≈ 2,8·10⁶, 4×4×4 ≈ 9,6·10⁶, 4×4×5 ≈ 2,3·10⁷; 5×5×5 (~1,2·10⁸) queda fuera.
pub const HENSEL_MAX: usize = 25_000_000;

/// ¿Cabe el esquema en el levantamiento de Hensel?
pub fn hensel_fits(s: &Scheme) -> bool {
    let (n, m, p) = (s.n, s.m, s.p);
    s.rank() * (n * m + m * p + n * p) * (n * m * m * p * n * p) <= HENSEL_MAX
}

/// Levantamiento de Hensel completo de un esquema correcto módulo 2: prueba `tries`
/// elecciones de las variables libres y devuelve, de los que cumplen Brent exacto en los
/// racionales, el de coeficientes más simples.
pub fn hensel(s: &Scheme, tries: usize, seed: u64) -> Option<QScheme> {
    let mut best: Option<QScheme> = None;
    let mut rng = Rng::new(seed);
    let core = HenselCore::new(s);
    for attempt in 0..tries.max(1) {
        let Some(terms) = core.attempt(attempt, &mut rng) else {
            continue;
        };
        let q = QScheme {
            n: s.n,
            m: s.m,
            p: s.p,
            terms,
        };
        if best.as_ref().is_none_or(|b| q.height() < b.height()) {
            best = Some(q);
        }
    }
    best
}

/// Como [`hensel`], pero buscando los coeficientes **más simples** (idealmente enteros): el
/// mejor de `tries` intentos al azar y después subida de colina, cambiando el signo de una
/// variable libre cada vez y quedándose el cambio si baja la altura, hasta `deadline`, hasta que
/// una pasada entera no mejore o hasta que el resultado sea entero.
pub fn hensel_simplest(
    s: &Scheme,
    tries: usize,
    seed: u64,
    deadline: std::time::Instant,
) -> Option<QScheme> {
    let core = HenselCore::new(s);
    let mut rng = Rng::new(seed);
    let wrap = |terms: Vec<QTerm>| QScheme {
        n: s.n,
        m: s.m,
        p: s.p,
        terms,
    };
    let odd = core.odd_free();
    let mut best: Option<(QScheme, Vec<bool>)> = None;
    for attempt in 0..tries.max(1) {
        let mut neg = vec![false; s.terms.len() * core.per];
        if attempt > 0 {
            for &v in &odd {
                neg[v] = rng.below(2) == 1;
            }
        }
        if let Some(t) = core.lift_with(&neg) {
            let q = wrap(t);
            if best.as_ref().is_none_or(|(b, _)| q.height() < b.height()) {
                best = Some((q, neg));
            }
        }
    }
    let (mut q, mut neg) = best?;
    let mut order = odd;
    loop {
        if q.to_scheme().is_some() || std::time::Instant::now() >= deadline {
            return Some(q);
        }
        for i in (1..order.len()).rev() {
            order.swap(i, rng.below(i as u64 + 1) as usize);
        }
        let mut improved = false;
        for &v in &order {
            if std::time::Instant::now() >= deadline {
                break;
            }
            neg[v] ^= true;
            match core.lift_with(&neg).map(wrap) {
                Some(c) if c.height() < q.height() => {
                    q = c;
                    improved = true;
                    if q.to_scheme().is_some() {
                        return Some(q);
                    }
                }
                _ => neg[v] ^= true,
            }
        }
        if !improved {
            return Some(q);
        }
    }
}

/// Lo que no cambia entre intentos: jacobiano escalonado y solución mod 2.
struct HenselCore<'a> {
    s: &'a Scheme,
    dims: [usize; 3],
    per: usize,
    off: [usize; 3],
    x0: Vec<bool>,
    jac: Jacobian,
    is_pivot: Vec<bool>,
}

impl<'a> HenselCore<'a> {
    fn idx(&self, t: usize, f: usize, j: usize) -> usize {
        t * self.per + self.off[f] + j
    }

    fn new(s: &'a Scheme) -> HenselCore<'a> {
        let (n, m, p) = (s.n, s.m, s.p);
        let dims = [n * m, m * p, n * p];
        let per = dims[0] + dims[1] + dims[2];
        let off = [0, dims[0], dims[0] + dims[1]];
        let vars = s.rank() * per;
        let idx = |t: usize, f: usize, j: usize| t * per + off[f] + j;
        let x0: Vec<bool> = s
            .terms
            .iter()
            .flat_map(|t| {
                t.iter()
                    .flat_map(|f| f.iter().map(|&c| c.rem_euclid(2) == 1))
            })
            .collect();
        // jacobiano mod 2 de cada ecuación (a, b, c)
        let words = vars.div_ceil(64).max(1);
        let mut rows = Vec::with_capacity(dims[0] * dims[1] * dims[2]);
        for a in 0..dims[0] {
            for b in 0..dims[1] {
                for c in 0..dims[2] {
                    let mut row = vec![0u64; words];
                    for t in 0..s.rank() {
                        let (u, v, w) = (x0[idx(t, 0, a)], x0[idx(t, 1, b)], x0[idx(t, 2, c)]);
                        for (on, var) in [
                            (v && w, idx(t, 0, a)),
                            (u && w, idx(t, 1, b)),
                            (u && v, idx(t, 2, c)),
                        ] {
                            if on {
                                row[var / 64] ^= 1 << (var % 64);
                            }
                        }
                    }
                    rows.push(row);
                }
            }
        }
        let jac = Jacobian::new(vars, rows);
        let mut is_pivot = vec![false; vars];
        for (c, _) in &jac.pivots {
            is_pivot[*c] = true;
        }
        HenselCore {
            s,
            dims,
            per,
            off,
            x0,
            jac,
            is_pivot,
        }
    }

    /// Variables libres que valen 1 mod 2: las que pueden ser +1 o −1.
    fn odd_free(&self) -> Vec<usize> {
        (0..self.x0.len())
            .filter(|&v| !self.is_pivot[v] && self.x0[v])
            .collect()
    }

    /// Un intento: libres a +1 (el primero) o ±1 al azar.
    fn attempt(&self, attempt: usize, rng: &mut Rng) -> Option<Vec<QTerm>> {
        let mut negative = vec![false; self.x0.len()];
        if attempt > 0 {
            for v in self.odd_free() {
                negative[v] = rng.below(2) == 1;
            }
        }
        self.lift_with(&negative)
    }

    /// Levanta con las libres impares en −1 donde `negative` (−1 = …111 en 2-ádicos) y en +1
    /// el resto; a 2^40, reconstruye y comprueba.
    fn lift_with(&self, negative: &[bool]) -> Option<Vec<QTerm>> {
        const BITS: u32 = 40;
        let (s, dims) = (self.s, self.dims);
        let (m, p) = (s.m, s.p);
        let eqs = dims[0] * dims[1] * dims[2];
        let ewords = eqs.div_ceil(64).max(1);
        let mut x: Vec<u64> = self.x0.iter().map(|&b| b as u64).collect();
        for k in 1..BITS {
            // residuo F(x) módulo 2^64 (exacto en los bits bajos); su bit k es el lado derecho
            let mut b = vec![0u64; ewords];
            let mut e = 0;
            for a in 0..dims[0] {
                for bb in 0..dims[1] {
                    for c in 0..dims[2] {
                        let mut f = 0u64;
                        for t in 0..s.rank() {
                            f = f.wrapping_add(
                                x[self.idx(t, 0, a)]
                                    .wrapping_mul(x[self.idx(t, 1, bb)])
                                    .wrapping_mul(x[self.idx(t, 2, c)]),
                            );
                        }
                        let (i, kk) = (a / m, a % m);
                        let (k2, j) = (bb / p, bb % p);
                        f = f.wrapping_sub(u64::from(kk == k2 && c == i * p + j));
                        debug_assert_eq!(f & ((1u64 << k) - 1), 0);
                        if (f >> k) & 1 == 1 {
                            b[e / 64] |= 1 << (e % 64);
                        }
                        e += 1;
                    }
                }
            }
            let y = self.jac.solve(&b, negative)?;
            for (xv, yv) in x.iter_mut().zip(y) {
                if yv {
                    *xv = xv.wrapping_add(1u64 << k);
                }
            }
        }
        let mask = (1u64 << BITS) - 1;
        let qs = x
            .iter()
            .map(|&v| rational_reconstruct(v & mask, BITS))
            .collect::<Option<Vec<_>>>()?;
        let terms: Vec<QTerm> = (0..s.rank())
            .map(|t| std::array::from_fn(|f| (0..dims[f]).map(|j| qs[self.idx(t, f, j)]).collect()))
            .collect();
        is_correct_q(s.n, m, p, &terms).then_some(terms)
    }
}

/// Levanta un esquema correcto módulo 2 (coeficientes 0/1) a los enteros con coeficientes
/// ±1: resuelve los signos módulo 4 y, desde hasta `tries` soluciones al azar, desciende por el
/// espacio de soluciones mod 4 hasta que el error de Brent en los enteros sea 0.
pub fn lift(s: &Scheme, tries: usize, seed: u64) -> Lift {
    let (n, m, p) = (s.n, s.m, s.p);
    let dims = [n * m, m * p, n * p];
    // una variable por coeficiente no nulo
    let mut var: Vec<[Vec<usize>; 3]> = Vec::with_capacity(s.rank());
    let mut vars = 0;
    for t in &s.terms {
        let mut ids: [Vec<usize>; 3] = Default::default();
        for f in 0..3 {
            ids[f] = (0..dims[f])
                .map(|j| {
                    if t[f][j] != 0 {
                        vars += 1;
                        vars - 1
                    } else {
                        usize::MAX
                    }
                })
                .collect();
        }
        var.push(ids);
    }
    // ecuaciones con algún término: qué términos aportan a cada (a, b, c)
    let mut eqs: HashMap<(usize, usize, usize), Vec<usize>> = HashMap::new();
    for (r, t) in s.terms.iter().enumerate() {
        let nz = |f: usize| (0..dims[f]).filter(move |&j| t[f][j] != 0);
        for a in nz(0) {
            for b in nz(1) {
                for c in nz(2) {
                    eqs.entry((a, b, c)).or_default().push(r);
                }
            }
        }
    }
    let words = vars.div_ceil(64).max(1);
    let mut rows = Vec::with_capacity(eqs.len());
    // las mismas ecuaciones para medir el error en los enteros (orden fijo)
    let mut keys: Vec<_> = eqs.keys().copied().collect();
    keys.sort_unstable();
    let mut ints: Vec<(i64, Vec<[usize; 3]>)> = Vec::with_capacity(keys.len());
    let mut occ: Vec<Vec<(usize, usize)>> = vec![Vec::new(); vars];
    for &(a, b, c) in &keys {
        let (i, k) = (a / m, a % m);
        let (k2, j) = (b / p, b % p);
        let e = ints.len();
        let cs: Vec<[usize; 3]> = eqs[&(a, b, c)]
            .iter()
            .map(|&r| [var[r][0][a], var[r][1][b], var[r][2][c]])
            .collect();
        for (k, cv) in cs.iter().enumerate() {
            for &v in cv {
                occ[v].push((e, k));
            }
        }
        ints.push((i64::from(k == k2 && c == i * p + j), cs));
    }
    for (&(a, b, c), rs) in &eqs {
        let (i, k) = (a / m, a % m);
        let (k2, j) = (b / p, b % p);
        let want = i64::from(k == k2 && c == i * p + j);
        let cnt = rs.len() as i64;
        let mut row = vec![0u64; words];
        for &r in rs {
            for v in [var[r][0][a], var[r][1][b], var[r][2][c]] {
                row[v / 64] ^= 1 << (v % 64);
            }
        }
        rows.push((row, (want - cnt).rem_euclid(4) == 2));
    }
    // orden fijo (el HashMap no lo tiene), para que el resultado sea reproducible
    rows.sort();
    let Some(sys) = Gf2System::solve(vars, rows) else {
        return Lift::NoSigns;
    };
    let basis = sys.null_basis();
    let mut rng = Rng::new(seed);
    for attempt in 0..tries.max(1) {
        let x0 = sys.solution(if attempt == 0 { None } else { Some(&mut rng) });
        // desde una solución mod 4, bajar el error en los enteros sin salir de ellas
        let mut signs = Signs::new(&ints, &occ, x0);
        if !descend(&mut signs, &basis, &mut rng) {
            continue;
        }
        let x = signs.x;
        let mut z = s.clone();
        for (r, t) in z.terms.iter_mut().enumerate() {
            for f in 0..3 {
                for j in 0..dims[f] {
                    if t[f][j] != 0 {
                        t[f][j] = if x[var[r][f][j]] { -1 } else { 1 };
                    }
                }
            }
        }
        if z.is_correct() {
            return Lift::Lifted(z);
        }
    }
    Lift::NotExact
}
