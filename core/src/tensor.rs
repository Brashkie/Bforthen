// SPDX-License-Identifier: GPL-3.0-or-later
//! Algoritmos de multiplicación de matrices como descomposiciones de tensores (fase 0.8).
//!
//! Multiplicar A (n×m) por B (m×p) con R productos es escribir el tensor de la
//! multiplicación como suma de R términos de rango uno:
//!
//! ```text
//! M_r = (Σ u_r[ik]·A_ik) · (Σ v_r[kj]·B_kj),     C_ij = Σ_r w_r[ij]·M_r
//! ```
//!
//! El algoritmo es correcto si y solo si se cumplen las **ecuaciones de Brent**:
//! `Σ_r u_r[a]·v_r[b]·w_r[c] = T[a][b][c]` para todo (a, b, c), con T = 1 exactamente
//! cuando a = (i,k), b = (k,j), c = (i,j). Comprobarlas con enteros exactos es una
//! **demostración** de que el algoritmo multiplica bien cualquier par de matrices.
//!
//! Búsqueda: **grafo de flips** (Kauers y Moosbauer, 2022). Se parte del algoritmo trivial
//! (R = n·m·p) y se aplican *flips*, transformaciones que conservan la corrección:
//!
//! ```text
//! u⊗v⊗w + u⊗v'⊗w'  =  u⊗(v + λv')⊗w + u⊗v'⊗(w' − λw)
//! ```
//!
//! Cuando dos términos comparten dos factores se **fusionan** (u⊗v⊗w + u⊗v⊗w' = u⊗v⊗(w+w'))
//! y el rango baja. Los coeficientes se limitan a {−1, 0, 1}.
//!
//! La búsqueda corre en el kernel Zig `kernels/zig/flips.zig` (factores como máscaras de bits,
//! reducción incremental), en paralelo; este módulo la orquesta y **demuestra** cada resultado
//! con las ecuaciones de Brent, de forma independiente del kernel.

/// Un término de rango uno: coeficientes de A, de B y de C.
pub type Term = [Vec<i8>; 3];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scheme {
    pub n: usize,
    pub m: usize,
    pub p: usize,
    pub terms: Vec<Term>,
}

impl Scheme {
    /// El algoritmo trivial: un producto A_ik·B_kj por cada (i, k, j).
    pub fn standard(n: usize, m: usize, p: usize) -> Scheme {
        let mut terms = Vec::new();
        for i in 0..n {
            for k in 0..m {
                for j in 0..p {
                    let mut u = vec![0; n * m];
                    let mut v = vec![0; m * p];
                    let mut w = vec![0; n * p];
                    u[i * m + k] = 1;
                    v[k * p + j] = 1;
                    w[i * p + j] = 1;
                    terms.push([u, v, w]);
                }
            }
        }
        Scheme { n, m, p, terms }
    }

    pub fn rank(&self) -> usize {
        self.terms.len()
    }

    /// Forma normal para mostrarla: el primer coeficiente no nulo de u y de v es positivo
    /// (el signo pasa a w, sin cambiar el producto), y los términos se ordenan.
    pub fn normalize(&mut self) {
        for t in &mut self.terms {
            for f in 0..2 {
                if t[f].iter().find(|&&c| c != 0).is_some_and(|&c| c < 0) {
                    t[f].iter_mut().for_each(|c| *c = -*c);
                    t[2].iter_mut().for_each(|c| *c = -*c);
                }
            }
        }
        self.terms.sort_by_key(|t| {
            let nz = |x: &Vec<i8>| x.iter().filter(|&&c| c != 0).count();
            (
                nz(&t[0]) + nz(&t[1]),
                t[0].iter().map(|c| -c).collect::<Vec<_>>(),
                t[1].clone(),
            )
        });
    }

    /// Ecuaciones de Brent con aritmética entera exacta: (cumplidas, total).
    pub fn brent(&self) -> (usize, usize) {
        let (n, m, p) = (self.n, self.m, self.p);
        let (na, nb, nc) = (n * m, m * p, n * p);
        let mut ok = 0;
        for a in 0..na {
            for b in 0..nb {
                for c in 0..nc {
                    let s: i64 = self
                        .terms
                        .iter()
                        .map(|t| t[0][a] as i64 * t[1][b] as i64 * t[2][c] as i64)
                        .sum();
                    let (i, k) = (a / m, a % m);
                    let (k2, j) = (b / p, b % p);
                    let want = i64::from(k == k2 && c == i * p + j);
                    ok += usize::from(s == want);
                }
            }
        }
        (ok, na * nb * nc)
    }

    /// ¿Es un algoritmo correcto? (todas las ecuaciones de Brent)
    pub fn is_correct(&self) -> bool {
        let (ok, total) = self.brent();
        ok == total
    }

    /// Multiplica dos matrices (por filas) con el algoritmo.
    pub fn multiply(&self, a: &[i64], b: &[i64]) -> Vec<i64> {
        let mut c = vec![0i64; self.n * self.p];
        for t in &self.terms {
            let x: i64 = t[0].iter().zip(a).map(|(&u, &v)| u as i64 * v).sum();
            let y: i64 = t[1].iter().zip(b).map(|(&u, &v)| u as i64 * v).sum();
            let mr = x * y;
            for (ci, &w) in c.iter_mut().zip(&t[2]) {
                *ci += w as i64 * mr;
            }
        }
        c
    }

    /// Texto del algoritmo: productos M_r y combinaciones C_ij.
    pub fn show(&self) -> Vec<String> {
        let name = |mat: char, rows: usize, cols: usize, coef: &[i8]| -> String {
            let mut s = String::new();
            for (idx, &c) in coef.iter().enumerate() {
                if c == 0 {
                    continue;
                }
                let e = format!("{mat}{}{}", idx / cols + 1, idx % cols + 1);
                let _ = rows;
                if s.is_empty() {
                    s = if c < 0 { format!("−{e}") } else { e };
                } else {
                    s.push_str(if c < 0 { " − " } else { " + " });
                    s.push_str(&e);
                }
            }
            if s.contains(' ') { format!("({s})") } else { s }
        };
        let mut out = Vec::new();
        for (r, t) in self.terms.iter().enumerate() {
            out.push(format!(
                "M{} = {} · {}",
                r + 1,
                name('A', self.n, self.m, &t[0]),
                name('B', self.m, self.p, &t[1])
            ));
        }
        for i in 0..self.n {
            for j in 0..self.p {
                let mut s = String::new();
                for (r, t) in self.terms.iter().enumerate() {
                    let c = t[2][i * self.p + j];
                    if c == 0 {
                        continue;
                    }
                    if s.is_empty() {
                        s = if c < 0 {
                            format!("−M{}", r + 1)
                        } else {
                            format!("M{}", r + 1)
                        };
                    } else {
                        s.push_str(if c < 0 { " − " } else { " + " });
                        s.push_str(&format!("M{}", r + 1));
                    }
                }
                out.push(format!("C{}{} = {s}", i + 1, j + 1));
            }
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct WalkResult {
    pub best: Scheme,
    pub flips: u64,
    pub restarts: u64,
}

/// Semilla del hilo `t` (el hilo 0 usa la semilla dada).
fn thread_seed(seed: u64, t: usize) -> u64 {
    seed ^ (t as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

impl Scheme {
    /// Esquema a partir de los coeficientes del kernel (término a término: u, v, w).
    fn from_coefs(n: usize, m: usize, p: usize, coefs: &[i8]) -> Scheme {
        let width = n * m + m * p + n * p;
        let terms = coefs
            .chunks_exact(width)
            .map(|c| {
                [
                    c[..n * m].to_vec(),
                    c[n * m..n * m + m * p].to_vec(),
                    c[n * m + m * p..].to_vec(),
                ]
            })
            .collect();
        Scheme { n, m, p, terms }
    }
}

/// Paseo aleatorio por el grafo de flips hasta alcanzar `target` (o agotar `max_flips`), en un
/// hilo y reproducible con la semilla. Si en `plateau` flips no baja el rango, vuelve a
/// empezar desde el algoritmo trivial.
pub fn walk(
    n: usize,
    m: usize,
    p: usize,
    target: usize,
    seed: u64,
    max_flips: u64,
    plateau: u64,
) -> WalkResult {
    walk_until(n, m, p, target, seed, max_flips, plateau, None, 1)
}

/// Como [`walk`], con un instante límite opcional y `threads` paseos independientes en
/// paralelo (semillas distintas). En cuanto uno llega al objetivo, paran todos; se queda el de
/// menor rango. El kernel es Zig (`kernels/zig/flips.zig`); el resultado lo comprueba quien
/// llama con [`Scheme::is_correct`] (ecuaciones de Brent, en Rust).
#[allow(clippy::too_many_arguments)]
pub fn walk_until(
    n: usize,
    m: usize,
    p: usize,
    target: usize,
    seed: u64,
    max_flips: u64,
    plateau: u64,
    deadline: Option<std::time::Instant>,
    threads: usize,
) -> WalkResult {
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc::{RecvTimeoutError, channel};
    let threads = threads.max(1);
    let stop = AtomicU32::new(0);
    let (tx, rx) = channel::<()>();
    let walks = std::thread::scope(|sc| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let (tx, stop) = (tx.clone(), &stop);
                sc.spawn(move || {
                    let r = crate::zk::flip_walk(
                        n,
                        m,
                        p,
                        target,
                        thread_seed(seed, t),
                        max_flips,
                        plateau,
                        stop,
                    );
                    let _ = tx.send(());
                    r
                })
            })
            .collect();
        drop(tx);
        // el tiempo límite lo vigila este hilo: al vencer, levanta el indicador de parada
        let (mut deadline, mut done) = (deadline, 0);
        while done < threads {
            let got = match deadline {
                Some(d) => rx.recv_timeout(d.saturating_duration_since(std::time::Instant::now())),
                None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match got {
                Ok(()) => done += 1,
                Err(RecvTimeoutError::Timeout) => {
                    stop.store(1, Ordering::Relaxed);
                    deadline = None;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        handles
            .into_iter()
            .map(|h| h.join().expect("un paseo del kernel de flips falló"))
            .collect::<Vec<_>>()
    });
    let mut best = Scheme::standard(n, m, p);
    let (mut flips, mut restarts) = (0, 0);
    for w in walks.into_iter().flatten() {
        flips += w.flips;
        restarts += w.restarts;
        if w.rank < best.rank() {
            best = Scheme::from_coefs(n, m, p, &w.coefs);
        }
    }
    WalkResult {
        best,
        flips,
        restarts,
    }
}

/// Línea de `discoveries/algoritmos.log` para un algoritmo correcto.
pub fn log_line(date: &str, s: &Scheme) -> String {
    let (ok, total) = s.brent();
    format!(
        "{date}  DEMOSTRADO  matrices {}x{}x{}  {} productos (trivial {})  [ecuaciones de Brent {ok}/{total}]  {}",
        s.n,
        s.m,
        s.p,
        s.rank(),
        s.n * s.m * s.p,
        s.show().join("; ")
    )
}

/// Mejor número de productos conocido (literatura) para n×m·m×p, coeficientes racionales.
pub fn best_known(n: usize, m: usize, p: usize) -> Option<usize> {
    let mut d = [n, m, p];
    d.sort();
    Some(match d {
        [2, 2, 2] => 7,
        [2, 2, 3] => 11,
        [2, 2, 4] => 14,
        [2, 3, 3] => 15,
        [2, 3, 4] => 20,
        [3, 3, 3] => 23,
        [2, 4, 4] => 26,
        [3, 3, 4] => 29,
        [3, 4, 4] => 38,
        [4, 4, 4] => 49,
        _ => return None,
    })
}
