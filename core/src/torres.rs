// SPDX-License-Identifier: GPL-3.0-or-later
//! OEIS A198683: cuántos valores distintos da i^i^…^i con n letras i y todos los paréntesis
//! posibles (potencia con el valor principal, z^w = exp(w·Log z)).
//!
//! Cada valor se guarda por su exponente E: valor = exp(iπ/2·E). Para i, E = 1. Si z = exp(iπ/2·E_z),
//! su logaritmo principal es iπ/2·Λ con Λ = E_z − 4k y Re Λ ∈ (−2, 2], así que
//! E(z^w) = exp(iπ/2·E_w)·Λ. Dos valores son iguales si y solo si E₁ − E₂ es múltiplo entero de 4.
//!
//! Los exponentes se calculan con bolas ([`crate::bola`]); un par es DISTINTO si las bolas lo
//! demuestran. Cuando exp(iπ/2·E_w) no cabe (|E| del orden de e^(10³⁴), desde n = 12), el valor
//! pasa a ser astronómico y se guarda por el logaritmo de su exponente. Lo que no se puede decidir
//! con ninguna precisión alcanzable (fases que dependen de un número con 10³⁵ cifras) se anota
//! como SUPUESTO: se cuenta como distinto y se lista, para que el resultado diga de qué depende.

use std::cmp::Ordering;

use crate::bigint::Int;
use crate::bola::{Complex, Rad, Real};
use crate::formas::{Form, Formas};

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
                    let f0 = Some(cx.formas.intern(crate::formas::Form::constant((0, 0))));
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

/// Contadores de tiempo de las herramientas de separación (con `BF_PERFIL`): llamadas, éxitos y
/// nanosegundos de escalar con más bits (0), la partición E₀ + δ (1) y la evaluación lejana (2).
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

/// Con `BF_COMPROBAR_FRANJA`, cada franja se contrasta con la comparación completa (lento: para
/// pruebas).
fn comprobar_franja() -> bool {
    static SI: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SI.get_or_init(|| std::env::var_os("BF_COMPROBAR_FRANJA").is_some())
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
    evals_clear();
    let mut imlog = std::collections::HashMap::new();
    let mut formas = Formas::new();
    let mut vals: Vec<Val> = vec![Val::Fin(Complex::from_i64(1, 0))];
    let mut fid: Vec<Option<u32>> = vec![Some(formas.intern(Form::constant((1, 0))))];
    let mut sets: Vec<Vec<usize>> = vec![vec![], vec![0]];
    let mut orig = vec![(0, 0)];
    let mut out = vec![Termino {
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
    }];
    for n in 2..=nmax {
        let t_nivel = std::time::Instant::now();
        let mut cand: Vec<usize> = vec![];
        let mut motivos: std::collections::BTreeMap<String, usize> = Default::default();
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
                    let (v, f) = match r {
                        Ok(v) => (v, form_of(&mut formas, &vals, &fid, z, w, p, pmax)),
                        Err(e) => {
                            // fuera del método: valor libre (no afirma nada, siempre indeciso)
                            *motivos.entry(e).or_default() += 1;
                            (
                                Val::Libre { z, w },
                                form_of(&mut formas, &vals, &fid, z, w, p, pmax),
                            )
                        }
                    };
                    let v = afinar(v, f, &mut formas, p, pmax);
                    orig.push((z, w));
                    vals.push(v);
                    fid.push(f);
                    cand.push(vals.len() - 1);
                }
            }
        }
        let t_gen = t_nivel.elapsed().as_secs_f64();
        let total = cand.len();
        let mut keys: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
        let key_of = |formas: &mut Formas, i: usize| fid[i].map(|f| formas.value_key(f));
        let (mut demostradas, mut contradicciones, mut separadas) = (0, 0, 0);
        // normales: ordenados por Im E y comparados con los cercanos
        let (mut fin, rest): (Vec<usize>, Vec<usize>) = cand
            .into_iter()
            .partition(|&i| matches!(vals[i], Val::Fin(_)));
        let im = |i: usize| match &vals[i] {
            Val::Fin(e) => e.im.to_f64(),
            _ => 0.0,
        };
        fin.sort_by(|&a, &b| im(a).total_cmp(&im(b)));
        let mut uniq: Vec<usize> = vec![];
        let mut start = 0;
        let mut pares: Vec<(usize, usize)> = vec![]; // normales que nada separa
        let mut anchos: Vec<usize> = vec![]; // posiciones en uniq con Im E imprecisa
        // muestras al azar (reproducibles) para el contraste en Ada
        let mut m_fus = Reserva::new(1000, 0xF05 ^ n as u64);
        let mut m_vec = Reserva::new(1000, 0xBEC ^ n as u64);
        let mut m_casi = Reserva::new(1000, 0xCA5 ^ n as u64);
        for c in fin {
            let key = key_of(&mut formas, c);
            // 1) misma forma exacta: igualdad demostrada (y las bolas deben estar de acuerdo)
            if let Some(&u) = key.and_then(|k| keys.get(&k)) {
                m_fus.push(|| (prefija(&orig, c), prefija(&orig, u)));
                demostradas += 1;
                if cmp_fin(vals_fin(&vals, c), vals_fin(&vals, u), p) == Cmp::Distinto {
                    contradicciones += 1;
                }
                continue;
            }
            // 2) bolas
            let ci = im(c);
            while start < uniq.len() && im(uniq[start]) < ci - 1e-9 * (1.0 + ci.abs()) {
                start += 1;
            }
            // fuera de la ventana Im E ya los separa, salvo que una de las dos sea imprecisa
            let todo = im_imprecisa(vals_fin(&vals, c));
            let lejos: Vec<usize> = if todo {
                uniq[..start].to_vec()
            } else {
                anchos
                    .iter()
                    .copied()
                    .filter(|&i| i < start)
                    .map(|i| uniq[i])
                    .collect()
            };
            if todo {
                anchos.push(uniq.len());
            }
            for &u in lejos.iter().chain(&uniq[start..]) {
                if cmp_fin(vals_fin(&vals, c), vals_fin(&vals, u), p) != Cmp::Igual {
                    continue;
                }
                // formas distintas: puede ser una casi-igualdad (p. ej. 1 − 10^−1299)
                if let (Some(fc), Some(fu)) = (fid[c], fid[u])
                    && (perfil(0, || escalate(&formas, fc, fu, pmax)) == Cmp::Distinto
                        || perfil(1, || casi_cmp(&mut formas, fc, fu, pmax)) == Cmp::Distinto
                        || perfil(2, || escalate_far(&formas, fc, fu)) == Cmp::Distinto)
                {
                    m_casi.push(|| (prefija(&orig, c), prefija(&orig, u)));
                    separadas += 1;
                    continue;
                }
                // nada lo separa ni lo iguala (formas distintas): nunca se fusiona sin demostración
                pares.push((c, u));
            }
            // el vecino más cercano en Im E: la separación más ajustada
            // (solo si lo separan las bolas: los separados con más bits van en las casi-iguales)
            if let Some(&u) = uniq.last()
                && cmp_fin(vals_fin(&vals, c), vals_fin(&vals, u), p) == Cmp::Distinto
            {
                m_vec.push(|| (prefija(&orig, c), prefija(&orig, u)));
            }
            if let Some(k) = key {
                keys.insert(k, c);
            }
            uniq.push(c);
        }
        // apartando estos pocos valores, los demás normales quedan separados dos a dos
        let apartados = apartar(&pares);
        let numericas = apartados.len();
        let sin_separar: Vec<String> = apartados
            .iter()
            .map(|&a| {
                let k = pares.iter().filter(|x| x.0 == a || x.1 == a).count();
                format!("{} (de {k} valores)", prefija(&orig, a))
            })
            .collect();
        let t_norm = t_nivel.elapsed().as_secs_f64() - t_gen;
        // monstruos: contra todo lo anterior
        // Im E de los normales en el orden de uniq (ordenados por Im E) y los que hay que mirar siempre:
        // Im E imprecisa o fuera del rango de f64
        let im_normales: Vec<f64> = uniq.iter().map(|&u| im(u)).collect();
        let especiales: Vec<usize> = (0..uniq.len())
            .filter(|&i| !im_normales[i].is_finite() || im_imprecisa(vals_fin(&vals, uniq[i])))
            .collect();
        let mut supuestos = vec![];
        let mut monstruos = 0;
        let mut tipos = vec![];
        // por monstruo: None si no está separado de todos los normales; si lo está, los monstruos
        // anteriores (por orden) de los que no se sabe separar
        let normales = uniq.len();
        let mut dudas: Vec<Option<Vec<usize>>> = vec![];
        let mut sospechosas = vec![];
        let mut candidatos_monstruo = vec![];
        let mut por_rama = 0usize;
        // cada normal sin separar puede coincidir, como mucho, con una clase
        let mut indecisos = numericas;
        if numericas > 0 {
            supuestos.push(format!(
                "{numericas} valores normales que nada separa de otros (formas distintas, sin \
                 igualdad demostrada): contados como distintos"
            ));
        }
        for c in rest {
            let key = key_of(&mut formas, c);
            let igual = key.and_then(|k| keys.get(&k).copied());
            candidatos_monstruo.push((prefija(&orig, c), igual.unwrap_or(c)));
            if igual.is_some() {
                demostradas += 1;
                continue;
            }
            let mut sup = 0usize;
            let mut duda = Some(vec![]);
            // normales que pueden no ser distintos de c (el resto lo son por Im E) y todos los
            // monstruos anteriores
            let franja = {
                let mut cx = Ctx {
                    vals: &vals,
                    fid: &fid,
                    formas: &mut formas,
                    p,
                    pmax,
                    imlog: &mut imlog,
                };
                franja_normales(&mut cx, c, &im_normales, &especiales)
            };
            let todos = || (0..uniq.len()).collect::<Vec<usize>>();
            let revisar: Vec<usize> = match &franja {
                None => todos(),
                Some(v) => v.iter().copied().chain(normales..uniq.len()).collect(),
            };
            if comprobar_franja() && franja.is_some() {
                comprobar_franja_contra_todos(
                    &vals,
                    &fid,
                    &mut formas,
                    p,
                    pmax,
                    &mut imlog,
                    c,
                    &uniq[..normales],
                    &revisar,
                );
            }
            for iu in revisar {
                let u = uniq[iu];
                let r = {
                    let mut cx = Ctx {
                        vals: &vals,
                        fid: &fid,
                        formas: &mut formas,
                        p,
                        pmax,
                        imlog: &mut imlog,
                    };
                    compare(&mut cx, c, u)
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
                    por_rama += 1;
                    Cmp::Distinto
                } else {
                    r
                };
                match r {
                    // igualdad solo numérica: no se fusiona, cuenta como indecidible
                    r @ (Cmp::Igual | Cmp::Supuesto) => {
                        sup += 1;
                        if r == Cmp::Igual {
                            let ver =
                                |i: usize| format!("{} [{}]", torre(&orig, i), kind(&vals[i]));
                            sospechosas.push(format!("{} y {}", ver(u), ver(c)));
                        }
                        if iu < normales {
                            // la duda con un normal apartado no impide añadir el monstruo
                            if !apartados.contains(&u) {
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
                indecisos += 1;
                supuestos.push(format!(
                    "valor {} nuevo: {sup} comparaciones sin decidir, contadas como distintas",
                    kind(&vals[c])
                ));
            }
            if let Some(k) = key {
                keys.insert(k, c);
            }
            dudas.push(duda);
            monstruos += 1;
            tipos.push(kind(&vals[c]));
            uniq.push(c);
        }
        let t_mon = t_nivel.elapsed().as_secs_f64() - t_gen - t_norm;
        for (m, k) in motivos {
            supuestos.push(format!("{k} candidatos libres ({m})"));
        }
        out.push(Termino {
            n,
            valor: uniq.len(),
            candidatos: total,
            monstruos,
            indecisos,
            sospechosas,
            candidatos_monstruo,
            representantes: if EXPORTAR.load(std::sync::atomic::Ordering::Relaxed) {
                uniq.iter()
                    .map(|&i| {
                        let e = match &vals[i] {
                            Val::Fin(x) => Some((x.re.to_f64(), x.im.to_f64())),
                            _ => None,
                        };
                        (prefija(&orig, i), kind(&vals[i]), e)
                    })
                    .collect()
            } else {
                vec![]
            },
            segundos: [t_gen, t_norm, t_mon],
            muestras: Muestras {
                fusiones: m_fus.items,
                vecinas: m_vec.items,
                casi: m_casi.items,
            },
            por_rama,
            cota: cota_inferior(uniq.len() - dudas.len() - numericas, &dudas),
            tipos,
            supuestos,
            iguales_demostradas: demostradas,
            iguales_numericas: numericas,
            sin_separar,
            contradicciones,
            separadas_con_mas_bits: separadas,
        });
        sets.push(uniq);
    }
    (out, None)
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
    let g = |c: &crate::formas::G| {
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
    *celda.get_or_init(|| escalate_far_raw(formas, a, b, p))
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
    let g = |c: &crate::formas::G| {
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
        let r = crate::formas::mod4(&am2);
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
