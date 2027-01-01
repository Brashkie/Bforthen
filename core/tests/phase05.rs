// SPDX-License-Identifier: GPL-3.0-or-later
//! Fase 0.5: biblioteca C de algoritmos clásicos y fórmulas cerradas para sus sucesiones.

use bforthen::bigint::{Int, Nat};
use bforthen::ck;
use bforthen::expr::Arena;
use bforthen::fit::{self, Outcome, Target};
use bforthen::modp::{self, P};
use bforthen::parse::parse;
use bforthen::prove::{self, Verdict};

fn terms(name: &str, count: usize) -> Vec<Int> {
    let s = ck::find(name).unwrap_or_else(|| panic!("falta la sucesión {name}"));
    ck::terms(s.id, count).unwrap()
}

fn small(v: &[Int]) -> Vec<i128> {
    v.iter().map(|x| x.to_i128().unwrap()).collect()
}

#[test]
fn catalogo_con_al_menos_20_sucesiones() {
    let cat = ck::catalog();
    assert!(cat.len() >= 20, "solo {} sucesiones", cat.len());
    let mut names: Vec<&str> = cat.iter().map(|s| s.name.as_str()).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), cat.len(), "nombres repetidos");
    for s in &cat {
        assert!(!s.family.is_empty() && !s.desc.is_empty(), "{}", s.name);
        let t = ck::terms(s.id, 24).unwrap();
        assert_eq!(t.len(), 24, "{} no da los 24 términos de la traza", s.name);
    }
    assert!(ck::terms(-1, 5).is_err());
    assert!(ck::terms(cat.len() as i32, 5).is_err());
}

#[test]
fn valores_conocidos() {
    assert_eq!(
        small(&terms("particiones", 15)),
        [1, 1, 2, 3, 5, 7, 11, 15, 22, 30, 42, 56, 77, 101, 135]
    );
    assert_eq!(
        small(&terms("bell", 10)),
        [1, 1, 2, 5, 15, 52, 203, 877, 4140, 21147]
    );
    assert_eq!(
        small(&terms("motzkin", 10)),
        [1, 1, 2, 4, 9, 21, 51, 127, 323, 835]
    );
    assert_eq!(
        small(&terms("desarreglos", 9)),
        [1, 0, 1, 2, 9, 44, 265, 1854, 14833]
    );
    assert_eq!(
        small(&terms("phi", 13)),
        [0, 1, 1, 2, 2, 4, 2, 6, 4, 6, 4, 10, 4]
    );
    assert_eq!(
        small(&terms("primos", 14)),
        [0, 0, 1, 2, 2, 3, 3, 4, 4, 4, 4, 5, 5, 6]
    );
    assert_eq!(
        small(&terms("collatz", 10)),
        [0, 0, 1, 7, 2, 5, 8, 16, 3, 19]
    );
    assert_eq!(
        small(&terms("perrin", 10)),
        [3, 0, 2, 3, 2, 5, 5, 7, 10, 12]
    );
}

/// Los enteros grandes de C (base 10⁹) y los de Rust (base 2³²) son implementaciones
/// independientes: deben dar exactamente lo mismo.
#[test]
fn enteros_grandes_de_c_contra_rust() {
    let n = 150;
    // n! y Catalan
    let fact = terms("factorial", n);
    let cat = terms("catalan_dp", n);
    let mut f = Nat::one();
    for (k, t) in fact.iter().enumerate() {
        assert_eq!(*t, Int::from_nat(f.clone()), "{k}!");
        f = f.mul_small((k + 1) as u32);
    }
    // Catalan(k) = C(2k, k) / (k + 1) con la aritmética de Rust
    for (k, t) in cat.iter().enumerate().step_by(7) {
        let mut c = Nat::one();
        for i in 0..k {
            c = c
                .mul_small((2 * k - i) as u32)
                .divrem_small((i + 1) as u32)
                .0;
        }
        c = c.divrem_small((k + 1) as u32).0;
        assert_eq!(*t, Int::from_nat(c), "Catalan({k})");
    }
    // Fibonacci y Pell con sumas en Rust
    let fib = terms("fibonacci", n);
    let (mut a, mut b) = (Int::zero(), Int::from_i128(1));
    for t in &fib {
        assert_eq!(*t, a);
        let c = a.add(&b);
        a = b;
        b = c;
    }
    // n^n hasta n = 149 (exponenciación rápida en C)
    let ap = terms("aplicaciones", n);
    for k in [0usize, 1, 2, 17, 64, 99, 149] {
        let mut x = Nat::one();
        for _ in 0..k {
            x = x.mul_small(k as u32);
        }
        assert_eq!(ap[k], Int::from_nat(x), "{k}^{k}");
    }
}

#[test]
fn decimales_y_residuos() {
    let s = "123456789012345678901234567890123456789";
    let x = Int::from_decimal(s).unwrap();
    assert_eq!(x.to_string(), s);
    assert_eq!(Int::from_decimal("-42").unwrap().to_i128(), Some(-42));
    assert_eq!(Int::from_decimal("0").unwrap(), Int::zero());
    assert!(Int::from_decimal("12a").is_none() && Int::from_decimal("").is_none());
    // residuo de un número grande, comparado con la reducción por partes
    let big = Nat::from_decimal("98765432109876543210987654321").unwrap();
    let r = big.rem_u64(P);
    let hi = 98765432109876543210u128 % P as u128;
    let expect = modp::add(modp::mul(hi as u64, 1_000_000_000), 987654321);
    assert_eq!(r, expect);
    // negativos en la traza
    let tr = fit::residues(&(0..24).map(|i| Int::from_i128(-i)).collect::<Vec<_>>()).unwrap();
    assert_eq!(tr[5], P - 5);
}

#[test]
fn comparar_formulas_humanas() {
    let check = |name: &str, f: &str| {
        let s = ck::find(name).unwrap();
        let t = ck::terms(s.id, fit::DEFAULT_TERMS).unwrap();
        fit::verify_formula(&s, &t, f).unwrap()
    };
    // Jacobsthal: la recurrencia del algoritmo convierte la comprobación en demostración
    assert!(matches!(
        check("jacobsthal", "(2^n - (-1)^n)/3"),
        Verdict::Proved { .. }
    ));
    assert!(matches!(
        check("lucas", "fib(n-1) + fib(n+1)"),
        Verdict::Proved { .. }
    ));
    // sin recurrencia declarada: solo conjetura, aunque sea cierta
    assert!(matches!(
        check("catalan_dp", "C(2*n, n)/(n+1)"),
        Verdict::Conjecture { checked: 120, .. }
    ));
    // falsas
    match check("tribonacci", "fib(n)") {
        Verdict::Refuted { n, .. } => assert_eq!(n, 1),
        v => panic!("{v}"),
    }
    // coincide al principio y falla después: 2^n − 1 = Mersenne ≠ fila de Pascal
    assert!(matches!(
        check("fila_pascal", "2^n - 1"),
        Verdict::Refuted { n: 0, .. }
    ));
}

#[test]
fn sumas_constantes_son_afines() {
    let mut a = Arena::new();
    let n = a.var_index("n").unwrap();
    let e = parse(&mut a, "fib(sum(k, 0, n, 1))").unwrap();
    assert_eq!(prove::order(&a, e, n).map(|o| o.r), Some(2));
    let e = parse(&mut a, "sum(k, 1, n, 2)").unwrap();
    assert!(prove::affine(&a, e, n).is_some());
    // con n = 0…3 la suma es vacía (vale 0, no −4·1): no es afín
    let e = parse(&mut a, "sum(k, 5, n, 1)").unwrap();
    assert!(prove::affine(&a, e, n).is_none());
    // el cuerpo depende del índice: no es una suma constante
    let e = parse(&mut a, "sum(k, 0, n, k)").unwrap();
    assert!(prove::affine(&a, e, n).is_none());
}

#[test]
fn ajuste_encuentra_y_demuestra() {
    let wanted = [
        "triangulares",
        "fibonacci",
        "hanoi",
        "factorial",
        "pares",
        "particiones",
    ];
    let targets: Vec<Target> = fit::load_targets(60)
        .unwrap()
        .into_iter()
        .filter(|t| wanted.contains(&t.seq.name.as_str()))
        .collect();
    let r = fit::fit_all(targets, 6, 4, 256 << 20, 7, |_| {});
    let get = |name: &str| {
        r.fits
            .iter()
            .find(|f| f.target.seq.name == name)
            .map(|f| f.outcome.clone())
            .unwrap()
    };
    let tag = |name: &str| match get(name) {
        Outcome::Found { verdict, .. } => verdict.tag(),
        Outcome::NotFound => "SIN-FORMULA",
        Outcome::TooFewTerms => "-",
    };
    assert_eq!(tag("triangulares"), "DEMOSTRADO");
    assert_eq!(tag("fibonacci"), "DEMOSTRADO");
    assert_eq!(tag("hanoi"), "DEMOSTRADO");
    assert_eq!(tag("factorial"), "CONJETURA");
    assert_eq!(tag("pares"), "CONJETURA");
    assert_eq!(tag("particiones"), "SIN-FORMULA");
    match get("fibonacci") {
        Outcome::Found { formula, size, .. } => {
            assert_eq!((formula.as_str(), size), ("fib(n)", 2));
        }
        o => panic!("{o:?}"),
    }
    let line = fit::log_line("2026-12-01T00:00:00Z", &r.fits[0]).unwrap();
    assert!(line.contains("sucesion") && line.contains("a(n) = "));
}
