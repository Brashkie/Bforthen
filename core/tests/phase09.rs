// SPDX-License-Identifier: GPL-3.0-or-later
//! Fase 0.9: búsqueda evolutiva (programación genética con sumas de dos variables).

use bforthen::bigint::BigQ;
use bforthen::exact::{self, ExactEnv, Limits};
use bforthen::expr::Arena;
use bforthen::gp::{self, Factor, Free, G, Hyper, Lin, Point, Species};
use bforthen::parse::parse;
use bforthen::rng::Rng;

fn lin(a: i8, b: i8, c: i8) -> Lin {
    Lin { a, b, c }
}

/// Motzkin: Σ C(n, 2k)·(2k)! / (k!·(k+1)!)
fn motzkin() -> Hyper {
    Hyper {
        num: 1,
        den: 1,
        sum: true,
        shift: false,
        factors: vec![
            (Factor::Binom(lin(1, 0, 0), lin(0, 2, 0)), false),
            (Factor::Fact(lin(0, 2, 0)), false),
            (Factor::Fact(lin(0, 1, 0)), true),
            (Factor::Fact(lin(0, 1, 1)), true),
        ],
    }
}

const MOTZKIN: [i128; 24] = [
    1, 1, 2, 4, 9, 21, 51, 127, 323, 835, 2188, 5798, 15511, 41835, 113634, 310572, 853467,
    2356779, 6536382, 18199284, 50852019, 142547559, 400763223, 1129760415,
];

fn target(v: &[i128; 24]) -> gp::Target {
    std::array::from_fn(|i| Some(v[i]))
}

/// El evaluador rápido (i128 + tablas) coincide con el exacto de enteros grandes en árboles
/// aleatorios, incluidas las sumas de dos variables.
#[test]
fn evaluador_rapido_contra_exacto() {
    let mut rng = Rng::new(42);
    let mut compared = 0;
    for _ in 0..1500 {
        let t = Free::random(&mut rng).tree();
        let vals = gp::values(&t);
        let mut a = Arena::new();
        let v = a.var_index("n").unwrap();
        let e = parse(&mut a, &gp::to_text(&t)).unwrap();
        let mut env = ExactEnv::new(Limits::default());
        for (n, p) in vals.iter().enumerate().take(12) {
            env.set(v, BigQ::from_i128(n as i128));
            env.reset_steps();
            let x = exact::eval(&a, e, &mut env);
            match p {
                // un error de recursos del exacto no es comparable; un valor distinto o un
                // error matemático, sí
                Point::Val(q) => match &x {
                    Ok(b) => {
                        assert_eq!(*b, BigQ::from_q(*q), "{}", gp::to_text(&t));
                        compared += 1;
                    }
                    Err(e) => assert!(!e.is_math(), "{}: {e:?}", gp::to_text(&t)),
                },
                Point::Undef => assert!(
                    // indefinido: el exacto no puede dar un valor (puede agotar recursos antes)
                    x.is_err(),
                    "{} en n = {n}: {x:?}",
                    gp::to_text(&t)
                ),
                Point::Overflow => {}
            }
        }
    }
    assert!(compared > 4000, "{compared}");
}

#[test]
fn genoma_hipergeometrico_de_motzkin() {
    let t = motzkin().tree();
    assert!(gp::valid(&t));
    assert_eq!(t.len(), 19);
    // los términos con (2k)! ≥ 34! desbordan i128 aunque C(n, 2k) = 0: el producto es 0
    // y los puntos restantes se deciden con aritmética exacta
    assert_eq!(gp::fitness(&t, &target(&MOTZKIN)).0, 24);
    assert_eq!(
        gp::to_text(&t),
        "sum(k, 0, n, ((C(n, (2 * k)) * fact((2 * k))) / (fact(k) * fact((k + 1)))))"
    );
}

#[test]
fn busqueda_local_completa_un_factor() {
    // falta (k+1)! en el denominador: la búsqueda local lo encuentra en un paso
    let mut h = motzkin();
    h.factors.pop();
    let tgt = target(&MOTZKIN);
    assert!(gp::fitness(&h.tree(), &tgt).0 < 24);
    let best = h
        .neighbors()
        .into_iter()
        .map(|s| (gp::fitness(&s.tree(), &tgt).0, s))
        .max_by_key(|x| x.0)
        .unwrap();
    assert_eq!(best.0, 24);
}

#[test]
fn simplificacion_conserva_aciertos() {
    // n + (n − n)·fib(3) → n
    let bloated = vec![G::Add, G::N, G::Mul, G::Sub, G::N, G::N, G::Fib, G::Three];
    let tgt: gp::Target = std::array::from_fn(|i| Some(i as i128));
    let s = gp::simplify(&bloated, &tgt);
    assert_eq!(s, vec![G::N]);
}

#[test]
fn validez_de_los_arboles() {
    assert!(gp::valid(&[G::Sum0, G::K]));
    assert!(!gp::valid(&[G::K])); // k fuera de una suma
    assert!(!gp::valid(&[G::Sum0, G::Sum1, G::K])); // sumas anidadas
    assert!(!gp::valid(&[G::Add, G::N])); // incompleto
    assert_eq!(gp::subtree_end(&[G::Add, G::N, G::Mul, G::N, G::One], 2), 5);
}

#[test]
fn evolucion_corta_encuentra_catalan() {
    // Catalan = C(2n, n)/(n + 1)
    let catalan: [i128; 24] = {
        let mut v = [0i128; 24];
        v[0] = 1;
        for i in 1..24 {
            v[i] = v[i - 1] * (4 * i as i128 - 2) / (i as i128 + 1);
        }
        v
    };
    let prm = gp::Params {
        population: 1500,
        islands: 4,
        time_limit: std::time::Duration::from_secs(90),
        seed: 3,
    };
    let o = gp::evolve::<Hyper>(&target(&catalan), &prm);
    assert!(o.solved(), "mejor: {}/{}", o.hits, o.points);
}
