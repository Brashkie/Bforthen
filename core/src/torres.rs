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
    /// E = exp(l), |E| astronómico (≥ e^(2^59)).
    Ast(Complex),
    /// Base astronómica elevada a un exponente c·Λ con c imaginario puro: módulo acotado por
    /// e^(±π|c|) y fase desconocida.
    Opaco { base: usize, w: usize, c: Complex },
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
    /// Candidatos repetidos con igualdad DEMOSTRADA (misma forma exacta salvo múltiplo de 4).
    pub iguales_demostradas: usize,
    /// Candidatos repetidos solo según las bolas (formas distintas): igualdad sin demostrar.
    pub iguales_numericas: usize,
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
    let k = e.re.mul_pow2(-2).round_mid_to_int();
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
            let (lz, _) = wrap(ez, p).ok_or("Λ en el borde ±2 (corte de rama)")?;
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
                return Ok(Val::Opaco { base: z, w, c });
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
            let (lz, _) = wrap(ez, p).ok_or("Λ en el borde ±2")?;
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
        (
            Opaco {
                base: b1, c: c1, ..
            },
            Opaco {
                base: b2, c: c2, ..
            },
        ) => {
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

/// Forma exacta de E(z^w) = X(E_w)·(E_z − 4k), si la base es normal y ambas formas se conocen.
fn form_of(
    formas: &mut Formas,
    vals: &[Val],
    fid: &[Option<u32>],
    z: usize,
    w: usize,
    p: u64,
) -> Option<u32> {
    let (Val::Fin(ez), Some(fz), Some(fw)) = (&vals[z], fid[z], fid[w]) else {
        return None;
    };
    let (_, k) = wrap(ez, p)?;
    let lam = formas.minus_4k(&formas.get(fz).clone(), &k);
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
    let mut formas = Formas::new();
    let mut vals: Vec<Val> = vec![Val::Fin(Complex::from_i64(1, 0))];
    let mut fid: Vec<Option<u32>> = vec![Some(formas.intern(Form::constant((1, 0))))];
    let mut sets: Vec<Vec<usize>> = vec![vec![], vec![0]];
    let mut out = vec![Termino {
        n: 1,
        valor: 1,
        candidatos: 1,
        monstruos: 0,
        supuestos: vec![],
        iguales_demostradas: 0,
        iguales_numericas: 0,
        contradicciones: 0,
        separadas_con_mas_bits: 0,
    }];
    for n in 2..=nmax {
        let mut cand: Vec<usize> = vec![];
        for k in 1..n {
            for &z in &sets[k] {
                for &w in &sets[n - k] {
                    match power(&vals, z, w, p) {
                        Ok(v) => {
                            let f = form_of(&mut formas, &vals, &fid, z, w, p);
                            vals.push(v);
                            fid.push(f);
                            cand.push(vals.len() - 1);
                        }
                        Err(e) => return (out, Some(format!("n = {n}: {e}"))),
                    }
                }
            }
        }
        let total = cand.len();
        let mut keys: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
        let key_of = |formas: &mut Formas, i: usize| fid[i].map(|f| formas.value_key(f));
        let (mut demostradas, mut numericas, mut contradicciones, mut separadas) = (0, 0, 0, 0);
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
        for c in fin {
            let key = key_of(&mut formas, c);
            // 1) misma forma exacta: igualdad demostrada (y las bolas deben estar de acuerdo)
            if let Some(&u) = key.and_then(|k| keys.get(&k)) {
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
            let mut igual = false;
            for &u in &uniq[start..] {
                if cmp_fin(vals_fin(&vals, c), vals_fin(&vals, u), p) != Cmp::Igual {
                    continue;
                }
                // formas distintas: puede ser una casi-igualdad (p. ej. 1 − 10^−1299)
                if let (Some(fc), Some(fu)) = (fid[c], fid[u])
                    && escalate(&formas, fc, fu, pmax) == Cmp::Distinto
                {
                    separadas += 1;
                    continue;
                }
                igual = true;
                break;
            }
            if igual {
                numericas += 1;
                continue;
            }
            if let Some(k) = key {
                keys.insert(k, c);
            }
            uniq.push(c);
        }
        // monstruos: contra todo lo anterior
        let mut supuestos = vec![];
        let mut monstruos = 0;
        for c in rest {
            let key = key_of(&mut formas, c);
            if key.is_some_and(|k| keys.contains_key(&k)) {
                demostradas += 1;
                continue;
            }
            let mut dup = false;
            let mut sup = 0usize;
            for &u in &uniq {
                match compare(&vals, c, u, p) {
                    Cmp::Igual => {
                        dup = true;
                        break;
                    }
                    Cmp::Supuesto => {
                        // casi 1 (desviación e^(−e^κ), κ > 20) frente a un normal que parece 1:
                        // si la forma del normal demuestra que no es 1, su desviación es mucho mayor
                        let resuelto = match (&vals[c], &vals[u], fid[u]) {
                            (Val::CasiUno { kappa, .. }, Val::Fin(_), Some(fu)) => {
                                kappa.sub(&Real::from_i64(20), p).sign() == Some(Ordering::Greater)
                                    && escalate_not_one(&formas, fu, pmax)
                            }
                            _ => false,
                        };
                        if !resuelto {
                            sup += 1;
                        }
                    }
                    Cmp::Distinto => {}
                }
            }
            if dup {
                numericas += 1;
                continue;
            }
            if let Val::Opaco { w, .. } = vals[c] {
                // c = X(E_w) = ±i exactamente si E_w es un entero impar (forma constante)
                let exacto = fid[w].is_some_and(|f| {
                    let g = formas.get(f);
                    g.t.is_empty() && g.c0.1.is_zero() && g.c0.0.is_odd()
                });
                if !exacto {
                    supuestos
                        .push("valor opaco: c imaginario puro (Re c = 0 a esta precisión)".into());
                }
            }
            if sup > 0 {
                supuestos.push(format!(
                    "valor {} nuevo: {sup} comparaciones sin decidir, contadas como distintas",
                    kind(&vals[c])
                ));
            }
            if let Some(k) = key {
                keys.insert(k, c);
            }
            monstruos += 1;
            uniq.push(c);
        }
        out.push(Termino {
            n,
            valor: uniq.len(),
            candidatos: total,
            monstruos,
            supuestos,
            iguales_demostradas: demostradas,
            iguales_numericas: numericas,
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

/// Dos valores normales que las bolas no separan pero con formas distintas: se reevalúan desde
/// las formas con precisión creciente. `Distinto` si alguna precisión los separa.
fn escalate(formas: &Formas, a: u32, b: u32, pmax: u64) -> Cmp {
    let mut p = 1024;
    while p <= pmax {
        let mut memo = std::collections::HashMap::new();
        if let (Some(x), Some(y)) = (
            eval_form(formas, a, p, &mut memo),
            eval_form(formas, b, p, &mut memo),
        ) && cmp_fin(&x, &y, p) == Cmp::Distinto
        {
            return Cmp::Distinto;
        }
        p *= 2;
    }
    Cmp::Igual
}

/// ¿E ≢ 0 (mod 4)? reevaluando la forma con precisión creciente (`true` = demostrado ≠ 1).
fn escalate_not_one(formas: &Formas, a: u32, pmax: u64) -> bool {
    let mut p = 1024;
    while p <= pmax {
        let mut memo = std::collections::HashMap::new();
        if let Some(x) = eval_form(formas, a, p, &mut memo)
            && cmp_fin(&x, &Complex::zero(), p) == Cmp::Distinto
        {
            return true;
        }
        p *= 2;
    }
    false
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
    /// Pares de clases con claves distintas que ni 16384 bits separan (deben ser 0).
    pub sin_separar: usize,
}

/// Contraste de [`calcular`] por otro camino: agrupa por clave exacta primero (sin mirar las
/// bolas), evalúa cada clase desde su forma con 1024 bits (no con las bolas incrementales) y
/// comprueba que las clases vecinas estén separadas, subiendo bits si hace falta.
pub fn contrastar(nmax: usize, p: u64, pmax: u64) -> (Vec<Contraste>, Option<String>) {
    let mut formas = Formas::new();
    let mut vals: Vec<Val> = vec![Val::Fin(Complex::from_i64(1, 0))];
    let mut fid: Vec<Option<u32>> = vec![Some(formas.intern(Form::constant((1, 0))))];
    let mut sets: Vec<Vec<usize>> = vec![vec![], vec![0]];
    let mut out = vec![];
    let pe = 1024;
    let mut memo = std::collections::HashMap::new();
    for n in 2..=nmax {
        let mut cand: Vec<usize> = vec![];
        for k in 1..n {
            for &z in &sets[k] {
                for &w in &sets[n - k] {
                    match power(&vals, z, w, p) {
                        Ok(v) => {
                            let f = form_of(&mut formas, &vals, &fid, z, w, p);
                            vals.push(v);
                            fid.push(f);
                            cand.push(vals.len() - 1);
                        }
                        Err(e) => return (out, Some(format!("n = {n}: {e}"))),
                    }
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
        for (&k, &c) in &by_key {
            match eval_form(&formas, k, pe, &mut memo) {
                Some(e) => reps.push((k, c, e)),
                None => {
                    return (
                        out,
                        Some(format!("n = {n}: forma no evaluable a {pe} bits")),
                    );
                }
            }
        }
        reps.sort_by(|a, b| a.2.im.to_f64().total_cmp(&b.2.im.to_f64()));
        // 3) vecinas: toda pareja dentro de la ventana debe separarse
        let (mut separadas, mut sin_separar) = (0, 0);
        for i in 0..reps.len() {
            let xi = reps[i].2.im.to_f64();
            for j in i + 1..reps.len() {
                let xj = reps[j].2.im.to_f64();
                if xj - xi > 1e-9 * (1.0 + xi.abs()) {
                    break;
                }
                if cmp_fin(&reps[i].2, &reps[j].2, pe) == Cmp::Distinto {
                    continue;
                }
                if escalate(&formas, reps[i].0, reps[j].0, pmax) == Cmp::Distinto {
                    separadas += 1;
                } else {
                    sin_separar += 1;
                }
            }
        }
        // 4) monstruos: por clave si la tienen; si no, comparados entre sí
        let mut mreps: Vec<usize> = vec![];
        let mut mkeys: std::collections::HashSet<u32> = std::collections::HashSet::new();
        for &c in &monst {
            if let Some(k) = fid[c].map(|f| formas.value_key(f)) {
                if by_key.contains_key(&k) || !mkeys.insert(k) {
                    continue;
                }
            } else if mreps.iter().any(|&u| compare(&vals, c, u, p) == Cmp::Igual) {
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
            sin_separar,
        });
        sets.push(uniq);
    }
    (out, None)
}
