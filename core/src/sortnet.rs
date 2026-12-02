// SPDX-License-Identifier: GPL-3.0-or-later
//! Redes de ordenación (fase 0.8).
//!
//! Una red de comparadores ordena **toda** entrada si y solo si ordena las 2ⁿ entradas de
//! ceros y unos (principio 0-1, Knuth TAOCP 5.3.4). Por eso:
//!
//! - **Búsqueda:** el estado es el conjunto de vectores 0/1 que pueden salir de la red parcial
//!   (un bitset de 2ⁿ bits); el kernel Zig `zk_net_children` aplica cada comparador al conjunto
//!   entero con operaciones de bits. Una búsqueda en haz guarda los `ancho` estados con menos
//!   salidas posibles; la red está completa cuando solo quedan las n + 1 salidas ordenadas.
//! - **Verificación:** se aplica la red a las 2ⁿ entradas binarias. Que todas salgan ordenadas
//!   es una **demostración** (principio 0-1) de que la red ordena cualquier entrada.

use std::collections::HashSet;
use std::time::{Duration, Instant};

use crate::mine::parallel;
use crate::rng::Rng;

unsafe extern "C" {
    fn zk_net_children(
        words: usize,
        state: *const u64,
        masks: *const u64,
        shifts: *const u32,
        ncmp: usize,
        out: *mut u64,
        pop: *mut u32,
    );
}

/// Tamaño (número de comparadores) óptimo conocido para n = 0…12 (Knuth; Codish et al. 2014
/// para n = 9, 10; Harder 2020 para n = 11, 12).
pub const OPTIMAL_SIZE: [usize; 13] = [0, 0, 1, 3, 5, 9, 12, 16, 19, 25, 29, 35, 39];
/// Profundidad óptima conocida para n = 0…12 (Parberry 1991; Bundala y Závodný 2014).
pub const OPTIMAL_DEPTH: [usize; 13] = [0, 0, 1, 3, 3, 5, 5, 6, 6, 7, 7, 8, 8];

/// Mayor n admitido (2¹² bits = 64 palabras por estado).
pub const MAX_N: usize = 12;

pub type Network = Vec<(u8, u8)>;

/// Hijo candidato en la búsqueda en haz: (cardinal, hash, padre, comparador, estado).
type Child = (u32, u64, u32, u16, Vec<u64>);

/// Comparadores posibles (i < j), con su máscara y desplazamiento en el bitset.
struct Comparators {
    n: usize,
    words: usize,
    pairs: Vec<(u8, u8)>,
    masks: Vec<u64>,
    shifts: Vec<u32>,
}

impl Comparators {
    fn new(n: usize) -> Comparators {
        let words = (1usize << n).div_ceil(64);
        let mut pairs = Vec::new();
        let mut masks = Vec::new();
        let mut shifts = Vec::new();
        for i in 0..n {
            for j in i + 1..n {
                pairs.push((i as u8, j as u8));
                let mut m = vec![0u64; words];
                for v in 0..1usize << n {
                    if (v >> i) & 1 == 1 && (v >> j) & 1 == 0 {
                        m[v / 64] |= 1 << (v % 64);
                    }
                }
                masks.extend(m);
                shifts.push((1u32 << j) - (1u32 << i));
            }
        }
        Comparators {
            n,
            words,
            pairs,
            masks,
            shifts,
        }
    }

    /// Todos los hijos de un estado (kernel Zig).
    fn children(&self, state: &[u64]) -> (Vec<u64>, Vec<u32>) {
        let k = self.pairs.len();
        let mut out = vec![0u64; k * self.words];
        let mut pop = vec![0u32; k];
        assert_eq!(state.len(), self.words);
        // SAFETY: todos los búferes tienen exactamente el tamaño que el kernel recorre
        // (`words`, `k × words`, `k`); el kernel no guarda punteros.
        unsafe {
            zk_net_children(
                self.words,
                state.as_ptr(),
                self.masks.as_ptr(),
                self.shifts.as_ptr(),
                k,
                out.as_mut_ptr(),
                pop.as_mut_ptr(),
            );
        }
        (out, pop)
    }

    /// Estado inicial: las 2ⁿ entradas posibles.
    fn full(&self) -> Vec<u64> {
        let mut s = vec![0u64; self.words];
        for v in 0..1usize << self.n {
            s[v / 64] |= 1 << (v % 64);
        }
        s
    }
}

fn popcount(s: &[u64]) -> u32 {
    s.iter().map(|w| w.count_ones()).sum()
}

/// Aplica la red a un vector de valores (`i < j`: el mínimo queda en i).
pub fn apply<T: Ord + Copy>(net: &[(u8, u8)], v: &mut [T]) {
    for &(i, j) in net {
        let (i, j) = (i as usize, j as usize);
        if v[i] > v[j] {
            v.swap(i, j);
        }
    }
}

/// ¿Ordena la red las 2ⁿ entradas binarias? (principio 0-1: entonces ordena toda entrada)
pub fn sorts_all(n: usize, net: &[(u8, u8)]) -> bool {
    (0..1u32 << n).all(|x| {
        let mut v: Vec<u8> = (0..n).map(|b| ((x >> b) & 1) as u8).collect();
        apply(net, &mut v);
        v.windows(2).all(|w| w[0] <= w[1])
    })
}

/// Profundidad: número de capas si cada comparador se ejecuta lo antes posible.
pub fn depth(n: usize, net: &[(u8, u8)]) -> usize {
    let mut level = vec![0usize; n];
    for &(i, j) in net {
        let l = level[i as usize].max(level[j as usize]) + 1;
        level[i as usize] = l;
        level[j as usize] = l;
    }
    level.into_iter().max().unwrap_or(0)
}

/// Capas de la red (para mostrarla).
pub fn layers(n: usize, net: &[(u8, u8)]) -> Vec<Vec<(u8, u8)>> {
    let mut level = vec![0usize; n];
    let mut out: Vec<Vec<(u8, u8)>> = Vec::new();
    for &(i, j) in net {
        let l = level[i as usize].max(level[j as usize]);
        level[i as usize] = l + 1;
        level[j as usize] = l + 1;
        if out.len() <= l {
            out.resize(l + 1, Vec::new());
        }
        out[l].push((i, j));
    }
    out
}

/// Búsqueda en haz de una red para n entradas. Empieza con la primera capa máxima
/// (0,1), (2,3), … y en cada paso conserva los `width` estados con menos salidas posibles
/// (desempate pseudoaleatorio según `seed`). Devuelve la primera red completa encontrada.
pub fn beam(n: usize, width: usize, seed: u64, threads: usize) -> Option<Network> {
    assert!((2..=MAX_N).contains(&n));
    let cmp = Comparators::new(n);
    let w = cmp.words;
    let goal = n as u32 + 1;

    // primera capa: emparejamiento máximo
    let mut start = cmp.full();
    let mut prefix: Network = Vec::new();
    for i in (0..n - 1).step_by(2) {
        let c = cmp
            .pairs
            .iter()
            .position(|&p| p == (i as u8, i as u8 + 1))
            .unwrap();
        let (out, _) = cmp.children(&start);
        start = out[c * w..(c + 1) * w].to_vec();
        prefix.push(cmp.pairs[c]);
    }
    if popcount(&start) == goal {
        return Some(prefix);
    }

    // haz: estados, más (padre, comparador) por nivel para reconstruir la red
    let mut beam_states: Vec<Vec<u64>> = vec![start];
    let mut history: Vec<Vec<(u32, u16)>> = Vec::new();
    let max_steps = OPTIMAL_SIZE.get(n).copied().unwrap_or(64) * 3;
    for _step in 0..max_steps {
        let chunk = beam_states.len().div_ceil(threads.max(1)).max(1);
        let groups = beam_states.len().div_ceil(chunk);
        let expanded: Vec<Vec<Child>> = parallel(groups, threads, |g| {
            let mut v = Vec::new();
            let lo = g * chunk;
            let hi = ((g + 1) * chunk).min(beam_states.len());
            for (idx, s) in beam_states[lo..hi].iter().enumerate() {
                let parent = (lo + idx) as u32;
                let base = popcount(s);
                let (out, pop) = cmp.children(s);
                for c in 0..cmp.pairs.len() {
                    if pop[c] >= base {
                        // el comparador no cambia nada (el cardinal nunca crece)
                        if out[c * w..(c + 1) * w] == s[..] {
                            continue;
                        }
                    }
                    let child = out[c * w..(c + 1) * w].to_vec();
                    // desempate pseudoaleatorio pero determinista
                    let mut h = seed ^ 0x9E37_79B9_7F4A_7C15;
                    for &x in &child {
                        h = (h ^ x).wrapping_mul(0x100_0000_01B3).rotate_left(23);
                    }
                    v.push((pop[c], h, parent, c as u16, child));
                }
            }
            v
        });
        let mut all: Vec<Child> = expanded.into_iter().flatten().collect();
        all.sort_unstable_by_key(|e| (e.0, e.1));
        let mut seen: HashSet<u64> = HashSet::new();
        let mut next_states = Vec::new();
        let mut links = Vec::new();
        for (pop, h, parent, c, child) in all {
            if !seen.insert(h) {
                continue; // mismo conjunto de salidas (hash de 64 bits del bitset)
            }
            if pop == goal {
                // reconstrucción
                let mut net = vec![cmp.pairs[c as usize]];
                let mut p = parent;
                for lv in history.iter().rev() {
                    let (pp, cc) = lv[p as usize];
                    net.push(cmp.pairs[cc as usize]);
                    p = pp;
                }
                net.reverse();
                let mut full = prefix.clone();
                full.extend(net);
                return Some(full);
            }
            next_states.push(child);
            links.push((parent, c));
            if next_states.len() >= width {
                break;
            }
        }
        if next_states.is_empty() {
            return None;
        }
        beam_states = next_states;
        history.push(links);
    }
    None
}

/// Elimina comparadores redundantes (los que no cambian el conjunto de salidas) sin dejar
/// de ordenar: una red más corta que se vuelve a verificar.
pub fn prune(n: usize, net: &Network) -> Network {
    let mut cur = net.clone();
    let mut i = 0;
    while i < cur.len() {
        let mut t = cur.clone();
        t.remove(i);
        if sorts_all(n, &t) {
            cur = t;
        } else {
            i += 1;
        }
    }
    cur
}

#[derive(Clone, Debug)]
pub struct NetResult {
    pub n: usize,
    pub net: Network,
    pub size: usize,
    pub depth: usize,
    /// Verificada con las 2ⁿ entradas binarias (principio 0-1).
    pub proved: bool,
    pub tries: usize,
    pub elapsed: Duration,
}

/// Busca, para cada n en 2..=n_max, la red más pequeña con varios anchos y semillas
/// (hasta alcanzar el óptimo conocido o agotar los intentos).
pub fn search(n_max: usize, width: usize, seeds: u64, threads: usize) -> Vec<NetResult> {
    (2..=n_max.min(MAX_N))
        .map(|n| {
            let t0 = Instant::now();
            let mut best: Option<Network> = None;
            let mut tries = 0;
            let mut rng = Rng::new(0xB4_0808 ^ n as u64);
            'outer: for wmul in [1usize, 4] {
                for _ in 0..seeds {
                    tries += 1;
                    let seed = rng.next_u64();
                    if let Some(net) = beam(n, width * wmul, seed, threads) {
                        let net = prune(n, &net);
                        if best.as_ref().is_none_or(|b| net.len() < b.len()) {
                            best = Some(net);
                        }
                        if best.as_ref().unwrap().len() <= OPTIMAL_SIZE[n] {
                            break 'outer;
                        }
                    }
                }
            }
            let net = best.unwrap_or_default();
            NetResult {
                n,
                size: net.len(),
                depth: depth(n, &net),
                proved: !net.is_empty() && sorts_all(n, &net),
                net,
                tries,
                elapsed: t0.elapsed(),
            }
        })
        .collect()
}

/// Red en texto: capas separadas por `|`.
pub fn show(n: usize, net: &[(u8, u8)]) -> String {
    layers(n, net)
        .iter()
        .map(|l| {
            l.iter()
                .map(|(i, j)| format!("({i},{j})"))
                .collect::<Vec<_>>()
                .join("")
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Línea de `discoveries/algoritmos.log` para una red verificada.
pub fn log_line(date: &str, r: &NetResult) -> String {
    format!(
        "{date}  DEMOSTRADO  red-ordenacion n={}  {} comparadores (optimo conocido {}), profundidad {}  [principio 0-1: {} entradas]  {}",
        r.n,
        r.size,
        OPTIMAL_SIZE[r.n],
        r.depth,
        1u64 << r.n,
        show(r.n, &r.net)
    )
}
