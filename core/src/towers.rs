// SPDX-License-Identifier: GPL-3.0-or-later
//! OEIS A198683: cuántos valores distintos da i^i^…^i con n letras i y todos los paréntesis
//! posibles (potencia con el valor principal, z^w = exp(w·Log z)).
//!
//! Cada valor se guarda por su exponente E: valor = exp(iπ/2·E). Para i, E = 1. Si z = exp(iπ/2·E_z),
//! su logaritmo principal es iπ/2·Λ con Λ = E_z − 4k y Re Λ ∈ (−2, 2], así que
//! E(z^w) = exp(iπ/2·E_w)·Λ. Dos valores son iguales si y solo si E₁ − E₂ es múltiplo entero de 4.
//!
//! Los exponentes se calculan con bolas ([`crate::ball`]); un par es DISTINTO si las bolas lo
//! demuestran. Cuando exp(iπ/2·E_w) no cabe (|E| del orden de e^(10³⁴), desde n = 12), el valor
//! pasa a ser astronómico y se guarda por el logaritmo de su exponente. Lo que no se puede decidir
//! con ninguna precisión alcanzable (fases que dependen de un número con 10³⁵ cifras) se anota
//! como SUPUESTO: se cuenta como distinto y se lista, para que el resultado diga de qué depende.

use std::cmp::Ordering;
use std::sync::atomic::AtomicUsize;

use crate::bigint::Int;
use crate::ball::{Complex, Rad, Real};
use crate::forms::{Form, Formas};

/// Un valor de la torre.
#[derive(Clone, Debug)]
pub enum Val {
    /// E conocido como bola.
    Fin(Complex),
    /// E = exp(l), |E| astronómico (≥ e^(2^59)), o con Re l mal conocido.
    Ast(Complex),
    /// E = exp(l) con Re l ≤ −2^59: no es 0, pero el valor es 1 + algo de tamaño e^(−10^34).
    Mini(Complex),
    /// Solo se sabe que Im E ∈ [lo, hi], es decir, que el módulo está en [e^(−π·hi/2), e^(−π·lo/2)];
    /// la fase depende de un número que no se puede calcular. (z, w) identifican la construcción.
    Opaco {
        lo: Real,
        hi: Real,
        z: usize,
        w: usize,
    },
    /// E = E₀ + δ con E₀ conocido (bola y forma exacta) y δ = c·δ_base ≠ 0, donde δ_base es la
    /// perturbación del valor `base` y |δ_base| ≤ e^(−e^κ)·(factor moderado). Por ejemplo,
    /// i^(i^M) con M astronómico: 1 + algo de tamaño 10^(−10^(10^34)).
    Casi {
        e0: Complex,
        f0: Option<u32>,
        base: usize,
        c: Complex,
        kappa: Real,
        z: usize,
        w: usize,
    },
    /// Exponente doblemente grande con fase desconocida.
    Doble { z: usize, w: usize },
    /// Nada se sabe del valor salvo cómo se construyó (p. ej. i^w con w astronómico de fase
    /// desconocida: |w| puede ser doblemente pequeño, doblemente grande o cualquier cosa).
    /// Toda comparación con él es indecidible, así que siempre cuenta como indeciso.
    Libre { z: usize, w: usize },
}

/// Resultado de comparar dos valores.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cmp {
    /// Demostrado distinto (las bolas se separan).
    Distinto,
    /// Iguales a la precisión usada (falta demostrarlo de forma exacta).
    Igual,
    /// No se puede decidir: se cuenta como distinto y se anota.
    Supuesto,
}

/// Resumen de un término.
#[derive(Clone, Debug)]
pub struct Termino {
    pub n: usize,
    /// a(n): clases tras fusionar los iguales.
    pub valor: usize,
    /// Candidatos (pares base, exponente) generados.
    pub candidatos: usize,
    /// Valores astronómicos o peores entre las clases.
    pub monstruos: usize,
    /// Monstruos nuevos con alguna comparación sin decidir: cada uno puede coincidir, como mucho,
    /// con una clase, así que a(n) está en [valor − indecisos, valor].
    pub indecisos: usize,
    /// Cota inferior DEMOSTRADA de a(n): tamaño de un conjunto de valores distintos dos a dos, todos
    /// con demostración (los normales separados más los monstruos que se pueden añadir).
    pub cota: usize,
    /// Pares de monstruos separados por un entero de rama no nulo (ver
    /// [`Formas::distintos_por_rama`]).
    pub por_rama: usize,
    /// Representantes de las clases (solo con [`EXPORTAR`]): torre, tipo y, si es normal, E aproximado.
    pub representantes: Vec<Representante>,
    /// Segundos de cada fase del nivel: generar los candidatos, separar los normales y comparar
    /// los monstruos.
    pub segundos: [f64; 3],
    /// Pares de valores normales sorteados para contrastarlos fuera (ver [`crate::ada::pruebas`]).
    pub muestras: Muestras,
    /// Todos los candidatos no normales de este nivel: torre en notación prefija (`^zw`) y clase
    /// (índice de su representante). Es lo que se contrasta con Ada ([`crate::ada`]).
    pub candidatos_monstruo: Vec<(String, usize)>,
    /// Pares de monstruos que los números no distinguen (misma magnitud y fase con bolas estrechas)
    /// y cuya igualdad no está demostrada: candidatos a repetido. Debería ser 0.
    pub sospechosas: Vec<String>,
    /// Tipo de cada monstruo nuevo de este nivel.
    pub tipos: Vec<&'static str>,
    /// Comparaciones que no se pudieron decidir (cada una cuenta como distinta).
    pub supuestos: Vec<String>,
    /// Candidatos repetidos con igualdad DEMOSTRADA (misma forma exacta salvo múltiplo de 4).
    pub iguales_demostradas: usize,
    /// Valores normales que hay que apartar para que los demás estén separados dos a dos: nada los
    /// separa de otro y la igualdad no está demostrada. NO se fusionan; cuentan como distintos.
    pub iguales_numericas: usize,
    /// Esos valores (torres escritas) y de cuántos no se separan.
    pub sin_separar: Vec<String>,
    /// Formas iguales con bolas separadas: sería un error del programa (debe ser 0).
    pub contradicciones: usize,
    /// Pares que las bolas de p bits no separaban y que, reevaluados desde la forma exacta con más
    /// bits, resultaron distintos (casi-igualdades).
    pub separadas_con_mas_bits: usize,
}

fn half_pi(p: u64) -> Real {
    Real::pi(p).mul_pow2(-1)
}

/// Λ = E − 4k con Re Λ ∈ (−2, 2]. `None` si la bola toca el borde ±2.
fn wrap(e: &Complex, p: u64) -> Option<(Complex, Int)> {
    // con radio ≥ 1 no hay entero que decidir (y desplazar la mantisa costaría memoria desorbitada)
    if e.re.rad().top() >= 0 {
        return None;
    }
    let k = e.re.mul_pow2(-2).round_mid_to_int()?;
    let l = e.re.sub(&Real::from_int(k.mul(&Int::from_i128(4))), p);
    let two = Real::from_i64(2);
    let hi = l.sub(&two, p).sign()?;
    let lo = l.add(&two, p).sign()?;
    (hi == Ordering::Less && lo == Ordering::Greater).then(|| (Complex::new(l, e.im.clone()), k))
}

/// Un logaritmo cualquiera (no necesariamente principal): ln z, o ln(−z) + iπ en el corte.
fn ln_any(z: &Complex, p: u64) -> Option<Complex> {
    if let Some(l) = z.ln(p) {
        return Some(l);
    }
    let l = z.neg().ln(p)?;
    Some(Complex::new(l.re, l.im.add(&Real::pi(p), p)))
}

/// Bits para operar con E con error absoluto de unos 2^−p: p más los de la parte entera, si la bola
/// los tiene.
fn bits_abs(e: &Complex, p: u64) -> u64 {
    if e.re.rad().top().max(e.im.rad().top()) >= 0 {
        return p;
    }
    p + e.re.top().max(e.im.top()).unwrap_or(0).clamp(0, 16384) as u64
}

/// iπ/2·E como complejo. Si |E| es grande y su bola estrecha, con bits de más para que el error
/// absoluto (la fase) siga siendo de unos 2^−p.
fn ipi2(e: &Complex, p: u64) -> Complex {
    let p = bits_abs(e, p);
    Complex::new(e.im.neg(), e.re.clone()).mul_real(&half_pi(p + 32), p)
}

/// ¿E₁ − E₂ es múltiplo de 4? (Fin contra Fin)
fn cmp_fin(a: &Complex, b: &Complex, p: u64) -> Cmp {
    let p = bits_abs(a, p).max(bits_abs(b, p));
    let d = a.sub(b, p);
    if !d.im.contains_zero() {
        return Cmp::Distinto;
    }
    if d.re.rad().top() >= 1 {
        return Cmp::Igual; // Re mod 4 indecidible a esta precisión: sin separar
    }
    let t = d.re.mul_pow2(-2);
    let Some(k) = t.round_mid_to_int() else {
        return Cmp::Igual; // sin separar
    };
    if t.sub(&Real::from_int(k), p).contains_zero() {
        Cmp::Igual
    } else {
        Cmp::Distinto
    }
}

/// Para E = exp(l): (signo de Im E, ln|Im E|).
fn im_log(l: &Complex, p: u64) -> Option<(Ordering, Real)> {
    // si la incertidumbre de la fase ya es ≥ π, no hay nada que calcular (y la reducción módulo
    // 2π de un argumento de miles de bits es carísima)
    if l.im.rad().top() >= 2 {
        return None;
    }
    let (s, _) = l.im.sin_cos(p)?;
    let sg = s.sign()?;
    let ls = if sg == Ordering::Less { s.neg() } else { s }.ln(p)?;
    Some((sg, l.re.add(&ls, p)))
}

/// El radio de Im E no es despreciable frente a la ventana de vecinos (1e-9 relativo).
fn im_imprecisa(e: &Complex) -> bool {
    !e.im.rad().is_zero() && e.im.rad().top() > e.im.top().unwrap_or(0).max(0) - 40
}

/// Valores que hay que apartar para que no quede ningún par sin separar (voraz: primero el que está
/// en más pares). Si uno solo choca con miles, se aparta ese y no los miles.
pub fn apartar(pares: &[(usize, usize)]) -> std::collections::BTreeSet<usize> {
    let mut fuera = std::collections::BTreeSet::new();
    loop {
        let mut grado: std::collections::BTreeMap<usize, usize> = Default::default();
        for &(a, b) in pares {
            if !fuera.contains(&a) && !fuera.contains(&b) {
                *grado.entry(a).or_default() += 1;
                *grado.entry(b).or_default() += 1;
            }
        }
        let Some((&v, _)) = grado.iter().max_by_key(|(_, g)| **g) else {
            return fuera;
        };
        fuera.insert(v);
    }
}

/// Tamaño de un conjunto de valores distintos dos a dos: `base` normales ya separados entre sí más
/// los monstruos que se puedan añadir. `dudas[i]` = None si el monstruo i no está separado de todos
/// los normales; si no, los monstruos j < i de los que no se sabe separar. Voraz por número de
/// dudas: cualquier conjunto válido es una cota correcta, aunque no sea el mayor posible.
pub fn cota_inferior(base: usize, dudas: &[Option<Vec<usize>>]) -> usize {
    let mut vec: Vec<Vec<usize>> = vec![vec![]; dudas.len()];
    for (i, d) in dudas.iter().enumerate() {
        for &j in d.iter().flatten() {
            if dudas[j].is_some() {
                vec[i].push(j);
                vec[j].push(i);
            }
        }
    }
    let mut orden: Vec<usize> = (0..dudas.len()).filter(|&i| dudas[i].is_some()).collect();
    orden.sort_by_key(|&i| (vec[i].len(), i));
    let mut dentro = vec![false; dudas.len()];
    for i in orden {
        dentro[i] = vec[i].iter().all(|&j| !dentro[j]);
    }
    base + dentro.iter().filter(|&&x| x).count()
}

/// Clasifica una sola torre (notación prefija: `i`, `^zw`) con `p` bits, sin calcular los niveles:
/// cada subtorre con su tipo, o el motivo si queda libre. Para diagnosticar.
pub fn diagnosticar(torre: &str, p: u64) -> Result<Vec<(String, String)>, String> {
    struct Est {
        vals: Vec<Val>,
        fid: Vec<Option<u32>>,
        formas: Formas,
        visto: std::collections::HashMap<String, usize>,
        out: Vec<(String, String)>,
    }
    fn eval(e: &mut Est, t: &str, p: u64) -> Result<usize, String> {
        if let Some(&i) = e.visto.get(t) {
            return Ok(i);
        }
        let mut pend = 1i32;
        let corte = t[1..]
            .bytes()
            .position(|c| {
                pend += if c == b'^' { 1 } else { -1 };
                pend == 0
            })
            .filter(|&j| j + 2 < t.len())
            .ok_or("torre mal escrita")?
            + 2;
        let z = eval(e, &t[1..corte], p)?;
        let w = eval(e, &t[corte..], p)?;
        let r = power(
            &mut Ctx {
                vals: &e.vals,
                fid: &e.fid,
                formas: &mut e.formas,
                p,
                pmax: 16384,
                imlog: &mut Default::default(),
            },
            z,
            w,
        );
        let (v, libre) = match r {
            Ok(v) => (v, None),
            Err(m) => (Val::Libre { z, w }, Some(m)),
        };
        let f = form_of(&mut e.formas, &e.vals, &e.fid, z, w, p, 16384);
        let v = afinar(v, f, &mut e.formas, p, 16384);
        let bola = match &v {
            Val::Fin(x) | Val::Ast(x) | Val::Mini(x) => format!(
                " re 2^{:?} ± 2^{}, im 2^{:?} ± 2^{}",
                x.re.top(),
                x.re.rad().top(),
                x.im.top(),
                x.im.rad().top()
            ),
            _ => String::new(),
        };
        let que = format!(
            "{}{bola}{}",
            kind(&v),
            libre.map_or(String::new(), |m| format!(": {m}"))
        );
        e.vals.push(v);
        e.fid.push(f);
        e.visto.insert(t.to_string(), e.vals.len() - 1);
        e.out.push((t.to_string(), que));
        Ok(e.vals.len() - 1)
    }
    if torre.is_empty() || !torre.bytes().all(|c| c == b'i' || c == b'^') {
        return Err("la torre se escribe con «i» y «^» (prefija: ^zw)".into());
    }
    evals_clear();
    let mut formas = Formas::new();
    let uno = formas.intern(Form::constant((1, 0)));
    let mut e = Est {
        vals: vec![Val::Fin(Complex::from_i64(1, 0))],
        fid: vec![Some(uno)],
        formas,
        visto: [("i".to_string(), 0)].into(),
        out: vec![],
    };
    eval(&mut e, torre, p)?;
    Ok(e.out)
}

/// Un normal con |E| tan grande que su bola no sabe ni la parte entera se reevalúa desde la forma
/// exacta con los bits que pide (hasta `pmax`).
fn afinar(v: Val, f: Option<u32>, formas: &mut Formas, p: u64, pmax: u64) -> Val {
    match (afinar_bola(v, f, formas, p, pmax), f) {
        (Val::Fin(e), Some(f)) => Val::Fin(ceros_exactos(e, f, formas)),
        (v, _) => v,
    }
}

/// Si la forma demuestra que E es real (conj E = E) o imaginario puro (conj E = −E), la componente
/// nula pasa a ser un 0 exacto. Sin esto, un real de tamaño 2^(10^16) tiene Im E = 0 ± 2^(10^16) y no
/// se separa de nada.
fn ceros_exactos(mut e: Complex, f: u32, formas: &mut Formas) -> Complex {
    if e.im.contains_zero() && formas.es_real(f) {
        e.im = Real::zero();
    } else if e.re.contains_zero() && formas.es_imaginario(f) {
        e.re = Real::zero();
    }
    e
}

fn afinar_bola(v: Val, f: Option<u32>, formas: &Formas, p: u64, pmax: u64) -> Val {
    let (Val::Fin(e), Some(f)) = (&v, f) else {
        return v;
    };
    let rad = e.re.rad().top().max(e.im.rad().top());
    let top = e.re.top().max(e.im.top()).unwrap_or(0).max(0) as u64;
    if rad < -(p as i64) / 2 || top + p > pmax {
        return v;
    }
    let q = (top + p).next_power_of_two().max(1024);
    match eval_cached(formas, f, q) {
        Some(x) => Val::Fin(x),
        None => v,
    }
}

/// Contexto para generar y comparar valores.
struct Ctx<'a> {
    vals: &'a [Val],
    fid: &'a [Option<u32>],
    formas: &'a mut Formas,
    p: u64,
    pmax: u64,
    /// ln|Im E| de cada valor astronómico, por índice (es caro: seno de un argumento de 10³⁴).
    imlog: &'a mut std::collections::HashMap<usize, Option<(Ordering, Real)>>,
}

/// |z| como bola.
fn cabs(z: &Complex, p: u64) -> Option<Real> {
    z.re.mul(&z.re, p).add(&z.im.mul(&z.im, p), p).sqrt(p)
}

/// La forma es un entero impar (entonces X(E) = ±i exactamente).
fn odd_integer(formas: &Formas, f: Option<u32>) -> bool {
    f.is_some_and(|f| {
        let g = formas.get(f);
        g.t.is_empty() && g.c0.1.is_zero() && g.c0.0.is_odd()
    })
}

/// ¿Es Λ = E − 4k exactamente 0 (valor 1)? Si la bola contiene el 0 lo decide la forma exacta: un
/// valor casi 1 no es 1. `Err` si no se puede saber.
fn lam_cero(formas: &Formas, f: Option<u32>, l: &Complex, k: &Int) -> Result<bool, String> {
    if !(l.re.contains_zero() && l.im.contains_zero()) {
        return Ok(false);
    }
    let exacto = f.is_some_and(|f| {
        let g = formas.minus_4k(formas.get(f), k);
        g.t.is_empty() && g.c0.0.is_zero() && g.c0.1.is_zero()
    });
    if exacto {
        Ok(true)
    } else {
        Err("base casi 1, indecidible".into())
    }
}

/// Genera z^w. `Err` si el caso se sale del método.
fn power(cx: &mut Ctx, z: usize, w: usize) -> Result<Val, String> {
    let p = cx.p;
    let tiny = || Complex::new(Real::zero().widen(Rad::pow2(-(p as i64) - 8)), Real::zero());
    match (&cx.vals[z], &cx.vals[w]) {
        (Val::Fin(ez), Val::Fin(ew)) => {
            let k = match decide_k(cx.formas, ez, cx.fid[z], p, cx.pmax) {
                Some(k) => k,
                None => {
                    // |E_z| enorme: Re E_z mod 4 no se puede calcular. Λ_z = ρ + i·Im E_z con
                    // ρ ∈ (−2, 2] desconocido, y Im(c·Λ_z) = Re(c)·Im E_z + Im(c)·ρ.
                    let c = ipi2(ew, p)
                        .exp(p + 32)
                        .ok_or("exponente demasiado grande con base enorme")?;
                    let m = c.re.mul(&ez.im, p);
                    let ci =
                        c.im.mul(&c.im, p)
                            .add(&Real::dyadic(1, -(p as i64)), p)
                            .sqrt(p)
                            .ok_or("|Im c|")?
                            .mul_pow2(1);
                    return Ok(Val::Opaco {
                        lo: m.sub(&ci, p),
                        hi: m.add(&ci, p),
                        z,
                        w,
                    });
                }
            };
            let lz = lam_k(ez, &k, p);
            let arg = ipi2(ew, p);
            match arg.exp(p + 32) {
                Some(x) => Ok(Val::Fin(x.mul(&lz, p))),
                None => {
                    let ll = ln_any(&lz, p + 32).ok_or("Λ = 0 con exponente astronómico")?;
                    Ok(por_tamano(arg.add(&ll, p), p))
                }
            }
        }
        (Val::Mini(l), Val::Fin(ew)) => {
            // Λ_z = E_z (Re E_z diminuto, k = 0): E = exp(l + iπ/2·E_w), exacto
            match por_tamano(l.add(&ipi2(ew, p), p), p) {
                Val::Ast(l2) if l2.re.sub(&grande(), p).sign() != Some(Ordering::Greater) => {
                    Err("mini por astronómico, de tamaño intermedio".into())
                }
                v => Ok(v),
            }
        }
        (Val::Fin(ez), Val::Mini(l)) => {
            // E = X(δ)·Λ_z = Λ_z·(1 + iπ/2·δ + O(δ²)) con δ = exp(l)
            let k = decide_k(cx.formas, ez, cx.fid[z], p, cx.pmax)
                .ok_or("Λ en el borde ±2, indecidible")?;
            let lz = lam_k(ez, &k, p);
            if lam_cero(cx.formas, cx.fid[z], &lz, &k)? {
                return Ok(Val::Fin(Complex::zero()));
            }
            let f0 = cx.fid[z].map(|fz| {
                let lam = cx.formas.minus_4k(cx.formas.get(fz), &k);
                cx.formas.intern(lam)
            });
            let ipi = Complex::new(Real::zero(), half_pi(p + 32));
            Ok(Val::Casi {
                c: lz.mul(&ipi, p).add(&tiny(), p),
                e0: lz,
                f0,
                base: w,
                kappa: l.re.neg().ln(p).ok_or("ln(−Re l)")?,
                z,
                w,
            })
        }
        (Val::Ast(l), Val::Fin(ew)) => {
            // Λ_z = ρ + i·Im E_z, ρ ∈ (−2, 2] desconocido; E = c·Λ_z con c = exp(iπ/2·E_w)
            let c = ipi2(ew, p)
                .exp(p + 32)
                .ok_or("base y exponente astronómicos")?;
            if odd_integer(cx.formas, cx.fid[w]) {
                // c = ±i exacto: Im E = Im(c)·ρ, acotado por 2|c|; la fase, indecidible
                let h = cabs(&c, p).ok_or("|c|")?.mul_pow2(1);
                return Ok(Val::Opaco {
                    lo: h.neg(),
                    hi: h,
                    z,
                    w,
                });
            }
            if c.re.contains_zero() {
                return Err("Re c indecidible con base astronómica".into());
            }
            let (sg, lim) = im_log(l, p + 32).ok_or("fase de una base astronómica indecidible")?;
            ast_por_c(&c, sg, lim, p)
        }
        (Val::Fin(ez), Val::Ast(lw)) => {
            // arg = iπ/2·exp(lw) = exp(la), la = lw + ln(π/2) + iπ/2
            let la_re = lw.re.add(&half_pi(p + 32).ln(p + 32).ok_or("ln(π/2)")?, p);
            let la_im = lw.im.add(&half_pi(p + 32), p);
            let (_, cs) = la_im.sin_cos(p + 32).ok_or("fase indecidible")?;
            let k = decide_k(cx.formas, ez, cx.fid[z], p, cx.pmax)
                .ok_or("Λ en el borde ±2, indecidible")?;
            let lz = lam_k(ez, &k, p);
            if lam_cero(cx.formas, cx.fid[z], &lz, &k)? {
                return Ok(Val::Fin(Complex::zero())); // 1^w = 1
            }
            match cs.sign() {
                Some(Ordering::Less) => {
                    // Re arg → −∞: E = X·Λ_z con |X| = e^(−e^κ), doblemente pequeño
                    let lc = cs.neg().ln(p + 32).ok_or("ln|cos|")?;
                    let kappa = la_re.add(&lc, p);
                    if kappa.sub(&Real::from_i64(64), p).sign() != Some(Ordering::Greater) {
                        return Err("perturbación no lo bastante pequeña (κ ≤ 64)".into());
                    }
                    // δ = X·Λ_z con X común a todas las bases: la perturbación de referencia es X
                    // (índice w) y el coeficiente, Λ_z. Así se distinguen z₁^w y z₂^w.
                    let f0 = Some(cx.formas.intern(crate::forms::Form::constant((0, 0))));
                    Ok(Val::Casi {
                        e0: Complex::zero(),
                        f0,
                        base: w,
                        c: lz,
                        kappa,
                        z,
                        w,
                    })
                }
                Some(_) => Ok(Val::Doble { z, w }),
                None => Err("fase de un exponente astronómico indecidible".into()),
            }
        }
        (
            Val::Casi {
                e0,
                f0,
                base,
                c: cz,
                kappa,
                ..
            },
            Val::Fin(ew),
        ) => {
            // E_z = E₀ + δ: Λ_z = Λ₀ + δ (E₀ lejos del borde); E = c_w·Λ₀ + c_w·δ
            let k =
                decide_k(cx.formas, e0, *f0, p, cx.pmax).ok_or("E₀ en el borde ±2, indecidible")?;
            let l0 = lam_k(e0, &k, p);
            let cw = ipi2(ew, p)
                .exp(p + 32)
                .ok_or("exponente demasiado grande")?;
            let f0n = match (f0, cx.fid[w]) {
                (Some(f0), Some(fw)) => {
                    let lam = cx.formas.minus_4k(&cx.formas.get(*f0).clone(), &k);
                    let f = cx.formas.times_x(fw, &lam);
                    Some(cx.formas.intern(f))
                }
                _ => None,
            };
            Ok(Val::Casi {
                e0: cw.mul(&l0, p),
                f0: f0n,
                base: *base,
                c: cw.mul(cz, p),
                kappa: kappa.clone(),
                z,
                w,
            })
        }
        (
            Val::Fin(ez),
            Val::Casi {
                e0,
                f0,
                base,
                c: cw,
                kappa,
                ..
            },
        ) => {
            // E = X(E₀ + δ)·Λ_z = X(E₀)·Λ_z·(1 + iπ/2·δ + O(δ²))
            let k = decide_k(cx.formas, ez, cx.fid[z], p, cx.pmax)
                .ok_or("Λ en el borde ±2, indecidible")?;
            let lz = lam_k(ez, &k, p);
            if lam_cero(cx.formas, cx.fid[z], &lz, &k)? {
                return Ok(Val::Fin(Complex::zero()));
            }
            let x0 = ipi2(e0, p)
                .exp(p + 32)
                .ok_or("exponente demasiado grande")?;
            let e0n = x0.mul(&lz, p);
            let f0n = match (f0, cx.fid[z]) {
                (Some(f0), Some(fz)) => {
                    let lam = cx.formas.minus_4k(&cx.formas.get(fz).clone(), &k);
                    let f = cx.formas.times_x(*f0, &lam);
                    Some(cx.formas.intern(f))
                }
                _ => None,
            };
            let ipi = Complex::new(Real::zero(), half_pi(p + 32));
            let cn = e0n.mul(&ipi, p).mul(cw, p).add(&tiny(), p);
            Ok(Val::Casi {
                e0: e0n,
                f0: f0n,
                base: *base,
                c: cn,
                kappa: kappa.clone(),
                z,
                w,
            })
        }
        (Val::Opaco { lo, hi, .. }, Val::Fin(ew)) => {
            // |Re Λ_z| ≤ 2, Im Λ_z ∈ [lo, hi]: |E| = |c·Λ_z| ≤ |c|·√(4 + h²), h = máx(|lo|, |hi|)
            let h = band_abs(lo, hi, p).ok_or("franja de un opaco demasiado ancha")?;
            let c = ipi2(ew, p)
                .exp(p + 32)
                .ok_or("exponente demasiado grande")?;
            // Im E = Re c·Im Λ_z + Im c·ρ con |ρ| ≤ 2: la franja [lo, hi] se escala y se ensancha
            if let Some(s) = c.re.sign() {
                let (a, b) = if s == Ordering::Greater {
                    (lo, hi)
                } else {
                    (hi, lo)
                };
                let r = cabs(&c, p).ok_or("|c|")?.mul_pow2(1);
                return Ok(Val::Opaco {
                    lo: c.re.mul(a, p).sub(&r, p),
                    hi: c.re.mul(b, p).add(&r, p),
                    z,
                    w,
                });
            }
            let lam = Real::from_i64(4).add(&h.mul(&h, p), p).sqrt(p).ok_or("√")?;
            let hn = cabs(&c, p).ok_or("|c|")?.mul(&lam, p);
            Ok(Val::Opaco {
                lo: hn.neg(),
                hi: hn,
                z,
                w,
            })
        }
        (Val::Fin(ez), Val::Opaco { lo, hi, .. }) => {
            // E = X(E_w)·Λ_z con |X(E_w)| = |w| = e^(−π/2·Im E_w) ≤ e^(−π/2·lo)
            let k = decide_k(cx.formas, ez, cx.fid[z], p, cx.pmax)
                .ok_or("Λ en el borde ±2, indecidible")?;
            let lz = lam_k(ez, &k, p);
            if lam_cero(cx.formas, cx.fid[z], &lz, &k)? {
                return Ok(Val::Fin(Complex::zero()));
            }
            // franja entera astronómica: se sabe el tamaño de X(E_w), doblemente pequeño o grande
            let lejos = Real::dyadic(1, 100);
            if lo.sub(&lejos, p).sign() == Some(Ordering::Greater) {
                // |X(E_w)| = e^(−π/2·Im E_w) = e^(−e^κ), κ entre ln(π/2·lo) y ln(π/2·hi)
                let k0 = lo.mul(&half_pi(p + 32), p).ln(p).ok_or("ln lo")?;
                let k1 = hi.mul(&half_pi(p + 32), p).ln(p).ok_or("ln hi")?;
                let f0 = Some(cx.formas.intern(Form::constant((0, 0))));
                return Ok(Val::Casi {
                    e0: Complex::zero(),
                    f0,
                    base: w,
                    c: lz,
                    kappa: k0.clone().widen(k1.sub(&k0, p).mag_upper()),
                    z,
                    w,
                });
            }
            if hi.add(&lejos, p).sign() == Some(Ordering::Less) {
                return Ok(Val::Doble { z, w });
            }
            let mw = lo
                .neg()
                .mul(&half_pi(p + 32), p)
                .exp(p + 32)
                .ok_or("cota demasiado grande")?;
            let hn = mw.mul(&cabs(&lz, p).ok_or("|Λ|")?, p);
            Ok(Val::Opaco {
                lo: hn.neg(),
                hi: hn,
                z,
                w,
            })
        }
        (a, b) => Err(format!("nivel 3: {} ^ {}", kind(a), kind(b))),
    }
}

/// ¿Es |exp(−e^a)| astronómicamente mayor que |exp(−e^b)| (a < b)? Con e^a·(b − a) > e^64 la
/// diferencia de logaritmos tapa cualquier coeficiente moderado (ln|c| < 2^60).
fn domina(a: &Real, b: &Real, p: u64) -> bool {
    let m = b.sub(a, p);
    m.sign() == Some(Ordering::Greater)
        && m.ln(p).is_some_and(|lm| {
            a.add(&lm, p).sub(&Real::from_i64(64), p).sign() == Some(Ordering::Greater)
        })
}

/// 2^59: límite de tamaño (en ln|E|) entre lo normal y lo astronómico o diminuto.
fn grande() -> Real {
    Real::dyadic(1, 59)
}

/// E = exp(l), clasificado: diminuto si Re l ≤ −2^59 demostrado; si no, astronómico.
fn por_tamano(l: Complex, p: u64) -> Val {
    if l.re.add(&grande(), p).sign() == Some(Ordering::Less) {
        Val::Mini(l)
    } else {
        Val::Ast(l)
    }
}

/// E = c·Λ_z con base astronómica: Λ_z = ρ + i·Im E_z, ρ ∈ (−2, 2] desconocido y ln|Im E_z| = lim.
fn ast_por_c(c: &Complex, sg: Ordering, lim: Real, p: u64) -> Result<Val, String> {
    // lim > p: el error de ignorar ρ, 2·e^(−lim), queda por debajo de 2^−p
    if lim.sub(&Real::from_i64(p as i64 + 16), p).sign() != Some(Ordering::Greater) {
        return Err("parte imaginaria de una base astronómica demasiado pequeña".into());
    }
    let lc = ln_any(c, p + 32).ok_or("logaritmo de c")?;
    let mut im = half_pi(p + 32); // ln i = iπ/2
    if sg == Ordering::Less {
        im = im.add(&Real::pi(p + 32), p + 32);
    }
    // ρ cambia ln E en menos de 4·e^(−|Im E|): muy por debajo de 2^−p
    let tiny = Complex::new(Real::zero().widen(Rad::pow2(-(p as i64) - 8)), Real::zero());
    let l2 = lc.add(&Complex::new(lim, im), p).add(&tiny, p);
    Ok(Val::Ast(l2))
}

/// E₀ de un «casi» frente a otro E₀ o a un E normal (con formas): `Distinto` si se separan incluso
/// sumando una perturbación de hasta 2^(−2^58); `Igual` si son el mismo valor exacto.
fn cmp_e0(cx: &mut Ctx, e: &Complex, fe: Option<u32>, e0: &Complex, f0: Option<u32>) -> Cmp {
    if let (Some(a), Some(b)) = (fe, f0)
        && cx.formas.value_key(a) == cx.formas.value_key(b)
    {
        return Cmp::Igual; // E₀ exacto: los valores difieren justo en δ ≠ 0
    }
    let cerca = |x: &Complex| {
        let r = Rad::pow2(-(1 << 58));
        Complex::new(x.re.clone().widen(r), x.im.clone().widen(r))
    };
    if cmp_fin(e, &cerca(e0), cx.p) == Cmp::Distinto {
        return Cmp::Distinto;
    }
    let (Some(a), Some(b)) = (fe, f0) else {
        return Cmp::Supuesto;
    };
    let mut q = 1024;
    while q <= cx.pmax {
        if let (Some(x), Some(y)) = (eval_cached(cx.formas, a, q), eval_cached(cx.formas, b, q))
            && cmp_fin(&x, &cerca(&y), q) == Cmp::Distinto
        {
            return Cmp::Distinto;
        }
        q *= 2;
    }
    Cmp::Supuesto
}

/// |δ| = |c|·e^(−e^κ) ≤ 2^(−2^58): con κ ≥ ln 2^59 basta |c| < 2^(2^57).
fn moderado(c: &Complex) -> bool {
    c.re.mag_upper().add(c.im.mag_upper()).top() < 1 << 57
}

/// Im E fuera de [lo, hi], demostrado (entonces el valor está fuera de la franja de un opaco).
fn outside(e: &Complex, lo: &Real, hi: &Real, p: u64) -> bool {
    e.im.sub(hi, p).sign() == Some(Ordering::Greater)
        || e.im.sub(lo, p).sign() == Some(Ordering::Less)
}

/// Cota superior de |Im E| en la franja: √(1 + lo² + hi²) ≥ máx(|lo|, |hi|) (siempre > 0).
/// `None` si la franja es tan ancha que la bola ya no sabe que la suma es positiva.
fn band_abs(lo: &Real, hi: &Real, p: u64) -> Option<Real> {
    Real::from_i64(1)
        .add(&lo.mul(lo, p), p)
        .add(&hi.mul(hi, p), p)
        .sqrt(p)
}

/// ln|Im E| del valor astronómico `i` (con caché).
fn im_log_c(cx: &mut Ctx, i: usize, l: &Complex) -> Option<(Ordering, Real)> {
    if let Some(v) = cx.imlog.get(&i) {
        return v.clone();
    }
    let v = im_log(l, cx.p);
    cx.imlog.insert(i, v.clone());
    v
}

/// |Im E| astronómico (ln|Im E| bien por encima de log₂|Im E_otro|).
fn ast_far(lg: Option<(Ordering, Real)>, e: &Complex, p: u64) -> bool {
    lg.is_some_and(|(_, lim)| {
        let t = e.im.mag_upper().top().max(0);
        lim.sub(&Real::from_i64(t + 2), p).sign() == Some(Ordering::Greater)
    })
}

/// Contadores de tiempo de las herramientas de separación (con `BF_PROFILE`): llamadas, éxitos y
/// nanosegundos de escalar con más bits (0), la partición E₀ + δ (1) y la evaluación lejana (2).
/// Candidatos que con los bits de la pasada salían libres y se decidieron rehaciendo su subtorre con
/// más bits (ver `recalcular`).
pub static RECALCULADAS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub static PERFIL: [[std::sync::atomic::AtomicU64; 3]; 3] =
    [const { [const { std::sync::atomic::AtomicU64::new(0) }; 3] }; 3];

fn perfil(i: usize, f: impl FnOnce() -> Cmp) -> Cmp {
    use std::sync::atomic::Ordering::Relaxed;
    let t = std::time::Instant::now();
    let r = f();
    PERFIL[i][0].fetch_add(1, Relaxed);
    PERFIL[i][1].fetch_add(u64::from(r == Cmp::Distinto), Relaxed);
    PERFIL[i][2].fetch_add(t.elapsed().as_nanos() as u64, Relaxed);
    r
}

/// Índices (en `im`, ordenado) de los normales que podrían no ser distintos del monstruo `c`; `None`
/// si hay que mirarlos todos. Es un superconjunto de los que [`compare`] no da por distintos: fuera de
/// la franja, Im E ya separa los valores (mismas condiciones que `compare`, con margen).
fn franja_normales(cx: &mut Ctx, c: usize, im: &[f64], especiales: &[usize]) -> Option<Vec<usize>> {
    let p = cx.p;
    let v = cx.vals[c].clone();
    // intervalos cerrados de Im E (en f64) que pueden chocar
    let mut tramos: Vec<(f64, f64)> = vec![];
    // el mismo margen que la ventana de los normales, 1e-9·(1 + |x|): una bola con radio menor que
    // 2^−40 no cuenta como imprecisa (ver `im_imprecisa`), así que cabe en él
    let cerca = |x: f64| (1.0 + x.abs()) * 1e-9;
    match &v {
        Val::Casi { c: k, .. } if !moderado(k) => return None,
        Val::Ast(l) => {
            let (_, lim) = im_log_c(cx, c, l)?;
            // ast_far: distinto si ln|Im E_ast| > top(|Im E|) + 2, con top ≤ log₂|Im E| + 1
            let t = lim.to_f64() - 4.0;
            if !t.is_finite() {
                return None;
            }
            let umbral = if t > 1100.0 {
                f64::INFINITY
            } else {
                2f64.powf(t)
            };
            tramos.push((f64::NEG_INFINITY, -umbral));
            tramos.push((umbral, f64::INFINITY));
        }
        Val::Mini(_) => tramos.push((-cerca(0.0), cerca(0.0))),
        Val::Casi { e0, .. } => {
            if im_imprecisa(e0) {
                return None;
            }
            let x = e0.im.to_f64();
            if !x.is_finite() {
                return None;
            }
            tramos.push((x - cerca(x), x + cerca(x)));
        }
        Val::Opaco { lo, hi, .. } => {
            let (a, b) = (lo.to_f64(), hi.to_f64());
            if !(a.is_finite() && b.is_finite()) {
                return None;
            }
            tramos.push((a - cerca(a), b + cerca(b)));
        }
        _ => return None,
    }
    let mut out: Vec<usize> = especiales.to_vec();
    for (a, b) in tramos {
        if a > b {
            continue;
        }
        let i0 = im.partition_point(|&x| x.total_cmp(&a).is_lt());
        let i1 = im.partition_point(|&x| x.total_cmp(&b).is_le());
        out.extend(i0..i1);
    }
    out.sort_unstable();
    out.dedup();
    let _ = p;
    Some(out)
}

/// Con `BF_CHECK_BAND`, cada franja se contrasta con la comparación completa (lento: para
/// pruebas).
fn comprobar_franja() -> bool {
    static SI: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SI.get_or_init(|| std::env::var_os("BF_CHECK_BAND").is_some())
}

/// Todo normal fuera de `revisar` debe salir distinto de `c` con [`compare`].
#[allow(clippy::too_many_arguments)]
fn comprobar_franja_contra_todos(
    vals: &[Val],
    fid: &[Option<u32>],
    formas: &mut Formas,
    p: u64,
    pmax: u64,
    imlog: &mut std::collections::HashMap<usize, Option<(Ordering, Real)>>,
    c: usize,
    normales: &[usize],
    revisar: &[usize],
) {
    let dentro: std::collections::HashSet<usize> = revisar.iter().copied().collect();
    for (i, &u) in normales.iter().enumerate() {
        if dentro.contains(&i) {
            continue;
        }
        let mut cx = Ctx {
            vals,
            fid,
            formas,
            p,
            pmax,
            imlog,
        };
        assert_eq!(
            compare(&mut cx, c, u),
            Cmp::Distinto,
            "franja: el normal {u} (Im {:e}, {:?}) quedó fuera y no es distinto del monstruo {c} ({}, {:?})",
            vals_fin(vals, u).im.to_f64(),
            vals_fin(vals, u).im.rad().top(),
            kind(&vals[c]),
            match &vals[c] {
                Val::Casi { e0, .. } =>
                    format!("e0 im {:e} rad {}", e0.im.to_f64(), e0.im.rad().top()),
                Val::Opaco { lo, hi, .. } => format!("lo {:e} hi {:e}", lo.to_f64(), hi.to_f64()),
                Val::Ast(l) => format!("ln {:e}", l.re.to_f64()),
                _ => String::new(),
            }
        );
    }
}

/// Compara dos valores.
fn compare(cx: &mut Ctx, a: usize, b: usize) -> Cmp {
    use Val::*;
    let p = cx.p;
    let vals = cx.vals; // préstamo propio: sin copiar los valores
    let (va, vb) = (&vals[a], &vals[b]);
    for v in [va, vb] {
        if let Casi { c, .. } = v
            && !moderado(c)
        {
            return Cmp::Supuesto;
        }
    }
    match (va, vb) {
        (Fin(x), Fin(y)) => cmp_fin(x, y, p),
        (Ast(l), Fin(e)) | (Fin(e), Ast(l)) => {
            let ai = if matches!(va, Ast(_)) { a } else { b };
            let lg = im_log_c(cx, ai, l);
            if ast_far(lg, e, p) {
                Cmp::Distinto
            } else {
                Cmp::Supuesto
            }
        }
        (Ast(l1), Ast(l2)) => {
            let d = l1.sub(l2, p);
            // solo con bolas estrechas: si la fase es desconocida, solaparse no prueba nada
            let narrow = d.im.rad().top() < -16 && d.re.rad().top() < -16;
            if narrow
                && d.re.contains_zero()
                && let Some(t) = d.im.div(&Real::pi(p).mul_pow2(1), p)
            {
                let k = t.round_mid_to_int().unwrap_or_default();
                if t.sub(&Real::from_int(k), p).contains_zero() {
                    return Cmp::Igual;
                }
            }
            match (im_log_c(cx, a, l1), im_log_c(cx, b, l2)) {
                (Some((s1, a1)), Some((s2, a2))) if s1 != s2 || !a1.sub(&a2, p).contains_zero() => {
                    Cmp::Distinto
                }
                _ => Cmp::Supuesto,
            }
        }
        (Opaco { z: z1, w: w1, .. }, Opaco { z: z2, w: w2, .. }) => {
            if z1 == z2 && w1 == w2 {
                Cmp::Igual
            } else {
                Cmp::Supuesto
            }
        }
        (Opaco { lo, hi, .. }, Fin(e)) | (Fin(e), Opaco { lo, hi, .. }) => {
            if outside(e, lo, hi, p) {
                Cmp::Distinto
            } else {
                Cmp::Supuesto
            }
        }
        (Opaco { lo, hi, .. }, Ast(l)) | (Ast(l), Opaco { lo, hi, .. }) => {
            // con fase desconocida, Im E del astronómico podría caer dentro de la franja
            let ai = if matches!(va, Ast(_)) { a } else { b };
            let lg = im_log_c(cx, ai, l);
            match band_abs(lo, hi, p) {
                Some(h) if ast_far(lg, &Complex::new(Real::zero(), h.clone()), p) => Cmp::Distinto,
                _ => Cmp::Supuesto,
            }
        }
        (Casi { e0, .. }, Ast(l)) | (Ast(l), Casi { e0, .. }) => {
            let ai = if matches!(va, Ast(_)) { a } else { b };
            let lg = im_log_c(cx, ai, l);
            if ast_far(lg, e0, p) {
                Cmp::Distinto
            } else {
                Cmp::Supuesto
            }
        }
        (Casi { e0, f0, .. }, Fin(e)) => {
            let fe = cx.fid[b];
            match cmp_e0(cx, e, fe, e0, *f0) {
                Cmp::Supuesto => Cmp::Supuesto,
                _ => Cmp::Distinto, // E₀ distinto, o E₀ igual y δ ≠ 0
            }
        }
        (Fin(e), Casi { e0, f0, .. }) => {
            let fe = cx.fid[a];
            match cmp_e0(cx, e, fe, e0, *f0) {
                Cmp::Supuesto => Cmp::Supuesto,
                _ => Cmp::Distinto,
            }
        }
        (Casi { e0, .. }, Opaco { lo, hi, .. }) | (Opaco { lo, hi, .. }, Casi { e0, .. }) => {
            if outside(e0, lo, hi, p) {
                Cmp::Distinto
            } else {
                Cmp::Supuesto
            }
        }
        (
            Casi {
                e0: e1,
                f0: f1,
                base: b1,
                c: c1,
                kappa: k1,
                z: z1,
                w: w1,
            },
            Casi {
                e0: e2,
                f0: f2,
                base: b2,
                c: c2,
                kappa: k2,
                z: z2,
                w: w2,
            },
        ) => {
            if z1 == z2 && w1 == w2 {
                return Cmp::Igual;
            }
            match cmp_e0(cx, e1, *f1, e2, *f2) {
                Cmp::Distinto => Cmp::Distinto,
                Cmp::Supuesto => Cmp::Supuesto,
                Cmp::Igual => {
                    // mismo E₀ exacto: decide δ
                    if b1 == b2 {
                        if cmp_c(c1, c2, p) {
                            Cmp::Igual // sospechosa: los números no las distinguen
                        } else {
                            Cmp::Distinto
                        }
                    } else {
                        // bases distintas: |δ| ~ e^(−e^κ); si κ difiere en m con κ + ln m > 64,
                        // los tamaños difieren en un factor astronómico
                        let d = k1.sub(k2, p);
                        let (lo, m) = match d.sign() {
                            Some(Ordering::Greater) => (k2, d),
                            Some(Ordering::Less) => (k1, d.neg()),
                            // mismo tamaño con bolas estrechas: sospechosa
                            _ if d.rad().top() < -16 => return Cmp::Igual,
                            _ => return Cmp::Supuesto,
                        };
                        match m.ln(p) {
                            Some(lm)
                                if lo.add(&lm, p).sub(&Real::from_i64(64), p).sign()
                                    == Some(Ordering::Greater) =>
                            {
                                Cmp::Distinto
                            }
                            _ => Cmp::Supuesto,
                        }
                    }
                }
            }
        }
        (Mini(l1), Mini(l2)) => {
            // los dos diminutos: iguales solo si l₁ − l₂ es múltiplo de 2πi
            let d = l1.sub(l2, p);
            if !d.re.contains_zero() {
                return Cmp::Distinto;
            }
            if d.im.rad().top() >= -16 || d.re.rad().top() >= -16 {
                return Cmp::Supuesto; // fase desconocida
            }
            let vueltas = d.im.div(&Real::pi(p).mul_pow2(1), p);
            match vueltas.and_then(|t| Some((t.round_mid_to_int()?, t))) {
                Some((k, t)) if !t.sub(&Real::from_int(k.clone()), p).contains_zero() => {
                    Cmp::Distinto
                }
                Some(_) => Cmp::Igual, // sospechosa
                None => Cmp::Supuesto,
            }
        }
        (Mini(l), Casi { e0, f0, kappa, .. }) | (Casi { e0, f0, kappa, .. }, Mini(l)) => {
            let uno = Some(cx.formas.intern(Form::constant((0, 0))));
            match cmp_e0(cx, e0, *f0, &Complex::zero(), uno) {
                // los dos casi 1: |E| = e^(−|Re l|) frente a |c|·e^(−e^κ)
                Cmp::Igual => match l.re.neg().ln(p) {
                    Some(kl) if domina(&kl, kappa, p) || domina(kappa, &kl, p) => Cmp::Distinto,
                    _ => Cmp::Supuesto,
                },
                r => r,
            }
        }
        (Mini(_), Fin(e)) | (Fin(e), Mini(_)) => {
            let fe = cx.fid[if matches!(va, Fin(_)) { a } else { b }];
            let uno = Some(cx.formas.intern(Form::constant((0, 0))));
            match cmp_e0(cx, e, fe, &Complex::zero(), uno) {
                Cmp::Supuesto => Cmp::Supuesto,
                _ => Cmp::Distinto, // lejos de 1, o exactamente 1 (y E ≠ 0)
            }
        }
        (Mini(_), Ast(l)) | (Ast(l), Mini(_)) => {
            let ai = if matches!(va, Ast(_)) { a } else { b };
            let lg = im_log_c(cx, ai, l);
            if ast_far(lg, &Complex::from_i64(0, 1), p) {
                Cmp::Distinto
            } else {
                Cmp::Supuesto
            }
        }
        (Mini(_), Opaco { lo, hi, .. }) | (Opaco { lo, hi, .. }, Mini(_)) => {
            let r = Real::zero().widen(Rad::pow2(-(1 << 58)));
            if outside(&Complex::new(Real::zero(), r), lo, hi, p) {
                Cmp::Distinto
            } else {
                Cmp::Supuesto
            }
        }
        (Doble { z: z1, w: w1 }, Doble { z: z2, w: w2 }) if z1 == z2 && w1 == w2 => Cmp::Igual,
        _ => Cmp::Supuesto,
    }
}

fn cmp_c(a: &Complex, b: &Complex, p: u64) -> bool {
    let d = a.sub(b, p);
    d.re.contains_zero() && d.im.contains_zero()
}

/// La torre con sus paréntesis; `orig[i]` = (base, exponente) del valor i (el 0 es la letra i).
fn torre(orig: &[(usize, usize)], i: usize) -> String {
    if i == 0 {
        return "i".into();
    }
    let (z, w) = orig[i];
    format!("({}^{})", torre(orig, z), torre(orig, w))
}

/// Una clase exportada: torre (notación prefija), tipo y, si es normal, (Re E, Im E) aproximado.
pub type Representante = (String, &'static str, Option<(f64, f64)>);

/// Si está activo, cada [`Termino`] guarda sus representantes (para `torres … exportar=`).
pub static EXPORTAR: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Avance del cálculo en curso, para la barra de `torres`: nivel, fase (1 generar, 2 separar
/// normales, 3 comparar monstruos) y cuántos de cuántos van hechos en esa fase.
pub static AV_N: AtomicUsize = AtomicUsize::new(0);
pub static AV_FASE: AtomicUsize = AtomicUsize::new(0);
pub static AV_HECHO: AtomicUsize = AtomicUsize::new(0);
pub static AV_TOTAL: AtomicUsize = AtomicUsize::new(0);
/// Bits de la evaluación lejana en curso (0 si no hay): un solo par gigante puede tardar minutos.
pub static AV_LEJANA: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Segundos de cada fase en el nivel anterior (bits de f64), para estimar lo que queda.
pub static AV_PREVIO: [std::sync::atomic::AtomicU64; 3] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 3];
/// Pausa pedida (Ctrl+C): con guardado, se guarda en cuanto se puede y [`calcular_guardando`] acaba
/// con `Err(PAUSADO)`.
pub static PAUSA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// El error de [`calcular_guardando`] cuando se pausa.
pub const PAUSADO: &str = "pausado";

fn avance(n: usize, fase: usize, hecho: usize, total: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    AV_N.store(n, Relaxed);
    AV_FASE.store(fase, Relaxed);
    AV_TOTAL.store(total, Relaxed);
    AV_HECHO.store(hecho, Relaxed);
}

fn pausa() -> bool {
    PAUSA.load(std::sync::atomic::Ordering::Relaxed)
}

/// Pares de torres (notación prefija) sorteados en un nivel.
#[derive(Clone, Debug, Default)]
pub struct Muestras {
    /// Candidato y representante fusionados por forma exacta (deben valer lo mismo).
    pub fusiones: Vec<(String, String)>,
    /// Clase nueva y la anterior más cercana en Im E (deben ser distintas).
    pub vecinas: Vec<(String, String)>,
    /// Casi-igualdades que solo separaron más bits o la partición E₀ + δ.
    pub casi: Vec<(String, String)>,
}

/// Muestreo por reservorio: `cap` elementos al azar de una secuencia de longitud desconocida, y el
/// texto solo se construye para los que entran.
struct Reserva {
    cap: usize,
    vistos: usize,
    items: Vec<(String, String)>,
    rng: crate::rng::Rng,
}

impl Default for Reserva {
    fn default() -> Reserva {
        Reserva::new(0, 0)
    }
}

impl Reserva {
    fn new(cap: usize, seed: u64) -> Reserva {
        Reserva {
            cap,
            vistos: 0,
            items: vec![],
            rng: crate::rng::Rng::new(seed),
        }
    }
    fn push(&mut self, f: impl FnOnce() -> (String, String)) {
        self.vistos += 1;
        if self.items.len() < self.cap {
            self.items.push(f());
        } else {
            let j = self.rng.below(self.vistos as u64) as usize;
            if j < self.cap {
                self.items[j] = f();
            }
        }
    }
}

/// La torre en notación prefija: `^zw` es z^w.
fn prefija(orig: &[(usize, usize)], i: usize) -> String {
    if i == 0 {
        return "i".into();
    }
    let (z, w) = orig[i];
    format!("^{}{}", prefija(orig, z), prefija(orig, w))
}

fn kind(v: &Val) -> &'static str {
    match v {
        Val::Fin(_) => "normal",
        Val::Ast(_) => "astronómico",
        Val::Mini(_) => "casi 1 (mini)",
        Val::Opaco { .. } => "opaco",
        Val::Casi { e0, .. } if e0.re.contains_zero() && e0.im.contains_zero() => "casi 1",
        Val::Casi { .. } => "casi normal",
        Val::Doble { .. } => "doble",
        Val::Libre { .. } => "libre",
    }
}

/// |Re E| > 2 demostrado (entonces el entero de rama de E no es 0).
fn re_grande(v: &Val) -> bool {
    let p = 256;
    match v {
        Val::Fin(e) => e.re.mag_lower_gt(2),
        // Re E = e^(Re l)·cos(Im l): con la fase conocida y Re l grande
        Val::Ast(l) => {
            l.re.sub(&Real::from_i64(200), p).sign() == Some(Ordering::Greater)
                && l.im.rad().top() < 0
                && l.im
                    .sin_cos(p)
                    .is_some_and(|(_, c)| c.mag_lower_gt_pow2(-100))
        }
        _ => false,
    }
}

/// Forma exacta de E(z^w) = X(E_w)·(E_z − 4k). Si k no se puede calcular, va como símbolo.
fn form_of(
    formas: &mut Formas,
    vals: &[Val],
    fid: &[Option<u32>],
    z: usize,
    w: usize,
    p: u64,
    pmax: u64,
) -> Option<u32> {
    let (Some(fz), Some(fw)) = (fid[z], fid[w]) else {
        return None;
    };
    let k = match &vals[z] {
        Val::Fin(ez) => decide_k(formas, ez, fid[z], p, pmax),
        Val::Mini(_) => Some(Int::zero()), // |E_z| < 1
        // E = E₀ + δ con E₀ lejos del borde: el mismo k que E₀
        Val::Casi { e0, f0, .. } => decide_k(formas, e0, *f0, p, pmax),
        _ => None,
    };
    let lam = match k {
        Some(k) => formas.minus_4k(formas.get(fz), &k),
        // k desconocido: símbolo entero (y si |Re E_z| > 2 consta, K ≠ 0)
        None => formas.lambda_simbolico(fz, re_grande(&vals[z])),
    };
    let f = formas.times_x(fw, &lam);
    Some(formas.intern(f))
}

/// Calcula a(1..=nmax) con `p` bits. Devuelve los términos calculados; si un nivel se sale del
/// método, para ahí con el motivo.
pub fn calcular(nmax: usize, p: u64) -> (Vec<Termino>, Option<String>) {
    calcular_hasta(nmax, p, 16384)
}

/// Como [`calcular`], con `pmax` bits como máximo al reevaluar casi-igualdades desde las formas.
pub fn calcular_hasta(nmax: usize, p: u64, pmax: u64) -> (Vec<Termino>, Option<String>) {
    match calcular_guardando(nmax, p, pmax, None) {
        Ok(r) => r,
        Err(e) => (vec![], Some(e)),
    }
}

/// Dónde y cada cuánto guardar el avance de [`calcular_guardando`].
pub struct Guardado {
    /// Archivo del estado. Si existe al empezar, se retoma desde él.
    pub ruta: std::path::PathBuf,
    /// Tiempo mínimo entre dos guardados dentro de un nivel.
    pub cada: std::time::Duration,
    /// Solo para pruebas: tras este número de guardados, se interrumpe como si se cortara la luz.
    pub parar_tras: Option<usize>,
}

/// Estado completo del cálculo: lo que hace falta para retomarlo exactamente donde se quedó.
struct Estado {
    p: u64,
    pmax: u64,
    formas: Formas,
    vals: Vec<Val>,
    fid: Vec<Option<u32>>,
    orig: Vec<(usize, usize)>,
    sets: Vec<Vec<usize>>,
    out: Vec<Termino>,
    /// Nivel en curso (o el siguiente, si `nivel` es `None`).
    n: usize,
    nivel: Option<Nivel>,
}

/// Trabajo de un nivel a medias. `fase` 1: separando normales (siguiente: `fin[i_fin]`); 2:
/// comparando monstruos (siguiente: `rest[i_rest]`).
#[derive(Default)]
struct Nivel {
    fase: u8,
    t_gen: f64,
    t_norm: f64,
    t_mon: f64,
    total: usize,
    motivos: std::collections::BTreeMap<String, usize>,
    fin: Vec<usize>,
    i_fin: usize,
    rest: Vec<usize>,
    i_rest: usize,
    keys: std::collections::HashMap<u32, usize>,
    uniq: Vec<usize>,
    start: usize,
    pares: Vec<(usize, usize)>,
    anchos: Vec<usize>,
    m_fus: Reserva,
    m_vec: Reserva,
    m_casi: Reserva,
    demostradas: usize,
    contradicciones: usize,
    separadas: usize,
    // fase 2
    apartados: std::collections::BTreeSet<usize>,
    numericas: usize,
    sin_separar: Vec<String>,
    normales: usize,
    supuestos: Vec<String>,
    monstruos: usize,
    tipos: Vec<&'static str>,
    dudas: Vec<Option<Vec<usize>>>,
    sospechosas: Vec<String>,
    candidatos_monstruo: Vec<(String, usize)>,
    por_rama: usize,
    indecisos: usize,
}

const MARCA: &str = "bforthen-a198683-estado-1";

impl Estado {
    fn nuevo(p: u64, pmax: u64) -> Estado {
        let mut formas = Formas::new();
        let uno = formas.intern(Form::constant((1, 0)));
        Estado {
            p,
            pmax,
            formas,
            vals: vec![Val::Fin(Complex::from_i64(1, 0))],
            fid: vec![Some(uno)],
            orig: vec![(0, 0)],
            sets: vec![vec![], vec![0]],
            out: vec![Termino {
                n: 1,
                valor: 1,
                candidatos: 1,
                monstruos: 0,
                indecisos: 0,
                cota: 1,
                sospechosas: vec![],
                candidatos_monstruo: vec![],
                muestras: Muestras::default(),
                segundos: [0.0; 3],
                representantes: vec![],
                por_rama: 0,
                tipos: vec![],
                supuestos: vec![],
                iguales_demostradas: 0,
                iguales_numericas: 0,
                sin_separar: vec![],
                contradicciones: 0,
                separadas_con_mas_bits: 0,
            }],
            n: 2,
            nivel: None,
        }
    }

    /// Escribe el estado por partes (mismo formato que lee [`Estado::leer`]).
    fn volcar<W: std::io::Write>(
        &self,
        v: &mut crate::checkpoint::Volcado<W>,
    ) -> std::io::Result<()> {
        v.put(&MARCA.to_string())?;
        v.put(&self.p)?;
        v.put(&self.pmax)?;
        self.formas.volcar(v)?;
        v.put_vec(&self.vals)?;
        v.put_vec(&self.fid)?;
        v.put_vec(&self.orig)?;
        v.put_vec(&self.sets)?;
        v.put_vec(&self.out)?;
        v.put(&self.n)?;
        v.put(&self.nivel)
    }

    fn leer(datos: &[u8], p: u64, pmax: u64) -> Result<Estado, String> {
        use crate::checkpoint::Bin;
        let r = &mut &datos[..];
        let mal = || "estado guardado ilegible o de otra versión".to_string();
        if String::get(r).ok_or_else(mal)? != MARCA {
            return Err(mal());
        }
        let (pp, pm) = (u64::get(r).ok_or_else(mal)?, u64::get(r).ok_or_else(mal)?);
        if (pp, pm) != (p, pmax) {
            return Err(format!(
                "el estado guardado es de {pp} bits (máx. {pm}), no de {p} (máx. {pmax})"
            ));
        }
        Ok(Estado {
            p,
            pmax,
            formas: Bin::get(r).ok_or_else(mal)?,
            vals: Bin::get(r).ok_or_else(mal)?,
            fid: Bin::get(r).ok_or_else(mal)?,
            orig: Bin::get(r).ok_or_else(mal)?,
            sets: Bin::get(r).ok_or_else(mal)?,
            out: Bin::get(r).ok_or_else(mal)?,
            n: Bin::get(r).ok_or_else(mal)?,
            nivel: Bin::get(r).ok_or_else(mal)?,
        })
    }
}

/// Lleva la cuenta de los guardados (y del tiempo desde el último).
struct Guardador<'a> {
    g: Option<&'a Guardado>,
    ultimo: std::time::Instant,
    hechos: usize,
}

impl Guardador<'_> {
    /// Guarda si toca (o si `ya`); `Err` si hay que interrumpir (pruebas) o no se pudo escribir.
    fn quizas(&mut self, e: &Estado, ya: bool) -> Result<(), String> {
        let Some(g) = self.g else {
            return Ok(());
        };
        if !ya && !pausa() && self.ultimo.elapsed() < g.cada {
            return Ok(());
        }
        crate::checkpoint::escribir_atomico_con(&g.ruta, |v| e.volcar(v))
            .map_err(|x| format!("no se pudo guardar el avance en {}: {x}", g.ruta.display()))?;
        self.ultimo = std::time::Instant::now();
        self.hechos += 1;
        if g.parar_tras.is_some_and(|k| self.hechos >= k) {
            return Err("interrumpido (prueba)".into());
        }
        if pausa() {
            return Err(PAUSADO.into());
        }
        Ok(())
    }
}

/// [`calcular_hasta`] guardando el avance en `g` (si se da) cada `g.cada` y al acabar cada nivel. Si
/// el archivo ya existe, retoma desde él: el resultado es el mismo que sin cortes.
pub fn calcular_guardando(
    nmax: usize,
    p: u64,
    pmax: u64,
    g: Option<&Guardado>,
) -> Result<(Vec<Termino>, Option<String>), String> {
    evals_clear();
    let mut e = match g.filter(|g| g.ruta.exists()) {
        Some(g) => {
            let datos = std::fs::read(&g.ruta).map_err(|x| x.to_string())?;
            Estado::leer(&datos, p, pmax)?
        }
        None => Estado::nuevo(p, pmax),
    };
    let mut guardador = Guardador {
        g,
        ultimo: std::time::Instant::now(),
        hechos: 0,
    };
    let mut imlog = std::collections::HashMap::new();
    while e.n <= nmax {
        let n = e.n;
        if let Some(t) = e.out.last() {
            for (a, s) in AV_PREVIO.iter().zip(t.segundos) {
                a.store(s.to_bits(), std::sync::atomic::Ordering::Relaxed);
            }
        }
        let mut nv = match e.nivel.take() {
            Some(nv) => nv,
            None => generar_nivel(&mut e, n, &mut imlog, g.is_some())?,
        };
        if nv.fase == 1 {
            separar_normales(&mut e, &mut nv, &mut guardador)?;
        }
        comparar_monstruos(&mut e, &mut nv, &mut imlog, &mut guardador)?;
        cerrar_nivel(&mut e, n, nv);
        guardador.quizas(&e, true)?;
    }
    Ok((e.out.into_iter().take(nmax.max(1)).collect(), None))
}

fn im_de(vals: &[Val], i: usize) -> f64 {
    match &vals[i] {
        Val::Fin(e) => e.im.to_f64(),
        _ => 0.0,
    }
}

/// Bits que pediría z^w para no perder la fase: con un operando astronómico de ln ≈ 2^m (o un
/// exponente normal de ≈ 2^m), unos m + 128. `None` si ningún operando lo dice.
fn bits_pedidos(vals: &[Val], z: usize, w: usize) -> Option<u64> {
    let tam = |v: &Val| match v {
        Val::Fin(x) | Val::Ast(x) => Some(x.re.top().max(x.im.top()).unwrap_or(0).max(0) as u64),
        _ => None,
    };
    let m = tam(&vals[z]).into_iter().chain(tam(&vals[w])).max()?;
    Some(m + 128)
}

/// z^w recalculado con `q` bits desde la letra i: rehace con `q` bits toda la subtorre de z y de w
/// (por `orig`) y la potencia final. Para cuando con los bits de la pasada la fase no se decide;
/// las bolas siguen siendo rigurosas, así que lo que salga vale.
fn recalcular(
    orig: &[(usize, usize)],
    fid: &[Option<u32>],
    formas: &mut Formas,
    z: usize,
    w: usize,
    q: u64,
    pmax: u64,
) -> Result<Val, String> {
    struct L<'a> {
        orig: &'a [(usize, usize)],
        fid0: &'a [Option<u32>],
        vals: Vec<Val>,
        fid: Vec<Option<u32>>,
        idx: std::collections::HashMap<usize, usize>,
        imlog: std::collections::HashMap<usize, Option<(Ordering, Real)>>,
    }
    fn pot(
        l: &mut L,
        formas: &mut Formas,
        a: usize,
        b: usize,
        q: u64,
        pmax: u64,
    ) -> Result<Val, String> {
        let (ja, jb) = (sub(l, formas, a, q, pmax)?, sub(l, formas, b, q, pmax)?);
        let mut cx = Ctx {
            vals: &l.vals,
            fid: &l.fid,
            formas,
            p: q,
            pmax,
            imlog: &mut l.imlog,
        };
        power(&mut cx, ja, jb)
    }
    fn sub(l: &mut L, formas: &mut Formas, i: usize, q: u64, pmax: u64) -> Result<usize, String> {
        if let Some(&j) = l.idx.get(&i) {
            return Ok(j);
        }
        let (a, b) = l.orig[i];
        let v = pot(l, formas, a, b, q, pmax)?;
        let v = afinar(v, l.fid0[i], formas, q, pmax);
        l.vals.push(v);
        l.fid.push(l.fid0[i]);
        l.idx.insert(i, l.vals.len() - 1);
        Ok(l.vals.len() - 1)
    }
    let mut l = L {
        orig,
        fid0: fid,
        vals: vec![Val::Fin(Complex::from_i64(1, 0))],
        fid: vec![fid[0]],
        idx: [(0, 0)].into(),
        imlog: Default::default(),
    };
    pot(&mut l, formas, z, w, q, pmax)
}

/// Fase 0: los candidatos z^w del nivel n, ya clasificados (normales ordenados por Im E).
fn generar_nivel(
    e: &mut Estado,
    n: usize,
    imlog: &mut std::collections::HashMap<usize, Option<(Ordering, Real)>>,
    pausable: bool,
) -> Result<Nivel, String> {
    let (p, pmax) = (e.p, e.pmax);
    let t = std::time::Instant::now();
    let esperados: usize = (1..n).map(|k| e.sets[k].len() * e.sets[n - k].len()).sum();
    avance(n, 1, 0, esperados);
    let mut cand: Vec<usize> = vec![];
    let mut motivos: std::collections::BTreeMap<String, usize> = Default::default();
    for k in 1..n {
        for zi in 0..e.sets[k].len() {
            for wi in 0..e.sets[n - k].len() {
                let (z, w) = (e.sets[k][zi], e.sets[n - k][wi]);
                let r = {
                    let mut cx = Ctx {
                        vals: &e.vals,
                        fid: &e.fid,
                        formas: &mut e.formas,
                        p,
                        pmax,
                        imlog,
                    };
                    power(&mut cx, z, w)
                };
                // fuera del método con estos bits: si un operando es tan grande que con más bits
                // se decidiría, se rehace la subtorre con los que pida (hasta pmax)
                let r = match (r, bits_pedidos(&e.vals, z, w)) {
                    (Err(m), Some(b)) if b > p && b <= pmax => {
                        let q = b.next_power_of_two();
                        let r2 = recalcular(&e.orig, &e.fid, &mut e.formas, z, w, q, pmax);
                        if r2.is_ok() {
                            RECALCULADAS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                        r2.map_err(|_| m)
                    }
                    (r, _) => r,
                };
                let (v, f) = match r {
                    Ok(v) => (v, form_of(&mut e.formas, &e.vals, &e.fid, z, w, p, pmax)),
                    Err(m) => {
                        // fuera del método: valor libre (no afirma nada, siempre indeciso)
                        *motivos.entry(m).or_default() += 1;
                        (
                            Val::Libre { z, w },
                            form_of(&mut e.formas, &e.vals, &e.fid, z, w, p, pmax),
                        )
                    }
                };
                let v = afinar(v, f, &mut e.formas, p, pmax);
                e.orig.push((z, w));
                e.vals.push(v);
                e.fid.push(f);
                cand.push(e.vals.len() - 1);
                avance(n, 1, cand.len(), esperados);
                // la generación no se guarda a medias: al pausar se pierde solo la de este nivel
                if pausable && pausa() {
                    return Err(PAUSADO.into());
                }
            }
        }
    }
    let total = cand.len();
    let (mut fin, rest): (Vec<usize>, Vec<usize>) = cand
        .into_iter()
        .partition(|&i| matches!(e.vals[i], Val::Fin(_)));
    fin.sort_by(|&a, &b| im_de(&e.vals, a).total_cmp(&im_de(&e.vals, b)));
    Ok(Nivel {
        fase: 1,
        t_gen: t.elapsed().as_secs_f64(),
        total,
        motivos,
        fin,
        rest,
        // muestras al azar (reproducibles) para el contraste en Ada
        m_fus: Reserva::new(1000, 0xF05 ^ n as u64),
        m_vec: Reserva::new(1000, 0xBEC ^ n as u64),
        m_casi: Reserva::new(1000, 0xCA5 ^ n as u64),
        ..Default::default()
    })
}

/// Fase 1: normales, en orden de Im E, contra los cercanos.
fn separar_normales(
    e: &mut Estado,
    nv: &mut Nivel,
    guardador: &mut Guardador,
) -> Result<(), String> {
    let (p, pmax) = (e.p, e.pmax);
    let t = std::time::Instant::now();
    while nv.i_fin < nv.fin.len() {
        let c = nv.fin[nv.i_fin];
        {
            let (formas, vals, fid, orig) = (&mut e.formas, &e.vals, &e.fid, &e.orig);
            let im = |i: usize| im_de(vals, i);
            let key = fid[c].map(|f| formas.value_key(f));
            // 1) misma forma exacta: igualdad demostrada (y las bolas deben estar de acuerdo)
            if let Some(&u) = key.and_then(|k| nv.keys.get(&k)) {
                nv.m_fus.push(|| (prefija(orig, c), prefija(orig, u)));
                nv.demostradas += 1;
                if cmp_fin(vals_fin(vals, c), vals_fin(vals, u), p) == Cmp::Distinto {
                    nv.contradicciones += 1;
                }
            } else {
                // 2) bolas
                let ci = im(c);
                while nv.start < nv.uniq.len()
                    && im(nv.uniq[nv.start]) < ci - 1e-9 * (1.0 + ci.abs())
                {
                    nv.start += 1;
                }
                // fuera de la ventana Im E ya los separa, salvo que una de las dos sea imprecisa
                let todo = im_imprecisa(vals_fin(vals, c));
                let lejos: Vec<usize> = if todo {
                    nv.uniq[..nv.start].to_vec()
                } else {
                    nv.anchos
                        .iter()
                        .copied()
                        .filter(|&i| i < nv.start)
                        .map(|i| nv.uniq[i])
                        .collect()
                };
                if todo {
                    nv.anchos.push(nv.uniq.len());
                }
                // una bola ancha choca con casi todo lo anterior, y separar cada par a mano cuesta
                // dos evaluaciones (n = 18: más de un millón de pares, unas 20 h). Se afina c una
                // sola vez desde su forma: lo que esa bola separe es justo lo que `escalate`
                // separaría (con más bits la bola solo encoge), y se cuenta igual
                let fina = match (todo, fid[c]) {
                    (true, Some(fc)) => bola_fina(formas, fc, pmax),
                    _ => None,
                };
                for &u in lejos.iter().chain(&nv.uniq[nv.start..]) {
                    if cmp_fin(vals_fin(vals, c), vals_fin(vals, u), p) != Cmp::Igual {
                        continue;
                    }
                    if let Some(x) = &fina
                        && fid[u].is_some()
                        && cmp_fin(x, vals_fin(vals, u), p) == Cmp::Distinto
                    {
                        nv.m_casi.push(|| (prefija(orig, c), prefija(orig, u)));
                        nv.separadas += 1;
                        continue;
                    }
                    // formas distintas: puede ser una casi-igualdad (p. ej. 1 − 10^−1299)
                    if let (Some(fc), Some(fu)) = (fid[c], fid[u])
                        && (perfil(0, || escalate(formas, fc, fu, pmax)) == Cmp::Distinto
                            || perfil(1, || casi_cmp(formas, fc, fu, pmax)) == Cmp::Distinto
                            || perfil(2, || escalate_far(formas, fc, fu)) == Cmp::Distinto)
                    {
                        nv.m_casi.push(|| (prefija(orig, c), prefija(orig, u)));
                        nv.separadas += 1;
                        continue;
                    }
                    // nada lo separa ni lo iguala (formas distintas): nunca se fusiona sin
                    // demostración
                    nv.pares.push((c, u));
                }
                // el vecino más cercano en Im E: la separación más ajustada (solo si lo separan las
                // bolas: los separados con más bits van en las casi-iguales)
                if let Some(&u) = nv.uniq.last()
                    && cmp_fin(vals_fin(vals, c), vals_fin(vals, u), p) == Cmp::Distinto
                {
                    nv.m_vec.push(|| (prefija(orig, c), prefija(orig, u)));
                }
                if let Some(k) = key {
                    nv.keys.insert(k, c);
                }
                nv.uniq.push(c);
            }
        }
        nv.i_fin += 1;
        avance(e.n, 2, nv.i_fin, nv.fin.len());
        if guardador.g.is_some()
            && (pausa() || guardador.ultimo.elapsed() >= guardador.g.unwrap().cada)
        {
            nv.t_norm += t.elapsed().as_secs_f64();
            let tt = std::time::Instant::now();
            e.nivel = Some(std::mem::take(nv));
            let r = guardador.quizas(e, false);
            *nv = e.nivel.take().expect("nivel en curso");
            r?;
            nv.t_norm -= tt.elapsed().as_secs_f64();
        }
    }
    nv.t_norm += t.elapsed().as_secs_f64();
    // apartando estos pocos valores, los demás normales quedan separados dos a dos
    nv.apartados = apartar(&nv.pares);
    nv.numericas = nv.apartados.len();
    nv.sin_separar = nv
        .apartados
        .iter()
        .map(|&a| {
            let k = nv.pares.iter().filter(|x| x.0 == a || x.1 == a).count();
            format!("{} (de {k} valores)", prefija(&e.orig, a))
        })
        .collect();
    nv.normales = nv.uniq.len();
    // cada normal sin separar puede coincidir, como mucho, con una clase
    nv.indecisos = nv.numericas;
    if nv.numericas > 0 {
        nv.supuestos.push(format!(
            "{} valores normales que nada separa de otros (formas distintas, sin igualdad \
             demostrada): contados como distintos",
            nv.numericas
        ));
    }
    nv.fase = 2;
    Ok(())
}

/// Fase 2: monstruos, contra los normales de su franja y contra los monstruos anteriores.
fn comparar_monstruos(
    e: &mut Estado,
    nv: &mut Nivel,
    imlog: &mut std::collections::HashMap<usize, Option<(Ordering, Real)>>,
    guardador: &mut Guardador,
) -> Result<(), String> {
    let (p, pmax) = (e.p, e.pmax);
    let t = std::time::Instant::now();
    let normales = nv.normales;
    // Im E de los normales en el orden de uniq (ordenados por Im E) y los que hay que mirar siempre:
    // Im E imprecisa o fuera del rango de f64 (se recalculan al retomar)
    let im_normales: Vec<f64> = nv.uniq[..normales]
        .iter()
        .map(|&u| im_de(&e.vals, u))
        .collect();
    let especiales: Vec<usize> = (0..normales)
        .filter(|&i| !im_normales[i].is_finite() || im_imprecisa(vals_fin(&e.vals, nv.uniq[i])))
        .collect();
    let mut es_especial = vec![false; normales];
    for &i in &especiales {
        es_especial[i] = true;
    }
    while nv.i_rest < nv.rest.len() {
        let c = nv.rest[nv.i_rest];
        nv.i_rest += 1;
        avance(e.n, 3, nv.i_rest, nv.rest.len());
        let t_c = std::time::Instant::now();
        let mut traza = (0usize, false);
        let (formas, vals, fid, orig) = (&mut e.formas, &e.vals, &e.fid, &e.orig);
        let key = fid[c].map(|f| formas.value_key(f));
        let igual = key.and_then(|k| nv.keys.get(&k).copied());
        nv.candidatos_monstruo
            .push((prefija(orig, c), igual.unwrap_or(c)));
        if igual.is_some() {
            nv.demostradas += 1;
        } else {
            let mut sup = 0usize;
            let mut duda = Some(vec![]);
            // normales que pueden no ser distintos de c (el resto lo son por Im E) y todos los
            // monstruos anteriores
            let franja = {
                let mut cx = Ctx {
                    vals,
                    fid,
                    formas,
                    p,
                    pmax,
                    imlog,
                };
                franja_normales(&mut cx, c, &im_normales, &especiales)
            };
            let revisar: Vec<usize> = match &franja {
                None => (0..nv.uniq.len()).collect(),
                Some(v) => v.iter().copied().chain(normales..nv.uniq.len()).collect(),
            };
            traza = (revisar.len(), franja.is_none());
            if comprobar_franja() && franja.is_some() {
                comprobar_franja_contra_todos(
                    vals,
                    fid,
                    formas,
                    p,
                    pmax,
                    imlog,
                    c,
                    &nv.uniq[..normales],
                    &revisar,
                );
            }
            // un opaco solo se separa de un normal si Im E cae fuera de [lo, hi]: los normales de
            // bola estrecha claramente dentro (con el margen de la franja) salen siempre «sin
            // decidir» y se cuentan sin compararlos uno a uno (n = 18: 960 000 por opaco, 2 s)
            // (con lo/hi fuera del rango de f64 se compara con todos, y la cota se recorta a ±10^300:
            // un normal por encima sigue comparándose uno a uno)
            let dentro = match &vals[c] {
                Val::Opaco { lo, hi, .. } => {
                    let tope = |x: f64| x.clamp(-1e300, 1e300);
                    let (a, b) = (tope(lo.to_f64()), tope(hi.to_f64()));
                    let (a, b) = (a + (1.0 + a.abs()) * 1e-9, b - (1.0 + b.abs()) * 1e-9);
                    if a.is_finite() && b.is_finite() && a <= b {
                        let i0 = im_normales.partition_point(|&x| x.total_cmp(&a).is_lt());
                        let i1 = im_normales.partition_point(|&x| x.total_cmp(&b).is_le());
                        i0..i1
                    } else {
                        0..0
                    }
                }
                _ => 0..0,
            };
            for iu in revisar {
                let u = nv.uniq[iu];
                let r = {
                    let mut cx = Ctx {
                        vals,
                        fid,
                        formas,
                        p,
                        pmax,
                        imlog,
                    };
                    if dentro.contains(&iu) && !es_especial[iu] {
                        if comprobar_franja() {
                            assert_ne!(
                                compare(&mut cx, c, u),
                                Cmp::Distinto,
                                "opaco: un normal de dentro salió distinto"
                            );
                        }
                        Cmp::Supuesto
                    } else {
                        compare(&mut cx, c, u)
                    }
                };
                // dos monstruos con formas que difieren en un entero de rama: distintos
                let r = if r != Cmp::Distinto
                    && iu >= normales
                    && let (Some(a), Some(b)) = (fid[c], fid[u])
                    && formas.distintos_por_rama(
                        a,
                        b,
                        r == Cmp::Igual
                            && matches!((&vals[c], &vals[u]), (Val::Casi { .. }, Val::Casi { .. })),
                    ) {
                    nv.por_rama += 1;
                    Cmp::Distinto
                } else {
                    r
                };
                match r {
                    // igualdad solo numérica: no se fusiona, cuenta como indecidible
                    r @ (Cmp::Igual | Cmp::Supuesto) => {
                        sup += 1;
                        if r == Cmp::Igual {
                            let ver = |i: usize| format!("{} [{}]", torre(orig, i), kind(&vals[i]));
                            nv.sospechosas.push(format!("{} y {}", ver(u), ver(c)));
                        }
                        if iu < normales {
                            // la duda con un normal apartado no impide añadir el monstruo
                            if !nv.apartados.contains(&u) {
                                duda = None;
                            }
                        } else if let Some(d) = &mut duda {
                            d.push(iu - normales);
                        }
                    }
                    Cmp::Distinto => {}
                }
            }
            if sup > 0 {
                nv.indecisos += 1;
                nv.supuestos.push(format!(
                    "valor {} nuevo: {sup} comparaciones sin decidir, contadas como distintas",
                    kind(&vals[c])
                ));
            }
            if let Some(k) = key {
                nv.keys.insert(k, c);
            }
            nv.dudas.push(duda);
            nv.monstruos += 1;
            nv.tipos.push(kind(&vals[c]));
            nv.uniq.push(c);
        }
        trazar_monstruo(
            &e.vals[c],
            traza,
            nv.uniq.len() - normales,
            especiales.len(),
            t_c,
        );
        if guardador.g.is_some()
            && (pausa() || guardador.ultimo.elapsed() >= guardador.g.unwrap().cada)
        {
            nv.t_mon += t.elapsed().as_secs_f64();
            let tt = std::time::Instant::now();
            e.nivel = Some(std::mem::take(nv));
            let r = guardador.quizas(e, false);
            *nv = e.nivel.take().expect("nivel en curso");
            r?;
            nv.t_mon -= tt.elapsed().as_secs_f64();
        }
    }
    nv.t_mon += t.elapsed().as_secs_f64();
    Ok(())
}

/// Con `BF_TRACE_MONSTERS=archivo`, una línea por monstruo: tipo, valores revisados (y si fue sin
/// franja, contra todos), monstruos anteriores, normales especiales y milisegundos.
fn trazar_monstruo(
    v: &Val,
    (revisados, sin_franja): (usize, bool),
    previos: usize,
    especiales: usize,
    t: std::time::Instant,
) {
    use std::io::Write;
    static F: std::sync::OnceLock<Option<std::sync::Mutex<std::fs::File>>> =
        std::sync::OnceLock::new();
    let f = F.get_or_init(|| {
        let r = std::env::var_os("BF_TRACE_MONSTERS")?;
        let f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(r)
            .ok()?;
        Some(std::sync::Mutex::new(f))
    });
    if let Some(m) = f
        && let Ok(mut f) = m.lock()
    {
        let _ = writeln!(
            f,
            "{}	{revisados}	{}	{previos}	{especiales}	{:.1}",
            kind(v),
            if sin_franja { "todos" } else { "franja" },
            t.elapsed().as_secs_f64() * 1e3
        );
    }
}

/// Resultado del nivel n y paso al siguiente.
fn cerrar_nivel(e: &mut Estado, n: usize, nv: Nivel) {
    let mut supuestos = nv.supuestos;
    for (m, k) in &nv.motivos {
        supuestos.push(format!("{k} candidatos libres ({m})"));
    }
    let representantes = if EXPORTAR.load(std::sync::atomic::Ordering::Relaxed) {
        nv.uniq
            .iter()
            .map(|&i| {
                let x = match &e.vals[i] {
                    Val::Fin(x) => Some((x.re.to_f64(), x.im.to_f64())),
                    _ => None,
                };
                (prefija(&e.orig, i), kind(&e.vals[i]), x)
            })
            .collect()
    } else {
        vec![]
    };
    e.out.push(Termino {
        n,
        valor: nv.uniq.len(),
        candidatos: nv.total,
        monstruos: nv.monstruos,
        indecisos: nv.indecisos,
        sospechosas: nv.sospechosas,
        candidatos_monstruo: nv.candidatos_monstruo,
        representantes,
        segundos: [nv.t_gen, nv.t_norm, nv.t_mon],
        muestras: Muestras {
            fusiones: nv.m_fus.items,
            vecinas: nv.m_vec.items,
            casi: nv.m_casi.items,
        },
        por_rama: nv.por_rama,
        cota: cota_inferior(nv.uniq.len() - nv.dudas.len() - nv.numericas, &nv.dudas),
        tipos: nv.tipos,
        supuestos,
        iguales_demostradas: nv.demostradas,
        iguales_numericas: nv.numericas,
        sin_separar: nv.sin_separar,
        contradicciones: nv.contradicciones,
        separadas_con_mas_bits: nv.separadas,
    });
    e.sets.push(nv.uniq);
    e.n = n + 1;
    e.nivel = None;
}

/// Los tipos de valor, para leerlos de un estado guardado.
const TIPOS: [&str; 8] = [
    "normal",
    "astronómico",
    "casi 1 (mini)",
    "opaco",
    "casi 1",
    "casi normal",
    "doble",
    "libre",
];

fn tipo_estatico(s: &str) -> Option<&'static str> {
    TIPOS.iter().copied().find(|t| *t == s)
}

impl crate::checkpoint::Bin for Val {
    fn put(&self, w: &mut Vec<u8>) {
        match self {
            Val::Fin(x) => {
                0u8.put(w);
                x.put(w);
            }
            Val::Ast(x) => {
                1u8.put(w);
                x.put(w);
            }
            Val::Mini(x) => {
                2u8.put(w);
                x.put(w);
            }
            Val::Opaco { lo, hi, z, w: ww } => {
                3u8.put(w);
                lo.put(w);
                hi.put(w);
                z.put(w);
                ww.put(w);
            }
            Val::Casi {
                e0,
                f0,
                base,
                c,
                kappa,
                z,
                w: ww,
            } => {
                4u8.put(w);
                e0.put(w);
                f0.put(w);
                base.put(w);
                c.put(w);
                kappa.put(w);
                z.put(w);
                ww.put(w);
            }
            Val::Doble { z, w: ww } => {
                5u8.put(w);
                z.put(w);
                ww.put(w);
            }
            Val::Libre { z, w: ww } => {
                6u8.put(w);
                z.put(w);
                ww.put(w);
            }
        }
    }
    fn get(r: &mut crate::checkpoint::Lector) -> Option<Self> {
        use crate::checkpoint::Bin;
        Some(match u8::get(r)? {
            0 => Val::Fin(Bin::get(r)?),
            1 => Val::Ast(Bin::get(r)?),
            2 => Val::Mini(Bin::get(r)?),
            3 => Val::Opaco {
                lo: Bin::get(r)?,
                hi: Bin::get(r)?,
                z: Bin::get(r)?,
                w: Bin::get(r)?,
            },
            4 => Val::Casi {
                e0: Bin::get(r)?,
                f0: Bin::get(r)?,
                base: Bin::get(r)?,
                c: Bin::get(r)?,
                kappa: Bin::get(r)?,
                z: Bin::get(r)?,
                w: Bin::get(r)?,
            },
            5 => Val::Doble {
                z: Bin::get(r)?,
                w: Bin::get(r)?,
            },
            6 => Val::Libre {
                z: Bin::get(r)?,
                w: Bin::get(r)?,
            },
            _ => return None,
        })
    }
}

impl crate::checkpoint::Bin for Muestras {
    fn put(&self, w: &mut Vec<u8>) {
        self.fusiones.put(w);
        self.vecinas.put(w);
        self.casi.put(w);
    }
    fn get(r: &mut crate::checkpoint::Lector) -> Option<Self> {
        use crate::checkpoint::Bin;
        Some(Muestras {
            fusiones: Bin::get(r)?,
            vecinas: Bin::get(r)?,
            casi: Bin::get(r)?,
        })
    }
}

impl crate::checkpoint::Bin for Reserva {
    fn put(&self, w: &mut Vec<u8>) {
        self.cap.put(w);
        self.vistos.put(w);
        self.items.put(w);
        self.rng.put(w);
    }
    fn get(r: &mut crate::checkpoint::Lector) -> Option<Self> {
        use crate::checkpoint::Bin;
        Some(Reserva {
            cap: Bin::get(r)?,
            vistos: Bin::get(r)?,
            items: Bin::get(r)?,
            rng: Bin::get(r)?,
        })
    }
}

/// Los tipos de valor se guardan por nombre.
fn put_tipos(t: &[&'static str], w: &mut Vec<u8>) {
    use crate::checkpoint::Bin;
    t.iter().map(|s| s.to_string()).collect::<Vec<_>>().put(w);
}

fn get_tipos(r: &mut crate::checkpoint::Lector) -> Option<Vec<&'static str>> {
    use crate::checkpoint::Bin;
    Vec::<String>::get(r)?
        .iter()
        .map(|s| tipo_estatico(s))
        .collect()
}

impl crate::checkpoint::Bin for Termino {
    fn put(&self, w: &mut Vec<u8>) {
        self.n.put(w);
        self.valor.put(w);
        self.candidatos.put(w);
        self.monstruos.put(w);
        self.indecisos.put(w);
        self.cota.put(w);
        self.por_rama.put(w);
        self.representantes
            .iter()
            .map(|(a, b, c)| (a.clone(), b.to_string(), *c))
            .collect::<Vec<_>>()
            .put(w);
        self.segundos.put(w);
        self.muestras.put(w);
        self.candidatos_monstruo.put(w);
        self.sospechosas.put(w);
        put_tipos(&self.tipos, w);
        self.supuestos.put(w);
        self.iguales_demostradas.put(w);
        self.iguales_numericas.put(w);
        self.sin_separar.put(w);
        self.contradicciones.put(w);
        self.separadas_con_mas_bits.put(w);
    }
    fn get(r: &mut crate::checkpoint::Lector) -> Option<Self> {
        use crate::checkpoint::Bin;
        Some(Termino {
            n: Bin::get(r)?,
            valor: Bin::get(r)?,
            candidatos: Bin::get(r)?,
            monstruos: Bin::get(r)?,
            indecisos: Bin::get(r)?,
            cota: Bin::get(r)?,
            por_rama: Bin::get(r)?,
            representantes: Vec::<(String, String, Option<(f64, f64)>)>::get(r)?
                .into_iter()
                .map(|(a, b, c)| Some((a, tipo_estatico(&b)?, c)))
                .collect::<Option<Vec<_>>>()?,
            segundos: Bin::get(r)?,
            muestras: Bin::get(r)?,
            candidatos_monstruo: Bin::get(r)?,
            sospechosas: Bin::get(r)?,
            tipos: get_tipos(r)?,
            supuestos: Bin::get(r)?,
            iguales_demostradas: Bin::get(r)?,
            iguales_numericas: Bin::get(r)?,
            sin_separar: Bin::get(r)?,
            contradicciones: Bin::get(r)?,
            separadas_con_mas_bits: Bin::get(r)?,
        })
    }
}

impl crate::checkpoint::Bin for Nivel {
    fn put(&self, w: &mut Vec<u8>) {
        self.fase.put(w);
        self.t_gen.put(w);
        self.t_norm.put(w);
        self.t_mon.put(w);
        self.total.put(w);
        self.motivos.put(w);
        self.fin.put(w);
        self.i_fin.put(w);
        self.rest.put(w);
        self.i_rest.put(w);
        self.keys.put(w);
        self.uniq.put(w);
        self.start.put(w);
        self.pares.put(w);
        self.anchos.put(w);
        self.m_fus.put(w);
        self.m_vec.put(w);
        self.m_casi.put(w);
        self.demostradas.put(w);
        self.contradicciones.put(w);
        self.separadas.put(w);
        self.apartados.put(w);
        self.numericas.put(w);
        self.sin_separar.put(w);
        self.normales.put(w);
        self.supuestos.put(w);
        self.monstruos.put(w);
        put_tipos(&self.tipos, w);
        self.dudas.put(w);
        self.sospechosas.put(w);
        self.candidatos_monstruo.put(w);
        self.por_rama.put(w);
        self.indecisos.put(w);
    }
    fn get(r: &mut crate::checkpoint::Lector) -> Option<Self> {
        use crate::checkpoint::Bin;
        Some(Nivel {
            fase: Bin::get(r)?,
            t_gen: Bin::get(r)?,
            t_norm: Bin::get(r)?,
            t_mon: Bin::get(r)?,
            total: Bin::get(r)?,
            motivos: Bin::get(r)?,
            fin: Bin::get(r)?,
            i_fin: Bin::get(r)?,
            rest: Bin::get(r)?,
            i_rest: Bin::get(r)?,
            keys: Bin::get(r)?,
            uniq: Bin::get(r)?,
            start: Bin::get(r)?,
            pares: Bin::get(r)?,
            anchos: Bin::get(r)?,
            m_fus: Bin::get(r)?,
            m_vec: Bin::get(r)?,
            m_casi: Bin::get(r)?,
            demostradas: Bin::get(r)?,
            contradicciones: Bin::get(r)?,
            separadas: Bin::get(r)?,
            apartados: Bin::get(r)?,
            numericas: Bin::get(r)?,
            sin_separar: Bin::get(r)?,
            normales: Bin::get(r)?,
            supuestos: Bin::get(r)?,
            monstruos: Bin::get(r)?,
            tipos: get_tipos(r)?,
            dudas: Bin::get(r)?,
            sospechosas: Bin::get(r)?,
            candidatos_monstruo: Bin::get(r)?,
            por_rama: Bin::get(r)?,
            indecisos: Bin::get(r)?,
        })
    }
}

fn vals_fin(vals: &[Val], i: usize) -> &Complex {
    match &vals[i] {
        Val::Fin(e) => e,
        _ => unreachable!("solo se llama con valores normales"),
    }
}

/// Valor numérico (bola) del exponente de una forma, con `p` bits; memoriza por forma.
fn eval_form(
    formas: &Formas,
    id: u32,
    p: u64,
    memo: &mut std::collections::HashMap<u32, Option<Complex>>,
) -> Option<Complex> {
    if let Some(v) = memo.get(&id) {
        return v.clone();
    }
    let f = formas.get(id).clone();
    let g = |c: &crate::forms::G| {
        Complex::new(Real::from_int(c.0.clone()), Real::from_int(c.1.clone()))
    };
    let mut acc = Some(g(&f.c0));
    for (h, c) in &f.t {
        let r = (|| {
            let e = eval_form(formas, *h, p, memo)?;
            let x = ipi2(&e, p).exp(p + 32)?;
            Some(acc.as_ref()?.add(&g(c).mul(&x, p), p))
        })();
        acc = r;
        if acc.is_none() {
            break;
        }
    }
    memo.insert(id, acc.clone());
    acc
}

type Memo = std::collections::HashMap<u32, Option<Complex>>;

thread_local! {
    /// Evaluaciones de formas por precisión, compartidas durante un cálculo (las formas comparten
    /// subexpresiones). Los números de forma solo valen dentro de una ejecución: se vacía al empezar.
    static EVALS: std::cell::RefCell<std::collections::HashMap<u64, Memo>> = Default::default();
}

fn evals_clear() {
    EVALS.with(|c| c.borrow_mut().clear());
}

/// [`eval_form`] con la caché compartida.
fn eval_cached(formas: &Formas, id: u32, p: u64) -> Option<Complex> {
    EVALS.with(|c| eval_form(formas, id, p, c.borrow_mut().entry(p).or_default()))
}

/// Dos valores normales que las bolas no separan pero con formas distintas: se reevalúan desde
/// las formas con precisión creciente. `Distinto` si alguna precisión los separa.
fn escalate(formas: &Formas, a: u32, b: u32, pmax: u64) -> Cmp {
    let mut p = 1024;
    while p <= pmax {
        if let (Some(x), Some(y)) = (eval_cached(formas, a, p), eval_cached(formas, b, p))
            && cmp_fin(&x, &y, p) == Cmp::Distinto
        {
            return Cmp::Distinto;
        }
        // si Im E₁ = Im E₂ exactos y Re E necesita más bits que pmax, subir no sirve de nada
        if let (Some(x), Some(y)) = (eval_cached(formas, a, p), eval_cached(formas, b, p)) {
            let top = x.re.top().max(y.re.top()).unwrap_or(0);
            if x.im.rad().is_zero() && y.im.rad().is_zero() && top > pmax as i64 {
                return Cmp::Igual;
            }
        }
        p *= 2;
    }
    Cmp::Igual
}

/// La bola de E más estrecha que dan las precisiones de [`escalate`] (hasta `pmax` bits), o `None`
/// si la forma no se puede evaluar. Se para en cuanto Im E deja de ser imprecisa.
fn bola_fina(formas: &Formas, id: u32, pmax: u64) -> Option<Complex> {
    let mut mejor = None;
    let mut q = 1024;
    while q <= pmax {
        if let Some(x) = eval_cached(formas, id, q) {
            let listo = !im_imprecisa(&x);
            mejor = Some(x);
            if listo {
                break;
            }
        }
        q *= 2;
    }
    mejor
}

/// Último recurso para dos normales gigantes (|E| ≈ 2^t, con t de cientos de miles) que ni
/// `pmax` bits ni la partición separan: decidir Re(E₁ − E₂) mod 4 pide unos t + 256 bits. Se
/// evalúan las dos formas una vez con esa precisión si cabe en `PFAR` bits.
const PFAR: u64 = 1 << 20;

/// Una celda por par de formas: quien llega primero calcula y los demás hilos esperan.
type Veredictos =
    std::collections::HashMap<(String, String), std::sync::Arc<std::sync::OnceLock<Cmp>>>;

/// Veredictos de [`escalate_far`] por par de formas escritas (los números de forma cambian de una
/// ejecución a otra; el texto no). Cada uno cuesta minutos: lo comparten las pasadas con p y 2p bits
/// y el contraste, que corren en paralelo.
static FAR: std::sync::LazyLock<std::sync::Mutex<Veredictos>> =
    std::sync::LazyLock::new(Default::default);

fn escalate_far(formas: &Formas, a: u32, b: u32) -> Cmp {
    // primero, lo barato: los bits que hacen falta (bolas ya en caché); si no caben, no hay nada que
    // calcular ni que guardar
    let Some(p) = bits_lejanos(formas, a, b) else {
        return Cmp::Igual;
    };
    // hasta 2^16 bits, con la caché de evaluaciones compartida: las formas comparten subexpresiones y
    // en n = 17 hay miles de pares a esta escala
    if p <= 1 << 16 {
        return match (eval_cached(formas, a, p), eval_cached(formas, b, p)) {
            (Some(x), Some(y)) => cmp_fin(&x, &y, p),
            _ => Cmp::Igual,
        };
    }
    let (sa, sb) = (formas.show(a), formas.show(b));
    let key = if sa <= sb { (sa, sb) } else { (sb, sa) };
    let celda = FAR
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .entry(key)
        .or_default()
        .clone();
    *celda.get_or_init(|| {
        AV_LEJANA.store(p, std::sync::atomic::Ordering::Relaxed);
        let r = escalate_far_raw(formas, a, b, p);
        AV_LEJANA.store(0, std::sync::atomic::Ordering::Relaxed);
        r
    })
}

/// Bits con los que [`escalate_far`] evaluaría el par, o `None` si no caben en `PFAR`.
fn bits_lejanos(formas: &Formas, a: u32, b: u32) -> Option<u64> {
    let top = |id| {
        eval_cached(formas, id, 1024).map(|e: Complex| {
            let t = |r: &Real| r.top().unwrap_or(0).max(r.rad().top());
            t(&e.re).max(t(&e.im))
        })
    };
    let (ta, tb) = (top(a)?, top(b)?);
    let need = (ta.max(tb).max(0) as u64 + 256).next_power_of_two();
    (need <= PFAR).then_some(need.max(2048))
}

fn escalate_far_raw(formas: &Formas, a: u32, b: u32, p: u64) -> Cmp {
    match (
        eval_form(formas, a, p, &mut Default::default()),
        eval_form(formas, b, p, &mut Default::default()),
    ) {
        (Some(x), Some(y)) => cmp_fin(&x, &y, p),
        _ => Cmp::Igual,
    }
}

/// Una forma partida en E = E₀ + δ: E₀ sin los términos diminutos (forma exacta y bola) y, si
/// hay perturbación, δ = exp(L) con L como bola (los términos menores ya van en su radio).
#[derive(Clone)]
struct Split {
    f0: u32,
    e0: Complex,
    d: Option<Complex>,
}

/// L ensanchado en e^x (x < −64): cubre ln(1 + u) con |u| ≤ e^x/2.
fn widen_log(l: &Complex, x: &Real) -> Option<Complex> {
    let xh = x.to_f64() + 1.0;
    if xh >= -64.0 || !xh.is_finite() {
        return None;
    }
    let k = (xh / std::f64::consts::LN_2).floor() as i64 + 2;
    let r = Rad::pow2(k);
    Some(Complex::new(l.re.clone().widen(r), l.im.clone().widen(r)))
}

/// Suma dos perturbaciones exp(a) + exp(b): queda la dominante si lo es por más de e^64.
fn merge_pert(acc: Option<Complex>, l: Complex, p: u64) -> Option<Option<Complex>> {
    let Some(a) = acc else {
        return Some(Some(l));
    };
    let d = a.re.sub(&l.re, p);
    let sixty_four = Real::from_i64(64);
    if d.sub(&sixty_four, p).sign() == Some(Ordering::Greater) {
        Some(Some(widen_log(&a, &d.neg())?))
    } else if d.add(&sixty_four, p).sign() == Some(Ordering::Less) {
        Some(Some(widen_log(&l, &d)?))
    } else {
        None
    }
}

/// Parte la forma `id` en E₀ + exp(L): los términos c·X(F) con |X(F₀)| < e^t (t muy negativo)
/// son perturbación; X(F₀ + δ) = X(F₀)·(1 + iπ/2·δ + O(δ²)) propaga las interiores.
fn split(
    formas: &mut Formas,
    id: u32,
    p: u64,
    t: &Real,
    memo: &mut std::collections::HashMap<u32, Option<Split>>,
) -> Option<Split> {
    if let Some(s) = memo.get(&id) {
        return s.clone();
    }
    let r = split_raw(formas, id, p, t, memo);
    memo.insert(id, r.clone());
    r
}

fn split_raw(
    formas: &mut Formas,
    id: u32,
    p: u64,
    t: &Real,
    memo: &mut std::collections::HashMap<u32, Option<Split>>,
) -> Option<Split> {
    let f = formas.get(id).clone();
    let g = |c: &crate::forms::G| {
        Complex::new(Real::from_int(c.0.clone()), Real::from_int(c.1.clone()))
    };
    let mut e0f = Form {
        c0: f.c0.clone(),
        t: vec![],
    };
    let mut val = g(&f.c0);
    let mut pert: Option<Complex> = None;
    let ipi = Complex::new(Real::zero(), half_pi(p + 32));
    for (h, c) in &f.t {
        let s = split(formas, *h, p, t, memo)?;
        let y = ipi2(&s.e0, p);
        let cg = g(c);
        if y.re.sub(t, p).sign() == Some(Ordering::Less) {
            // término diminuto entero: c·X(F₀ + δ_h) = exp(ln c + iπ/2·F₀ + iπ/2·δ_h)
            let mut l = ln_any(&cg, p)?.add(&y, p);
            if let Some(lh) = &s.d {
                // |iπ/2·δ_h| ≤ 2·e^(Re L_h)
                l = widen_log(&l, &lh.re.add(&Real::from_i64(2), p))?;
            }
            pert = merge_pert(pert, l, p)?;
            continue;
        }
        let x0 = y.exp(p + 32)?;
        let term = cg.mul(&x0, p);
        val = val.add(&term, p);
        // c·X(F₀) con las reglas exactas (X(a + H) = iᵃ·X(H), X(entero) constante)
        let cf = Form {
            c0: c.clone(),
            t: vec![],
        };
        let one = formas.times_x(s.f0, &cf);
        e0f = formas.add(&e0f, &one);
        if let Some(lh) = &s.d {
            // c·X(F₀)·iπ/2·δ_h·(1 + O(δ_h))
            let k = term.mul(&ipi, p);
            let l = ln_any(&k, p)?.add(lh, p);
            let l = widen_log(&l, &lh.re.add(&Real::from_i64(2), p))?;
            pert = merge_pert(pert, l, p)?;
        }
    }
    if let Some(l) = &pert {
        // la perturbación debe ser de verdad diminuta (justifica despreciar O(δ²))
        if l.re.add(&Real::from_i64(200), p).sign() != Some(Ordering::Less) {
            return None;
        }
    }
    Some(Split {
        f0: formas.intern(e0f),
        e0: val,
        d: pert,
    })
}

/// Dos valores normales que ni `pmax` bits separan: se parten en E₀ + δ y se comparan las
/// perturbaciones. Misma clave exacta de E₀: E₁ − E₂ = δ₁ − δ₂, distinto si δ₁ ≠ δ₂ (demostrado
/// con los logaritmos). `Supuesto` si no se puede decidir.
fn casi_cmp(formas: &mut Formas, a: u32, b: u32, pmax: u64) -> Cmp {
    let p = 1024;
    let t = Real::from_i64(-((pmax as f64 * std::f64::consts::LN_2) as i64));
    let mut memo = std::collections::HashMap::new();
    let (Some(sa), Some(sb)) = (
        split(formas, a, p, &t, &mut memo),
        split(formas, b, p, &t, &mut memo),
    ) else {
        return Cmp::Supuesto;
    };
    if formas.value_key(sa.f0) == formas.value_key(sb.f0) {
        return match (&sa.d, &sb.d) {
            (None, None) => Cmp::Igual,
            (Some(_), None) | (None, Some(_)) => Cmp::Distinto,
            (Some(la), Some(lb)) => {
                let dl = la.sub(lb, p);
                if !dl.re.contains_zero() {
                    return Cmp::Distinto;
                }
                let Some(q) = dl.im.div(&Real::pi(p).mul_pow2(1), p) else {
                    return Cmp::Supuesto;
                };
                let k = q.round_mid_to_int().unwrap_or_default();
                if q.sub(&Real::from_int(k), p).contains_zero() {
                    Cmp::Supuesto
                } else {
                    Cmp::Distinto
                }
            }
        };
    }
    // E₀ distintos: bolas de E₀ ensanchadas en |δ|
    let widen_e = |s: &Split| -> Option<Complex> {
        match &s.d {
            None => Some(s.e0.clone()),
            Some(l) => {
                let w = widen_log(&Complex::new(Real::zero(), Real::zero()), &l.re)?;
                Some(s.e0.add(&w, p))
            }
        }
    };
    match (widen_e(&sa), widen_e(&sb)) {
        (Some(x), Some(y)) if cmp_fin(&x, &y, p) == Cmp::Distinto => Cmp::Distinto,
        _ => Cmp::Supuesto,
    }
}

/// Resultado del contraste independiente de un término.
#[derive(Clone, Debug)]
pub struct Contraste {
    pub n: usize,
    /// Clases distintas: claves exactas de valores normales más monstruos distintos.
    pub valor: usize,
    /// Claves exactas distintas entre los valores normales.
    pub claves: usize,
    /// Pares de clases vecinas que las bolas de 1024 bits no separaban y la reevaluación sí.
    pub separadas_con_mas_bits: usize,
    /// Clases que hay que apartar para que las demás queden separadas dos a dos (ver [`apartar`]):
    /// cuentan como distintas, y deben ser tantas como en el cálculo principal.
    pub sin_separar: usize,
    /// Clases cuya forma no se pudo evaluar a 1024 bits (fase astronómica): se usó la bola del
    /// cálculo principal.
    pub sin_evaluar: usize,
}

/// Contraste de [`calcular`] por otro camino: agrupa por clave exacta primero (sin mirar las
/// bolas), evalúa cada clase desde su forma con 1024 bits (no con las bolas incrementales) y
/// comprueba que las clases vecinas estén separadas, subiendo bits si hace falta.
pub fn contrastar(nmax: usize, p: u64, pmax: u64) -> (Vec<Contraste>, Option<String>) {
    let mut imlog = std::collections::HashMap::new();
    let mut formas = Formas::new();
    let mut vals: Vec<Val> = vec![Val::Fin(Complex::from_i64(1, 0))];
    let mut fid: Vec<Option<u32>> = vec![Some(formas.intern(Form::constant((1, 0))))];
    let mut orig: Vec<(usize, usize)> = vec![(0, 0)];
    let mut sets: Vec<Vec<usize>> = vec![vec![], vec![0]];
    let mut out = vec![];
    let pe = 1024;
    evals_clear();
    for n in 2..=nmax {
        let mut cand: Vec<usize> = vec![];
        for k in 1..n {
            for &z in &sets[k] {
                for &w in &sets[n - k] {
                    let r = {
                        let mut cx = Ctx {
                            vals: &vals,
                            fid: &fid,
                            formas: &mut formas,
                            p,
                            pmax,
                            imlog: &mut imlog,
                        };
                        power(&mut cx, z, w)
                    };
                    // como en el cálculo: si con más bits se decidiría, se rehace la subtorre
                    let r = match (r, bits_pedidos(&vals, z, w)) {
                        (Err(m), Some(b)) if b > p && b <= pmax => {
                            recalcular(&orig, &fid, &mut formas, z, w, b.next_power_of_two(), pmax)
                                .map_err(|_| m)
                        }
                        (r, _) => r,
                    };
                    let (v, f) = match r {
                        Ok(v) => (v, form_of(&mut formas, &vals, &fid, z, w, p, pmax)),
                        Err(_) => (
                            Val::Libre { z, w },
                            form_of(&mut formas, &vals, &fid, z, w, p, pmax),
                        ),
                    };
                    let v = afinar(v, f, &mut formas, p, pmax);
                    vals.push(v);
                    fid.push(f);
                    cand.push(vals.len() - 1);
                    orig.push((z, w));
                }
            }
        }
        // 1) clases por clave exacta (los normales siempre tienen forma)
        let mut by_key: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
        let mut monst: Vec<usize> = vec![];
        for &c in &cand {
            match (&vals[c], fid[c]) {
                (Val::Fin(_), Some(f)) => {
                    let k = formas.value_key(f);
                    by_key.entry(k).or_insert(c);
                }
                (Val::Fin(_), None) => {
                    return (out, Some(format!("n = {n}: valor normal sin forma exacta")));
                }
                _ => monst.push(c),
            }
        }
        // 2) cada clase evaluada desde su forma, ordenada por Im E
        let mut reps: Vec<(u32, usize, Complex)> = vec![];
        let mut sin_eval = 0;
        for (&k, &c) in &by_key {
            match eval_cached(&formas, k, pe) {
                Some(e) => {
                    // con los bits que pida su tamaño, y los ceros exactos
                    let v = afinar(Val::Fin(e), Some(k), &mut formas, pe, pmax);
                    if let Val::Fin(e) = v {
                        reps.push((k, c, e));
                    }
                }
                None => {
                    // forma no evaluable (fase astronómica): se usa la bola incremental
                    sin_eval += 1;
                    reps.push((k, c, vals_fin(&vals, c).clone()));
                }
            }
        }
        reps.sort_by(|a, b| a.2.im.to_f64().total_cmp(&b.2.im.to_f64()));
        // 3) vecinas: toda pareja dentro de la ventana debe separarse. Las clases con |Im E| fuera
        // del rango de f64 (±∞ al convertir) no caben en la ventana: ∞ − ∞ no es mayor que nada y
        // cada una acababa comparada con todas las demás (3,3 millones de pares en n = 15). Van
        // aparte: entre sí y con las finitas de |Im E| > 10³⁰⁰, las únicas que pueden estar cerca.
        let mut separadas = 0;
        let mut juntos: Vec<(usize, usize)> = vec![];
        let mut pairs: Vec<(usize, usize)> = vec![];
        let fin: Vec<usize> = (0..reps.len())
            .filter(|&i| reps[i].2.im.to_f64().is_finite())
            .collect();
        let big: Vec<usize> = (0..reps.len())
            .filter(|&i| !reps[i].2.im.to_f64().is_finite())
            .collect();
        for (a, &i) in fin.iter().enumerate() {
            let xi = reps[i].2.im.to_f64();
            for &j in &fin[a + 1..] {
                if reps[j].2.im.to_f64() - xi > 1e-9 * (1.0 + xi.abs()) {
                    break;
                }
                pairs.push((i, j));
            }
        }
        // Im E imprecisa: la ventana (puntos medios) no basta, van contra todas
        let anchas: Vec<usize> = (0..reps.len())
            .filter(|&i| im_imprecisa(&reps[i].2))
            .collect();
        for &i in &anchas {
            pairs.extend(
                (0..reps.len())
                    .filter(|&j| j != i)
                    .map(|j| (i.min(j), i.max(j))),
            );
        }
        for (a, &i) in big.iter().enumerate() {
            pairs.extend(big[a + 1..].iter().map(|&j| (i, j)));
            pairs.extend(
                fin.iter()
                    .filter(|&&j| reps[j].2.im.to_f64().abs() > 1e300)
                    .map(|&j| (i, j)),
            );
        }
        pairs.sort_unstable();
        pairs.dedup();
        for (i, j) in pairs {
            if cmp_fin(&reps[i].2, &reps[j].2, pe) == Cmp::Distinto {
                continue;
            }
            if escalate(&formas, reps[i].0, reps[j].0, pmax) == Cmp::Distinto
                || casi_cmp(&mut formas, reps[i].0, reps[j].0, pmax) == Cmp::Distinto
                || escalate_far(&formas, reps[i].0, reps[j].0) == Cmp::Distinto
            {
                separadas += 1;
            } else {
                juntos.push((i, j));
            }
        }
        // 4) monstruos: se fusionan solo por clave exacta (nunca por igualdad numérica)
        let mut mreps: Vec<usize> = vec![];
        let mut mkeys: std::collections::HashSet<u32> = std::collections::HashSet::new();
        for &c in &monst {
            if let Some(k) = fid[c].map(|f| formas.value_key(f))
                && (by_key.contains_key(&k) || !mkeys.insert(k))
            {
                continue;
            }
            mreps.push(c);
        }
        let mut uniq: Vec<usize> = reps.iter().map(|r| r.1).collect();
        uniq.extend(&mreps);
        out.push(Contraste {
            n,
            valor: uniq.len(),
            claves: reps.len(),
            separadas_con_mas_bits: separadas,
            sin_separar: apartar(&juntos).len(),
            sin_evaluar: sin_eval,
        });
        sets.push(uniq);
    }
    (out, None)
}

/// x / 4 para x múltiplo de 4.
fn div4(x: &Int) -> Int {
    let (q, _) = x.mag().divrem_small(4);
    let q = Int::from_nat(q);
    if x.is_neg() { q.neg() } else { q }
}

/// El entero k con Re(E − 4k) ∈ (−2, 2]. Primero con las bolas; si E cae en el borde, con la
/// forma exacta: si es constante a + bi, k = ⌈(a − 2)/4⌉ exacto (Re Λ = 2 es válido: arg = π);
/// si no, reevaluando la forma con más bits hasta saber de qué lado cae.
fn decide_k(formas: &Formas, e: &Complex, fe: Option<u32>, p: u64, pmax: u64) -> Option<Int> {
    if let Some((_, k)) = wrap(e, p) {
        return Some(k);
    }
    let f = fe?;
    let g = formas.get(f);
    if g.t.is_empty() {
        let a = g.c0.0.clone();
        let am2 = a.sub(&Int::from_i128(2));
        let r = crate::forms::mod4(&am2);
        let up = if r == 0 {
            am2
        } else {
            am2.add(&Int::from_i128(4 - r as i128))
        };
        return Some(div4(&up));
    }
    // hacen falta unos log₂|Re E| + 64 bits: si no caben en pmax, no merece la pena escalar
    let need = e.re.top().unwrap_or(0).max(0) as u64 + 128;
    if need > pmax {
        return None;
    }
    let mut q = 1024;
    while q < need {
        q *= 2;
    }
    while q <= pmax {
        if let Some(e2) = eval_cached(formas, f, q)
            && let Some((_, k)) = wrap(&e2, q)
        {
            return Some(k);
        }
        q *= 2;
    }
    None
}

/// Λ = E − 4k como bola.
fn lam_k(e: &Complex, k: &Int, p: u64) -> Complex {
    let re = e.re.sub(&Real::from_int(k.mul(&Int::from_i128(4))), p);
    Complex::new(re, e.im.clone())
}
