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

    /// ¿Multiplica bien módulo `q`? (ecuaciones de Brent con la suma reducida mod q)
    pub fn is_correct_mod(&self, q: i64) -> bool {
        let (n, m, p) = (self.n, self.m, self.p);
        let (na, nb, nc) = (n * m, m * p, n * p);
        (0..na).all(|a| {
            (0..nb).all(|b| {
                (0..nc).all(|c| {
                    let s: i64 = self
                        .terms
                        .iter()
                        .map(|t| t[0][a] as i64 * t[1][b] as i64 * t[2][c] as i64)
                        .sum();
                    let (i, k) = (a / m, a % m);
                    let (k2, j) = (b / p, b % p);
                    (s - i64::from(k == k2 && c == i * p + j)).rem_euclid(q) == 0
                })
            })
        })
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

    /// Texto del algoritmo: productos M_r y combinaciones C_ij (un coeficiente distinto de ±1
    /// se escribe delante: `2·A21`, `−4·M3`).
    pub fn show(&self) -> Vec<String> {
        /// Combinación lineal `c₁·x₁ ± c₂·x₂ …` de los nombres con coeficiente no nulo.
        fn lin(items: impl Iterator<Item = (String, i8)>) -> String {
            let mut s = String::new();
            for (e, c) in items {
                if c == 0 {
                    continue;
                }
                let mag = if c.unsigned_abs() == 1 {
                    e
                } else {
                    format!("{}·{e}", c.unsigned_abs())
                };
                if s.is_empty() {
                    s = if c < 0 { format!("−{mag}") } else { mag };
                } else {
                    s.push_str(if c < 0 { " − " } else { " + " });
                    s.push_str(&mag);
                }
            }
            s
        }
        let name = |mat: char, cols: usize, coef: &[i8]| -> String {
            let s = lin(coef
                .iter()
                .enumerate()
                .map(|(idx, &c)| (format!("{mat}{}{}", idx / cols + 1, idx % cols + 1), c)));
            if s.contains(' ') { format!("({s})") } else { s }
        };
        let mut out = Vec::new();
        for (r, t) in self.terms.iter().enumerate() {
            out.push(format!(
                "M{} = {} · {}",
                r + 1,
                name('A', self.m, &t[0]),
                name('B', self.p, &t[1])
            ));
        }
        for i in 0..self.n {
            for j in 0..self.p {
                let s = lin(self
                    .terms
                    .iter()
                    .enumerate()
                    .map(|(r, t)| (format!("M{}", r + 1), t[2][i * self.p + j])));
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

impl Scheme {
    /// Coeficientes término a término (u, v, w), el formato del kernel.
    pub fn coefs(&self) -> Vec<i8> {
        self.terms.iter().flatten().flatten().copied().collect()
    }

    /// Producto de Kronecker: multiplicar por bloques, con `self` sobre los bloques y `o`
    /// dentro de cada bloque. Da un algoritmo (n₁n₂)×(m₁m₂) por (m₁m₂)×(p₁p₂) con r₁·r₂
    /// productos; p. ej. Strassen ⊗ Strassen = 4×4 con 49. Los coeficientes siguen en
    /// {−1, 0, 1} (productos de ellos).
    pub fn kron(&self, o: &Scheme) -> Scheme {
        let (n, m, p) = (self.n * o.n, self.m * o.m, self.p * o.p);
        // entrada (i, j) de una matriz de r₁×c₁ bloques de r₂×c₂ → índice en la grande
        let idx = |cols1: usize, rows2: usize, cols2: usize, a: usize, b: usize| {
            let (i1, j1, i2, j2) = (a / cols1, a % cols1, b / cols2, b % cols2);
            (i1 * rows2 + i2) * (cols1 * cols2) + j1 * cols2 + j2
        };
        let mut terms = Vec::with_capacity(self.rank() * o.rank());
        for x in &self.terms {
            for y in &o.terms {
                let mut t: Term = [vec![0; n * m], vec![0; m * p], vec![0; n * p]];
                let shapes = [(self.m, o.n, o.m), (self.p, o.m, o.p), (self.p, o.n, o.p)];
                for (f, &(c1, r2, c2)) in shapes.iter().enumerate() {
                    for (a, &ca) in x[f].iter().enumerate() {
                        if ca == 0 {
                            continue;
                        }
                        for (b, &cb) in y[f].iter().enumerate() {
                            if cb != 0 {
                                t[f][idx(c1, r2, c2, a, b)] = ca * cb;
                            }
                        }
                    }
                }
                terms.push(t);
            }
        }
        Scheme { n, m, p, terms }
    }
}

/// Rango con el que se cuenta para una forma pequeña al componer: el mejor conocido si se
/// alcanza en segundos (≤ 27 productos triviales, hasta 3×3×3), el trivial con alguna dimensión 1 (es
/// óptimo), y si no, ninguno.
fn base_rank(n: usize, m: usize, p: usize) -> Option<usize> {
    if n.min(m).min(p) == 1 {
        return Some(n * m * p);
    }
    (n * m * p <= 27).then(|| best_known(n, m, p)).flatten()
}

/// Mejor descomposición n×m×p = (n₁×m₁×p₁) ⊗ (n₂×m₂×p₂) con formas pequeñas: (rango previsto,
/// forma exterior, forma interior). `None` si ninguna mejora el algoritmo trivial.
pub fn kron_plan(n: usize, m: usize, p: usize) -> Option<(usize, [usize; 3], [usize; 3])> {
    let divs = |x: usize| (1..=x).filter(move |d| x.is_multiple_of(*d));
    let mut best: Option<(usize, [usize; 3], [usize; 3])> = None;
    for n1 in divs(n) {
        for m1 in divs(m) {
            for p1 in divs(p) {
                let (a, b) = ([n1, m1, p1], [n / n1, m / m1, p / p1]);
                if a == [1, 1, 1] || b == [1, 1, 1] {
                    continue;
                }
                let (Some(ra), Some(rb)) =
                    (base_rank(a[0], a[1], a[2]), base_rank(b[0], b[1], b[2]))
                else {
                    continue;
                };
                let r = ra * rb;
                if r < n * m * p && best.is_none_or(|(br, _, _)| r < br) {
                    best = Some((r, a, b));
                }
            }
        }
    }
    best
}

/// Algoritmo de partida compuesto según [`kron_plan`]: las formas pequeñas se buscan (en
/// segundos) hasta su mejor rango conocido y se multiplican por Kronecker. Se comprueba con
/// las ecuaciones de Brent antes de devolverlo.
pub fn kron_seed(n: usize, m: usize, p: usize, seed: u64, threads: usize) -> Option<Scheme> {
    let (r, a, b) = kron_plan(n, m, p)?;
    let small = |d: [usize; 3], s: u64| -> Option<Scheme> {
        let want = base_rank(d[0], d[1], d[2])?;
        if d.contains(&1) {
            return Some(Scheme::standard(d[0], d[1], d[2]));
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        let w = walk_until(
            d[0],
            d[1],
            d[2],
            want,
            s,
            u64::MAX / 64,
            200_000,
            Some(deadline),
            threads,
        );
        (w.best.rank() == want).then_some(w.best)
    };
    let s = small(a, seed)?.kron(&small(b, seed ^ 0x5EED)?);
    (s.rank() == r && s.is_correct()).then_some(s)
}

/// Rango previsto de una forma al componer: pequeña conocida, o Kronecker, o trivial.
fn plan_rank(n: usize, m: usize, p: usize) -> usize {
    let triv = n * m * p;
    base_rank(n, m, p)
        .into_iter()
        .chain(kron_plan(n, m, p).map(|x| x.0))
        .fold(triv, usize::min)
}

/// Mejor partición por bloques: cada dimensión entera o en dos partes (a + resto). El producto
/// se hace bloque a bloque, C_IJ = Σ_K A_IK·B_KJ, cada uno con el mejor algoritmo de su forma.
/// (rango previsto, partes de n, de m y de p). `None` si no mejora el trivial.
pub fn block_plan(n: usize, m: usize, p: usize) -> Option<(usize, [Vec<usize>; 3])> {
    let splits = |d: usize| {
        let mut v = vec![vec![d]];
        v.extend((1..=d / 2).map(|a| vec![a, d - a]));
        v
    };
    let mut best: Option<(usize, [Vec<usize>; 3])> = None;
    for sn in splits(n) {
        for sm in splits(m) {
            for sp in splits(p) {
                if sn.len() + sm.len() + sp.len() == 3 {
                    continue; // sin partir: es la forma misma
                }
                let mut r = 0;
                for &a in &sn {
                    for &b in &sm {
                        for &c in &sp {
                            r += plan_rank(a, b, c);
                        }
                    }
                }
                if r < n * m * p && best.as_ref().is_none_or(|(br, _)| r < *br) {
                    best = Some((r, [sn.clone(), sm.clone(), sp.clone()]));
                }
            }
        }
    }
    best
}

/// El mejor algoritmo de una forma pequeña o compuesta por Kronecker (para los bloques).
fn part_scheme(n: usize, m: usize, p: usize, seed: u64, threads: usize) -> Scheme {
    if n.min(m).min(p) > 1
        && let Some(want) = base_rank(n, m, p)
    {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        let w = walk_until(
            n,
            m,
            p,
            want,
            seed,
            u64::MAX / 64,
            200_000,
            Some(deadline),
            threads,
        );
        if w.best.rank() == want {
            return w.best;
        }
    }
    kron_seed(n, m, p, seed, threads).unwrap_or_else(|| Scheme::standard(n, m, p))
}

impl Scheme {
    /// Copia los términos de `sub` (forma a×b×c) en el bloque que empieza en la fila `i0` y
    /// columna `k0` de A, fila `k0` y columna `j0` de B, y fila `i0` y columna `j0` de C.
    fn embed(&mut self, sub: &Scheme, i0: usize, k0: usize, j0: usize) {
        for t in &sub.terms {
            let mut u = vec![0; self.n * self.m];
            let mut v = vec![0; self.m * self.p];
            let mut w = vec![0; self.n * self.p];
            for (x, &c) in t[0].iter().enumerate() {
                u[(i0 + x / sub.m) * self.m + k0 + x % sub.m] = c;
            }
            for (x, &c) in t[1].iter().enumerate() {
                v[(k0 + x / sub.p) * self.p + j0 + x % sub.p] = c;
            }
            for (x, &c) in t[2].iter().enumerate() {
                w[(i0 + x / sub.p) * self.p + j0 + x % sub.p] = c;
            }
            self.terms.push([u, v, w]);
        }
    }
}

/// Algoritmo de partida por bloques según [`block_plan`], comprobado con Brent.
pub fn block_seed(n: usize, m: usize, p: usize, seed: u64, threads: usize) -> Option<Scheme> {
    let (r, [sn, sm, sp]) = block_plan(n, m, p)?;
    let mut s = Scheme {
        n,
        m,
        p,
        terms: Vec::new(),
    };
    let mut i0 = 0;
    for &a in &sn {
        let mut k0 = 0;
        for &b in &sm {
            let mut j0 = 0;
            for &c in &sp {
                let sub = part_scheme(a, b, c, seed ^ (i0 * 64 + k0 * 8 + j0) as u64, threads);
                s.embed(&sub, i0, k0, j0);
                j0 += c;
            }
            k0 += b;
        }
        i0 += a;
    }
    (s.rank() <= r && s.is_correct()).then_some(s)
}

/// El mejor algoritmo de partida que se sabe construir para n×m×p (Kronecker o bloques), o
/// `None` si ninguno mejora el trivial. Siempre comprobado con las ecuaciones de Brent.
pub fn seed_scheme(n: usize, m: usize, p: usize, seed: u64, threads: usize) -> Option<Scheme> {
    let k = kron_plan(n, m, p).map(|x| x.0);
    let b = block_plan(n, m, p).map(|x| x.0);
    match (k, b) {
        (Some(k), Some(b)) if b < k => block_seed(n, m, p, seed, threads),
        (Some(_), _) => kron_seed(n, m, p, seed, threads),
        (None, Some(_)) => block_seed(n, m, p, seed, threads),
        (None, None) => None,
    }
}
impl Scheme {
    /// El algoritmo para una submatriz: filas `ii` de A (y de C), índices `kk` (columnas de A y
    /// filas de B) y columnas `jj` de B (y de C). Es poner a cero el resto de A y B y no mirar el
    /// resto de C, así que es correcto si el original lo es; los términos con un factor nulo
    /// desaparecen.
    pub fn restrict(&self, ii: &[usize], kk: &[usize], jj: &[usize]) -> Scheme {
        let pick = |f: &[i8], rows: &[usize], cols: &[usize], width: usize| -> Vec<i8> {
            rows.iter()
                .flat_map(|&r| cols.iter().map(move |&c| f[r * width + c]))
                .collect()
        };
        let terms = self
            .terms
            .iter()
            .map(|t| {
                [
                    pick(&t[0], ii, kk, self.m),
                    pick(&t[1], kk, jj, self.p),
                    pick(&t[2], ii, jj, self.p),
                ]
            })
            .filter(|t| t.iter().all(|f| f.iter().any(|&c| c != 0)))
            .collect();
        Scheme {
            n: ii.len(),
            m: kk.len(),
            p: jj.len(),
            terms,
        }
    }
}

/// La restricción de `big` a n×m×p con menos productos, probando qué filas y columnas se quitan
/// (Kauers y Wood: los algoritmos grandes son buenos puntos de partida para formas menores).
/// `None` si n×m×p no cabe en `big`. Comprobada con las ecuaciones de Brent.
pub fn restrict_best(big: &Scheme, n: usize, m: usize, p: usize) -> Option<Scheme> {
    if n > big.n || m > big.m || p > big.p || n == 0 || m == 0 || p == 0 {
        return None;
    }
    // subconjuntos de `keep` índices de 0..len (len ≤ 5: a lo sumo 10)
    let subsets = |len: usize, keep: usize| -> Vec<Vec<usize>> {
        (0u32..1 << len)
            .filter(|s| s.count_ones() as usize == keep)
            .map(|s| (0..len).filter(|&i| s >> i & 1 == 1).collect())
            .collect()
    };
    let (is, ks, js) = (subsets(big.n, n), subsets(big.m, m), subsets(big.p, p));
    let mut best: Option<Scheme> = None;
    for ii in &is {
        for kk in &ks {
            for jj in &js {
                let s = big.restrict(ii, kk, jj);
                if best.as_ref().is_none_or(|b| s.rank() < b.rank()) {
                    best = Some(s);
                }
            }
        }
    }
    best.filter(Scheme::is_correct)
}

/// Semilla del hilo `t` (el hilo 0 usa la semilla dada).
fn thread_seed(seed: u64, t: usize) -> u64 {
    seed ^ (t as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

impl Scheme {
    /// Esquema a partir de los coeficientes del kernel (término a término: u, v, w).
    pub fn from_coefs(n: usize, m: usize, p: usize, coefs: &[i8]) -> Scheme {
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
    walk_from(
        n, m, p, target, seed, max_flips, plateau, deadline, threads, None,
    )
}

/// Como [`walk_until`], partiendo de `start` (p. ej. [`kron_seed`]) en la mitad de los hilos
/// (los pares; con un solo hilo, en ese) y del algoritmo trivial en la otra mitad, para no
/// perder variedad. Los paseos que parten de `start` vuelven a él al reiniciar.
#[allow(clippy::too_many_arguments)]
pub fn walk_from(
    n: usize,
    m: usize,
    p: usize,
    target: usize,
    seed: u64,
    max_flips: u64,
    plateau: u64,
    deadline: Option<std::time::Instant>,
    threads: usize,
    start: Option<&Scheme>,
) -> WalkResult {
    let walks = parallel_walks(
        n, m, p, target, seed, max_flips, plateau, deadline, threads, start, false,
    );
    let mut best = start.cloned().unwrap_or_else(|| Scheme::standard(n, m, p));
    let (mut flips, mut restarts) = (0, 0);
    for w in walks {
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

/// Un paseo por hilo (con `gf2`, módulo 2), con parada común al llegar al objetivo o al
/// vencer `deadline`. Devuelve el resultado de cada hilo.
#[allow(clippy::too_many_arguments)]
fn parallel_walks(
    n: usize,
    m: usize,
    p: usize,
    target: usize,
    seed: u64,
    max_flips: u64,
    plateau: u64,
    deadline: Option<std::time::Instant>,
    threads: usize,
    start: Option<&Scheme>,
    gf2: bool,
) -> Vec<crate::zk::FlipWalk> {
    let start_coefs = start.map(Scheme::coefs);
    run_parallel(threads, deadline, |t, stop| {
        let from = start_coefs.as_deref().filter(|_| t % 2 == 0);
        crate::zk::flip_walk(
            n,
            m,
            p,
            target,
            thread_seed(seed, t),
            max_flips,
            plateau,
            from,
            stop,
            gf2,
        )
    })
}

/// `run(t, stop)` en `threads` hilos, con un indicador de parada común que se levanta al vencer
/// `deadline` (o que levanta el kernel al llegar al objetivo).
fn run_parallel<F>(
    threads: usize,
    deadline: Option<std::time::Instant>,
    run: F,
) -> Vec<crate::zk::FlipWalk>
where
    F: Fn(usize, &std::sync::atomic::AtomicU32) -> Option<crate::zk::FlipWalk> + Sync,
{
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::mpsc::{RecvTimeoutError, channel};
    let threads = threads.max(1);
    let stop = AtomicU32::new(0);
    let (tx, rx) = channel::<()>();
    let run = &run;
    let walks = std::thread::scope(|sc| {
        let handles: Vec<_> = (0..threads)
            .map(|t| {
                let (tx, stop) = (tx.clone(), &stop);
                sc.spawn(move || {
                    let r = run(t, stop);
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
    walks.into_iter().flatten().collect()
}

/// Comprobación independiente en Fortran (otro proceso, otro lenguaje): `Some(true)` si
/// cumple todas las ecuaciones de Brent, `Some(false)` si alguna falla, `None` si no hay
/// verificador Fortran (o no respondió).
pub fn fortran_check(s: &Scheme) -> Option<bool> {
    let head = format!("BR {} {} {} {}", s.n, s.m, s.p, s.rank());
    fortran_brent(head, s.terms.iter().flatten().flatten().map(|&c| c as i64))
}

/// Lo mismo para un algoritmo con coeficientes racionales: se envía escalado a enteros
/// (`BQ`, Σ u'⊗v'⊗w' = D·T). `None` si no hay verificador o la escala no cabe en i64.
pub fn fortran_check_q(q: &crate::lift::QScheme) -> Option<bool> {
    let (coefs, d) = q.scaled()?;
    let head = format!("BQ {} {} {} {} {d}", q.n, q.m, q.p, q.rank());
    fortran_brent(head, coefs.into_iter())
}

fn fortran_brent(head: String, coefs: impl Iterator<Item = i64>) -> Option<bool> {
    let mut line = head;
    for c in coefs {
        line.push(' ');
        line.push_str(&c.to_string());
    }
    let out = crate::fortran::query(&[line], 1).pop()??;
    match out.split_whitespace().next() {
        Some("OK") => Some(true),
        Some("FAIL") => Some(false),
        _ => None,
    }
}

/// Línea de `discoveries/algoritmos.log` para un algoritmo correcto. Si el verificador
/// Fortran también lo comprobó, se indica.
pub fn log_line(date: &str, s: &Scheme) -> String {
    let (ok, total) = s.brent();
    let fortran = if fortran_check(s) == Some(true) {
        "; Fortran: todas"
    } else {
        ""
    };
    format!(
        "{date}  DEMOSTRADO  matrices {}x{}x{}  {} productos (trivial {})  [ecuaciones de Brent {ok}/{total}{fortran}]  {}",
        s.n,
        s.m,
        s.p,
        s.rank(),
        s.n * s.m * s.p,
        s.show().join("; ")
    )
}

/// Línea de `discoveries/algoritmos.log` para un algoritmo correcto con coeficientes
/// racionales (mismo formato que [`log_line`], que es lo que leen los récords y el catálogo).
pub fn log_line_q(date: &str, q: &crate::lift::QScheme) -> String {
    let total = q.n * q.m * q.m * q.p * q.n * q.p;
    let ok = if q.is_correct() { total } else { 0 };
    let fortran = if fortran_check_q(q) == Some(true) {
        "; Fortran: todas"
    } else {
        ""
    };
    format!(
        "{date}  DEMOSTRADO  matrices {}x{}x{}  {} productos (trivial {}, coeficientes racionales)  [ecuaciones de Brent {ok}/{total} en los racionales{fortran}]  {}",
        q.n,
        q.m,
        q.p,
        q.rank(),
        q.n * q.m * q.p,
        q.show().join("; ")
    )
}

/// Mejor número de productos conocido (literatura) para n×m·m×p, coeficientes racionales.
/// Contrastado el 2026-12-08 con el catálogo de Sedoglavic (fmm.univ-lille.fr), que no
/// distingue cuerpos salvo en notas (en 𝔽₂, 4×4·4×4 baja a 47).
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
        // AlphaEvolve (2025), con complejos; Dumas, Pernet y Sedoglavic (2025), sin complejos
        [4, 4, 4] => 48,
        [3, 3, 5] => 36,
        [2, 3, 5] => 25,
        [2, 4, 5] => 32,
        [2, 5, 5] => 40,
        [3, 4, 5] => 47,
        [3, 5, 5] => 58,
        [4, 4, 5] => 61,
        [4, 5, 5] => 76,
        [5, 5, 5] => 93,
        _ => return None,
    })
}

/// Resultado de [`search_gf2`].
#[derive(Debug)]
pub struct Gf2Result {
    /// Mejor algoritmo **en los enteros** obtenido levantando (comprobado con Brent).
    pub best: Option<Scheme>,
    /// Menor rango módulo 2 visto.
    pub best_mod2: usize,
    /// Esquemas mod 2 que se intentó levantar, y cómo acabó cada intento.
    pub candidates: usize,
    pub lifted: usize,
    pub no_signs: usize,
    pub not_exact: usize,
    /// Mejor algoritmo con coeficientes **racionales** (levantamiento de Hensel), si tiene
    /// menos productos que `best`.
    pub best_q: Option<crate::lift::QScheme>,
    /// Levantamientos de Hensel que dieron un algoritmo exacto.
    pub hensel: usize,
    pub flips: u64,
}

/// Búsqueda **módulo 2** con levantamiento a los enteros: rondas de paseos GF(2) en paralelo
/// (desde `start` en la mitad de los hilos); al final de cada ronda se intenta levantar el
/// mejor esquema de cada hilo ([`crate::lift::lift`]: signos ±1; si no basta y el esquema no es
/// muy grande, [`crate::lift::hensel`]: coeficientes racionales) y se guarda el mejor. Cada
/// ronda apunta a un producto menos que el mejor levantado (escalera).
#[allow(clippy::too_many_arguments)]
pub fn search_gf2(
    n: usize,
    m: usize,
    p: usize,
    target: usize,
    seed: u64,
    deadline: std::time::Instant,
    round: std::time::Duration,
    threads: usize,
    start: Option<&Scheme>,
) -> Gf2Result {
    let base = start.map_or(n * m * p, Scheme::rank);
    lifting_rounds(
        n,
        m,
        p,
        target,
        seed,
        deadline,
        round,
        Some(base),
        |goal, s, end| {
            parallel_walks(
                n,
                m,
                p,
                goal,
                s,
                u64::MAX / 64,
                200_000,
                Some(end),
                threads,
                start,
                true,
            )
        },
    )
}

/// Partición de la diagonal con la que empieza la búsqueda simétrica de n×n (la del artículo de
/// Moosbauer y Poole para 5×5: {1,5}, {2,4}, {3}; en general, i con n+1−i).
pub fn sym_partition(n: usize) -> Vec<u8> {
    (0..n).map(|i| i.min(n - 1 - i) as u8).collect()
}

/// Como [`search_gf2`], pero con el grafo de flips **simétrico** (órbitas de la simetría cíclica
/// Z₃; solo matrices cuadradas n×n, n ≤ 5) desde la partición `part` de la diagonal.
#[allow(clippy::too_many_arguments)]
pub fn search_sym(
    n: usize,
    part: &[u8],
    target: usize,
    seed: u64,
    deadline: std::time::Instant,
    round: std::time::Duration,
    threads: usize,
) -> Gf2Result {
    lifting_rounds(
        n,
        n,
        n,
        target,
        seed,
        deadline,
        round,
        None,
        |goal, s, end| {
            run_parallel(threads, Some(end), |t, stop| {
                crate::zk::flip_walk_sym(
                    n,
                    part,
                    goal,
                    thread_seed(s, t),
                    u64::MAX / 64,
                    SYM_PLATEAU,
                    SYM_PLUS,
                    stop,
                )
            })
        },
    )
}

/// Flips sin mejora antes de reiniciar, y entre transiciones «plus» (búsqueda simétrica; los
/// valores del artículo son 10⁸ y 5·10⁴).
pub const SYM_PLATEAU: u64 = 20_000_000;
pub const SYM_PLUS: u64 = 50_000;

/// Rondas de paseos módulo 2 (`walks(objetivo, semilla, fin)`) y levantamiento a los enteros
/// del mejor esquema de cada paseo. Con `ladder` = Some(rango de partida), escalera: cada ronda
/// apunta a uno menos que el mejor (para levantar en cuanto se alcanza); con None, al objetivo.
#[allow(clippy::too_many_arguments)]
fn lifting_rounds(
    n: usize,
    m: usize,
    p: usize,
    target: usize,
    seed: u64,
    deadline: std::time::Instant,
    round: std::time::Duration,
    ladder: Option<usize>,
    mut walks_of: impl FnMut(usize, u64, std::time::Instant) -> Vec<crate::zk::FlipWalk>,
) -> Gf2Result {
    use crate::lift::{Lift, hensel, hensel_fits, is_correct_mod2, lift};
    let mut res = Gf2Result {
        best: None,
        best_mod2: usize::MAX,
        candidates: 0,
        lifted: 0,
        no_signs: 0,
        not_exact: 0,
        best_q: None,
        hensel: 0,
        flips: 0,
    };
    let mut k = 0u64;
    // escalera: cada ronda apunta a un producto menos que el mejor levantado, para intentar
    // levantar en cuanto se alcanza (un rango mod 2 más bajo puede no levantarse)
    while std::time::Instant::now() < deadline {
        let end = (std::time::Instant::now() + round).min(deadline);
        // sin escalera (`ladder` = None), cada paseo apunta al objetivo final
        let goal = ladder.map_or(target, |base| {
            res.best_rank()
                .unwrap_or(base)
                .saturating_sub(1)
                .max(target)
        });
        let walks = walks_of(goal, seed ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15), end);
        k += 1;
        for w in walks {
            res.flips += w.flips;
            let s = Scheme::from_coefs(n, m, p, &w.coefs);
            res.best_mod2 = res.best_mod2.min(s.rank());
            // se salta si ya hay uno entero igual o mejor, o uno racional mejor (con uno racional
            // del mismo rango se sigue buscando una versión entera)
            let covered = res.best.as_ref().is_some_and(|b| b.rank() <= s.rank())
                || res.best_q.as_ref().is_some_and(|q| q.rank() < s.rank());
            if covered || !is_correct_mod2(&s) {
                continue;
            }
            res.candidates += 1;
            match lift(&s, 32, seed ^ k) {
                Lift::Lifted(z) => {
                    res.lifted += 1;
                    res.best = Some(z);
                }
                failed => {
                    if matches!(failed, Lift::NoSigns) {
                        res.no_signs += 1;
                    } else {
                        res.not_exact += 1;
                    }
                    // sin signos ±1: coeficientes racionales por Hensel
                    if hensel_fits(&s)
                        && let Some(q) = hensel(&s, 16, seed ^ k)
                    {
                        res.hensel += 1;
                        match q.to_scheme() {
                            Some(z) => res.best = Some(z),
                            // racional: si tiene menos productos, o los mismos con
                            // coeficientes más simples
                            None => {
                                if res
                                    .best_q
                                    .as_ref()
                                    .is_none_or(|b| (q.rank(), q.height()) < (b.rank(), b.height()))
                                {
                                    res.best_q = Some(q);
                                }
                            }
                        }
                    }
                }
            }
        }
        if res.best_rank().is_some_and(|b| b <= target) {
            break;
        }
    }
    // el racional solo cuenta si mejora al entero
    if let (Some(q), Some(b)) = (&res.best_q, &res.best)
        && q.rank() >= b.rank()
    {
        res.best_q = None;
    }
    res
}

impl Gf2Result {
    /// Menos productos entre el mejor entero y el mejor racional.
    pub fn best_rank(&self) -> Option<usize> {
        let a = self.best.as_ref().map(Scheme::rank);
        let b = self.best_q.as_ref().map(crate::lift::QScheme::rank);
        match (a, b) {
            (Some(x), Some(y)) => Some(x.min(y)),
            (x, y) => x.or(y),
        }
    }
}

/// Esquemas **módulo 3** (coeficientes −1, 0, 1 leídos mod 3) de `threads` paseos en paralelo
/// hasta `goal` productos o hasta `deadline`, desde `start` (o el trivial).
#[allow(clippy::too_many_arguments)]
pub fn gf3_walks(
    n: usize,
    m: usize,
    p: usize,
    goal: usize,
    seed: u64,
    deadline: std::time::Instant,
    threads: usize,
    start: Option<&Scheme>,
) -> Vec<Scheme> {
    // un algoritmo entero vale también mod 3: sus coeficientes, reducidos a −1, 0, 1
    let start_coefs = start.map(|s| {
        s.coefs()
            .into_iter()
            .map(|c| ((i16::from(c) + 1).rem_euclid(3) - 1) as i8)
            .collect::<Vec<i8>>()
    });
    run_parallel(threads, Some(deadline), |t, stop| {
        let from = start_coefs.as_deref().filter(|_| t % 2 == 0);
        crate::zk::flip_walk_en(
            n,
            m,
            p,
            goal,
            thread_seed(seed, t),
            u64::MAX / 64,
            200_000,
            from,
            stop,
            crate::zk::Cuerpo::Gf3,
        )
    })
    .into_iter()
    .map(|w| Scheme::from_coefs(n, m, p, &w.coefs))
    .collect()
}

/// Esquemas módulo 2 (coeficientes 0/1) de `threads` paseos en paralelo hasta `goal` productos
/// o hasta `deadline`, desde `start` (o el trivial).
#[allow(clippy::too_many_arguments)]
pub fn gf2_walks(
    n: usize,
    m: usize,
    p: usize,
    goal: usize,
    seed: u64,
    deadline: std::time::Instant,
    threads: usize,
    start: Option<&Scheme>,
) -> Vec<Scheme> {
    parallel_walks(
        n,
        m,
        p,
        goal,
        seed,
        u64::MAX / 64,
        200_000,
        Some(deadline),
        threads,
        start,
        true,
    )
    .into_iter()
    .map(|w| Scheme::from_coefs(n, m, p, &w.coefs))
    .collect()
}

/// Como [`walk`], pero **módulo 2** (un hilo, reproducible): el esquema resultante multiplica
/// bien mod 2 y tiene coeficientes 0/1.
pub fn walk_gf2(
    n: usize,
    m: usize,
    p: usize,
    target: usize,
    seed: u64,
    max_flips: u64,
    plateau: u64,
) -> WalkResult {
    let ws = parallel_walks(
        n, m, p, target, seed, max_flips, plateau, None, 1, None, true,
    );
    let w = ws.into_iter().next();
    WalkResult {
        best: w.as_ref().map_or_else(
            || Scheme::standard(n, m, p),
            |w| Scheme::from_coefs(n, m, p, &w.coefs),
        ),
        flips: w.as_ref().map_or(0, |w| w.flips),
        restarts: w.map_or(0, |w| w.restarts),
    }
}

/// Paseo aleatorio de `flips` flips sobre los enteros desde `s` (ver [`crate::zk::flip_wander`]):
/// otro algoritmo correcto con los mismos productos o menos, o `None` si no cabe en el kernel.
pub fn wander(s: &Scheme, seed: u64, flips: u64) -> Option<Scheme> {
    let w = crate::zk::flip_wander(s.n, s.m, s.p, seed, flips, &s.coefs())?;
    Some(Scheme::from_coefs(s.n, s.m, s.p, &w.coefs))
}

/// Resultado de [`muestrear_gf3`].
#[derive(Debug, Default)]
pub struct Muestreo {
    /// Esquemas distintos del rango objetivo (o menos) probados.
    pub probados: usize,
    /// Pasos de Hensel superados por cada uno (el mejor de su búsqueda local); 37 es el final.
    pub pasos: Vec<u32>,
    /// Algoritmos levantados a los racionales (correctos, comprobados con Brent exacto).
    pub levantados: Vec<crate::lift::QScheme>,
}

/// Muestrea esquemas módulo 3 de `goal` productos o menos: un paseo hasta `goal` desde `start` y,
/// a partir de ahí, un paseo aleatorio **sin salir del nivel** (`zk_flip_wander_gf3`), entregando
/// el esquema cada `paso` flips. Cada uno distinto se intenta levantar durante `por_esquema`
/// buscando la elección de las variables libres ([`crate::lift3::hensel3_escalada`]). Para al primer algoritmo levantado o en `deadline`.
#[allow(clippy::too_many_arguments)]
pub fn muestrear_gf3(
    n: usize,
    m: usize,
    p: usize,
    goal: usize,
    seed: u64,
    deadline: std::time::Instant,
    threads: usize,
    start: &Scheme,
    paso: u64,
    por_esquema: std::time::Duration,
) -> Muestreo {
    use std::sync::Mutex;
    let total = Mutex::new(Muestreo::default());
    let vistos = Mutex::new(std::collections::HashSet::<Vec<i8>>::new());
    let hecho = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|sc| {
        for t in 0..threads.max(1) {
            let (total, vistos, hecho) = (&total, &vistos, &hecho);
            sc.spawn(move || {
                let s0 = thread_seed(seed, t);
                // primero, bajar hasta el objetivo
                let mut cur = gf3_walks(n, m, p, goal, s0, deadline, 1, Some(start))
                    .into_iter()
                    .next();
                let mut k = 0u64;
                while let Some(s) = cur.take() {
                    if std::time::Instant::now() >= deadline
                        || hecho.load(std::sync::atomic::Ordering::Relaxed)
                    {
                        break;
                    }
                    if s.rank() > goal {
                        break;
                    }
                    let coefs = s.coefs();
                    if vistos.lock().unwrap().insert(coefs.clone()) {
                        let fin = (std::time::Instant::now() + por_esquema).min(deadline);
                        let (av, lev) = crate::lift3::hensel3_escalada(&s, s0 ^ k, fin);
                        let mut tot = total.lock().unwrap();
                        tot.probados += 1;
                        tot.pasos.push(av.map_or(0, |a| a.pasos));
                        if let Some(q) = lev {
                            tot.levantados.push(q);
                            hecho.store(true, std::sync::atomic::Ordering::Relaxed);
                        }
                    }
                    k += 1;
                    cur = crate::zk::flip_wander_en(
                        n,
                        m,
                        p,
                        s0.wrapping_add(k),
                        paso,
                        &coefs,
                        crate::zk::Cuerpo::Gf3,
                    )
                    .map(|w| Scheme::from_coefs(n, m, p, &w.coefs));
                }
            });
        }
    });
    total.into_inner().unwrap()
}
