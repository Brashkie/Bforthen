// SPDX-License-Identifier: GPL-3.0-or-later
//! Forma canónica.
//!
//! `canon(e)` devuelve una expresión equivalente en forma normal. Garantías:
//!
//! 1. **Conserva el valor:** si `e` vale `v`, `canon(e)` vale `v` (o se desborda).
//! 2. **Conserva los errores matemáticos:** si `e` falla (división entre cero,
//!    dominio), `canon(e)` también falla. Por eso `1/n - 1/n` NO se convierte en `0`,
//!    pero `n - n` sí.
//! 3. **Idempotente:** `canon(canon(e)) == canon(e)`.
//! 4. **Canónica módulo asociatividad y conmutatividad (AC):** expresiones que solo
//!    difieren en el orden o agrupación de sumas y productos, en `a - b` frente a
//!    `a + (-b)`, en `a/b` frente a `a * b^-1`, o en el nombre de las variables
//!    ligadas, dan el mismo `Id`.
//!
//! Reglas:
//! - `a - b → a + (-1)*b`, `-a → (-1)*a`, `a/b → a * b^-1`.
//! - Sumas y productos: se aplanan, se ordenan con un orden estructural total y se
//!   pliegan las constantes.
//! - Sumas: se agrupan términos semejantes (`2n + 3n → 5n`). Un término con
//!   coeficiente 0 solo se elimina si no puede fallar.
//! - Productos: se agrupan potencias de la misma base (`n*n^2 → n^3`) solo cuando
//!   los exponentes tienen el mismo signo, para no perder un error en 0.
//!   En un producto con constante 0 se descartan todos los factores que no pueden
//!   fallar y se conservan los demás: `0*n*(1/n) → 0/n`, `0*n → 0`.
//! - Potencias: `x^1 → x`; `x^0 → 1` si `x` no puede fallar;
//!   `(x^a)^b → x^(ab)` con `a, b` enteros no nulos y no ambos negativos;
//!   `(a·b)^k → a^k·b^k` con `k` entero no nulo.
//! - Variables ligadas de `sum` → `k, j, i…` según la profundidad.
//! - Subexpresiones sin variables libres que evalúan sin error → constante.
//!
//! La igualdad *semántica* general (p. ej. `(n+1)^2` frente a `n^2 + 2n + 1`) NO es
//! tarea de esta fase: la resolverán las huellas de la fase 0.2.
//!
//! **Rango.** Las garantías 3 y 4 valen mientras todas las constantes que aparecen
//! quepan en `i64`. Si alguna no cabe, el plegado de constantes queda incompleto y
//! el resultado puede depender de la agrupación. Esa situación se detecta y se
//! informa con [`Canon::in_range`] `= false`. Las garantías 1 y 2 (valor y errores)
//! se mantienen siempre.

use std::cmp::Ordering;

use crate::eval::{Env, eval};
use crate::expr::{Arena, BOUND_BASE, Id, Node};
use crate::rational::Q;

/// Resultado de [`canon_checked`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Canon {
    pub id: Id,
    /// `false` si alguna constante no cupo en `i64`: el valor sigue siendo correcto,
    /// pero no se garantiza que la forma sea canónica.
    pub in_range: bool,
}

/// Forma canónica (ver el comentario del módulo).
pub fn canon(a: &mut Arena, id: Id) -> Id {
    canon_checked(a, id).id
}

/// Forma canónica e indicación de si se mantuvo dentro del rango de `i64`.
pub fn canon_checked(a: &mut Arena, id: Id) -> Canon {
    let saved = std::mem::replace(&mut a.out_of_range, false);
    let r = canon_at(a, id, 0);
    let oor = std::mem::replace(&mut a.out_of_range, saved);
    Canon {
        id: r,
        in_range: !oor,
    }
}

fn canon_at(a: &mut Arena, id: Id, depth: u8) -> Id {
    if let Some(&(r, oor)) = a.canon_memo.get(&(id, depth)) {
        a.out_of_range |= oor;
        return r;
    }
    let outer = std::mem::replace(&mut a.out_of_range, false);
    let r = match a.get(id) {
        Node::Num(..) | Node::Var(_) => id,
        Node::Neg(x) => {
            let cx = canon_at(a, x, depth);
            let m1 = a.int(-1);
            mk_mul(a, vec![m1, cx])
        }
        Node::Add(x, y) => {
            let (cx, cy) = (canon_at(a, x, depth), canon_at(a, y, depth));
            mk_add(a, vec![cx, cy])
        }
        Node::Sub(x, y) => {
            let (cx, cy) = (canon_at(a, x, depth), canon_at(a, y, depth));
            let m1 = a.int(-1);
            let ny = mk_mul(a, vec![m1, cy]);
            mk_add(a, vec![cx, ny])
        }
        Node::Mul(x, y) => {
            let (cx, cy) = (canon_at(a, x, depth), canon_at(a, y, depth));
            mk_mul(a, vec![cx, cy])
        }
        Node::Div(x, y) => {
            let (cx, cy) = (canon_at(a, x, depth), canon_at(a, y, depth));
            let m1 = a.int(-1);
            let inv = mk_pow(a, cy, m1);
            mk_mul(a, vec![cx, inv])
        }
        Node::Pow(x, y) => {
            let (cx, cy) = (canon_at(a, x, depth), canon_at(a, y, depth));
            mk_pow(a, cx, cy)
        }
        n @ (Node::Fact(_) | Node::Fib(_) | Node::Binom(..)) => {
            let n2 = n.map(|c| canon_at(a, c, depth));
            let id2 = a.intern(n2);
            fold(a, id2)
        }
        Node::Sum { var, lo, hi, body } => {
            let (cl, ch) = (canon_at(a, lo, depth), canon_at(a, hi, depth));
            let nv = BOUND_BASE
                .checked_add(depth)
                .expect("demasiadas sumas anidadas");
            let body = if var == nv {
                body
            } else {
                let nvid = a.var(nv);
                a.subst(body, var, nvid)
            };
            let cb = canon_at(a, body, depth + 1);
            let s = a.intern(Node::Sum {
                var: nv,
                lo: cl,
                hi: ch,
                body: cb,
            });
            fold(a, s)
        }
    };
    let oor = a.out_of_range;
    a.out_of_range = outer || oor;
    a.canon_memo.insert((id, depth), (r, oor));
    r
}

/// Si la expresión no tiene variables libres y evalúa sin error, la sustituye por su valor.
fn fold(a: &mut Arena, id: Id) -> Id {
    if matches!(a.get(id), Node::Num(..)) || !a.is_closed(id) {
        return id;
    }
    match eval(a, id, &mut Env::new()) {
        Ok(q) => a.num_q(q).unwrap_or_else(|| {
            a.out_of_range = true; // el valor existe pero no cabe en i64
            id
        }),
        Err(e) => {
            if !e.is_math() {
                a.out_of_range = true;
            }
            id
        }
    }
}

fn q_of(n: i64, d: i64) -> Q {
    Q::new(n as i128, d as i128).expect("Num siempre tiene denominador > 0")
}

fn fits(q: Q) -> bool {
    i64::try_from(q.num()).is_ok() && i64::try_from(q.den()).is_ok()
}

fn chain(a: &mut Arena, fs: Vec<Id>, mul: bool) -> Id {
    let mut it = fs.into_iter();
    let mut acc = it.next().expect("cadena vacía");
    for f in it {
        acc = a.intern(if mul {
            Node::Mul(acc, f)
        } else {
            Node::Add(acc, f)
        });
    }
    fold(a, acc)
}

fn sort(a: &Arena, v: &mut [Id]) {
    v.sort_by(|&x, &y| order(a, x, y));
}

// ---- productos ---------------------------------------------------------------

/// Producto canónico de factores ya canónicos.
fn mk_mul(a: &mut Arena, input: Vec<Id>) -> Id {
    let mut flat = Vec::new();
    for f in input {
        a.flatten(f, true, &mut flat);
    }
    let mut c = Q::ONE;
    let mut loose: Vec<Id> = Vec::new(); // constantes que no se pudieron plegar (desbordamiento)
    let mut entries: Vec<(Id, i64)> = Vec::new(); // (base, exponente entero)
    for f in flat {
        let merged = match a.get(f) {
            Node::Num(n, d) => match c.mul(q_of(n, d)) {
                Ok(x) if fits(x) => {
                    c = x;
                    true
                }
                _ => {
                    loose.push(f);
                    false
                }
            },
            Node::Pow(b, e) => match a.get(e) {
                Node::Num(k, 1) => push_entry(&mut entries, b, k),
                _ => push_entry(&mut entries, f, 1),
            },
            _ => push_entry(&mut entries, f, 1),
        };
        a.out_of_range |= !merged;
    }
    if c == Q::ZERO {
        // 0 · (factores que no pueden fallar) = 0: se descartan todos ellos, sea cual sea
        // la agrupación original. Solo se conservan los que pueden fallar, para no perder
        // su error. Así el resultado no depende de cómo estaba agrupado el producto.
        entries.retain(|&(b, k)| !(k >= 0 && a.is_total(b)));
        loose.clear();
        if entries.is_empty() {
            return a.int(0);
        }
    }
    let mut fs: Vec<Id> = Vec::with_capacity(entries.len() + 1);
    for (b, k) in entries {
        if k == 1 {
            fs.push(b);
        } else {
            let e = a.int(k);
            fs.push(mk_pow(a, b, e));
        }
    }
    fs.extend(loose);
    sort(a, &mut fs);
    if c != Q::ONE || fs.is_empty() {
        let cid = a.num_q(c).expect("c cabe por construcción");
        fs.insert(0, cid);
    }
    if fs.len() == 1 {
        return fs[0];
    }
    chain(a, fs, true)
}

/// Junta `base^k` con una entrada previa de la misma base si los exponentes tienen
/// el mismo signo estricto (`x^2 * x^-1` no se junta: perdería el error en x = 0).
/// Devuelve `false` solo si la suma de exponentes se desbordó.
fn push_entry(entries: &mut Vec<(Id, i64)>, base: Id, k: i64) -> bool {
    if k != 0 {
        for e in entries.iter_mut() {
            if e.0 == base && e.1.signum() == k.signum() {
                match e.1.checked_add(k) {
                    Some(s) => {
                        e.1 = s;
                        return true;
                    }
                    None => {
                        entries.push((base, k));
                        return false;
                    }
                }
            }
        }
    }
    entries.push((base, k));
    true
}

/// Potencia canónica de base y exponente ya canónicos.
fn mk_pow(a: &mut Arena, b: Id, e: Id) -> Id {
    if let Node::Num(k, 1) = a.get(e) {
        if k == 1 {
            return b;
        }
        if k == 0 && a.is_total(b) {
            return a.int(1);
        }
        // (a·b)^k = a^k · b^k para k entero, con los mismos errores:
        // ambos lados fallan exactamente cuando a = 0 o b = 0 (si k < 0).
        if k != 0 && matches!(a.get(b), Node::Mul(..)) {
            let mut fs = Vec::new();
            a.flatten(b, true, &mut fs);
            let ps: Vec<Id> = fs.into_iter().map(|f| mk_pow(a, f, e)).collect();
            return mk_mul(a, ps);
        }
        if let Node::Pow(x, e2) = a.get(b)
            && let Node::Num(j, 1) = a.get(e2)
            && j != 0
            && k != 0
            && !(j < 0 && k < 0)
        {
            match j.checked_mul(k) {
                Some(m) => {
                    let me = a.int(m);
                    return mk_pow(a, x, me);
                }
                None => a.out_of_range = true,
            }
        }
    }
    let p = a.intern(Node::Pow(b, e));
    fold(a, p)
}

// ---- sumas -------------------------------------------------------------------

/// Separa un término en (coeficiente, factores no constantes).
fn split_term(a: &Arena, t: Id) -> (Q, Vec<Id>) {
    if let Node::Mul(..) = a.get(t) {
        let mut fs = Vec::new();
        a.flatten(t, true, &mut fs);
        if let Node::Num(n, d) = a.get(fs[0]) {
            return (q_of(n, d), fs[1..].to_vec());
        }
        return (Q::ONE, fs);
    }
    (Q::ONE, vec![t])
}

/// Suma canónica de términos ya canónicos.
fn mk_add(a: &mut Arena, input: Vec<Id>) -> Id {
    // Se mide el desbordamiento de esta llamada por separado del que ya traía la arena.
    let outer_oor = std::mem::replace(&mut a.out_of_range, false);
    let r = mk_add_inner(a, input);
    a.out_of_range |= outer_oor;
    r
}

fn mk_add_inner(a: &mut Arena, input: Vec<Id>) -> Id {
    let mut flat = Vec::new();
    for t in input {
        a.flatten(t, false, &mut flat);
    }
    let mut c = Q::ZERO;
    let mut loose: Vec<Id> = Vec::new();
    let mut groups: Vec<(Vec<Id>, Q)> = Vec::new();
    'terms: for t in flat {
        if let Node::Num(n, d) = a.get(t) {
            match c.add(q_of(n, d)) {
                Ok(x) if fits(x) => c = x,
                _ => {
                    loose.push(t);
                    a.out_of_range = true;
                }
            }
            continue;
        }
        let (coef, fac) = split_term(a, t);
        for g in groups.iter_mut() {
            if g.0 == fac {
                if let Ok(s) = g.1.add(coef)
                    && fits(s)
                {
                    g.1 = s;
                    continue 'terms;
                }
                a.out_of_range = true;
            }
        }
        groups.push((fac, coef));
    }
    let mut terms: Vec<Id> = Vec::with_capacity(groups.len() + 1);
    for (fac, coef) in groups {
        if coef == Q::ZERO && fac.iter().all(|&f| a.is_total(f)) {
            continue;
        }
        let mut v = Vec::with_capacity(fac.len() + 1);
        if coef != Q::ONE {
            v.push(a.num_q(coef).expect("coef cabe por construcción"));
        }
        v.extend(fac);
        terms.push(mk_mul(a, v));
    }
    // Hay que volver a agrupar si al reconstruir:
    // - un término quedó como suma (3(n-1) - 2(n-1) → n - 1) o como constante, o
    // - dos términos acabaron con los mismos factores (0*n*n^-1 → 0*n^-1, igual que n^-1).
    // Termina: cada vuelta reduce el anidamiento o el número de términos. Si hubo
    // desbordamiento, dos claves repetidas pueden no ser fusionables: no se reintenta.
    let mut keys: Vec<Vec<Id>> = terms.iter().map(|&t| split_term(a, t).1).collect();
    keys.sort();
    let dup = !a.out_of_range && keys.windows(2).any(|w| w[0] == w[1]);
    if dup
        || terms
            .iter()
            .any(|&t| matches!(a.get(t), Node::Add(..) | Node::Num(..)))
    {
        terms.extend(loose);
        if c != Q::ZERO {
            terms.push(a.num_q(c).expect("c cabe por construcción"));
        }
        return mk_add(a, terms);
    }
    terms.extend(loose);
    sort(a, &mut terms);
    if c != Q::ZERO || terms.is_empty() {
        terms.push(a.num_q(c).expect("c cabe por construcción")); // la constante, al final
    }
    if terms.len() == 1 {
        return terms[0];
    }
    chain(a, terms, false)
}

// ---- orden estructural total ---------------------------------------------------

fn rank(n: Node) -> u8 {
    match n {
        Node::Num(..) => 0,
        Node::Var(_) => 1,
        Node::Pow(..) => 2,
        Node::Fact(_) => 3,
        Node::Fib(_) => 4,
        Node::Binom(..) => 5,
        Node::Sum { .. } => 6,
        Node::Mul(..) => 7,
        Node::Add(..) => 8,
        Node::Neg(_) => 9,
        Node::Sub(..) => 10,
        Node::Div(..) => 11,
    }
}

/// Orden total que solo depende de la estructura (no del orden de creación de los `Id`),
/// para que la forma canónica sea la misma en cualquier ejecución.
pub fn order(a: &Arena, x: Id, y: Id) -> Ordering {
    if x == y {
        return Ordering::Equal;
    }
    let (nx, ny) = (a.get(x), a.get(y));
    let r = rank(nx).cmp(&rank(ny));
    if r != Ordering::Equal {
        return r;
    }
    match (nx, ny) {
        (Node::Num(n1, d1), Node::Num(n2, d2)) => (n1, d1).cmp(&(n2, d2)),
        (Node::Var(v1), Node::Var(v2)) => v1.cmp(&v2),
        (Node::Sum { var: v1, .. }, Node::Sum { var: v2, .. }) if v1 != v2 => v1.cmp(&v2),
        _ => {
            let ((kx, n), (ky, _)) = (nx.kids(), ny.kids());
            for i in 0..n {
                let o = order(a, kx[i], ky[i]);
                if o != Ordering::Equal {
                    return o;
                }
            }
            Ordering::Equal
        }
    }
}
