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

/// Un valor de la torre.
#[derive(Clone, Debug)]
pub enum Val {
    /// E conocido como bola.
    Fin(Complex),
    /// E = exp(l), |E| astronómico (≥ e^(2^59)).
    Ast(Complex),
    /// Base astronómica elevada a un exponente c·Λ con c imaginario puro: módulo acotado por
    /// e^(±π|c|) y fase desconocida.
    Opaco { base: usize, c: Complex },
    /// Exponente doblemente pequeño: el valor es 1 + algo de tamaño e^(−e^κ), con κ en la bola.
    CasiUno { kappa: Real, z: usize, w: usize },
    /// Exponente doblemente grande con fase desconocida.
    Doble { z: usize, w: usize },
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
    /// Comparaciones que no se pudieron decidir (cada una cuenta como distinta).
    pub supuestos: Vec<String>,
}

fn half_pi(p: u64) -> Real {
    Real::pi(p).mul_pow2(-1)
}

/// Λ = E − 4k con Re Λ ∈ (−2, 2]. `None` si la bola toca el borde ±2.
fn wrap(e: &Complex, p: u64) -> Option<Complex> {
    let k = e.re.mul_pow2(-2).round_mid_to_int();
    let l = e.re.sub(&Real::from_int(k.mul(&Int::from_i128(4))), p);
    let two = Real::from_i64(2);
    let hi = l.sub(&two, p).sign()?;
    let lo = l.add(&two, p).sign()?;
    (hi == Ordering::Less && lo == Ordering::Greater).then(|| Complex::new(l, e.im.clone()))
}

/// Un logaritmo cualquiera (no necesariamente principal): ln z, o ln(−z) + iπ en el corte.
fn ln_any(z: &Complex, p: u64) -> Option<Complex> {
    if let Some(l) = z.ln(p) {
        return Some(l);
    }
    let l = z.neg().ln(p)?;
    Some(Complex::new(l.re, l.im.add(&Real::pi(p), p)))
}

/// iπ/2·E como complejo.
fn ipi2(e: &Complex, p: u64) -> Complex {
    Complex::new(e.im.neg(), e.re.clone()).mul_real(&half_pi(p + 32), p)
}

/// ¿E₁ − E₂ es múltiplo de 4? (Fin contra Fin)
fn cmp_fin(a: &Complex, b: &Complex, p: u64) -> Cmp {
    let d = a.sub(b, p);
    if !d.im.contains_zero() {
        return Cmp::Distinto;
    }
    let t = d.re.mul_pow2(-2);
    let k = t.round_mid_to_int();
    if t.sub(&Real::from_int(k), p).contains_zero() {
        Cmp::Igual
    } else {
        Cmp::Distinto
    }
}

/// Para E = exp(l): (signo de Im E, ln|Im E|).
fn im_log(l: &Complex, p: u64) -> Option<(Ordering, Real)> {
    let (s, _) = l.im.sin_cos(p)?;
    let sg = s.sign()?;
    let ls = if sg == Ordering::Less { s.neg() } else { s }.ln(p)?;
    Some((sg, l.re.add(&ls, p)))
}

/// Genera z^w. `Err` si el caso se sale de lo que el método sabe tratar.
fn power(vals: &[Val], z: usize, w: usize, p: u64) -> Result<Val, String> {
    match (&vals[z], &vals[w]) {
        (Val::Fin(ez), Val::Fin(ew)) => {
            let lz = wrap(ez, p).ok_or("Λ en el borde ±2 (corte de rama)")?;
            let arg = ipi2(ew, p);
            match arg.exp(p + 32) {
                Some(x) => Ok(Val::Fin(x.mul(&lz, p))),
                None => {
                    let ll = ln_any(&lz, p + 32).ok_or("Λ = 0 con exponente astronómico")?;
                    Ok(Val::Ast(arg.add(&ll, p)))
                }
            }
        }
        (Val::Ast(l), Val::Fin(ew)) => {
            // Λ_z = i·Im E_z + ρ, ρ ∈ (−2, 2] desconocido; E = c·Λ_z con c = exp(iπ/2·E_w)
            let c = ipi2(ew, p)
                .exp(p + 32)
                .ok_or("base y exponente astronómicos")?;
            if c.re.contains_zero() {
                return Ok(Val::Opaco { base: z, c });
            }
            let (sg, lim) = im_log(l, p + 32).ok_or("fase de una base astronómica indecidible")?;
            if lim.sub(&Real::from_i64(64), p).sign() != Some(Ordering::Greater) {
                return Err("parte imaginaria de una base astronómica demasiado pequeña".into());
            }
            let lc = ln_any(&c, p + 32).ok_or("logaritmo de c")?;
            let mut im = half_pi(p + 32); // ln i = iπ/2
            if sg == Ordering::Less {
                im = im.add(&Real::pi(p + 32), p + 32);
            }
            // ρ cambia ln E en menos de 4·e^(−|Im E|): muy por debajo de 2^−p
            let l2 = lc.add(&Complex::new(lim, im), p).add(
                &Complex::new(Real::zero().widen(Rad::pow2(-(p as i64))), Real::zero()),
                p,
            );
            Ok(Val::Ast(l2))
        }
        (Val::Fin(ez), Val::Ast(lw)) => {
            // arg = iπ/2·exp(lw) = exp(la), la = lw + ln(π/2) + iπ/2
            let la_re = lw.re.add(&half_pi(p + 32).ln(p + 32).ok_or("ln(π/2)")?, p);
            let la_im = lw.im.add(&half_pi(p + 32), p);
            let (_, cs) = la_im.sin_cos(p + 32).ok_or("fase indecidible")?;
            let lz = wrap(ez, p).ok_or("Λ en el borde ±2")?;
            if lz.re.contains_zero() && lz.im.contains_zero() {
                return Ok(Val::Fin(Complex::zero())); // 1^w = 1
            }
            match cs.sign() {
                Some(Ordering::Less) => {
                    // Re arg → −∞: |E| = e^(Re arg)·|Λ| doblemente pequeño
                    let lc = cs.neg().ln(p + 32).ok_or("ln|cos|")?;
                    Ok(Val::CasiUno {
                        kappa: la_re.add(&lc, p),
                        z,
                        w,
                    })
                }
                Some(_) => Ok(Val::Doble { z, w }),
                None => Err("fase de un exponente astronómico indecidible".into()),
            }
        }
        _ => Err("valor demasiado grande para este método (nivel 3)".into()),
    }
}

/// Compara dos valores (al menos uno no es Fin, o ambos Fin).
fn compare(vals: &[Val], a: usize, b: usize, p: u64) -> Cmp {
    use Val::*;
    match (&vals[a], &vals[b]) {
        (Fin(x), Fin(y)) => cmp_fin(x, y, p),
        (Ast(l), Fin(e)) | (Fin(e), Ast(l)) => {
            // |Im E| astronómico frente a uno moderado
            match im_log(l, p) {
                Some((_, lim)) => {
                    // |Im E_fin| < 2^t, así que ln|Im E_fin| < t (ln 2 < 1)
                    let t = e.im.mag_upper().top().max(0);
                    let big = lim.sub(&Real::from_i64(t + 2), p).sign() == Some(Ordering::Greater);
                    if big { Cmp::Distinto } else { Cmp::Supuesto }
                }
                None => Cmp::Supuesto,
            }
        }
        (Ast(l1), Ast(l2)) => {
            let d = l1.sub(l2, p);
            if d.re.contains_zero() {
                let t = d.im.div(&Real::pi(p).mul_pow2(1), p);
                if let Some(t) = t {
                    let k = t.round_mid_to_int();
                    if t.sub(&Real::from_int(k), p).contains_zero() {
                        return Cmp::Igual;
                    }
                }
            }
            match (im_log(l1, p), im_log(l2, p)) {
                (Some((s1, a1)), Some((s2, a2))) => {
                    if s1 != s2 || !a1.sub(&a2, p).contains_zero() {
                        Cmp::Distinto
                    } else {
                        Cmp::Supuesto
                    }
                }
                _ => Cmp::Supuesto,
            }
        }
        (Opaco { base: b1, c: c1 }, Opaco { base: b2, c: c2 }) => {
            if b1 == b2 && cmp_c(c1, c2, p) {
                Cmp::Igual
            } else {
                Cmp::Supuesto
            }
        }
        (Opaco { c, .. }, Fin(e)) | (Fin(e), Opaco { c, .. }) => {
            // |valor opaco| ∈ [e^(−π|c|), e^(π|c|)]; |valor| = e^(−π/2·Im E)
            let cm = c.re.mul(&c.re, p).add(&c.im.mul(&c.im, p), p).sqrt(p);
            match cm {
                Some(cm) => {
                    let lim = cm.mul_pow2(1); // π|c| / (π/2) = 2|c|
                    let a = e.im.mul(&e.im, p).sqrt(p);
                    match a {
                        Some(a) if a.sub(&lim, p).sign() == Some(Ordering::Greater) => {
                            Cmp::Distinto
                        }
                        _ => Cmp::Supuesto,
                    }
                }
                None => Cmp::Supuesto,
            }
        }
        (Opaco { .. }, Ast(_)) | (Ast(_), Opaco { .. }) => Cmp::Distinto,
        (CasiUno { .. }, Ast(_)) | (Ast(_), CasiUno { .. }) => Cmp::Distinto,
        (
            CasiUno {
                kappa: k1,
                z: z1,
                w: w1,
            },
            CasiUno {
                kappa: k2,
                z: z2,
                w: w2,
            },
        ) => {
            if z1 == z2 && w1 == w2 {
                Cmp::Igual
            } else if !k1.sub(k2, p).contains_zero() {
                Cmp::Distinto
            } else {
                Cmp::Supuesto
            }
        }
        (CasiUno { .. }, Fin(e)) | (Fin(e), CasiUno { .. }) => {
            // el casi-uno es ≠ 1; el otro es 1 exacto o está lejos de 1
            match cmp_fin(e, &Complex::zero(), p) {
                Cmp::Distinto => Cmp::Distinto,
                _ => Cmp::Supuesto,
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

fn kind(v: &Val) -> &'static str {
    match v {
        Val::Fin(_) => "normal",
        Val::Ast(_) => "astronómico",
        Val::Opaco { .. } => "opaco",
        Val::CasiUno { .. } => "casi 1",
        Val::Doble { .. } => "doble",
    }
}

/// Calcula a(1..=nmax) con `p` bits. Devuelve los términos calculados; si un nivel se sale del
/// método, para ahí con el motivo.
pub fn calcular(nmax: usize, p: u64) -> (Vec<Termino>, Option<String>) {
    let mut vals: Vec<Val> = vec![Val::Fin(Complex::from_i64(1, 0))];
    let mut sets: Vec<Vec<usize>> = vec![vec![], vec![0]];
    let mut out = vec![Termino {
        n: 1,
        valor: 1,
        candidatos: 1,
        monstruos: 0,
        supuestos: vec![],
    }];
    for n in 2..=nmax {
        let mut cand: Vec<usize> = vec![];
        for k in 1..n {
            for &z in &sets[k] {
                for &w in &sets[n - k] {
                    match power(&vals, z, w, p) {
                        Ok(v) => {
                            vals.push(v);
                            cand.push(vals.len() - 1);
                        }
                        Err(e) => return (out, Some(format!("n = {n}: {e}"))),
                    }
                }
            }
        }
        let total = cand.len();
        // normales: ordenados por Im E y comparados con los cercanos
        let (mut fin, rest): (Vec<usize>, Vec<usize>) = cand
            .into_iter()
            .partition(|&i| matches!(vals[i], Val::Fin(_)));
        let im = |i: usize| match &vals[i] {
            Val::Fin(e) => e.im.to_f64(),
            _ => 0.0,
        };
        fin.sort_by(|&a, &b| im(a).partial_cmp(&im(b)).unwrap_or(Ordering::Equal));
        let mut uniq: Vec<usize> = vec![];
        let mut start = 0;
        for c in fin {
            let ci = im(c);
            while start < uniq.len() && im(uniq[start]) < ci - 1e-9 * (1.0 + ci.abs()) {
                start += 1;
            }
            if !uniq[start..]
                .iter()
                .any(|&u| cmp_fin(vals_fin(&vals, c), vals_fin(&vals, u), p) == Cmp::Igual)
            {
                uniq.push(c);
            }
        }
        // monstruos: contra todo lo anterior
        let mut supuestos = vec![];
        let mut monstruos = 0;
        for c in rest {
            let mut dup = false;
            let mut sup = 0usize;
            for &u in &uniq {
                match compare(&vals, c, u, p) {
                    Cmp::Igual => {
                        dup = true;
                        break;
                    }
                    Cmp::Supuesto => sup += 1,
                    Cmp::Distinto => {}
                }
            }
            if !dup {
                if let Val::Opaco { .. } = vals[c] {
                    supuestos
                        .push("valor opaco: c imaginario puro (Re c = 0 a esta precisión)".into());
                }
                if sup > 0 {
                    supuestos.push(format!(
                        "valor {} nuevo: {sup} comparaciones sin decidir, contadas como distintas",
                        kind(&vals[c])
                    ));
                }
                monstruos += 1;
                uniq.push(c);
            }
        }
        out.push(Termino {
            n,
            valor: uniq.len(),
            candidatos: total,
            monstruos,
            supuestos,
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
