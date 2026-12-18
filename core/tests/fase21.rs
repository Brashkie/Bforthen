// SPDX-License-Identifier: GPL-3.0-or-later
//! Aritmética de bolas (`bola.rs`): constantes con 100 decimales, identidades que deben contener
//! el 0, argumentos enormes y casos que no se pueden decidir.

use bforthen::bola::{Complex, Real};
use std::cmp::Ordering;

const PI100: &str = "31415926535897932384626433832795028841971693993751\
                     058209749445923078164062862089986280348253421170679";
const E100: &str = "27182818284590452353602874713526624977572470936999\
                    595749669676277240766303535475945713821785251664274";
const LN2_100: &str = "6931471805599453094172321214581765680755001343602\
                       552541206800094933936219696947156058633269964186875";

#[test]
fn constantes_con_100_decimales() {
    let p = 420;
    assert_eq!(Real::pi(p).digits(100), PI100);
    assert_eq!(Real::from_i64(1).exp(p).unwrap().digits(100), E100);
    assert_eq!(Real::ln2(p).digits(100), LN2_100);
    // el radio es del orden de la precisión pedida
    assert!(Real::pi(p).rad().top() < -(p as i64) + 8);
}

#[test]
fn identidades_que_contienen_el_cero() {
    let p = 300;
    let third = Real::from_i64(1).div(&Real::from_i64(3), p).unwrap();
    // x = 10^34 + 1/3: el seno necesita reducir un argumento de 113 bits
    let big = Real::from_int(bforthen::bigint::Int::from_i128(10i128.pow(34))).add(&third, p);
    for x in [
        third.clone(),
        big.clone(),
        third.neg(),
        Real::dyadic(-7, -3),
    ] {
        let (s, c) = x.sin_cos(p).unwrap();
        let one = s
            .mul(&s, p)
            .add(&c.mul(&c, p), p)
            .sub(&Real::from_i64(1), p);
        assert!(one.contains_zero(), "sen² + cos² − 1 no contiene 0");
        // el radio crece con |x| (x lleva su propio error de redondeo relativo)
        assert!(one.rad().top() < -(p as i64) + 40 + x.top().unwrap_or(0).max(0));
    }
    for x in [third.clone(), Real::from_i64(12345), Real::dyadic(3, -200)] {
        let back = x.ln(p).unwrap().exp(p).unwrap().sub(&x, p);
        assert!(back.contains_zero(), "exp(ln x) − x no contiene 0");
    }
    // atan(1) = π/4, raíz de 2 al cuadrado
    let d = Real::from_i64(1)
        .atan(p)
        .unwrap()
        .mul_pow2(2)
        .sub(&Real::pi(p), p);
    assert!(d.contains_zero());
    let r2 = Real::from_i64(2).sqrt(p).unwrap();
    assert!(r2.mul(&r2, p).sub(&Real::from_i64(2), p).contains_zero());
}

#[test]
fn argumentos_y_cuadrantes() {
    let p = 200;
    let pi = Real::pi(p);
    let one = Real::from_i64(1);
    let m1 = Real::from_i64(-1);
    let z = Real::zero();
    // (y, x, múltiplo de π/4)
    for (y, x, k) in [
        (&one, &one, 1),
        (&one, &m1, 3),
        (&m1, &m1, -3),
        (&m1, &one, -1),
        (&one, &z, 2),
        (&m1, &z, -2),
        (&z, &m1, 4),
    ] {
        let a = Real::atan2(y, x, p).unwrap();
        let want = pi.mul_i64(k, p).mul_pow2(-2);
        assert!(a.sub(&want, p).contains_zero(), "atan2({k})");
    }
    // en el corte de rama con una bola que contiene 0 no se decide
    let fuzzy = Real::zero().widen(bforthen::bola::Rad::pow2(-50));
    assert!(Real::atan2(&fuzzy, &m1, p).is_none());
    assert_eq!(Real::from_i64(-3).sign(), Some(Ordering::Less));
    assert_eq!(fuzzy.sign(), None);
}

#[test]
fn exponencial_y_logaritmo_complejos() {
    let p = 256;
    let i = Complex::from_i64(0, 1);
    // i^i = exp(i·Log i) = e^(−π/2)
    let li = i.ln(p).unwrap();
    let ii = i.mul(&li, p).exp(p).unwrap();
    let want = Real::pi(p).mul_pow2(-1).neg().exp(p).unwrap();
    assert!(ii.re.sub(&want, p).contains_zero());
    assert!(ii.im.contains_zero());
    // ln(exp(z)) = z si Im z ∈ (−π, π)
    let z = Complex::new(Real::dyadic(5, -1), Real::dyadic(-11, -2));
    let back = z.exp(p).unwrap().ln(p).unwrap().sub(&z, p);
    assert!(back.re.contains_zero() && back.im.contains_zero());
    // exp de un argumento ≥ 2^60 no cabe: se rechaza en lugar de dar basura
    assert!(Real::dyadic(1, 61).exp(p).is_none());
}

#[test]
fn mas_precision_da_bolas_dentro_de_las_anteriores() {
    let x = Real::from_int(bforthen::bigint::Int::from_i128(10i128.pow(34)))
        .add(&Real::dyadic(1, -5), 1200);
    let (s1, _) = x.sin_cos(160).unwrap();
    let (s2, _) = x.sin_cos(1000).unwrap();
    // el centro fino está dentro de la bola gruesa, y la fina es mucho más estrecha
    assert!(s1.sub(&s2.mid(), 1000).contains_zero());
    assert!(s2.rad().top() < s1.rad().top() - 700);
}

#[test]
fn a198683_reproduce_los_terminos_publicados() {
    // OEIS A198683, a(1..12); a(12) = 2926 confirmado en noviembre de 2026
    let known = [1, 1, 2, 3, 7, 15, 34, 77, 187, 462, 1152, 2926];
    let (t, fallo) = bforthen::torres::calcular(12, 256);
    assert!(fallo.is_none());
    for (x, k) in t.iter().zip(known) {
        assert_eq!(x.valor, k, "a({})", x.n);
        assert!(x.supuestos.is_empty(), "a({}) sin supuestos", x.n);
    }
    // n = 12: exactamente un valor astronómico (módulo e^(±e^(10³⁴))), demostrado distinto
    assert_eq!(t[11].monstruos, 1);
}

#[test]
fn formas_exactas_reglas_basicas() {
    use bforthen::formas::{Form, Formas};
    let mut f = Formas::new();
    let one = f.intern(Form::constant((1, 0)));
    // E(i^i) = X(1)·1 = i (constante: X(1) = i, no queda término X)
    let e_ii = f.times_x(one, &Form::constant((1, 0)));
    assert_eq!(e_ii, Form::constant((0, 1)));
    // (i^i)^i: X(1)·i = −1;  i^((i^i)^i): X(−1)·1 = −i;  ((i^i)^i)^i: X(1)·(−1) = −i  → iguales
    let e_iii = f.times_x(one, &e_ii);
    assert_eq!(e_iii, Form::constant((-1, 0)));
    let m1 = f.intern(e_iii.clone());
    let a = f.times_x(m1, &Form::constant((1, 0)));
    let b = f.times_x(one, &e_iii);
    let (ka, kb) = (f.intern(a), f.intern(b));
    assert_eq!(f.value_key(ka), f.value_key(kb));
    // E y E + 4 dan el mismo valor; E + 2 no
    let k0 = f.value_key(ka);
    let shifted = f.minus_4k(&f.get(ka).clone(), &bforthen::bigint::Int::from_i128(-1));
    let ks = f.intern(shifted);
    assert_eq!(f.value_key(ks), k0);
}

#[test]
fn a198683_igualdades_demostradas_y_a13() {
    let (t, fallo) = bforthen::torres::calcular(13, 256);
    assert!(fallo.is_none());
    for x in &t {
        // toda fusión de valores tiene demostración exacta (misma forma salvo múltiplo de 4)
        assert_eq!(x.iguales_numericas, 0, "n = {}", x.n);
        assert_eq!(x.contradicciones, 0, "n = {}", x.n);
    }
    // n = 13: 5 casi-iguales (como 1 − 10^−1299) que 256 bits no separan y la forma sí
    assert_eq!(t[12].separadas_con_mas_bits, 5);
    assert_eq!(t[12].valor, 7541);
    // un solo supuesto: el valor opaco, de fase indecidible
    assert_eq!(t[12].supuestos.len(), 1);
}

#[test]
fn a198683_contraste_independiente_hasta_11() {
    // clases por clave exacta, evaluadas desde la forma: mismo resultado y todo separado
    let (a, _) = bforthen::torres::calcular(11, 256);
    let (c, fallo) = bforthen::torres::contrastar(11, 256, 16384);
    assert!(fallo.is_none());
    for (x, y) in c.iter().zip(a.iter().skip(1)) {
        assert_eq!(x.valor, y.valor, "n = {}", x.n);
        assert_eq!(x.sin_separar, 0, "n = {}", x.n);
    }
}

#[test]
fn potencias_reproduce_las_sucesiones_publicadas() {
    // A002845, A003018, A003019, A145545…A145549 (bases 2 a 9): formas exactas
    for (a, nmax) in [
        (2u8, 16usize),
        (3, 16),
        (4, 15),
        (5, 15),
        (6, 14),
        (7, 14),
        (8, 14),
        (9, 14),
    ] {
        let (t, fallo) = bforthen::potencias::calcular(a, nmax, 30_000_000);
        assert!(fallo.is_none(), "base {a}");
        let known = bforthen::potencias::conocidos(a);
        for x in &t {
            assert_eq!(x.valor as u64, known[x.n - 1], "base {a}, n = {}", x.n);
        }
    }
    // la igualdad 2^S + 2^S = 2^(S+1) (acarreo) es la que fusiona valores en base 2
    let (t2, _) = bforthen::potencias::calcular(2, 4, 1000);
    let (t5, _) = bforthen::potencias::calcular(5, 4, 1000);
    assert_eq!((t2[2].valor, t5[2].valor), (1, 2));
}

#[test]
fn a198683_a14_con_horquilla_rigurosa() {
    let (t, fallo) = bforthen::torres::calcular(14, 256);
    assert!(fallo.is_none(), "{fallo:?}");
    let x = &t[13];
    // toda fusión demostrada por forma exacta; ninguna solo numérica
    assert_eq!(x.iguales_numericas, 0);
    assert_eq!(x.contradicciones, 0);
    // a(14) = 19620 si ningún monstruo coincide por accidente; horquilla demostrada [19604, 19620]:
    // 19588 normales más 16 monstruos distintos de todo lo demás, dos a dos
    assert_eq!(x.valor, 19620);
    // ningún par de monstruos que los números no distingan queda sin demostrar
    assert!(x.sospechosas.is_empty(), "{:?}", x.sospechosas);
    assert_eq!(x.valor - x.indecisos, 19588);
    assert_eq!(x.cota, 19604);
    // 7 valores 1 + e^(−10^34), que antes se tomaban por astronómicos de fase desconocida
    let mini = x.tipos.iter().filter(|&&k| k == "casi 1 (mini)").count();
    assert_eq!(mini, 7);
    // la cota nueva nunca es peor que restar todos los indecisos
    for x in &t {
        assert!(
            x.valor - x.indecisos <= x.cota && x.cota <= x.valor,
            "n = {}",
            x.n
        );
    }
    // a(13): [7540, 7541]
    assert_eq!((t[12].valor, t[12].indecisos), (7541, 1));
    assert_eq!(t[12].cota, 7540);
}

/// La cota inferior es el tamaño de un conjunto distinto dos a dos: en grafos pequeños al azar no
/// puede pasar del máximo exacto (fuerza bruta).
#[test]
fn cota_inferior_no_supera_el_maximo_exacto() {
    use bforthen::torres::cota_inferior;
    let mut r = bforthen::rng::Rng::new(198683);
    let mut iguales = 0;
    for _ in 0..2000 {
        let n = 1 + r.below(10) as usize;
        let dudas: Vec<Option<Vec<usize>>> = (0..n)
            .map(|i| (r.below(5) > 0).then(|| (0..i).filter(|_| r.below(4) == 0).collect()))
            .collect();
        let max = (0u32..1 << n)
            .filter(|s| {
                (0..n).filter(|i| s >> i & 1 == 1).all(|i| match &dudas[i] {
                    None => false,
                    Some(d) => d.iter().all(|j| s >> j & 1 == 0),
                })
            })
            .map(|s| s.count_ones() as usize)
            .max()
            .unwrap();
        let c = cota_inferior(100, &dudas);
        assert!(c <= 100 + max, "{dudas:?}");
        iguales += usize::from(c == 100 + max);
    }
    assert!(
        iguales > 1800,
        "la búsqueda voraz solo acierta {iguales} de 2000"
    );
}

/// Alrededor de 1 minuto en release: `cargo test --release -- --ignored a198683_a15`.
#[test]
#[ignore]
fn a198683_a15_con_horquilla_rigurosa() {
    let (t, fallo) = bforthen::torres::calcular(15, 256);
    assert!(fallo.is_none(), "{fallo:?}");
    let x = &t[14];
    // las casi-igualdades de tamaño 10^(−150000) se separan partiendo la forma en E₀ + δ
    assert_eq!(x.iguales_numericas, 0);
    assert_eq!(x.contradicciones, 0);
    // 51500 y no 51512: repetidos del tipo (y^W)^a = (y^a)^W, con W diminuto o y^W casi 1
    assert_eq!(x.valor, 51500);
    // el único par sin demostrar es distinto (E₁ − E₂ = 4k·e^(−π/2), trascendente si k ≠ 0)
    assert_eq!(x.sospechosas.len(), 1);
    assert_eq!(x.valor - x.indecisos, 51351);
    assert_eq!(x.cota, 51420);
    // Ada, con reglas y aritmética independientes, da la misma partición de los monstruos
    if bforthen::ada::path().is_some() {
        let c = bforthen::ada::contrastar(&t).unwrap();
        assert!(c.iter().all(|x| x.coincide()), "{c:?}");
        assert_eq!(c.last().map(|x| x.clases_ada), Some(149));
    }
    // candidatos libres (fuera del método): nada se afirma de ellos
    assert_eq!(x.tipos.iter().filter(|&&k| k == "libre").count(), 16);
}

/// Un símbolo (exponente desconocido) solo coincide consigo mismo, y demuestra (i^Y)^i = (i^i)^Y.
#[test]
fn simbolos_para_exponentes_desconocidos() {
    use bforthen::formas::{Form, Formas};
    let mut f = Formas::new();
    let uno = Form::constant((1, 0));
    let i = f.intern(uno.clone());
    let (s, t) = (f.simbolo(), f.simbolo());
    assert_ne!(f.value_key(s), f.value_key(t));
    // E(i^Y) = X(S); E((i^Y)^i) = X(1)·X(S); E((i^i)^Y) = X(S)·X(1)
    let iy = f.times_x(s, &uno);
    let iyi = f.times_x(i, &iy);
    let ii = f.times_x(i, &uno);
    let iiy = f.times_x(s, &ii);
    let otro = f.times_x(t, &ii);
    let (a, b, c) = (f.intern(iyi), f.intern(iiy), f.intern(otro));
    assert_eq!(f.value_key(a), f.value_key(b));
    assert_ne!(f.value_key(a), f.value_key(c));
    // X(S)·X(T) = X(T)·X(S), y S + T no se confunde con otro símbolo
    let (xs, xt) = (f.times_x(s, &uno), f.times_x(t, &uno));
    let (st, ts) = (f.times_x(s, &xt), f.times_x(t, &xs));
    assert_eq!(f.intern(st), f.intern(ts));
    let suma = f.add(&f.get(s).clone(), &f.get(t).clone());
    let (suma, u) = (f.intern(suma), f.simbolo());
    assert_ne!(f.value_key(suma), f.value_key(u));
}
