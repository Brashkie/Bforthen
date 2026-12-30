// SPDX-License-Identifier: GPL-3.0-or-later
//! `bforthen medir`: banco de medición de los kernels calientes de cada lenguaje, con entradas
//! fijas (misma semilla) y una huella de los resultados. Sirve para comparar antes y después de
//! cada optimización: si el tiempo baja y la huella no cambia, la mejora es real y no altera
//! ningún resultado.
//!
//! Todo se mide en un hilo, para que el número no dependa de cuántos núcleos haya libres.

use std::hint::black_box;
use std::time::Instant;

use crate::rng::Rng;

/// Una medición: qué kernel, en qué lenguaje, cuánto tarda y huella de lo que calculó.
pub struct Row {
    pub kernel: &'static str,
    pub lang: &'static str,
    /// Nanosegundos por operación.
    pub ns: f64,
    pub unit: &'static str,
    pub print: u64,
}

fn fnv(h: u64, x: u64) -> u64 {
    (h ^ x).wrapping_mul(0x100_0000_01b3)
}

/// Mide `f` sobre `items` repitiendo hasta ~`ms` milisegundos (mínimo una pasada). Devuelve
/// (ns por elemento, huella de la última pasada).
fn time<T>(items: &[T], ms: u64, mut f: impl FnMut(&T) -> u64) -> (f64, u64) {
    let t0 = Instant::now();
    let (mut passes, mut print) = (0u64, 0);
    while passes == 0 || t0.elapsed().as_millis() < ms as u128 {
        print = items
            .iter()
            .fold(0xcbf2_9ce4_8422_2325, |h, x| fnv(h, f(x)));
        passes += 1;
    }
    let ns = t0.elapsed().as_nanos() as f64 / (passes as f64 * items.len() as f64);
    (ns, black_box(print))
}

/// Todas las mediciones. `scale` multiplica el tamaño de cada prueba (1 = unos segundos).
pub fn run(scale: u64) -> Vec<Row> {
    let scale = scale.max(1);
    let ms = 400 * scale;
    let mut rows = Vec::new();
    let mut rng = Rng::new(0xB4_3D1D);

    // MCD de 64 bits: ASM contra Stein portable (mismos pares)
    let pairs: Vec<(u64, u64)> = (0..100_000)
        .map(|_| (rng.next_u64(), rng.next_u64() >> rng.below(40)))
        .collect();
    let (ns, print) = time(&pairs, ms, |&(a, b)| crate::arch::gcd_u64(a, b));
    rows.push(Row {
        kernel: "MCD u64 (bf_gcd_u64)",
        lang: "ASM",
        ns,
        unit: "llamada",
        print,
    });
    let (ns, print) = time(&pairs, ms, |&(a, b)| {
        black_box(crate::arch::gcd_u64_ref as fn(u64, u64) -> u64)(a, b)
    });
    rows.push(Row {
        kernel: "MCD u64 (Stein, referencia)",
        lang: "Rust",
        ns,
        unit: "llamada",
        print,
    });

    // multiplicación módulo 2⁶¹ − 1
    let p = crate::modp::P;
    let mpairs: Vec<(u64, u64)> = (0..100_000)
        .map(|_| (rng.next_u64() % p, rng.next_u64() % p))
        .collect();
    let (ns, print) = time(&mpairs, ms, |&(a, b)| crate::arch::mulmod61(a, b));
    rows.push(Row {
        kernel: "mulmod 2⁶¹−1 (mulmod61)",
        lang: "ASM",
        ns,
        unit: "llamada",
        print,
    });
    let (ns, print) = time(&mpairs, ms, |&(a, b)| {
        black_box(crate::modp::mulmod_ref as fn(u64, u64) -> u64)(a, b)
    });
    rows.push(Row {
        kernel: "mulmod 2⁶¹−1 (referencia)",
        lang: "Rust",
        ns,
        unit: "llamada",
        print,
    });

    // enteros grandes de 16384 bits (los de bola.rs en las casi-igualdades de A198683)
    {
        use crate::bigint::{Alg, Nat};
        // generador propio: no altera las entradas (ni las huellas) de las filas siguientes
        let mut brng = Rng::new(0x16384);
        let mut big = |limbs: usize| {
            (0..limbs).fold(Nat::zero(), |acc, _| {
                acc.shl(32)
                    .add(&Nat::from_u128(brng.next_u64() as u32 as u128 | 1))
            })
        };
        let nums: Vec<(Nat, Nat)> = (0..8).map(|_| (big(512), big(512))).collect();
        let fp = |x: &Nat| x.rem_u64(crate::modp::P);
        let (ns, print) = time(&nums, ms, |(a, b)| fp(&a.mul(b)));
        rows.push(Row {
            kernel: "producto 16384 bits (zk_nat_mul)",
            lang: "Zig",
            ns,
            unit: "producto",
            print,
        });
        let (ns, print) = time(&nums, ms, |(a, b)| fp(&a.mul_school(b)));
        rows.push(Row {
            kernel: "producto 16384 bits (escolar, referencia)",
            lang: "Rust",
            ns,
            unit: "producto",
            print,
        });
        let divs: Vec<(Nat, Nat)> = (0..8).map(|_| (big(1024), big(512))).collect();
        let (ns, print) = time(&divs, ms, |(u, d)| {
            let (q, r) = u.divrem(d);
            fp(&q) ^ fp(&r).rotate_left(17)
        });
        rows.push(Row {
            kernel: "división 32768/16384 bits (zk_nat_divrem)",
            lang: "Zig",
            ns,
            unit: "división",
            print,
        });
        // producto de 524288 bits (escalada dirigida de A198683): NTT contra Karatsuba
        let mut huge = || {
            let m = (0..33).fold(big(512), |acc, _| acc.mul(&big(512)).add(&Nat::one()));
            m.shr(m.bits() - (1 << 19))
        };
        let nums: Vec<(Nat, Nat)> = (0..2).map(|_| (huge(), huge())).collect();
        for (kernel, alg) in [
            ("producto 524288 bits (NTT, ntt.zig)", Alg::Ntt),
            (
                "producto 524288 bits (Karatsuba, referencia)",
                Alg::Karatsuba,
            ),
        ] {
            let (ns, print) = time(&nums, ms, |(a, b)| fp(&a.mul_zig(b, alg)));
            rows.push(Row {
                kernel,
                lang: "Zig",
                ns,
                unit: "producto",
                print,
            });
        }
    }

    // aptitud de la búsqueda evolutiva: árboles fijos contra Catalan (catalan_dp)
    if let Some(seq) = crate::ck::find("catalan_dp") {
        let terms = crate::ck::terms(seq.id, crate::gp::NP).unwrap_or_default();
        let target: crate::gp::Target =
            std::array::from_fn(|i| terms.get(i).and_then(|t| t.to_i128()));
        let corpus = crate::gp::bench_corpus(2000, 0xB4_6E0);
        let (print, secs) = crate::gp::bench_fitness(&corpus, &target, 5 * scale as usize);
        rows.push(Row {
            kernel: "aptitud evolutiva (zk_gp_values)",
            lang: "Zig",
            ns: secs * 1e9 / corpus.len() as f64,
            unit: "fórmula",
            print,
        });
    }

    // racionales exactos de Rust (Q, i128): el evaluador de referencia sobre el mismo corpus
    {
        let corpus = crate::gp::bench_corpus(400, 0xB4_6E0);
        let mut forms = Vec::new();
        for t in &corpus {
            let mut a = crate::expr::Arena::new();
            if let (Ok(id), Some(v)) = (
                crate::parse::parse(&mut a, &crate::gp::to_text(t)),
                a.var_index("n"),
            ) {
                forms.push((a, id, v));
            }
        }
        let (ns, print) = time(&forms, ms, |(a, id, v)| {
            (0..crate::gp::NP as i128).fold(0u64, |h, n| {
                let mut env = crate::eval::Env::new();
                env.set(*v, crate::rational::Q::int(n));
                let x = match crate::eval::eval(a, *id, &mut env) {
                    Ok(q) => (q.num() as u64) ^ (q.den() as u64).rotate_left(32),
                    Err(e) => e as u64,
                };
                fnv(h, x)
            })
        });
        rows.push(Row {
            kernel: "evaluador exacto Q (eval.rs)",
            lang: "Rust",
            ns,
            unit: "fórmula",
            print,
        });
    }

    // fracciones continuas en f64 con aceleración (búsqueda masiva)
    let cfs: Vec<([i64; 2], [i64; 3])> = (0..2000)
        .map(|_| {
            (
                [rng.range(1, 6), rng.range(0, 6)],
                [rng.range(-6, 6), rng.range(-6, 6), rng.range(1, 6)],
            )
        })
        .collect();
    let (ns, print) = time(&cfs, ms, |(a, b)| match crate::zk::cf_f64(a, b) {
        crate::zk::Fast::Converged(v, _) => v.to_bits(),
        _ => 0,
    });
    rows.push(Row {
        kernel: "fracción continua f64 (zk_cf_f64)",
        lang: "Zig",
        ns,
        unit: "fracción",
        print,
    });
    // las mismas fracciones, de cuatro en cuatro (la huella debe ser la misma)
    let bits = |f: &crate::zk::Fast| match f {
        crate::zk::Fast::Converged(v, _) => v.to_bits(),
        _ => 0,
    };
    let chunks: Vec<Vec<(&[i64], &[i64])>> = cfs
        .chunks(4)
        .map(|c| c.iter().map(|(a, b)| (&a[..], &b[..])).collect())
        .collect();
    for (avx2, kernel) in [
        (false, "fracción continua f64 ×4 (zk_cf_f64_x4)"),
        (true, "fracción continua f64 ×4 AVX2 (si hay)"),
    ] {
        crate::zk::usar_avx2(avx2);
        let (ns4, _) = time(&chunks, ms, |c| {
            crate::zk::cf_f64_x4(c)
                .iter()
                .fold(0, |h, f| fnv(h, bits(f)))
        });
        let print = chunks
            .iter()
            .flat_map(|c| crate::zk::cf_f64_x4(c))
            .fold(0xcbf2_9ce4_8422_2325, |h, f| fnv(h, bits(&f)));
        rows.push(Row {
            kernel,
            lang: "Zig",
            ns: ns4 * chunks.len() as f64 / cfs.len() as f64,
            unit: "fracción",
            print,
        });
    }
    crate::zk::usar_avx2(std::env::var_os("BF_SIN_AVX2").is_none());

    // grafo de flips (enteros, módulo 2 y simétrico): objetivo inalcanzable, flips fijos, mejor
    // de 3. 3×3×3 tiene ~25 términos; 5×5×5 más de 100, donde pesa la búsqueda de parejas. En el
    // simétrico, cada flip de órbita son tres flips del esquema.
    let flips = 200_000 * scale;
    for (kernel, kind, d) in [
        ("grafo de flips 3×3×3 (zk_flip_walk)", Walk::Z, 3),
        (
            "grafo de flips mod 2 3×3×3 (zk_flip_walk_gf2)",
            Walk::Gf2,
            3,
        ),
        ("grafo de flips 5×5×5 (zk_flip_walk)", Walk::Z, 5),
        (
            "grafo de flips mod 2 5×5×5 (zk_flip_walk_gf2)",
            Walk::Gf2,
            5,
        ),
        ("grafo simétrico Z₃ 5×5×5 (zk_flip_walk_sym)", Walk::Sym, 5),
    ] {
        let (ns, print) = flip_row(kind, d, flips);
        rows.push(Row {
            kernel,
            lang: "Zig",
            ns,
            unit: if kind == Walk::Sym { "órbita" } else { "flip" },
            print,
        });
    }
    rows
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Walk {
    Z,
    Gf2,
    Sym,
}

/// ns por flip (mejor de 3 paseos idénticos) y huella del esquema final.
fn flip_row(kind: Walk, d: usize, flips: u64) -> (f64, u64) {
    let mut best = f64::INFINITY;
    let mut print = 0;
    for _ in 0..3 {
        let t0 = Instant::now();
        let (terms, done, restarts) = match kind {
            Walk::Sym => {
                let stop = std::sync::atomic::AtomicU32::new(0);
                let part = crate::tensor::sym_partition(d);
                let w = crate::zk::flip_walk_sym(
                    d,
                    &part,
                    1,
                    0xB4_F11,
                    flips,
                    crate::tensor::SYM_PLATEAU,
                    crate::tensor::SYM_PLUS,
                    &stop,
                )
                .expect("5×5 cabe en el kernel");
                (w.coefs, w.flips, w.restarts)
            }
            _ => {
                let r = if kind == Walk::Gf2 {
                    crate::tensor::walk_gf2(d, d, d, 1, 0xB4_F11, flips, 200_000)
                } else {
                    crate::tensor::walk(d, d, d, 1, 0xB4_F11, flips, 200_000)
                };
                let c: Vec<i8> = r.best.terms.iter().flatten().flatten().copied().collect();
                (c, r.flips, r.restarts)
            }
        };
        let ns = t0.elapsed().as_secs_f64() * 1e9 / done.max(1) as f64;
        best = best.min(ns);
        print = terms
            .iter()
            .fold(fnv(0, restarts), |h, &c| fnv(h, c as u8 as u64));
    }
    (best, print)
}

/// Tabla legible: ns por operación, operaciones por segundo y huella.
pub fn table(rows: &[Row]) -> String {
    let mut s = format!(
        "{:<46} {:<5} {:>10} {:>13} {:<9} huella\n",
        "kernel", "leng.", "ns/op", "op/s", "op ="
    );
    for r in rows {
        s.push_str(&format!(
            "{:<46} {:<5} {:>10.1} {:>13.0} {:<9} {:016x}\n",
            r.kernel,
            r.lang,
            r.ns,
            1e9 / r.ns,
            r.unit,
            r.print
        ));
    }
    s
}
