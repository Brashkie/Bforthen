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
