// SPDX-License-Identifier: GPL-3.0-or-later
//! Comprobación masiva de la fase 0.1 (criterio de salida del roadmap).
//!
//! Para cada expresión aleatoria `e`:
//! 1. **Valor:** `eval(e)` y `eval(canon(e))` coinciden en varios valores de `n`.
//!    Se acepta que `canon` se desborde donde `e` no lo hacía (es un límite de
//!    `i128`, no un error de valor), pero nunca un valor distinto ni un error perdido.
//! 2. **Idempotencia:** `canon(canon(e)) == canon(e)`.
//! 3. **Canonicidad:** `canon(variant(e)) == canon(e)`.
//!
//! La 1 se exige siempre. La 2 y la 3 solo cuando la forma canónica está dentro de
//! rango (todas las constantes caben en `i64`); el resto se cuenta aparte.

use std::time::{Duration, Instant};

use crate::canon::{canon, canon_checked};
use crate::eval::{Env, eval};
use crate::expr::Arena;
use crate::rational::{Error, Q, R};
use crate::testgen::{Rng, random_expr, variant};

const SAMPLE_N: [i128; 8] = [-2, -1, 0, 1, 2, 3, 5, 7];
const EVALS_PER_EXPR: usize = 3;
const ARENA_RESET: u64 = 4_000;
const MAX_EXAMPLES: usize = 5;

#[derive(Default, Debug, Clone)]
pub struct Report {
    pub exprs: u64,
    pub evals: u64,
    pub same_value: u64,
    pub same_error: u64,
    pub overflow_skip: u64,
    pub canon_rescued: u64,
    pub value_fail: u64,
    pub idempotence_fail: u64,
    pub variant_fail: u64,
    /// Expresiones cuya forma canónica salió del rango de `i64` (no se comprueban 2 y 3).
    pub out_of_range: u64,
    pub nodes_in: u64,
    pub nodes_out: u64,
    pub examples: Vec<String>,
    pub elapsed: Duration,
}

impl Report {
    pub fn failures(&self) -> u64 {
        self.value_fail + self.idempotence_fail + self.variant_fail
    }
    fn merge(&mut self, o: Report) {
        self.exprs += o.exprs;
        self.evals += o.evals;
        self.same_value += o.same_value;
        self.same_error += o.same_error;
        self.overflow_skip += o.overflow_skip;
        self.canon_rescued += o.canon_rescued;
        self.value_fail += o.value_fail;
        self.idempotence_fail += o.idempotence_fail;
        self.variant_fail += o.variant_fail;
        self.out_of_range += o.out_of_range;
        self.nodes_in += o.nodes_in;
        self.nodes_out += o.nodes_out;
        for e in o.examples {
            if self.examples.len() < MAX_EXAMPLES {
                self.examples.push(e);
            }
        }
    }
}

enum Verdict {
    SameValue,
    SameError,
    OverflowSkip,
    Rescued,
    Fail,
}

fn compare(orig: R<Q>, can: R<Q>) -> Verdict {
    match (orig, can) {
        (Ok(x), Ok(y)) if x == y => Verdict::SameValue,
        (Ok(_), Ok(_)) => Verdict::Fail,
        (Ok(_), Err(Error::Overflow)) => Verdict::OverflowSkip,
        (Ok(_), Err(_)) => Verdict::Fail,
        (Err(e), Err(f)) if e.is_math() && f.is_math() => Verdict::SameError,
        (Err(e), Err(Error::Overflow)) if e.is_math() => Verdict::OverflowSkip,
        (Err(e), Ok(_)) if e.is_math() => Verdict::Fail,
        (Err(_), Ok(_)) => Verdict::Rescued,
        (Err(_), Err(_)) => Verdict::OverflowSkip,
    }
}

fn worker(count: u64, seed: u64) -> Report {
    let mut rng = Rng::new(seed);
    let mut rep = Report::default();
    let mut a = Arena::new();
    let mut n = 0u8;
    let mut env = Env::new();
    for i in 0..count {
        if i % ARENA_RESET == 0 {
            a = Arena::new();
            n = a.var_index("n").unwrap();
        }
        let e = random_expr(&mut a, &mut rng, n, 5);
        let ce = canon_checked(&mut a, e);
        let c = ce.id;
        rep.exprs += 1;
        rep.nodes_in += a.size(e) as u64;
        rep.nodes_out += a.size(c) as u64;

        let fail = |rep: &mut Report, what: &str, a: &Arena| {
            if rep.examples.len() < MAX_EXAMPLES {
                rep.examples.push(format!(
                    "{what}\n    e     = {}\n    canon = {}",
                    a.show(e),
                    a.show(c)
                ));
            }
        };

        let v = variant(&mut a, &mut rng, e);
        let cv = canon_checked(&mut a, v);
        if !ce.in_range || !cv.in_range {
            rep.out_of_range += 1;
        } else {
            if canon(&mut a, c) != c {
                rep.idempotence_fail += 1;
                fail(&mut rep, "no idempotente", &a);
            }
            if cv.id != c {
                rep.variant_fail += 1;
                let msg = format!("variante con otra forma canónica: {}", a.show(cv.id));
                fail(&mut rep, &msg, &a);
            }
        }
        for _ in 0..EVALS_PER_EXPR {
            let nv = SAMPLE_N[rng.below(SAMPLE_N.len() as u64) as usize];
            env.set(n, Q::int(nv));
            env.reset_budget();
            let r1 = eval(&a, e, &mut env);
            env.reset_budget();
            let r2 = eval(&a, c, &mut env);
            rep.evals += 1;
            match compare(r1, r2) {
                Verdict::SameValue => rep.same_value += 1,
                Verdict::SameError => rep.same_error += 1,
                Verdict::OverflowSkip => rep.overflow_skip += 1,
                Verdict::Rescued => rep.canon_rescued += 1,
                Verdict::Fail => {
                    rep.value_fail += 1;
                    let msg = format!("valor distinto en n = {nv}: {r1:?} frente a {r2:?}");
                    fail(&mut rep, &msg, &a);
                }
            }
        }
    }
    rep
}

/// Ejecuta la comprobación con `threads` hilos.
pub fn run(count: u64, seed: u64, threads: usize) -> Report {
    let t0 = Instant::now();
    let threads = threads.max(1) as u64;
    let mut total = Report::default();
    let parts: Vec<Report> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                let c = count / threads + u64::from(t < count % threads);
                let sd = seed.wrapping_add(t.wrapping_mul(0x9E37_79B9_7F4A_7C15));
                s.spawn(move || worker(c, sd))
            })
            .collect();
        hs.into_iter()
            .map(|h| h.join().expect("un hilo de prueba falló"))
            .collect()
    });
    for p in parts {
        total.merge(p);
    }
    total.elapsed = t0.elapsed();
    total
}
