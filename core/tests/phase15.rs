// SPDX-License-Identifier: GPL-3.0-or-later
//! Kernels de la búsqueda (Zig): el evaluador de `kernels/zig/gpeval.zig` frente al evaluador
//! independiente de `core/src/eval.rs`, y el grafo de flips de `kernels/zig/flips.zig`.

use bforthen::eval::{self, Env};
use bforthen::expr::Arena;
use bforthen::gp::{self, G, Point};
use bforthen::parse::parse;
use bforthen::rational::{Error, Q};
use bforthen::tensor;

/// Valores de referencia en n = 0…23 con el evaluador de Rust.
fn reference(t: &[G]) -> Vec<Result<Q, Error>> {
    let mut a = Arena::new();
    let id = parse(&mut a, &gp::to_text(t)).expect("texto del árbol");
    let v = a.var_index("n").unwrap();
    (0..gp::NP)
        .map(|n| {
            let mut env = Env::new();
            env.set(v, Q::int(n as i128));
            eval::eval(&a, id, &mut env)
        })
        .collect()
}

#[test]
fn evaluador_zig_coincide_con_eval() {
    let (mut exact, mut total) = (0, 0);
    for seed in 0..20u64 {
        for t in gp::bench_corpus(2000, seed) {
            for (n, (z, r)) in gp::values(&t).iter().zip(reference(&t)).enumerate() {
                total += 1;
                let ok = match (z, &r) {
                    (Point::Val(q), Ok(w)) => {
                        exact += 1;
                        q == w
                    }
                    // desbordar significa «no se sabe»: en cualquiera de los dos lados es
                    // compatible con todo (el de la búsqueda puede desbordar antes, porque no
                    // reduce igual las fracciones intermedias; y si un operando desborda y otro
                    // es indefinido, eval informa del primero). Lo que nunca puede pasar es un
                    // valor distinto, o indefinido frente a un valor.
                    (_, Err(Error::Overflow)) | (Point::Overflow, _) => true,
                    (Point::Undef, Err(Error::Domain | Error::DivZero)) => true,
                    _ => false,
                };
                assert!(ok, "{} en n = {n}: Zig {z:?}, eval {r:?}", gp::to_text(&t));
            }
        }
    }
    // la mayoría de los puntos se comparan con valor exacto
    assert!(exact * 2 > total, "{exact} de {total}");
}

#[test]
fn minimo_de_i128_entre_menos_uno() {
    // regresión de la sesión autónoma 1: (−2 · 2^126) / (−1) = 2^127 no cabe en i128
    use G::*;
    let t = [
        Div, Mul, Neg, Two, Pow, Two, Mul, Two, Sub, Pow, Two, Mul, Two, Three, One, Neg, One,
    ];
    assert!(gp::valid(&t));
    assert!(gp::values(&t).iter().all(|p| *p == Point::Overflow));
    // −2 · 2^126 = i128::MIN sí cabe
    assert_eq!(gp::values(&t[1..15])[0], Point::Val(Q::int(i128::MIN)));
}

#[test]
fn arbol_mal_formado_no_rompe_nada() {
    // un árbol incompleto se rechaza como indefinido, sin leer fuera del array
    assert!(
        gp::values(&[G::Add, G::One])
            .iter()
            .all(|p| *p == Point::Undef)
    );
}

#[test]
fn flips_en_paralelo_alcanzan_el_optimo_2x2x2() {
    let r = tensor::walk_until(2, 2, 2, 7, 11, 1_000_000, 200_000, None, 4);
    assert_eq!(r.best.rank(), 7);
    assert!(r.best.is_correct());
}

/// Modelo coeficiente a coeficiente (el mismo de `verify/spark/src/bforthen-factors.ads`).
fn coefs(f: (u32, u32), len: u32) -> Vec<i32> {
    (0..len)
        .map(|i| i32::from(f.0 >> i & 1 == 1) - i32::from(f.1 >> i & 1 == 1))
        .collect()
}

#[test]
fn factores_zig_coinciden_con_el_modelo() {
    // todas las parejas de factores de 4 coeficientes y λ = ±1
    let all: Vec<(u32, u32)> = (0..81u32)
        .map(|mut v| {
            let (mut p, mut n) = (0, 0);
            for i in 0..4 {
                match v % 3 {
                    1 => p |= 1 << i,
                    2 => n |= 1 << i,
                    _ => {}
                }
                v /= 3;
            }
            (p, n)
        })
        .collect();
    for &x in &all {
        for &y in &all {
            for l in [1, -1] {
                let (s, r) = bforthen::zk::factor_ops(x, y, l).unwrap();
                let (cx, cy) = (coefs(x, 4), coefs(y, 4));
                let neg: Vec<i32> = cy.iter().map(|c| -c).collect();
                let want_s = if cx == cy {
                    1
                } else if cx == neg {
                    -1
                } else {
                    0
                };
                assert_eq!(s, want_s, "{x:?} {y:?}");
                let sum: Vec<i32> = cx.iter().zip(&cy).map(|(a, b)| a + l * b).collect();
                if sum.iter().all(|c| (-1..=1).contains(c)) {
                    let r = r.expect("debía caber");
                    assert_eq!(r.0 & r.1, 0);
                    assert_eq!(coefs(r, 4), sum);
                } else {
                    assert!(r.is_none());
                }
            }
        }
    }
    // entrada no válida: un coeficiente +1 y −1 a la vez
    assert!(bforthen::zk::factor_ops((1, 1), (0, 0), 1).is_none());
}

#[test]
fn parejas_simd_mod_2_y_carriles_de_todos_los_bloques() {
    // módulo 2: pareja ⇔ máscaras iguales, suma = XOR (σ = 2 sería un carril de más)
    for x in 0..64u32 {
        for y in 0..64u32 {
            assert_eq!(bforthen::zk::factor_ops_gf2(x, y), ((x == y) as i32, x ^ y));
        }
    }
    // factores de 32 coeficientes y signos opuestos, en carriles repartidos por los 8 bloques
    let mut rng = bforthen::rng::Rng::new(7);
    for _ in 0..20_000 {
        let p = rng.next_u64() as u32;
        let n = (rng.next_u64() as u32) & !p;
        let x = (p, n);
        assert_eq!(bforthen::zk::factor_ops(x, x, 1).unwrap().0, 1);
        let s = bforthen::zk::factor_ops(x, (n, p), 1).unwrap().0;
        assert_eq!(s, if p == n { 1 } else { -1 });
        let y = (p ^ 1, n & !1);
        if y != x && (y.0 & y.1) == 0 {
            assert_eq!(bforthen::zk::factor_ops(x, y, 1).unwrap().0, 0);
        }
    }
}

#[test]
fn strassen_por_strassen_da_4x4_con_49() {
    let s = tensor::walk(2, 2, 2, 7, 3, 1_000_000, 200_000).best;
    let k = s.kron(&s);
    assert_eq!((k.n, k.m, k.p, k.rank()), (4, 4, 4, 49));
    assert!(k.is_correct());
    assert_eq!(tensor::kron_plan(4, 4, 4).map(|x| x.0), Some(49));
}

#[test]
fn bloques_dan_5x5x5_con_108() {
    // 5 = 2 + 3 en cada dimensión: 7 + 3·11 + 3·15 + 23 = 108 productos
    assert_eq!(tensor::block_plan(5, 5, 5).map(|x| x.0), Some(108));
    let s = tensor::seed_scheme(5, 5, 5, 7, 4).unwrap();
    assert_eq!(s.rank(), 108);
    assert!(s.is_correct());
}

#[test]
fn un_esquema_sin_flips_posibles_se_reinicia() {
    // 2×3×3 se quedaba atascado en esquemas sin flips (86 766 flips y 0 reinicios)
    let r = tensor::walk(2, 3, 3, 14, 7, 2_000_000, 200_000);
    assert_eq!(r.flips, 2_000_000);
    assert!(r.restarts > 0);
    assert!(r.best.is_correct());
}
