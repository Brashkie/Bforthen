// SPDX-License-Identifier: GPL-3.0-or-later
//! Ejecución autónoma continua (fase 1.0).
//!
//! Encadena por ciclos todos los motores del proyecto hasta agotar el tiempo pedido:
//!
//! | Ciclo | Tareas |
//! |---|---|
//! | 0 | integridad (ASM contra SPARK), minería de identidades, fórmulas para la biblioteca C |
//! | 0…3 | fracciones continuas con coeficientes hasta k = 5, 6, 7, 8 |
//! | todos | un tamaño de matrices (récords), un n de redes de ordenación (haz creciente) y una sucesión sin fórmula (evolutiva) |
//! | final | integridad e informe |
//!
//! Todo queda en `discoveries/`: cada hallazgo en su registro (solo se añade, sin duplicados),
//! cada tarea en `autonomous.log` (inicio, fin, parámetros, semilla, duración, resultado y
//! huella del ejecutable), el estado para reanudar en `autonomous.state` y un informe legible
//! en `autonomous-report.md`, regenerado tras cada tarea.

use std::collections::BTreeMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::registry::{self, utc_now};
use crate::{cf, ck, fit, mine, sortnet, spark, tensor};

/// Formas de matrices que se recorren buscando récords (la de 2×2 se omite: es trivial).
/// Las cinco últimas (rectangulares hasta 5) nunca se habían buscado: parten de la restricción
/// de los récords de 4×5×5 y 5×5×5, y es donde un récord nuevo es más probable.
pub const SHAPES: [(usize, usize, usize); 18] = [
    (2, 2, 3),
    (2, 3, 3),
    (2, 2, 4),
    (3, 3, 3),
    (2, 3, 4),
    (2, 4, 4),
    (3, 3, 4),
    (3, 4, 4),
    (4, 4, 4),
    (3, 3, 5),
    (4, 4, 5),
    (4, 5, 5),
    (5, 5, 5),
    (2, 3, 5),
    (2, 4, 5),
    (2, 5, 5),
    (3, 4, 5),
    (3, 5, 5),
];

const EVENTS: &str = "autonomous.log";
const STATE: &str = "autonomous.state";
const REPORT: &str = "autonomous-report.md";

#[derive(Clone, Debug)]
pub struct Config {
    pub hours: f64,
    pub threads: usize,
    pub mem_mb: usize,
    pub seed: u64,
    /// Límite por tarea (matrices y evolutiva).
    pub task_secs: u64,
    /// Horas de esta sesión (si es menos que lo que falta, la ejecución queda en pausa).
    pub session_hours: Option<f64>,
}

/// Estado persistente (para reanudar tras una interrupción).
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub start: String,
    /// Fin de la sesión en curso (calculado al empezar o reanudar; no se usa entre sesiones).
    pub end_unix: u64,
    /// Segundos de trabajo acumulados en todas las sesiones.
    pub done_secs: u64,
    pub cycle: u64,
    pub seed: u64,
    pub hours: f64,
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl State {
    fn to_text(&self) -> String {
        format!(
            "inicio={}\nfin_unix={}\nhecho_s={}\nciclo={}\nsemilla={}\nhoras={}\n",
            self.start, self.end_unix, self.done_secs, self.cycle, self.seed, self.hours
        )
    }
    pub fn parse(text: &str) -> Option<State> {
        let mut m = BTreeMap::new();
        for l in text.lines() {
            if let Some((k, v)) = l.split_once('=') {
                m.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
        Some(State {
            start: m.get("inicio")?.clone(),
            end_unix: m.get("fin_unix")?.parse().ok()?,
            done_secs: m.get("hecho_s").and_then(|x| x.parse().ok()).unwrap_or(0),
            cycle: m.get("ciclo")?.parse().ok()?,
            seed: m.get("semilla")?.parse().ok()?,
            hours: m.get("horas")?.parse().ok()?,
        })
    }
    fn save(&self) -> Result<(), String> {
        if let Some(d) = registry::discoveries_dir() {
            std::fs::write(d.join(STATE), self.to_text()).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    pub fn load() -> Option<State> {
        let d = registry::discoveries_dir()?;
        State::parse(&std::fs::read_to_string(d.join(STATE)).ok()?)
    }
    /// Segundos que faltan para completar las horas pedidas (todas las sesiones).
    pub fn total_left(&self) -> u64 {
        ((self.hours * 3600.0) as u64).saturating_sub(self.done_secs)
    }
    fn remaining(&self) -> Duration {
        Duration::from_secs(self.end_unix.saturating_sub(now_unix()))
    }
}

/// Resultado de una tarea.
struct TaskResult {
    summary: String,
    /// (registro, línea) de cada hallazgo nuevo.
    added: Vec<(String, String)>,
}

#[derive(Default)]
struct TaskStats {
    runs: u64,
    secs: f64,
    added: usize,
    errors: u64,
}

/// Ejecución en curso.
pub struct Run {
    cfg: Config,
    state: State,
    fingerprint: String,
    stats: BTreeMap<String, TaskStats>,
    new_findings: Vec<(String, String)>,
    integrity: Vec<String>,
    unsolved: Vec<String>,
    t0: Instant,
    /// Segundos trabajados antes de esta sesión.
    base_done: u64,
}

/// Mejor resultado registrado: productos por forma de matrices.
pub fn matrix_records() -> BTreeMap<(usize, usize, usize), usize> {
    matrix_records_detail()
        .into_iter()
        .map(|(k, (r, _))| (k, r))
        .collect()
}

/// Como [`matrix_records`], y además si el mejor rango tiene alguna versión con coeficientes
/// enteros (`false` si todas las registradas son racionales).
pub fn matrix_records_detail() -> BTreeMap<(usize, usize, usize), (usize, bool)> {
    let mut m: BTreeMap<(usize, usize, usize), (usize, bool)> = BTreeMap::new();
    for l in registry::read_lines("algorithms.log") {
        let integer = !l.contains("rational coefficients");
        let f = registry::fields(&l);
        let (Some(kind), Some(prods)) = (f.get(2), f.get(3)) else {
            continue;
        };
        let Some(shape) = kind.strip_prefix("matrices ") else {
            continue;
        };
        let d: Vec<usize> = shape.split('x').filter_map(|x| x.parse().ok()).collect();
        let r: Option<usize> = prods.split_whitespace().next().and_then(|x| x.parse().ok());
        if let ([a, b, c], Some(r)) = (d.as_slice(), r) {
            let e = m.entry((*a, *b, *c)).or_insert((usize::MAX, false));
            if r < e.0 {
                *e = (r, integer);
            } else if r == e.0 {
                e.1 |= integer;
            }
        }
    }
    m
}

/// Registro de los algoritmos demostrados con menos productos que el mejor conocido de la tabla
/// [`tensor::best_known`]. Una entrada aquí **no** es un récord confirmado: hay que contrastarla a
/// mano con el catálogo público (la tabla puede estar desfasada) antes de anunciarla.
pub const POSSIBLE_RECORDS: &str = "possible-records.log";

/// Línea para [`POSSIBLE_RECORDS`] si `rank` baja del mejor conocido de n×m·m×p.
pub fn possible_record(now: &str, n: usize, m: usize, p: usize, rank: usize) -> Option<String> {
    let known = tensor::best_known(n, m, p)?;
    (rank < known).then(|| {
        format!(
            "{now}  POSSIBLE RECORD  matrices {n}x{m}x{p}  {rank} products (best known {known})  [algorithm in algorithms.log; check it against Sedoglavic's catalog, fmm.univ-lille.fr, before announcing it]"
        )
    })
}

/// El último algoritmo racional registrado con el mejor rango de la forma, y su texto leído.
fn last_rational_record(n: usize, m: usize, p: usize) -> Option<crate::lift::QScheme> {
    let rank = *matrix_records().get(&(n, m, p))?;
    let key = format!("matrices {n}x{m}x{p}  {rank} products");
    registry::read_lines("algorithms.log")
        .into_iter()
        .rev()
        .filter(|l| l.contains(&key) && l.contains("rational coefficients"))
        .filter_map(|l| crate::lift::parse_show(n, m, p, l.rsplit_once("]  ")?.1))
        .find(crate::lift::QScheme::is_correct)
}

/// El récord con coeficientes enteros de una forma (el más reciente con el mejor rango entero),
/// leído del registro y comprobado.
pub fn integer_record(n: usize, m: usize, p: usize) -> Option<tensor::Scheme> {
    let key = format!("matrices {n}x{m}x{p}  ");
    registry::read_lines("algorithms.log")
        .into_iter()
        .filter(|l| l.contains(&key) && !l.contains("rational coefficients"))
        .filter_map(|l| crate::lift::parse_show(n, m, p, l.rsplit_once("]  ")?.1)?.to_scheme())
        .filter(tensor::Scheme::is_correct)
        .min_by_key(tensor::Scheme::rank)
}

/// Registro de **variantes**: algoritmos distintos con el mismo número de productos que el récord
/// de su forma (p. ej. cada búsqueda simétrica de 5×5×5 con otra semilla da un 93 distinto). No
/// son hallazgos; sirven como puntos de partida distintos para la restricción.
pub const VARIANTS: &str = "variants.log";

/// Texto que identifica un algoritmo (sus productos, ya normalizado).
fn scheme_text(s: &tensor::Scheme) -> String {
    s.show().join("; ")
}

/// Los algoritmos enteros correctos de n×m×p con el menor número de productos registrado, del
/// registro de récords y del de variantes, sin repetidos.
pub fn integer_schemes(n: usize, m: usize, p: usize) -> Vec<tensor::Scheme> {
    let key = format!("matrices {n}x{m}x{p}  ");
    let mut seen = std::collections::HashSet::new();
    let mut v: Vec<tensor::Scheme> = ["algorithms.log", VARIANTS]
        .into_iter()
        .flat_map(registry::read_lines)
        .filter(|l| l.contains(&key) && !l.contains("rational coefficients"))
        .filter_map(|l| crate::lift::parse_show(n, m, p, l.rsplit_once("]  ")?.1)?.to_scheme())
        .filter(tensor::Scheme::is_correct)
        .filter(|s| seen.insert(scheme_text(s)))
        .collect();
    let best = v.iter().map(tensor::Scheme::rank).min().unwrap_or(0);
    v.retain(|s| s.rank() == best);
    v
}

/// Guarda `s` en [`VARIANTS`] si tiene los mismos productos que el récord de su forma y no está
/// ya registrado (ni como récord ni como variante). Devuelve si se guardó.
pub fn save_variant(s: &tensor::Scheme) -> Result<bool, String> {
    let (n, m, p) = (s.n, s.m, s.p);
    if matrix_records().get(&(n, m, p)) != Some(&s.rank()) || !s.is_correct() {
        return Ok(false);
    }
    let mut z = s.clone();
    z.normalize();
    let text = scheme_text(&z);
    if integer_schemes(n, m, p)
        .iter()
        .any(|x| scheme_text(x) == text)
    {
        return Ok(false);
    }
    registry::append_raw(VARIANTS, &tensor::log_line(&utc_now(), &z))?;
    Ok(true)
}

/// Puntos de partida para n×m×p obtenidos **restringiendo** cada algoritmo entero (récord o
/// variante) de cada forma mayor registrada, sin repetidos, de menos a más productos.
pub fn restricted_seeds(n: usize, m: usize, p: usize) -> Vec<tensor::Scheme> {
    let mut seen = std::collections::HashSet::new();
    let mut v: Vec<tensor::Scheme> = matrix_records_detail()
        .into_iter()
        .filter(|&((a, b, c), (_, integer))| {
            integer && a >= n && b >= m && c >= p && (a, b, c) != (n, m, p)
        })
        .flat_map(|((a, b, c), _)| integer_schemes(a, b, c))
        .filter_map(|big| tensor::restrict_best(&big, n, m, p))
        .filter(|s| seen.insert(scheme_text(s)))
        .collect();
    v.sort_by_key(tensor::Scheme::rank);
    v
}

/// El mejor punto de partida obtenido por restricción (el de menos productos), o `None`.
pub fn restricted_seed(n: usize, m: usize, p: usize) -> Option<tensor::Scheme> {
    restricted_seeds(n, m, p).into_iter().next()
}

/// Simplifica el récord racional de una forma: lo reduce módulo 2 y lo vuelve a levantar
/// buscando coeficientes más simples (`lift::hensel_simplest`) hasta `deadline`. Devuelve la
/// línea de registro si sale una versión entera o una racional más simple, y un resumen.
fn simplify_rational(
    n: usize,
    m: usize,
    p: usize,
    seed: u64,
    deadline: Instant,
) -> (Option<String>, String) {
    let Some(q0) = last_rational_record(n, m, p) else {
        return (None, "sin récord racional legible".into());
    };
    let Some(q) = q0
        .mod2()
        .and_then(|s| crate::lift::hensel_simplest(&s, 32, seed, deadline))
    else {
        return (None, "no se volvió a levantar".into());
    };
    if let Some(mut z) = q.to_scheme().filter(tensor::Scheme::is_correct) {
        if tensor::fortran_check(&z) == Some(false) {
            return (None, "Fortran refuta la versión entera".into());
        }
        z.normalize();
        return (
            Some(tensor::log_line(&utc_now(), &z)),
            "simplificado: versión entera".into(),
        );
    }
    if q.is_correct() && q.height() < q0.height() && tensor::fortran_check_q(&q) != Some(false) {
        let msg = format!("simplificado: altura {} → {}", q0.height(), q.height());
        return (Some(tensor::log_line_q(&utc_now(), &q)), msg);
    }
    (None, format!("sin simplificar (altura {})", q0.height()))
}

/// Mejor resultado registrado: comparadores por n.
pub fn network_records() -> BTreeMap<usize, usize> {
    let mut m = BTreeMap::new();
    for l in registry::read_lines("algorithms.log") {
        let f = registry::fields(&l);
        let (Some(kind), Some(size)) = (f.get(2), f.get(3)) else {
            continue;
        };
        let Some(n) = kind
            .strip_prefix("sorting-network n=")
            .and_then(|x| x.parse().ok())
        else {
            continue;
        };
        if let Some(s) = size.split_whitespace().next().and_then(|x| x.parse().ok()) {
            let e = m.entry(n).or_insert(usize::MAX);
            *e = (*e).min(s);
        }
    }
    m
}

fn mix(seed: u64, cycle: u64, salt: u64) -> u64 {
    let mut h = seed ^ cycle.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 31;
    h.wrapping_mul(0xBF58_476D_1CE4_E5B9)
}

impl Run {
    /// Empieza una ejecución nueva de `cfg.hours` horas.
    pub fn new(cfg: Config) -> Run {
        let state = State {
            start: utc_now(),
            end_unix: 0,
            done_secs: 0,
            cycle: 0,
            seed: cfg.seed,
            hours: cfg.hours,
        };
        Run::with_state(cfg, state)
    }

    /// Reanuda la ejecución guardada: misma semilla y mismas horas totales; sigue en su ciclo
    /// y descuenta el tiempo ya trabajado en sesiones anteriores.
    pub fn resume(cfg: Config) -> Option<Run> {
        let state = State::load()?;
        let cfg = Config {
            hours: state.hours,
            seed: state.seed,
            ..cfg
        };
        Some(Run::with_state(cfg, state))
    }

    fn with_state(cfg: Config, mut state: State) -> Run {
        // fin de esta sesión: lo que falta, o menos si se pidió una sesión más corta
        let mut left = state.total_left();
        if let Some(h) = cfg.session_hours {
            left = left.min((h * 3600.0) as u64);
        }
        state.end_unix = now_unix() + left;
        Run {
            base_done: state.done_secs,
            cfg,
            state,
            fingerprint: registry::binary_fingerprint(),
            stats: BTreeMap::new(),
            new_findings: Vec::new(),
            integrity: Vec::new(),
            unsolved: Vec::new(),
            t0: Instant::now(),
        }
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    fn event(&self, line: &str) {
        let _ = registry::append_raw(EVENTS, &format!("{}  {line}", utc_now()));
    }

    /// Ejecuta una tarea, la anota en el registro de eventos y actualiza el informe.
    fn task(
        &mut self,
        name: &str,
        params: &str,
        progress: &mut impl FnMut(&str),
        f: impl FnOnce(&mut Run) -> Result<TaskResult, String>,
    ) {
        progress(&format!("[ciclo {}] {name} ({params})…", self.state.cycle));
        let t = Instant::now();
        // un pánico en una tarea (un fallo del motor) queda como ERROR en el registro y la
        // sesión sigue con la siguiente; perderlo todo por una tarea sería peor
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(self))).unwrap_or_else(
            |p| {
                let msg = p
                    .downcast_ref::<&str>()
                    .map(|s| s.to_string())
                    .or_else(|| p.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "sin mensaje".into());
                Err(format!("PÁNICO: {msg}"))
            },
        );
        let secs = t.elapsed().as_secs_f64();
        let st = self.stats.entry(name.to_string()).or_default();
        st.runs += 1;
        st.secs += secs;
        let line = match r {
            Ok(r) => {
                let mut added = 0;
                for (log, l) in &r.added {
                    if registry::append_unique(log, std::slice::from_ref(l)).unwrap_or(0) > 0 {
                        added += 1;
                        self.new_findings.push((log.clone(), l.clone()));
                    }
                }
                let st = self.stats.get_mut(name).unwrap();
                st.added += added;
                format!(
                    "FIN     {name}  {params}  {secs:.1} s  nuevos={added}  {}",
                    r.summary
                )
            }
            Err(e) => {
                self.stats.get_mut(name).unwrap().errors += 1;
                format!("ERROR   {name}  {params}  {secs:.1} s  {e}")
            }
        };
        progress(&format!("    {line}"));
        self.event(&line);
        let _ = self.checkpoint();
        let _ = self.write_report();
    }

    fn integrity(&mut self, progress: &mut impl FnMut(&str)) {
        let threads = self.cfg.threads;
        self.task(
            "integridad",
            "ASM contra SPARK, 10⁶ casos",
            progress,
            |run| {
                if spark::reference_path().is_none() {
                    let s = "SPARK reference not available".to_string();
                    run.integrity.push(format!("{}: {s}", utc_now()));
                    return Ok(TaskResult {
                        summary: s,
                        added: vec![],
                    });
                }
                let r = spark::cross_check(1_000_000, now_unix(), threads)?;
                let total: u64 = r.cases.iter().sum();
                let s = format!("{total} casos, {} discrepancias", r.mismatches);
                run.integrity.push(format!("{}: {s}", utc_now()));
                if r.mismatches > 0 {
                    return Err(format!("INTEGRIDAD: {s}"));
                }
                Ok(TaskResult {
                    summary: s,
                    added: vec![],
                })
            },
        );
    }

    /// Ciclo completo del motor hasta agotar el tiempo.
    pub fn run(&mut self, mut progress: impl FnMut(&str)) -> Result<(), String> {
        let resumed = self.state.cycle > 0 || self.state.done_secs > 0;
        self.event(&format!(
            "{}  autonomo  horas={} semilla={} hilos={} huella={} fin_unix={} ciclo={}",
            if resumed { "REANUDA" } else { "INICIO " },
            self.cfg.hours,
            self.cfg.seed,
            self.cfg.threads,
            self.fingerprint,
            self.state.end_unix,
            self.state.cycle
        ));
        self.checkpoint()?;
        if !resumed {
            self.integrity(&mut progress);
        }
        self.refresh_unsolved(&mut progress, !resumed);

        while !self.state.remaining().is_zero() {
            let c = self.state.cycle;
            if c == 0 {
                self.mine(&mut progress);
            }
            if c <= 3 && !self.state.remaining().is_zero() {
                self.fractions(&mut progress, 5 + c as i64);
            }
            if !self.state.remaining().is_zero() {
                self.matrices(&mut progress);
            }
            if !self.state.remaining().is_zero() {
                self.networks(&mut progress);
            }
            if !self.state.remaining().is_zero() {
                self.evolve(&mut progress);
            }
            self.state.cycle += 1;
            self.checkpoint()?;
        }
        self.integrity(&mut progress);
        self.checkpoint()?;
        self.event(&format!(
            "{}  autonomo  ciclos={} nuevos={} sesion={:.0} s acumulado={:.2} h de {} h",
            if self.state.total_left() == 0 {
                "FIN    "
            } else {
                "PAUSA  "
            },
            self.state.cycle,
            self.new_findings.len(),
            self.t0.elapsed().as_secs_f64(),
            self.state.done_secs as f64 / 3600.0,
            self.state.hours
        ));
        self.write_report()?;
        // catálogo de hallazgos actualizado para GitHub
        match crate::catalog::write(&utc_now()) {
            Ok(p) => progress(&format!("catálogo actualizado: {}", p.display())),
            Err(e) => progress(&format!("catálogo no actualizado: {e}")),
        }
        Ok(())
    }

    /// Guarda el estado con el tiempo trabajado acumulado (para reanudar en otra sesión).
    fn checkpoint(&mut self) -> Result<(), String> {
        self.state.done_secs = self.base_done + self.t0.elapsed().as_secs();
        self.state.save()
    }

    fn mine(&mut self, progress: &mut impl FnMut(&str)) {
        let (threads, mem) = (self.cfg.threads, self.cfg.mem_mb << 20);
        self.task("mineria", "tamaño 8, verificar 3000", progress, |_| {
            let r = mine::mine(8, threads, mem, 0xB4_0404, 3000, |_| {});
            let date = utc_now();
            let added = r
                .identities
                .iter()
                .filter(|i| i.verdict.tag() != "REFUTED")
                .map(|i| ("identities.log".to_string(), mine::log_line(&date, i)))
                .collect::<Vec<_>>();
            let count = |t: &str| r.identities.iter().filter(|i| i.verdict.tag() == t).count();
            Ok(TaskResult {
                summary: format!(
                    "{} demostradas, {} conjeturas, {} descartadas",
                    count("PROVED"),
                    count("CONJECTURE"),
                    count("REFUTED")
                ),
                added,
            })
        });
    }

    /// Sucesiones de la biblioteca C sin fórmula (ni de la enumeración ni de la evolutiva).
    fn refresh_unsolved(&mut self, progress: &mut impl FnMut(&str), log_it: bool) {
        let (threads, mem) = (self.cfg.threads, self.cfg.mem_mb << 20);
        let mut unsolved = Vec::new();
        let mut run_fit = |run: &mut Run| -> Result<TaskResult, String> {
            let targets = fit::load_targets(fit::DEFAULT_TERMS)?;
            let r = fit::fit_all(targets, 9, threads, mem, 0xB4_0505, |_| {});
            let date = utc_now();
            let mut added = Vec::new();
            for f in &r.fits {
                match fit::log_line(&date, f) {
                    Some(l) => added.push(("sequences.log".to_string(), l)),
                    None => unsolved.push(f.target.seq.name.clone()),
                }
            }
            let solved_evo: Vec<String> = registry::read_lines("evolutionary.log")
                .iter()
                .filter_map(|l| registry::fields(l).get(3).map(|s| s.to_string()))
                .collect();
            unsolved.retain(|n| !solved_evo.contains(n));
            run.unsolved = unsolved.clone();
            Ok(TaskResult {
                summary: format!(
                    "{} con fórmula, {} sin fórmula pendientes",
                    r.fits.len() - unsolved.len(),
                    unsolved.len()
                ),
                added,
            })
        };
        if log_it {
            self.task("sucesiones", "tamaño 9, 120 términos", progress, run_fit);
        } else {
            let _ = run_fit(self);
        }
    }

    fn fractions(&mut self, progress: &mut impl FnMut(&str), k: i64) {
        let threads = self.cfg.threads;
        self.task(
            "fracciones",
            &format!("coeficientes ≤ {k}"),
            progress,
            |_| {
                let r = cf::search(k, threads);
                let date = utc_now();
                let added: Vec<(String, String)> = r
                    .findings
                    .iter()
                    .map(|f| ("fractions.log".to_string(), cf::log_line(&date, f)))
                    .collect();
                let conj = r
                    .findings
                    .iter()
                    .filter(|f| f.tag() == "CONJECTURE")
                    .count();
                Ok(TaskResult {
                    summary: format!(
                        "{} fracciones evaluadas, {} identidades ({conj} conjeturas)",
                        r.families.iter().map(|s| s.members).sum::<usize>(),
                        r.findings.len()
                    ),
                    added,
                })
            },
        );
    }

    fn matrices(&mut self, progress: &mut impl FnMut(&str)) {
        let c = self.state.cycle;
        // la siguiente forma con margen: las que ya están en el mejor rango conocido se saltan
        // (o cuyo récord solo existe con coeficientes racionales: se busca una versión entera)
        let records = matrix_records_detail();
        let room = |s: &(usize, usize, usize)| {
            let known = tensor::best_known(s.0, s.1, s.2);
            !matches!((records.get(s), known), (Some(&(r, true)), Some(k)) if r <= k)
        };
        // turno rotatorio entre las formas con margen, para que una forma atascada (p. ej. un
        // récord que pide coeficientes fuera de ±1) no acapare todos los ciclos
        let open: Vec<_> = SHAPES.iter().copied().filter(room).collect();
        let (n, m, p) = if open.is_empty() {
            SHAPES[(c as usize) % SHAPES.len()]
        } else {
            open[(c as usize) % open.len()]
        };
        // cuántas veces se ha visitado ya esta forma en la rotación: decide el punto de partida
        let visit = c as usize / open.len().max(1);
        let seed = mix(self.cfg.seed, c, 1);
        let budget = self
            .state
            .remaining()
            .min(Duration::from_secs(self.cfg.task_secs));
        let params = format!("{n}x{m}x{p}, semilla {seed}, {} s", budget.as_secs());
        let threads = self.cfg.threads;
        self.task("matrices", &params, progress, |_| {
            let known = tensor::best_known(n, m, p).unwrap_or(1);
            let detail = matrix_records_detail().get(&(n, m, p)).copied();
            let prev = detail.map(|d| d.0);
            // el récord solo existe con coeficientes racionales: una versión entera del mismo
            // rango también se registra (el catálogo muestra la entera)
            let mut only_rational = detail.is_some_and(|d| !d.1);
            let deadline = Instant::now() + budget;
            let mut added = Vec::new();
            // primero, simplificar el récord racional (hasta 60 s del presupuesto)
            let simplified = if only_rational {
                let (line, msg) = simplify_rational(
                    n,
                    m,
                    p,
                    seed,
                    (Instant::now() + Duration::from_secs(60)).min(deadline),
                );
                if let Some(l) = line {
                    only_rational &= l.contains("rational coefficients");
                    added.push(("algorithms.log".to_string(), l));
                }
                format!("; {msg}")
            } else {
                String::new()
            };
            // objetivo: superar lo registrado (o llegar al mejor conocido)
            let target = prev.map_or(known, |r| r.saturating_sub(1)).min(known);
            // matrices cuadradas: grafo de flips con simetría cíclica Z₃ (Moosbauer y Poole), una
            // sola ronda larga; las demás formas, desde el mejor punto de partida que se sabe
            // construir: un algoritmo compuesto (Kronecker o bloques) o la restricción de un
            // récord de una forma mayor
            // (solo 3×3×3 y 5×5×5: en 4×4×4 la simetría Z₃ se queda en 50, peor que el 49 compuesto,
            // medido en las dos tareas de la sesión del 2026-12-08)
            let symmetric = n == m && m == p && (n == 3 || n == 5);
            // El punto de partida con menos productos no es el mejor. Medido con 2 semillas y
            // 120 s: la restricción gana en 2×4×5 (33 frente a 34), 3×4×5 (48 frente a 50),
            // 3×5×5 (59 frente a 61 y 63) y 4×5×5 (79 frente a 84), aunque empiece con más; el
            // compuesto gana en 2×5×5 (41 frente a 42). Con 600 s (sesión del 2026-12-08), la
            // restricción iguala o gana en las 5 formas, también en 2×5×5 (41 frente a 42): 3×4×5 48
            // frente a 50, 3×5×5 59 frente a 63, 4×4×5 62 frente a 63. Por eso parte de la
            // restricción en 2 de cada 3 visitas y del compuesto en la tercera.
            let starts: Vec<(String, tensor::Scheme)> = if symmetric {
                Vec::new()
            } else {
                // la restricción de menos productos, entre récords y variantes. Rotar entre todas no
                // mejoró nada (60 s, 3 formas, 4 partidas distintas frente a 4 semillas: mismos 62,
                // 48 y 59), así que se descartó
                [
                    restricted_seed(n, m, p).map(|s| ("restricción".to_string(), s)),
                    tensor::seed_scheme(n, m, p, seed, threads).map(|s| ("compuesto".to_string(), s)),
                ]
                .into_iter()
                .flatten()
                .collect()
            };
            // por visitas, no al azar (al azar salieron 6 compuestos y 2 restricciones en 8 tareas);
            // la restricción va primero en `starts` cuando existe
            let pick = (!starts.is_empty()).then(|| usize::from(visit % 3 == 2) % starts.len());
            let (from, start) = match pick {
                Some(i) => (
                    format!(", partida {} ({})", starts[i].1.rank(), starts[i].0),
                    Some(starts[i].1.clone()),
                ),
                None => (String::new(), None),
            };
            // búsqueda módulo 2 (XOR, más rápida) con levantamiento a los enteros; si no levanta
            // nada, se queda la composición, o el algoritmo trivial
            let r = if symmetric {
                tensor::search_sym(
                    n,
                    &tensor::sym_partition(n),
                    target,
                    seed,
                    deadline,
                    budget,
                    threads,
                )
            } else {
                tensor::search_gf2(
                    n,
                    m,
                    p,
                    target,
                    seed,
                    deadline,
                    Duration::from_secs(60),
                    threads,
                    start.as_ref(),
                )
            };
            let mut s = [r.best.clone(), start]
                .into_iter()
                .flatten()
                .min_by_key(tensor::Scheme::rank)
                .unwrap_or_else(|| tensor::Scheme::standard(n, m, p));
            if !s.is_correct() {
                return Err("algoritmo incorrecto (no debería ocurrir)".into());
            }
            s.normalize();
            // con coeficientes racionales (Hensel), si tiene menos productos que el entero
            let q = r.best_q.as_ref().filter(|q| q.rank() < s.rank());
            if q.is_some_and(|q| !q.is_correct()) {
                return Err("algoritmo racional incorrecto (no debería ocurrir)".into());
            }
            let rank = q.map_or(s.rank(), |q| q.rank());
            // solo cuenta si mejora el método escolar y lo ya registrado
            let better = rank < n * m * p
                && (prev.is_none_or(|p| rank < p)
                    || (only_rational && q.is_none() && prev == Some(rank)));
            // un récord se comprueba también en Fortran (otro proceso, otro lenguaje)
            let refuted = match q {
                Some(q) => tensor::fortran_check_q(q) == Some(false),
                None => tensor::fortran_check(&s) == Some(false),
            };
            if better && refuted {
                return Err("el verificador Fortran refuta el algoritmo (no debería ocurrir)".into());
            }
            if better {
                let line = match q {
                    Some(q) => tensor::log_line_q(&utc_now(), q),
                    None => tensor::log_line(&utc_now(), &s),
                };
                added.push(("algorithms.log".to_string(), line));
                if let Some(l) = possible_record(&utc_now(), n, m, p, rank) {
                    added.push((POSSIBLE_RECORDS.to_string(), l));
                }
            }
            Ok(TaskResult {
                summary: format!(
                    "{rank} productos{} ({} flips{} mod 2, mejor mod 2 {}{from}, {} de {} levantados, {} por Hensel; registrado {}, mejor conocido {known}{simplified}){}",
                    if q.is_some() { " (racionales)" } else { "" },
                    r.flips,
                    if symmetric { " simétricos" } else { "" },
                    r.best_mod2,
                    r.lifted,
                    r.candidates,
                    r.hensel,
                    prev.map_or("—".into(), |x| x.to_string()),
                    if rank < known {
                        "  POSIBLE RÉCORD: baja del mejor conocido (contrastar con el catálogo)"
                    } else {
                        ""
                    }
                ),
                added,
            })
        });
    }

    fn networks(&mut self, progress: &mut impl FnMut(&str)) {
        let c = self.state.cycle;
        let n = 9 + (c as usize % 4);
        let width = 2000usize << (c / 4).min(4);
        let threads = self.cfg.threads;
        let params = format!("n = {n}, ancho {width}");
        self.task("redes", &params, progress, |_| {
            let prev = network_records().get(&n).copied();
            let seed = mix(0xB4_0808, c, n as u64);
            let mut best: Option<sortnet::Network> = None;
            for s in 0..3u64 {
                if let Some(net) = sortnet::beam(n, width, seed ^ s, threads) {
                    let net = sortnet::prune(n, &net);
                    if best.as_ref().is_none_or(|b| net.len() < b.len()) {
                        best = Some(net);
                    }
                }
            }
            let Some(net) = best else {
                return Ok(TaskResult {
                    summary: "ninguna red completa".into(),
                    added: vec![],
                });
            };
            if !sortnet::sorts_all(n, &net) {
                return Err("la red no ordena (no debería ocurrir)".into());
            }
            let r = sortnet::NetResult {
                n,
                size: net.len(),
                depth: sortnet::depth(n, &net),
                proved: true,
                net,
                tries: 3,
                elapsed: Duration::ZERO,
            };
            let better = prev.is_none_or(|p| r.size < p);
            let added = if better {
                vec![(
                    "algorithms.log".to_string(),
                    sortnet::log_line(&utc_now(), &r),
                )]
            } else {
                vec![]
            };
            Ok(TaskResult {
                summary: format!(
                    "{} comparadores, profundidad {} (registrado {}, óptimo {})",
                    r.size,
                    r.depth,
                    prev.map_or("—".into(), |x| x.to_string()),
                    sortnet::OPTIMAL_SIZE[n]
                ),
                added,
            })
        });
    }

    fn evolve(&mut self, progress: &mut impl FnMut(&str)) {
        if self.unsolved.is_empty() {
            return;
        }
        let c = self.state.cycle;
        let name = self.unsolved[c as usize % self.unsolved.len()].clone();
        let seed = mix(self.cfg.seed, c, 9);
        let secs = self
            .state
            .remaining()
            .min(Duration::from_secs(self.cfg.task_secs))
            .as_secs()
            .max(1);
        let threads = self.cfg.threads;
        let params = format!("{name}, semilla {seed}, {secs} s");
        self.task("evolutiva", &params, progress, |run| {
            let seq = ck::find(&name).ok_or("sucesión desconocida")?;
            let terms = ck::terms(seq.id, fit::DEFAULT_TERMS)?;
            let r = fit::evolve_sequence(&seq, &terms, secs, seed, threads)?;
            let line = fit::evo_log_line(&utc_now(), &seq, &r);
            if line.is_some() {
                run.unsolved.retain(|n| n != &name);
            }
            Ok(TaskResult {
                summary: match &r.verdict {
                    _ if line
                        .as_ref()
                        .is_some_and(|l| registry::fields(l).get(1) == Some(&"PROVED")) =>
                    {
                        format!("PROVED (Zeilberger): a(n) = {}", r.shown)
                    }
                    Some(v) => format!("{}: a(n) = {}", v.tag(), r.shown),
                    None => format!(
                        "sin fórmula (mejor {}/{} puntos)",
                        r.outcome.hits, r.outcome.points
                    ),
                },
                added: line
                    .map(|l| vec![("evolutionary.log".to_string(), l)])
                    .unwrap_or_default(),
            })
        });
    }

    /// Informe legible de la ejecución y del estado de todos los registros.
    pub fn write_report(&self) -> Result<(), String> {
        let Some(dir) = registry::discoveries_dir() else {
            return Ok(());
        };
        let mut s = String::new();
        let el = self.t0.elapsed().as_secs();
        s.push_str("# Informe de ejecución autónoma de Bforthen\n\n");
        s.push_str(&format!(
            "| | |\n|---|---|\n| Inicio | {} |\n| Última actualización | {} |\n| Duración pedida | {} h |\n| Transcurrido en esta sesión | {} h {:02} min |\n| Trabajado en total (todas las sesiones) | {:.2} h de {} h |\n| Ciclos completados | {} |\n| Semilla | {} |\n| Hilos | {} |\n| Huella del ejecutable | `{}` |\n\n",
            self.state.start,
            utc_now(),
            self.state.hours,
            el / 3600,
            el % 3600 / 60,
            (self.base_done + el) as f64 / 3600.0,
            self.state.hours,
            self.state.cycle,
            self.state.seed,
            self.cfg.threads,
            self.fingerprint
        ));
        s.push_str("## Integridad\n\nKernel ASM de las huellas comparado con la referencia Ada/SPARK demostrada:\n\n");
        for l in &self.integrity {
            s.push_str(&format!("- {l}\n"));
        }
        s.push_str("\n## Tareas\n\n| Tarea | Ejecuciones | Tiempo | Hallazgos nuevos | Errores |\n|---|---|---|---|---|\n");
        for (k, v) in &self.stats {
            s.push_str(&format!(
                "| {k} | {} | {:.0} s | {} | {} |\n",
                v.runs, v.secs, v.added, v.errors
            ));
        }
        s.push_str(&format!(
            "\n## Hallazgos nuevos en esta ejecución ({})\n\n",
            self.new_findings.len()
        ));
        if self.new_findings.is_empty() {
            s.push_str("Ninguno todavía.\n");
        }
        for (log, l) in self.new_findings.iter().rev().take(200) {
            let short: String = l.chars().take(240).collect();
            s.push_str(&format!("- `{log}`: {short}\n"));
        }
        s.push_str("\n## Récords: multiplicación de matrices\n\n| Forma | Método escolar | Mejor registrado | Mejor conocido |\n|---|---|---|---|\n");
        let mr = matrix_records();
        for &(n, m, p) in std::iter::once(&(2, 2, 2)).chain(SHAPES.iter()) {
            let known = tensor::best_known(n, m, p).unwrap_or(0);
            let got = mr
                .get(&(n, m, p))
                .map_or("—".to_string(), |r| r.to_string());
            s.push_str(&format!(
                "| {n}×{m}·{m}×{p} | {} | {got} | {known} |\n",
                n * m * p
            ));
        }
        s.push_str("\n## Récords: redes de ordenación\n\n| n | Mejor registrado | Óptimo conocido |\n|---|---|---|\n");
        let nr = network_records();
        for n in 2..=sortnet::MAX_N {
            let got = nr.get(&n).map_or("—".to_string(), |r| r.to_string());
            s.push_str(&format!("| {n} | {got} | {} |\n", sortnet::OPTIMAL_SIZE[n]));
        }
        s.push_str(
            "\n## Registros (`discoveries/`)\n\n| Registro | Líneas por estado |\n|---|---|\n",
        );
        for log in [
            "identities.log",
            "sequences.log",
            "fractions.log",
            "algorithms.log",
            "evolutionary.log",
        ] {
            let c = registry::count_tags(log);
            let txt: Vec<String> = c.iter().map(|(k, v)| format!("{k} {v}")).collect();
            s.push_str(&format!("| `{log}` | {} |\n", txt.join(" · ")));
        }
        s.push_str(&format!(
            "\n## Pendientes\n\nSucesiones de la biblioteca C aún sin fórmula: {}.\n",
            if self.unsolved.is_empty() {
                "ninguna".to_string()
            } else {
                self.unsolved.join(", ")
            }
        ));
        s.push_str("\n## Auditoría\n\nCada tarea está en `discoveries/autonomous.log` con su inicio, fin, parámetros, semilla,\nduración y resultado. Los hallazgos se pueden reproducir con los comandos de\n`docs/CORE.md` y las semillas anotadas. Para reanudar una ejecución interrumpida:\n`bforthen autonomous resume`.\n");
        std::fs::write(dir.join(REPORT), s).map_err(|e| e.to_string())
    }
}
