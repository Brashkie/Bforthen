// SPDX-License-Identifier: GPL-3.0-or-later
//! Grafo de flips con simetría cíclica Z₃ (Moosbauer y Poole): esquemas n×n hechos de órbitas
//! {t, σt, σ²t} y términos fijos, buscados módulo 2 y levantados a los enteros.

use bforthen::lift::is_correct_mod2;
use bforthen::tensor::{self, Scheme};
use std::collections::HashMap;
use std::sync::atomic::AtomicU32;
use std::time::{Duration, Instant};

/// Traspuesta de un factor n×n (por filas).
fn tr(x: &[i8], n: usize) -> Vec<i8> {
    (0..n * n).map(|k| x[(k % n) * n + k / n]).collect()
}

/// El esquema (módulo 2) es invariante bajo σ(U, V, W) = (V, Wᵀ, Uᵀ): cada término aparece
/// tantas veces como su imagen.
fn invariant(s: &Scheme) -> bool {
    let n = s.n;
    let key = |t: [Vec<i8>; 3]| t.map(|f| f.iter().map(|&c| (c & 1) as u8).collect::<Vec<_>>());
    let mut count: HashMap<_, i64> = HashMap::new();
    for t in &s.terms {
        *count.entry(key(t.clone())).or_default() += 1;
    }
    s.terms.iter().all(|t| {
        let img = key([t[1].clone(), tr(&t[2], n), tr(&t[0], n)]);
        count.get(&img) == count.get(&key(t.clone()))
    })
}

fn sym_walk(n: usize, part: &[u8], target: usize, seed: u64, flips: u64) -> Scheme {
    let stop = AtomicU32::new(0);
    let w = bforthen::zk::flip_walk_sym(n, part, target, seed, flips, 1_000_000, 50_000, &stop)
        .expect("dimensiones válidas");
    Scheme::from_coefs(n, n, n, &w.coefs)
}

#[test]
fn punto_de_partida_con_particion_diagonal() {
    // sin flips devuelve el punto de partida (ya reducido): como mucho (n³ − n)/3 órbitas de la
    // base, más las correcciones de cada grupo (|P|³ − |P|)/3, y un término fijo por grupo
    for (n, part, most) in [
        (3, vec![0u8, 1, 2], 27),      // la partición trivial: el algoritmo escolar
        (3, vec![0, 1, 0], 32),        // {1,3},{2}: 8 + 2 órbitas, 2 fijos
        (5, vec![0, 1, 2, 1, 0], 135), // la del artículo: 40 + 4 órbitas, 3 fijos
    ] {
        let s = sym_walk(n, &part, 1, 1, 0);
        assert!(
            is_correct_mod2(&s),
            "n = {n}: el punto de partida debe multiplicar mod 2"
        );
        assert!(
            invariant(&s),
            "n = {n}: el punto de partida debe ser simétrico"
        );
        assert!(
            s.rank() <= most,
            "n = {n}, partición {part:?}: {} > {most}",
            s.rank()
        );
        // rango = 3·órbitas + fijos: con un fijo por grupo, rango ≡ grupos (mod 3)
        let groups = part.iter().collect::<std::collections::HashSet<_>>().len();
        assert_eq!(s.rank() % 3, groups % 3, "n = {n}");
    }
    // la partición trivial no tiene nada que reducir: es exactamente el algoritmo escolar
    assert_eq!(sym_walk(3, &[0, 1, 2], 1, 1, 0).rank(), 27);
}

#[test]
fn laderman_3x3_con_23_productos_simetrico() {
    let part = tensor::sym_partition(3);
    for seed in 1..=5 {
        let s = sym_walk(3, &part, 23, seed, 5_000_000);
        assert_eq!(s.rank(), 23, "semilla {seed}");
        assert!(is_correct_mod2(&s), "semilla {seed}: correcto mod 2");
        assert!(invariant(&s), "semilla {seed}: invariante bajo la rotación");
    }
}

#[test]
fn paseos_simetricos_correctos_mod_2_en_4x4_y_5x5() {
    // cualquier rango intermedio también debe ser correcto e invariante
    for (n, flips) in [(4, 200_000), (5, 200_000)] {
        let part = tensor::sym_partition(n);
        for seed in 1..=3 {
            let s = sym_walk(n, &part, 1, seed, flips);
            assert!(
                s.rank() < n * n * n,
                "n = {n}: debe bajar del algoritmo escolar"
            );
            assert!(is_correct_mod2(&s), "n = {n}, semilla {seed}");
            assert!(invariant(&s), "n = {n}, semilla {seed}");
        }
    }
}

#[test]
fn busqueda_simetrica_levanta_a_los_enteros() {
    let r = tensor::search_sym(
        3,
        &tensor::sym_partition(3),
        23,
        7,
        Instant::now() + Duration::from_secs(30),
        Duration::from_secs(30),
        2,
    );
    let s = r.best.expect("levantado a los enteros");
    assert_eq!(s.rank(), 23);
    assert!(s.is_correct(), "ecuaciones de Brent exactas en los enteros");
}

#[test]
fn rechaza_dimensiones_que_no_caben() {
    let stop = AtomicU32::new(0);
    assert!(bforthen::zk::flip_walk_sym(6, &[0; 6], 1, 1, 10, 10, 10, &stop).is_none());
    assert!(bforthen::zk::flip_walk_sym(3, &[0; 2], 1, 1, 10, 10, 10, &stop).is_none());
    assert!(bforthen::zk::flip_walk_sym(3, &[0, 40, 0], 1, 1, 10, 10, 10, &stop).is_none());
}

#[test]
fn restriccion_de_un_algoritmo_mayor() {
    // el algoritmo escolar restringido es el escolar de la forma menor
    let s = Scheme::standard(3, 3, 3).restrict(&[0, 2], &[0, 1, 2], &[1, 2]);
    assert_eq!((s.n, s.m, s.p, s.rank()), (2, 3, 2, 12));
    assert!(s.is_correct());
    // Laderman simétrico (23, enteros) restringido a todas las formas menores: siempre correcto
    let r = tensor::search_sym(
        3,
        &tensor::sym_partition(3),
        23,
        3,
        Instant::now() + Duration::from_secs(30),
        Duration::from_secs(30),
        2,
    );
    let big = r.best.expect("23 levantado");
    for (n, m, p) in [(2, 3, 3), (3, 2, 3), (3, 3, 2), (2, 2, 3), (2, 2, 2)] {
        let s = tensor::restrict_best(&big, n, m, p).expect("cabe");
        assert!(s.is_correct(), "{n}×{m}×{p}");
        assert!(s.rank() <= 23, "{n}×{m}×{p}: {}", s.rank());
    }
    // 2×3×3 sale con menos productos que 23 (se pierden los términos de la fila quitada)
    assert!(tensor::restrict_best(&big, 2, 3, 3).unwrap().rank() < 23);
    // no cabe: forma mayor que el original
    assert!(tensor::restrict_best(&big, 4, 3, 3).is_none());
}

#[test]
fn formas_rectangulares_y_posibles_records() {
    use bforthen::autonomous::{SHAPES, possible_record};
    // toda forma de la rotación tiene un mejor conocido con el que compararse
    for &(n, m, p) in &SHAPES {
        assert!(tensor::best_known(n, m, p).is_some(), "{n}×{m}×{p}");
    }
    // las rectangulares nuevas caben en 4×5×5 (se puede partir de su restricción)
    for (n, m, p) in [(2, 3, 5), (2, 4, 5), (2, 5, 5), (3, 4, 5), (3, 5, 5)] {
        assert!(SHAPES.contains(&(n, m, p)));
        assert!(n <= 4 && m <= 5 && p <= 5);
    }
    // aviso solo por debajo del mejor conocido; igualarlo no es un posible récord
    let l = possible_record("t", 4, 4, 4, 47).expect("47 < 48");
    assert!(l.contains("POSIBLE RÉCORD  matrices 4x4x4  47 productos (mejor conocido 48)"));
    assert!(possible_record("t", 4, 4, 4, 48).is_none());
    assert!(possible_record("t", 3, 4, 5, 46).is_some());
    // forma sin mejor conocido en la tabla: no se puede afirmar nada
    assert!(possible_record("t", 5, 5, 4, 1).is_some()); // 4×5×5 en otro orden: 76
    assert!(possible_record("t", 1, 1, 7, 1).is_none());
}

#[test]
fn restricciones_de_records_y_variantes() {
    use bforthen::autonomous::{restricted_seed, restricted_seeds};
    // (solo lee los registros; sin registros, la lista está vacía y no hay nada que comprobar)
    let v = restricted_seeds(3, 4, 5);
    for w in v.windows(2) {
        assert!(
            w[0].rank() <= w[1].rank(),
            "ordenadas de menos a más productos"
        );
    }
    for s in &v {
        assert_eq!((s.n, s.m, s.p), (3, 4, 5));
        assert!(s.is_correct());
    }
    // sin repetidos
    let texts: std::collections::HashSet<_> = v.iter().map(|s| s.show().join("; ")).collect();
    assert_eq!(texts.len(), v.len());
    // la primera es la de menos productos
    assert_eq!(
        restricted_seed(3, 4, 5).map(|s| s.rank()),
        v.first().map(|s| s.rank())
    );
}

#[test]
fn paseo_aleatorio_da_variantes_correctas() {
    // desde el algoritmo escolar 3×3×3: cada paseo es correcto, con 27 productos o menos, y
    // semillas distintas dan algoritmos distintos
    let s0 = Scheme::standard(3, 3, 3);
    let mut seen = std::collections::HashSet::new();
    for seed in 0..6u64 {
        let s = tensor::wander(&s0, seed, 2_000).expect("cabe");
        assert!(s.is_correct(), "semilla {seed}");
        assert!(s.rank() <= 27);
        seen.insert(s.coefs());
    }
    assert!(seen.len() > 1, "semillas distintas, paseos distintos");
    // sin flips, el mismo algoritmo
    assert_eq!(tensor::wander(&s0, 1, 0).unwrap().coefs(), s0.coefs());
    // no cabe en el kernel: factores de más de 32 entradas
    assert!(bforthen::zk::flip_wander(6, 6, 6, 1, 10, &[0; 108]).is_none());
}
