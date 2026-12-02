// SPDX-License-Identifier: GPL-3.0-or-later
//! Minería de identidades (fase 0.4).
//!
//! 1. El enumerador registra cada **igualdad** candidata ≡ clase (misma traza en n = 0…23).
//! 2. Un **embudo de filtros** descarta las triviales:
//!    - *débiles*: definidas en menos de 20 puntos, o constantes;
//!    - *álgebra*: ambos lados usan solo `+ − × ÷ ^` (álgebra escolar);
//!    - *plegado de constantes*: contienen una subexpresión constante pequeña
//!      (`fib(3)`, `3! − 5`…): la misma identidad existe ya con la constante escrita;
//!    - *ley genérica*: siguen siendo ciertas al sustituir una subexpresión por valores
//!      **aleatorios** (`C(fib(n), 1) ≡ fib(n)` vale para cualquier cosa en lugar de `fib(n)`,
//!      así que es un caso particular de una ley más simple).
//! 3. Las supervivientes se **verifican con aritmética exacta** ([`crate::prove`]):
//!    DEMOSTRADO, CONJETURA o DESCARTADO.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use crate::enumerate::{self, Classes, NP, Op, Tables, Trace, ungen};
use crate::expr::Arena;
use crate::fingerprint::{Point, Space};
use crate::modp::P;
use crate::parse::parse;
use crate::prove::{self, Verdict};
use crate::rng::Rng;

#[derive(Clone, Debug)]
pub struct Identity {
    pub lhs: String,
    pub rhs: String,
    /// Tamaño de la candidata + tamaño del representante.
    pub size: u32,
    pub verdict: Verdict,
    /// Traza común (residuos; `P` = indefinido).
    pub trace: [u64; NP],
}

#[derive(Clone, Debug, Default)]
pub struct Funnel {
    pub pairs: u64,
    pub weak: u64,
    pub algebraic: u64,
    pub const_fold: u64,
    pub generic: u64,
    pub survivors: u64,
    /// Una por función: la fórmula alternativa más pequeña de cada clase.
    pub distinct: u64,
    /// Verificadas (las `distinct` más pequeñas, hasta el tope pedido).
    pub verified: u64,
}

/// Valores exactos comprobados para una conjetura durante la minería.
pub const MINING_CONJECTURE_TERMS: i64 = 40;

#[derive(Clone, Debug)]
pub struct Control {
    pub name: &'static str,
    pub lhs: &'static str,
    pub rhs: &'static str,
    pub verdict: Verdict,
    /// Identidad minada con la misma función, si la hay.
    pub rediscovered: Option<String>,
}

pub struct MineReport {
    pub enumeration: enumerate::Report,
    pub funnel: Funnel,
    pub identities: Vec<Identity>,
    pub controls: Vec<Control>,
    pub filter_time: Duration,
    pub verify_time: Duration,
}

/// Identidades de control del roadmap (y alguna más).
pub const CONTROLS: [(&str, &str, &str); 7] = [
    ("Σk = n(n+1)/2", "sum(k, 0, n, k)", "n*(n+1)/2"),
    (
        "Σk² = n(n+1)(2n+1)/6",
        "sum(k, 0, n, k^2)",
        "n*(n+1)*(2*n+1)/6",
    ),
    (
        "Nicómaco: Σk³ = (Σk)²",
        "sum(k, 0, n, k^3)",
        "sum(k, 0, n, k)^2",
    ),
    (
        "Σfib(k) = fib(n+2) − 1",
        "sum(k, 0, n, fib(k))",
        "fib(n+2) - 1",
    ),
    ("Cassini", "fib(n+1)*fib(n-1) - fib(n)^2", "(-1)^n"),
    ("Σ C(n,k) = 2ⁿ", "sum(k, 0, n, C(n, k))", "2^n"),
    (
        "Σ C(n,k)² = C(2n, n)",
        "sum(k, 0, n, C(n, k)^2)",
        "C(2*n, n)",
    ),
];

// ---- metadatos por clase ---------------------------------------------------------------

struct Meta {
    /// Solo `+ − × ÷ ^`, `n` y constantes (una constante cualquiera, como `3!`, cuenta como átomo).
    algebraic: Vec<bool>,
    /// Constante pequeña (−3…3) construida con operaciones (no hoja ni −hoja).
    small_const: Vec<bool>,
    /// Constante cualquiera (definida en todo punto, mismo valor).
    constant: Vec<bool>,
    /// No constante, pero constante en la cola (n = 12…23): soporte finito o escalón.
    eventually_const: Vec<bool>,
}

/// Puntos de la «cola» para detectar funciones finalmente constantes.
const TAIL: usize = 12;

fn eventually_constant(r: &[u64; NP]) -> bool {
    let tail = &r[TAIL..];
    tail.iter().all(|&x| x == tail[0])
}

fn is_leaf(op: Op) -> bool {
    (op as u8) < Op::Neg as u8
}

fn meta(cl: &Classes, t: &Tables) -> Meta {
    let n = cl.len();
    let mut algebraic = vec![false; n];
    let mut small_const = vec![false; n];
    let mut constant = vec![false; n];
    let mut eventually_const = vec![false; n];
    for id in 0..n {
        let (op, a, b) = (cl.op[id], cl.a[id] as usize, cl.b[id] as usize);
        if !is_leaf(op) {
            let tr = cl.trace(t, id as u32);
            let r0 = tr.r[0];
            constant[id] = r0 != P && tr.r.iter().all(|&r| r == r0);
            eventually_const[id] = !constant[id] && eventually_constant(&tr.r);
            let x0 = tr.x[0];
            small_const[id] = constant[id]
                && !(op == Op::Neg && is_leaf(cl.op[a]))
                && tr.x.iter().all(|&x| x == x0)
                && (-3..=3).contains(&x0);
        }
        algebraic[id] = constant[id]
            || match op {
                Op::N | Op::C1 | Op::C2 | Op::C3 => true,
                Op::Neg => algebraic[a],
                Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Pow => algebraic[a] && algebraic[b],
                _ => false,
            };
    }
    Meta {
        algebraic,
        small_const,
        constant,
        eventually_const,
    }
}

/// Clases no-hoja alcanzables desde `id` (incluida).
fn reach(cl: &Classes, id: u32, out: &mut Vec<u32>) {
    let op = cl.op[id as usize];
    if is_leaf(op) || out.contains(&id) {
        return;
    }
    out.push(id);
    reach(cl, cl.a[id as usize], out);
    if (op as u8) >= Op::Add as u8 {
        reach(cl, cl.b[id as usize], out);
    }
}

/// Qué se sustituye por valores aleatorios en la prueba de ley genérica.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sub {
    /// Una subexpresión (clase) concreta, en todas sus apariciones.
    Class(u32),
    /// La variable dentro de los cuerpos de las sumatorias (el índice k), es decir,
    /// el cuerpo pasa a ser una función arbitraria g(k). La `n` de fuera no se toca.
    BodyVar,
}

fn has_sum(cl: &Classes, id: u32) -> bool {
    let mut r = Vec::new();
    reach(cl, id, &mut r);
    r.iter()
        .any(|&c| matches!(cl.op[c as usize], Op::Sum0 | Op::Sum1))
}

/// Traza de `id` con la sustitución `sub` (`rnd` como valores). `in_body`: dentro de una
/// sumatoria. `None` si algún punto es desconocido.
fn eval_sub(
    cl: &Classes,
    t: &Tables,
    id: u32,
    sub: Sub,
    rnd: &Trace,
    in_body: bool,
) -> Option<Trace> {
    let op = cl.op[id as usize];
    match sub {
        Sub::Class(s) => {
            if id == s {
                return Some(*rnd);
            }
            let mut seen = Vec::new();
            reach(cl, id, &mut seen);
            if is_leaf(op) || !seen.contains(&s) {
                return Some(cl.trace(t, id));
            }
        }
        Sub::BodyVar => {
            if op == Op::N && in_body {
                return Some(*rnd);
            }
            if is_leaf(op) || (!in_body && !has_sum(cl, id)) {
                return Some(cl.trace(t, id));
            }
        }
    }
    let body = in_body || matches!(op, Op::Sum0 | Op::Sum1);
    let ta = eval_sub(cl, t, cl.a[id as usize], sub, rnd, body)?;
    let tb = if (op as u8) >= Op::Add as u8 {
        eval_sub(cl, t, cl.b[id as usize], sub, rnd, in_body)?
    } else {
        Trace::ZERO
    };
    compose(t, op, &ta, &tb)
}

fn compose(t: &Tables, op: Op, a: &Trace, b: &Trace) -> Option<Trace> {
    let mut out = Trace::ZERO;
    match t.compose(op, a, b, &mut out) {
        enumerate::Status::Unknown => None,
        _ => Some(out),
    }
}

/// Traza de la candidata `g` (op aplicado a dos clases) con una sustitución opcional.
fn eval_candidate(cl: &Classes, t: &Tables, g: u64, sub: Option<(Sub, &Trace)>) -> Option<Trace> {
    let (op, a, b) = ungen(g);
    let sum = matches!(op, Op::Sum0 | Op::Sum1);
    let child = |id, in_body| match sub {
        Some((s, rnd)) => eval_sub(cl, t, id, s, rnd, in_body),
        None => Some(cl.trace(t, id)),
    };
    let ta = if is_leaf(op) {
        Trace::ZERO
    } else {
        child(a, sum)?
    };
    let tb = if (op as u8) >= Op::Add as u8 {
        child(b, false)?
    } else {
        Trace::ZERO
    };
    compose(t, op, &ta, &tb)
}

/// ¿Sigue valiendo la igualdad al sustituir `sub` por valores aleatorios (dos intentos)?
fn holds_generically(
    cl: &Classes,
    t: &Tables,
    g: u64,
    class: u32,
    sub: Sub,
    rng: &mut Rng,
) -> bool {
    for _ in 0..2 {
        let mut rnd = Trace::ZERO;
        for i in 0..NP {
            let v = 1 + rng.below(9) as i32; // 1..9: sin ceros que oculten términos
            rnd.r[i] = v as u64;
            rnd.x[i] = v;
        }
        if sub == Sub::BodyVar {
            // g(0) = 0, como el índice k: así Σ_{k=1} g = Σ_{k=0} g (cambio del índice inicial)
            // se reconoce como ley general de las sumatorias y no como hallazgo.
            rnd.r[0] = 0;
            rnd.x[0] = 0;
        }
        let (Some(l), Some(r)) = (
            eval_candidate(cl, t, g, Some((sub, &rnd))),
            eval_sub(cl, t, class, sub, &rnd, false),
        ) else {
            return false;
        };
        let mut comparable = 0;
        for i in 0..NP {
            if l.r[i] != P && r.r[i] != P {
                if l.r[i] != r.r[i] {
                    return false;
                }
                comparable += 1;
            }
        }
        if comparable < 12 {
            return false;
        }
    }
    true
}

enum Fate {
    Weak,
    Algebraic,
    ConstFold,
    Generic,
    Keep(Box<Trace>),
}

fn judge(cl: &Classes, t: &Tables, m: &Meta, g: u64, class: u32) -> Fate {
    let Some(tr) = eval_candidate(cl, t, g, None) else {
        return Fate::Weak;
    };
    if !enumerate::worth_mining(&tr) || eventually_constant(&tr.r) {
        return Fate::Weak;
    }
    let (op, a, b) = ungen(g);
    let binary = (op as u8) >= Op::Add as u8;
    let alg_l = match op {
        Op::Neg => m.algebraic[a as usize],
        Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Pow => {
            m.algebraic[a as usize] && m.algebraic[b as usize]
        }
        _ => is_leaf(op),
    };
    if alg_l && m.algebraic[class as usize] {
        return Fate::Algebraic;
    }
    let mut subs = Vec::new();
    if !is_leaf(op) {
        reach(cl, a, &mut subs);
        if binary {
            reach(cl, b, &mut subs);
        }
    }
    reach(cl, class, &mut subs);
    if subs.iter().any(|&s| m.small_const[s as usize]) {
        return Fate::ConstFold;
    }
    // Una subfórmula con soporte finito (C(3, n), Σ C(1, k)…) hace que la identidad
    // dependa de unos pocos valores: coincidencia, no ley.
    if subs.iter().any(|&s| m.eventually_const[s as usize]) {
        return Fate::Weak;
    }
    // Σ de una constante: caso de Σc = c·(n+1).
    let sums_in_l = matches!(op, Op::Sum0 | Op::Sum1);
    let const_body =
        |c: u32| is_leaf(cl.op[c as usize]) && cl.op[c as usize] != Op::N || m.constant[c as usize];
    if (sums_in_l && const_body(a))
        || subs.iter().any(|&s| {
            matches!(cl.op[s as usize], Op::Sum0 | Op::Sum1) && const_body(cl.a[s as usize])
        })
    {
        return Fate::ConstFold;
    }
    let mut rng = Rng::new(g ^ ((class as u64) << 32));
    let any_sum = sums_in_l
        || subs
            .iter()
            .any(|&s| matches!(cl.op[s as usize], Op::Sum0 | Op::Sum1));
    if any_sum && holds_generically(cl, t, g, class, Sub::BodyVar, &mut rng) {
        return Fate::Generic;
    }
    if subs
        .iter()
        .any(|&s| holds_generically(cl, t, g, class, Sub::Class(s), &mut rng))
    {
        return Fate::Generic;
    }
    Fate::Keep(Box::new(tr))
}

// ---- verificación -----------------------------------------------------------------------

/// Verifica `lhs = rhs` (texto) para n ≥ 0.
pub fn verify_text(lhs: &str, rhs: &str) -> Result<Verdict, String> {
    let mut a = Arena::new();
    let n = a.var_index("n").ok_or("variables")?;
    let (l, r) = (parse(&mut a, lhs)?, parse(&mut a, rhs)?);
    Ok(prove::verify(&a, l, r, n))
}

fn control_trace(src: &str) -> Option<[u64; NP]> {
    let mut a = Arena::new();
    let n = a.var_index("n")?;
    let e = parse(&mut a, src).ok()?;
    let sp = Space::new(n, 1);
    let mut out = [0u64; NP];
    for (i, p) in crate::fingerprint::trace(&a, e, &sp)
        .into_iter()
        .enumerate()
    {
        out[i] = match p {
            Point::Val(r) => r,
            Point::Undef => P,
            Point::Unknown => return None,
        };
    }
    Some(out)
}

pub(crate) fn parallel<T: Send>(n: usize, threads: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<(usize, T)>> = Mutex::new(Vec::with_capacity(n));
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| {
                let mut local = Vec::new();
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    local.push((i, f(i)));
                }
                out.lock().unwrap().extend(local);
            });
        }
    });
    let mut v = out.into_inner().unwrap();
    v.sort_by_key(|e| e.0);
    v.into_iter().map(|e| e.1).collect()
}

/// Minería completa hasta `max_size`; se verifican como mucho `max_verify` identidades
/// (las más pequeñas).
pub fn mine(
    max_size: u8,
    threads: usize,
    mem_limit: usize,
    seed: u64,
    max_verify: usize,
    progress: impl FnMut(&enumerate::SizeStats),
) -> MineReport {
    let rep = enumerate::run_opts(max_size, threads, mem_limit, seed, true, progress);
    let t = Tables::new();
    let cl = &rep.classes;

    // --- embudo
    let t0 = Instant::now();
    let m = meta(cl, &t);
    let fates = parallel(rep.pairs.len(), threads, |i| {
        let (g, class) = rep.pairs[i];
        judge(cl, &t, &m, g, class)
    });
    let mut funnel = Funnel {
        pairs: rep.pairs.len() as u64,
        ..Default::default()
    };
    let mut kept: Vec<(u64, u32, Trace)> = Vec::new();
    for (i, f) in fates.into_iter().enumerate() {
        match f {
            Fate::Weak => funnel.weak += 1,
            Fate::Algebraic => funnel.algebraic += 1,
            Fate::ConstFold => funnel.const_fold += 1,
            Fate::Generic => funnel.generic += 1,
            Fate::Keep(tr) => kept.push((rep.pairs[i].0, rep.pairs[i].1, *tr)),
        }
    }
    funnel.survivors = kept.len() as u64;

    // --- una identidad por función: la candidata más pequeña de cada clase
    let cand_size = |g: u64| -> u32 {
        let (op, a, b) = ungen(g);
        1 + if is_leaf(op) {
            0
        } else {
            cl.size[a as usize] as u32
        } + if (op as u8) >= Op::Add as u8 {
            cl.size[b as usize] as u32
        } else {
            0
        }
    };
    let mut best: HashMap<u32, (u32, u64, Trace)> = HashMap::new();
    for (g, class, tr) in kept {
        let key = (cand_size(g), g);
        match best.get(&class) {
            Some(&(s, bg, _)) if (s, bg) <= key => {}
            _ => {
                best.insert(class, (key.0, g, tr));
            }
        }
    }
    let mut chosen: Vec<(u32, u64, u32, Trace)> = best
        .into_iter()
        .map(|(class, (s, g, tr))| (s + cl.size[class as usize] as u32, g, class, tr))
        .collect();
    chosen.sort_by_key(|c| (c.0, c.1));
    funnel.distinct = chosen.len() as u64;
    chosen.truncate(max_verify);
    funnel.verified = chosen.len() as u64;
    let filter_time = t0.elapsed();

    // --- verificación exacta
    let t1 = Instant::now();
    let lim = crate::exact::Limits {
        max_steps: 300_000,
        ..Default::default()
    };
    let mut identities: Vec<Identity> = parallel(chosen.len(), threads, |i| {
        let (size, g, class, tr) = &chosen[i];
        let (lhs, rhs) = (
            enumerate::show_gen(cl, *g),
            enumerate::show_class(cl, *class),
        );
        let mut a = Arena::new();
        let n = a.var_index("n").expect("una variable");
        let verdict = match (parse(&mut a, &lhs), parse(&mut a, &rhs)) {
            (Ok(l), Ok(r)) => prove::verify_with(&a, l, r, n, lim, MINING_CONJECTURE_TERMS),
            _ => Verdict::Undecided { checked: 0 },
        };
        Identity {
            lhs,
            rhs,
            size: *size,
            verdict,
            trace: tr.r,
        }
    });
    let rank = |v: &Verdict| match v {
        Verdict::Proved { .. } => 0,
        Verdict::Conjecture { .. } => 1,
        Verdict::Undecided { .. } => 2,
        Verdict::Refuted { .. } => 3,
    };
    identities.sort_by(|x, y| {
        rank(&x.verdict)
            .cmp(&rank(&y.verdict))
            .then(x.size.cmp(&y.size))
            .then_with(|| x.lhs.cmp(&y.lhs))
    });
    let verify_time = t1.elapsed();

    // --- identidades de control
    let mut by_trace: HashMap<[u64; NP], usize> = HashMap::new();
    for (i, id) in identities.iter().enumerate() {
        if !matches!(id.verdict, Verdict::Refuted { .. }) {
            by_trace.entry(id.trace).or_insert(i);
        }
    }
    let controls = CONTROLS
        .iter()
        .map(|&(name, lhs, rhs)| {
            let verdict = verify_text(lhs, rhs).unwrap_or(Verdict::Undecided { checked: 0 });
            let rediscovered = control_trace(lhs)
                .and_then(|tr| by_trace.get(&tr))
                .map(|&i| format!("{}  =  {}", identities[i].lhs, identities[i].rhs));
            Control {
                name,
                lhs,
                rhs,
                verdict,
                rediscovered,
            }
        })
        .collect();

    MineReport {
        enumeration: rep,
        funnel,
        identities,
        controls,
        filter_time,
        verify_time,
    }
}

/// Fecha UTC actual `AAAA-MM-DDThh:mm:ssZ`, sin dependencias (algoritmo civil de H. Hinnant).
pub fn utc_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs()) as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(mo <= 2);
    format!(
        "{y:04}-{mo:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

/// Línea del registro de descubrimientos.
pub fn log_line(date: &str, id: &Identity) -> String {
    let evidence = match &id.verdict {
        Verdict::Proved {
            order,
            start,
            checked,
        } => format!("método=C-finita orden≤{order} desde={start} términos={checked}"),
        Verdict::Conjecture { checked, undefined } => {
            format!("valores_exactos=0..{} indefinidos={undefined}", checked - 1)
        }
        Verdict::Refuted { n, .. } => format!("contraejemplo n={n}"),
        Verdict::Undecided { checked } => format!("evaluados={checked}"),
    };
    format!(
        "{date}  {:<10}  identidad  {} = {}  {evidence}",
        id.verdict.tag(),
        id.lhs,
        id.rhs
    )
}
