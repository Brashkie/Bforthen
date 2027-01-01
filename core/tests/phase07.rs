// SPDX-License-Identifier: GPL-3.0-or-later
//! Fase 0.7: referencia Ada/SPARK demostrada (`verify/spark`) y validación cruzada del ASM.
//!
//! La demostración en sí (`gnatprove -P verify/spark/bforthen_spark.gpr`) tarda varios
//! minutos y no se repite aquí; estas pruebas comprueban el ejecutable compilado.

use bforthen::spark;

fn available() -> bool {
    let ok = spark::reference_path().is_some();
    if !ok {
        eprintln!("referencia SPARK no disponible (falta GNAT): se omite");
    }
    ok
}

fn ask(reqs: &[&str]) -> Vec<String> {
    let v: Vec<String> = reqs.iter().map(|s| s.to_string()).collect();
    spark::query(&v, 1).unwrap()
}

#[test]
fn respuestas_conocidas() {
    if !available() {
        return;
    }
    let p = (1u64 << 61) - 1;
    let r = ask(&[
        &format!("M {} {}", p - 1, p - 1), // (−1)² = 1
        "M 3 5",
        &format!("A {} 5", p - 1),
        "S 3 5",
        "N 0",
        "R 18446744073709551615", // 2⁶⁴ − 1 ≡ 8 − 1
        "P 2 61",                 // 2⁶¹ ≡ 1
        "P 0 0",
        "X 4611686018427387904 2", // 2⁶³: desborda
        "X -3037000499 3037000499",
        "D 9223372036854775807 1",
        "D -9223372036854775808 -1",
    ]);
    assert_eq!(
        r,
        [
            "1",
            "15",
            "4",
            &(p - 2).to_string(),
            "0",
            "7",
            "1",
            "1",
            "0",
            "1 -9223372030926249001",
            "0",
            "0"
        ]
    );
}

#[test]
fn peticiones_no_validas() {
    if !available() {
        return;
    }
    let p = (1u64 << 61) - 1;
    let r = ask(&[
        &format!("M {p} 1"), // p no es un residuo canónico
        "M -1 2",
        "Z 1 2",
        "M 3",
        "R 18446744073709551616", // 2⁶⁴ no cabe
    ]);
    assert!(r.iter().all(|x| x == "ERR"), "{r:?}");
}

#[test]
fn asm_contra_spark() {
    if !available() {
        return;
    }
    let rep = spark::cross_check(200_000, 11, 4).unwrap();
    assert_eq!(rep.mismatches, 0, "{:?}", rep.failures);
    assert!(rep.cases.iter().all(|&c| c > 1000), "{:?}", rep.cases);
}
