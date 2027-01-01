// SPDX-License-Identifier: GPL-3.0-or-later
//! Fórmulas cerradas para sucesiones generadas por algoritmos (fase 0.5).
//!
//! 1. La biblioteca C ([`crate::ck`]) calcula los términos con su algoritmo.
//! 2. El enumerador (fase 0.3) genera todas las fórmulas hasta un tamaño dado, agrupadas
//!    por traza en n = 0…23. **La fórmula candidata es la clase cuya traza coincide con la
//!    de la sucesión**; como las clases se crean por tamaño creciente, es la más pequeña.
//! 3. La candidata se evalúa de forma exacta contra todos los términos disponibles
//!    (por defecto 120: mucho más allá de los 24 puntos de la huella).
//! 4. Si el algoritmo C **declara** una recurrencia lineal de orden r (es literalmente lo
//!    que hace su código) y la fórmula es C-finita de orden ≤ o, la diferencia cumple una
//!    recurrencia de orden ≤ r + o: coincidir en suficientes términos es una
//!    **demostración** ([`crate::prove`]). Si no, el resultado es una CONJETURA con el
//!    número de términos exactos comprobados.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::bigint::{BigQ, Int};
use crate::ck::Seq;
use crate::enumerate::{self, NP, SizeStats, Tables};
use crate::exact::{self, ExactEnv, Limits};
use crate::expr::Arena;
use crate::mine::parallel;
use crate::modp::{self, P};
use crate::parse::parse;
use crate::prove::{self, MAX_ORDER, Verdict};

/// Términos que se piden a la biblioteca C por defecto.
pub const DEFAULT_TERMS: usize = 120;
/// Términos exactos mínimos para hablar de conjetura.
pub const MIN_CONJECTURE: i64 = 30;

/// Sucesión objetivo con sus términos.
#[derive(Clone, Debug)]
pub struct Target {
    pub seq: Seq,
    pub terms: Vec<Int>,
}

#[derive(Clone, Debug)]
pub enum Outcome {
    /// Hay una fórmula de tamaño ≤ el máximo con la misma traza; `verdict` dice si resiste.
    Found {
        formula: String,
        size: u8,
        verdict: Verdict,
    },
    /// Ninguna fórmula hasta el tamaño máximo tiene esa traza.
    NotFound,
    /// La biblioteca no dio ni los 24 términos de la traza.
    TooFewTerms,
}

#[derive(Clone, Debug)]
pub struct Fit {
    pub target: Target,
    pub outcome: Outcome,
}

pub struct FitReport {
    pub sizes: Vec<SizeStats>,
    pub classes: usize,
    pub stopped: Option<String>,
    pub fits: Vec<Fit>,
    pub enum_time: Duration,
    pub match_time: Duration,
    pub verify_time: Duration,
}

/// Residuos módulo p de a(0), …, a(23) (la traza de la sucesión).
pub fn residues(terms: &[Int]) -> Option<[u64; NP]> {
    if terms.len() < NP {
        return None;
    }
    let mut r = [0u64; NP];
    for (slot, t) in r.iter_mut().zip(terms) {
        let m = t.mag().rem_u64(P);
        *slot = if t.is_neg() { modp::neg(m) } else { m };
    }
    Some(r)
}

/// Comprueba `a(n) = fórmula(n)` con todos los términos y, si se puede, lo demuestra.
pub fn verify_formula(seq: &Seq, terms: &[Int], formula: &str) -> Result<Verdict, String> {
    let mut a = Arena::new();
    let v = a.var_index("n").ok_or("variables")?;
    let e = parse(&mut a, formula)?;
    let mut env = ExactEnv::new(Limits::default());
    let mut checked: i64 = 0;
    for (n, t) in terms.iter().enumerate() {
        env.set(v, BigQ::from_i128(n as i128));
        env.reset_steps();
        let want = BigQ::int(t.clone());
        match exact::eval(&a, e, &mut env) {
            Ok(q) if q == want => checked += 1,
            Ok(q) => {
                return Ok(Verdict::Refuted {
                    n: n as i64,
                    lhs: t.to_string(),
                    rhs: q.to_string(),
                });
            }
            Err(err) if err.is_math() => {
                return Ok(Verdict::Refuted {
                    n: n as i64,
                    lhs: t.to_string(),
                    rhs: format!("indefinido ({err})"),
                });
            }
            Err(_) => break, // recursos agotados: se decide con lo comprobado
        }
    }
    if let (Some((r, s)), Some(o)) = (seq.order, prove::order(&a, e, v)) {
        let order = r + o.r;
        let start = s.max(o.start);
        // dos términos de margen, como en `prove::verify_with`
        let need = start + order as i64 + 2;
        if order <= MAX_ORDER && checked >= need {
            return Ok(Verdict::Proved {
                order,
                start,
                checked,
            });
        }
    }
    Ok(if checked >= MIN_CONJECTURE {
        Verdict::Conjecture {
            checked,
            undefined: 0,
        }
    } else {
        Verdict::Undecided { checked }
    })
}

/// Busca la fórmula más pequeña (tamaño ≤ `max_size`) de cada sucesión y la verifica.
pub fn fit_all(
    targets: Vec<Target>,
    max_size: u8,
    threads: usize,
    mem_limit: usize,
    seed: u64,
    progress: impl FnMut(&SizeStats),
) -> FitReport {
    let t0 = Instant::now();
    let rep = enumerate::run(max_size, threads, mem_limit, seed, progress);
    let enum_time = t0.elapsed();

    // --- búsqueda por traza
    let t1 = Instant::now();
    let mut wanted: HashMap<[u64; NP], Vec<usize>> = HashMap::new();
    for (i, t) in targets.iter().enumerate() {
        if let Some(r) = residues(&t.terms) {
            wanted.entry(r).or_default().push(i);
        }
    }
    let tables = Tables::new();
    let cl = &rep.classes;
    const CHUNK: usize = 1 << 16;
    let chunks = cl.len().div_ceil(CHUNK);
    let found: Vec<Vec<(usize, u32)>> = parallel(chunks, threads, |c| {
        let mut hits = Vec::new();
        let end = ((c + 1) * CHUNK).min(cl.len());
        for id in (c * CHUNK)..end {
            let tr = cl.trace(&tables, id as u32);
            if let Some(ts) = wanted.get(&tr.r) {
                hits.extend(ts.iter().map(|&t| (t, id as u32)));
            }
        }
        hits
    });
    // la clase de menor id es la de menor tamaño (y la primera en orden determinista)
    let mut best: HashMap<usize, u32> = HashMap::new();
    for (t, id) in found.into_iter().flatten() {
        let e = best.entry(t).or_insert(id);
        *e = (*e).min(id);
    }
    let match_time = t1.elapsed();

    // --- verificación exacta
    let t2 = Instant::now();
    let fits = parallel(targets.len(), threads, |i| {
        let target = &targets[i];
        let outcome = if target.terms.len() < NP {
            Outcome::TooFewTerms
        } else if let Some(&id) = best.get(&i) {
            let formula = enumerate::show_class(cl, id);
            let verdict = verify_formula(&target.seq, &target.terms, &formula)
                .unwrap_or(Verdict::Undecided { checked: 0 });
            Outcome::Found {
                formula,
                size: cl.size[id as usize],
                verdict,
            }
        } else {
            Outcome::NotFound
        };
        Fit {
            target: target.clone(),
            outcome,
        }
    });
    let verify_time = t2.elapsed();

    FitReport {
        classes: cl.len(),
        sizes: rep.sizes,
        stopped: rep.stopped,
        fits,
        enum_time,
        match_time,
        verify_time,
    }
}

/// Carga el catálogo C con `count` términos por sucesión.
pub fn load_targets(count: usize) -> Result<Vec<Target>, String> {
    crate::ck::catalog()
        .into_iter()
        .map(|seq| {
            let terms = crate::ck::terms(seq.id, count)?;
            Ok(Target { seq, terms })
        })
        .collect()
}

/// Línea del registro `discoveries/sequences.log`.
pub fn log_line(date: &str, fit: &Fit) -> Option<String> {
    let Outcome::Found {
        formula, verdict, ..
    } = &fit.outcome
    else {
        return None;
    };
    let evidence = match verdict {
        Verdict::Proved {
            order,
            start,
            checked,
        } => format!(
            "C-finito: orden ≤ {order} desde n = {start} (recurrencia declarada por el algoritmo C); {checked} términos exactos"
        ),
        Verdict::Conjecture { checked, .. } => format!("{checked} términos exactos"),
        Verdict::Refuted { n, .. } => format!("falla en n = {n}"),
        Verdict::Undecided { checked } => format!("solo {checked} términos"),
    };
    Some(format!(
        "{date}  {:<10}  sucesion  {}  a(n) = {formula}  [{evidence}]",
        verdict.tag(),
        fit.target.seq.name
    ))
}

/// Resultado de la búsqueda evolutiva (fase 0.9) para una sucesión de la biblioteca C.
pub struct EvoResult {
    pub outcome: crate::gp::Outcome,
    /// Mejor fórmula en notación legible.
    pub shown: String,
    /// Veredicto contra todos los términos (solo si acertó los 24 puntos de la traza).
    pub verdict: Option<Verdict>,
}

/// Evoluciona una fórmula para `seq` (especie hipergeométrica y luego árboles libres) y, si
/// acierta los 24 puntos, la verifica con todos los términos.
pub fn evolve_sequence(
    seq: &Seq,
    terms: &[Int],
    secs: u64,
    seed: u64,
    threads: usize,
) -> Result<EvoResult, String> {
    use crate::gp;
    let target: gp::Target = std::array::from_fn(|i| terms.get(i).and_then(|t| t.to_i128()));
    let prm = gp::Params {
        population: 3000,
        islands: threads,
        time_limit: std::time::Duration::from_secs(secs),
        seed: seed ^ seq.id as u64,
    };
    let outcome = gp::evolve_all(&target, &prm, 0.75);
    let text = gp::to_text(&outcome.best);
    let mut a = Arena::new();
    let shown = parse(&mut a, &text)
        .map(|e| a.show(e))
        .unwrap_or_else(|_| text.clone());
    let verdict = if outcome.solved() {
        Some(verify_formula(seq, terms, &text)?)
    } else {
        None
    };
    Ok(EvoResult {
        outcome,
        shown,
        verdict,
    })
}

/// Línea de `discoveries/evolutionary.log` (si la fórmula resistió la verificación).
pub fn evo_log_line(date: &str, seq: &Seq, r: &EvoResult) -> Option<String> {
    let v = r.verdict.as_ref()?;
    if matches!(v, Verdict::Refuted { .. }) {
        return None;
    }
    // Una conjetura con suma se intenta demostrar por Zeilberger.
    if !matches!(v, Verdict::Proved { .. })
        && let Ok(p) = crate::zeil::prove_sequence(&seq.name, &r.shown)
    {
        return Some(crate::zeil::log_line(date, &seq.name, &r.shown, &p));
    }
    Some(format!(
        "{date}  {:<10}  evolutiva  {}  a(n) = {}  [tamaño {}; {v}]",
        v.tag(),
        seq.name,
        r.shown,
        r.outcome.best.len()
    ))
}
