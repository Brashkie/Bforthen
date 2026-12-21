// SPDX-License-Identifier: GPL-3.0-or-later
//! Levantamiento de algoritmos de multiplicación de matrices de **módulo 3** a los **racionales**.
//!
//! La búsqueda módulo 3 (`kernels/zig/flips.zig`, cuerpo `GF3`) encuentra esquemas que
//! multiplican bien módulo 3, con coeficientes −1, 0, 1 leídos mod 3. Su interés: caben
//! algoritmos con coeficientes como 1/2 ≡ −1 (mod 3), imposibles módulo 2.
//!
//! Levantamiento de Hensel 3-ádico. Las ecuaciones de Brent son F(x) = 0 con F polinómica en los
//! coeficientes x. Si F(x) ≡ 0 (mod 3^k), entonces
//!
//! ```text
//! F(x + 3^k·y) ≡ F(x) + 3^k·J·y   (mod 3^(k+1))
//! ```
//!
//! con J el jacobiano en el esquema de partida (constante módulo 3), así que cada paso es un sistema
//! lineal sobre GF(3). Tras 38 pasos (3^38 < 2^63) cada coeficiente se reconstruye como fracción
//! p/q pequeña (Wang) y el resultado se comprueba con las ecuaciones de Brent **exactas**: si el
//! levantamiento o la reconstrucción no dan un algoritmo de verdad, se descarta. Las variables libres
//! (el sistema tiene muchas) se fijan a enteros pequeños congruentes con el valor de partida.

use crate::lift::{QScheme, QTerm, is_correct_q};
use crate::rational::Q;
use crate::rng::Rng;
use crate::tensor::Scheme;

/// Pasos del levantamiento: módulo 3^K, con 3^K < 2^63.
const K: u32 = 38;

/// Vector sobre GF(3): bit j de `p` si la entrada j es 1, de `n` si es 2 (≡ −1).
#[derive(Clone)]
struct Trits {
    p: Vec<u64>,
    n: Vec<u64>,
}

impl Trits {
    fn zero(len: usize) -> Trits {
        let w = len.div_ceil(64).max(1);
        Trits {
            p: vec![0; w],
            n: vec![0; w],
        }
    }
    fn get(&self, j: usize) -> u8 {
        let (w, b) = (j / 64, j % 64);
        ((self.p[w] >> b) & 1) as u8 + 2 * ((self.n[w] >> b) & 1) as u8
    }
    fn set(&mut self, j: usize, v: u8) {
        let (w, b) = (j / 64, 1u64 << (j % 64));
        self.p[w] &= !b;
        self.n[w] &= !b;
        match v % 3 {
            1 => self.p[w] |= b,
            2 => self.n[w] |= b,
            _ => {}
        }
    }
    /// self += c·o (c ∈ {1, 2}).
    fn add_scaled(&mut self, o: &Trits, c: u8) {
        let (op, on) = if c == 1 { (&o.p, &o.n) } else { (&o.n, &o.p) };
        for i in 0..self.p.len() {
            let (xp, xn, yp, yn) = (self.p[i], self.n[i], op[i], on[i]);
            let (xz, yz) = (!(xp | xn), !(yp | yn));
            self.p[i] = (xp & yz) | (yp & xz) | (xn & yn);
            self.n[i] = (xn & yz) | (yn & xz) | (xp & yp);
        }
    }
}

/// J·y = b sobre GF(3) por eliminación de Gauss, guardando las operaciones de fila para aplicarlas
/// a cada lado derecho sin repetir la eliminación.
struct Gf3Solver {
    vars: usize,
    /// Filas de la forma escalonada reducida que tienen pivote, con su columna.
    pivots: Vec<(usize, Trits)>,
    /// Transformación de las ecuaciones: cada fila de la forma reducida es esta combinación de
    /// las ecuaciones originales (una fila por fila de `pivots`, y las filas nulas aparte).
    combo: Vec<Trits>,
    /// Combinaciones de ecuaciones que dan 0 = 0: el lado derecho debe anularse en ellas.
    zeros: Vec<Trits>,
}

impl Gf3Solver {
    fn new(rows: Vec<Trits>, vars: usize) -> Gf3Solver {
        let eqs = rows.len();
        let mut work: Vec<(Trits, Trits)> = rows
            .into_iter()
            .enumerate()
            .map(|(i, r)| {
                let mut id = Trits::zero(eqs);
                id.set(i, 1);
                (r, id)
            })
            .collect();
        let mut pivots: Vec<(usize, Trits)> = vec![];
        let mut combo = vec![];
        let mut used = vec![false; work.len()];
        for col in 0..vars {
            let Some(pr) = (0..work.len()).find(|&i| !used[i] && work[i].0.get(col) != 0) else {
                continue;
            };
            used[pr] = true;
            // normalizar el pivote a 1
            if work[pr].0.get(col) == 2 {
                let (r, c) = &mut work[pr];
                std::mem::swap(&mut r.p, &mut r.n);
                std::mem::swap(&mut c.p, &mut c.n);
            }
            let (pivot, pc) = work[pr].clone();
            for (i, (r, c)) in work.iter_mut().enumerate() {
                if i == pr {
                    continue;
                }
                let v = r.get(col);
                if v != 0 {
                    // r −= v·pivote
                    r.add_scaled(&pivot, 3 - v);
                    c.add_scaled(&pc, 3 - v);
                }
            }
            pivots.push((col, pivot));
            combo.push(pc);
        }
        let zeros = work
            .into_iter()
            .zip(used)
            .filter(|(_, u)| !u)
            .map(|((_, c), _)| c)
            .collect();
        Gf3Solver {
            vars,
            pivots,
            combo,
            zeros,
        }
    }

    /// Una solución con las variables libres a 0, o `None` si el sistema no tiene.
    fn solve(&self, b: &Trits) -> Option<Trits> {
        let dot = |c: &Trits| -> u8 {
            let mut s = 0u32;
            for i in 0..c.p.len() {
                // Σ c_i·b_i con c, b ∈ {0, 1, 2}
                let (cp, cn, bp, bn) = (c.p[i], c.n[i], b.p[i], b.n[i]);
                s += (cp & bp).count_ones() + (cn & bn).count_ones(); // 1·1, 2·2 ≡ 1
                s += 2 * ((cp & bn).count_ones() + (cn & bp).count_ones()); // 1·2 ≡ 2
            }
            (s % 3) as u8
        };
        if self.zeros.iter().any(|z| dot(z) != 0) {
            return None;
        }
        let mut y = Trits::zero(self.vars);
        for ((col, _), c) in self.pivots.iter().zip(&self.combo) {
            y.set(*col, dot(c));
        }
        Some(y)
    }

    fn pivot_cols(&self) -> Vec<bool> {
        let mut v = vec![false; self.vars];
        for (c, _) in &self.pivots {
            v[*c] = true;
        }
        v
    }
}

/// p/q con p ≡ q·x (mod 3^K), |p| y q pequeños (Wang); `None` si no hay.
fn reconstruct(x: u64, modulus: u64) -> Option<Q> {
    let bound = ((modulus / 2) as f64).sqrt() as i128;
    let (mut r0, mut r1) = (modulus as i128, x as i128);
    let (mut t0, mut t1) = (0i128, 1i128);
    while r1 > bound {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (t0, t1) = (t1, t0 - q * t1);
    }
    if t1 == 0 || t1.abs() > bound {
        return None;
    }
    let (num, den) = if t1 < 0 { (-r1, -t1) } else { (r1, t1) };
    Q::new(num, den).ok()
}

/// Levanta un esquema correcto **módulo 3** a los racionales. Prueba `tries` elecciones de las
/// variables libres (la primera, el valor de partida −1, 0, 1; las demás, enteros pequeños
/// congruentes al azar) y devuelve el levantamiento correcto de coeficientes más simples.
pub fn hensel3(s: &Scheme, tries: usize, seed: u64) -> Option<QScheme> {
    if !s.is_correct_mod(3) {
        return None;
    }
    let (n, m, p) = (s.n, s.m, s.p);
    let dims = [n * m, m * p, n * p];
    let per = dims[0] + dims[1] + dims[2];
    let off = [0, dims[0], dims[0] + dims[1]];
    let r = s.rank();
    let vars = r * per;
    let idx = |t: usize, f: usize, j: usize| t * per + off[f] + j;
    let modulus = 3u64.pow(K);
    let md = |x: i128| x.rem_euclid(modulus as i128) as u64;
    let x0: Vec<i128> = s
        .terms
        .iter()
        .flat_map(|t| t.iter().flat_map(|f| f.iter().map(|&c| i128::from(c))))
        .collect();
    // jacobiano módulo 3 en x0
    let mut rows = vec![];
    for a in 0..dims[0] {
        for b in 0..dims[1] {
            for c in 0..dims[2] {
                let mut row = Trits::zero(vars);
                for t in 0..r {
                    let (u, v, w) = (x0[idx(t, 0, a)], x0[idx(t, 1, b)], x0[idx(t, 2, c)]);
                    for (val, var) in [
                        (v * w, idx(t, 0, a)),
                        (u * w, idx(t, 1, b)),
                        (u * v, idx(t, 2, c)),
                    ] {
                        let cur = i128::from(row.get(var));
                        row.set(var, (cur + val).rem_euclid(3) as u8);
                    }
                }
                rows.push(row);
            }
        }
    }
    let solver = Gf3Solver::new(rows, vars);
    let piv = solver.pivot_cols();
    let mut rng = Rng::new(seed);
    let mut best: Option<QScheme> = None;
    for attempt in 0..tries.max(1) {
        // valores de partida: las libres, enteros pequeños ≡ x0 (mod 3)
        let mut x: Vec<u64> = x0
            .iter()
            .enumerate()
            .map(|(v, &c)| {
                if attempt == 0 || piv[v] {
                    md(c)
                } else {
                    md(c + 3 * (rng.below(3) as i128 - 1))
                }
            })
            .collect();
        let mut ok = true;
        let mut pot = 1u64; // 3^k
        for _ in 1..K {
            pot *= 3;
            // F(x) mod 3^K; debe ser ≡ 0 mod 3^k: su cifra k da el lado derecho
            let mut b = Trits::zero(dims[0] * dims[1] * dims[2]);
            let mut e = 0;
            for a in 0..dims[0] {
                for bb in 0..dims[1] {
                    for c in 0..dims[2] {
                        let mut f: u128 = 0;
                        for t in 0..r {
                            let uv = u128::from(x[idx(t, 0, a)]) * u128::from(x[idx(t, 1, bb)])
                                % u128::from(modulus);
                            f = (f + uv * u128::from(x[idx(t, 2, c)])) % u128::from(modulus);
                        }
                        let (i, kk) = (a / m, a % m);
                        let (k2, j) = (bb / p, bb % p);
                        let want = u128::from(kk == k2 && c == i * p + j);
                        let fv = ((f + u128::from(modulus) - want) % u128::from(modulus)) as u64;
                        debug_assert_eq!(fv % pot, 0);
                        // J·y ≡ −(F/3^k) (mod 3)
                        let digit = (fv / pot) % 3;
                        b.set(e, ((3 - digit) % 3) as u8);
                        e += 1;
                    }
                }
            }
            let Some(y) = solver.solve(&b) else {
                ok = false;
                break;
            };
            for (v, xv) in x.iter_mut().enumerate() {
                let yv = u64::from(y.get(v));
                if yv != 0 {
                    *xv = (*xv + yv * pot) % modulus;
                }
            }
        }
        if !ok {
            continue;
        }
        let Some(qs) = x
            .iter()
            .map(|&v| reconstruct(v, modulus))
            .collect::<Option<Vec<Q>>>()
        else {
            continue;
        };
        let terms: Vec<QTerm> = (0..r)
            .map(|t| std::array::from_fn(|f| (0..dims[f]).map(|j| qs[idx(t, f, j)]).collect()))
            .collect();
        if !is_correct_q(n, m, p, &terms) {
            continue;
        }
        let q = QScheme { n, m, p, terms };
        if best.as_ref().is_none_or(|b| q.height() < b.height()) {
            best = Some(q);
        }
    }
    best
}
