// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI de Bforthen.
//!
//! ```text
//! bforthen eval  "<expresión>" [var=valor ...]
//! bforthen canon "<expresión>"
//! bforthen fingerprint "<expresión>"
//! bforthen equal "<expresión A>" "<expresión B>"
//! bforthen selftest [cantidad] [semilla]
//! bforthen selftest-fingerprints [pares mulmod] [expresiones] [semilla]
//! ```

use std::process::ExitCode;

use bforthen::canon::canon;
use bforthen::eval::{Env, eval};
use bforthen::expr::Arena;
use bforthen::fingerprint::{Point, Space, fingerprint, trace_full};
use bforthen::modp::P;
use bforthen::parse::parse;
use bforthen::rational::Q;
use bforthen::{arch, cf, ck, enumerate, fit, mine, prove, selftest, selftest_enum, selftest_fp};

const USO: &str = "uso:
  bforthen verify \"<L>\" \"<R>\"                 demuestra o comprueba L = R para n ≥ 0
  bforthen mine <tamaño> [MB] [verificar] [sem] busca identidades nuevas y las verifica
  bforthen fit [tamaño] [MB] [términos] [sem] fórmula cerrada de cada sucesión de la biblioteca C
  bforthen compare <sucesión> \"<fórmula>\" [t]   comprueba (o demuestra) una fórmula para una sucesión
  bforthen sequences [términos]                 catálogo de algoritmos C y sus primeros términos
  bforthen fractions [k]                        fracciones continuas para constantes (coef. ≤ k)
  bforthen fraction \"<a(n)>\" \"<b(n)>\"            identifica una fracción continua concreta
  bforthen matrices [n m p] [objetivo] [sem]     busca algoritmos de multiplicación de matrices (Strassen)
  bforthen symmetric <n> [s] [objetivo] [sem]    lo mismo para n×n con simetría cíclica Z₃ (Moosbauer–Poole)
  bforthen restrict <n m p> [s] [sem] [composed|k] parte de un récord mayor restringido (Kauers–Wood)
  bforthen variants <n m p> [cuántas] [flips] [sem] otros algoritmos con los productos del récord (paseo de flips)
  bforthen towers [n] [bits] [crosscheck] [sequential] [export=file] [save=folder]
                                                 OEIS A198683: valores distintos de i^i^…^i (guardar: retoma tras un corte)
  bforthen tower <prefija> [bits]                clasifica una torre de i y sus subtorres (^zw es z^w), para diagnosticar
  bforthen bluenoise [pasadas] [semilla]              ruido azul para Edilpir: reparte las semillas de píxel de un mosaico 64×64
  bforthen powers <base> [n]                  A002845, A003018, A003019, A145545…: valores de a^a^…^a (formas exactas)
  bforthen sorting [n máx] [ancho] [semillas] busca redes de ordenación de tamaño mínimo
  bforthen evolve [names|all] [s] [sem] búsqueda evolutiva de fórmulas grandes (fase 0.9)
  bforthen autonomous <h total> [h sesión] [s] [sem] ejecución autónoma acumulable por sesiones (1.0)
  bforthen autonomous resume [h sesión]          continúa la ejecución guardada
  bforthen enumerate <tamaño> [memoria MB] [sem]  enumera todas las fórmulas hasta ese tamaño
  bforthen eval  \"<expresión>\" [var=valor ...]   evalúa de forma exacta
  bforthen canon \"<expresión>\"                   muestra la forma canónica
  bforthen fingerprint \"<expresión>\"                  huella en n = 0..23
  bforthen equal \"<A>\" \"<B>\"                     ¿tienen A y B la misma huella?
  bforthen selftest [cantidad] [semilla]         comprobación masiva (fase 0.1)
  bforthen selftest-fingerprints [pares] [expr] [sem] comprobación masiva (fase 0.2)
  bforthen selftest-spark [casos] [sem]          kernel ASM contra la referencia SPARK (fase 0.7)
  bforthen selftest-asm [casos] [sem]            kernels de kernels/asm contra referencias Rust
  bforthen zeilberger <sucesión|\"T(n)\"> \"<suma>\" demuestra una suma por Zeilberger (o: registro)
  bforthen selftest-zeilberger [casos] [sem]     afirmaciones aleatorias: ninguna falsa demostrada
  bforthen catalog                              discoveries/catalog.md: todos los hallazgos con fórmulas

ejemplos:
  bforthen eval  \"sum(k, 1, n, k^3)\" n=10
  bforthen canon \"(n + 1)*2 - 2*n\"
  bforthen equal \"sum(k, 1, n, k^3)\" \"(n*(n+1)/2)^2\"";

/// Semilla fija de la CLI: las huellas de `huella` e `igual` son reproducibles.
const CLI_SEED: u64 = 0xB4F0;

fn arg_u64(args: &[String], i: usize, default: u64) -> Result<u64, String> {
    match args.get(i) {
        None => Ok(default),
        Some(s) => s
            .replace('_', "")
            .parse()
            .map_err(|_| format!("número no válido: {s}")),
    }
}

fn threads() -> usize {
    bforthen::system::threads()
}

fn show_point(r: &Result<bforthen::fingerprint::Dual, Point>) -> String {
    match r {
        Ok(d) => match d.exact {
            Some(q) => q.to_string(),
            None => format!("≡ {} (mod p)", d.r),
        },
        Err(Point::Undef) => "indefinido".into(),
        Err(Point::Unknown) => "desconocido".into(),
        Err(Point::Val(_)) => unreachable!(),
    }
}

fn cmd_huella(args: &[String]) -> Result<(), String> {
    let src = args.first().ok_or(USO)?;
    let mut a = Arena::new();
    let n = a.var_index("n").ok_or("demasiadas variables")?;
    let e = parse(&mut a, src)?;
    let sp = Space::new(n, CLI_SEED);
    let fp = fingerprint(&a, e, &sp);
    println!("expresión : {}", a.show(e));
    println!(
        "huella    : {:016x}   (puntos desconocidos: {})",
        fp.hash, fp.unknown
    );
    for (nv, r) in sp.points.iter().zip(trace_full(&a, e, &sp)) {
        println!("  n = {nv:>3}   {}", show_point(&r));
    }
    Ok(())
}

fn cmd_igual(args: &[String]) -> Result<bool, String> {
    let (sa, sb) = (args.first().ok_or(USO)?, args.get(1).ok_or(USO)?);
    let mut a = Arena::new();
    let n = a.var_index("n").ok_or("demasiadas variables")?;
    let (ea, eb) = (parse(&mut a, sa)?, parse(&mut a, sb)?);
    let sp = Space::new(n, CLI_SEED);
    let (ta, tb) = (trace_full(&a, ea, &sp), trace_full(&a, eb, &sp));
    let (fa, fb) = (fingerprint(&a, ea, &sp), fingerprint(&a, eb, &sp));
    println!("A: {}   huella {:016x}", a.show(ea), fa.hash);
    println!("B: {}   huella {:016x}", a.show(eb), fb.hash);
    let as_point =
        |r: &Result<bforthen::fingerprint::Dual, Point>| r.map_or_else(|e| e, |d| Point::Val(d.r));
    for (k, nv) in sp.points.iter().enumerate() {
        if as_point(&ta[k]) != as_point(&tb[k]) {
            println!(
                "DISTINTAS: en n = {nv}, A = {} y B = {}",
                show_point(&ta[k]),
                show_point(&tb[k])
            );
            return Ok(false);
        }
    }
    let unknown = fa.unknown.max(fb.unknown);
    println!(
        "MISMA HUELLA: coinciden en los {} puntos n = {}..{}{}",
        sp.points.len(),
        sp.points[0],
        sp.points[sp.points.len() - 1],
        if unknown > 0 {
            format!(" ({unknown} desconocidos)")
        } else {
            String::new()
        }
    );
    println!("(es evidencia, no demostración: la verificación exacta llega en la fase 0.4)");
    Ok(true)
}

fn cmd_selftest_huellas(args: &[String]) -> Result<bool, String> {
    let pairs = arg_u64(args, 0, 100_000_000)?;
    let exprs = arg_u64(args, 1, 1_000_000)?;
    let seed = arg_u64(args, 2, 0xB4_0202)?;
    let th = threads();
    println!("Bforthen · fase 0.2 · comprobación masiva");
    println!(
        "kernel: {}   p = 2^61 - 1 = {P}   hilos: {th}\n",
        arch::KERNEL
    );

    let m = selftest_fp::run_mulmod(pairs, seed, th);
    println!("1. KERNEL mulmod (ASM frente a referencia u128)");
    println!("   pares de casos límite      {:>14}", m.edge_pairs);
    println!("   pares aleatorios           {:>14}", m.random_pairs);
    println!("   discrepancias              {:>14}", m.mismatches);
    println!(
        "   tiempo                     {:>12.2} s\n",
        m.elapsed.as_secs_f64()
    );
    for ex in &m.examples {
        println!("   · {ex}");
    }

    let f = selftest_fp::run_fingerprints(exprs, seed, th);
    let pct = |x: u64| 100.0 * x as f64 / f.points.max(1) as f64;
    println!("2. HUELLAS frente a evaluación exacta");
    println!("   expresiones                {:>14}", f.exprs);
    println!("   puntos comparados          {:>14}", f.points);
    println!(
        "     valor exacto = residuo   {:>14}  ({:.2} %)",
        f.exact_value,
        pct(f.exact_value)
    );
    println!(
        "     error exacto = indefinido{:>14}  ({:.2} %)",
        f.exact_undef,
        pct(f.exact_undef)
    );
    println!(
        "     la huella llega donde el exacto se desborda {:>8}  ({:.2} %)",
        f.beyond_exact,
        pct(f.beyond_exact)
    );
    println!(
        "     desconocido              {:>14}  ({:.4} %)",
        f.unknown,
        pct(f.unknown)
    );
    println!("3. HUELLA invariante por forma canónica");
    println!("   expresiones comprobadas    {:>14}", f.canon_checked);
    println!(
        "   tiempo total {:.2} s   ·   {:.0} huellas/s ({} puntos cada una)\n",
        f.elapsed.as_secs_f64(),
        f.fp_per_sec,
        24
    );
    println!(
        "FALLOS  kernel: {}   huella≠exacto: {}   huella≠canónica: {}",
        m.mismatches, f.value_fail, f.canon_fail
    );
    for ex in &f.examples {
        println!("  · {ex}");
    }
    let ok = m.mismatches == 0 && f.failures() == 0;
    println!(
        "\n{}",
        if ok {
            "RESULTADO: SUPERADO (0 discrepancias)"
        } else {
            "RESULTADO: FALLIDO"
        }
    );
    Ok(ok)
}

fn parse_value(s: &str) -> Result<Q, String> {
    let bad = || format!("valor no válido: {s}");
    match s.split_once('/') {
        Some((n, d)) => Q::new(
            n.trim().parse().map_err(|_| bad())?,
            d.trim().parse().map_err(|_| bad())?,
        )
        .map_err(|e| e.to_string()),
        None => Ok(Q::int(s.trim().parse().map_err(|_| bad())?)),
    }
}

fn cmd_eval(args: &[String]) -> Result<(), String> {
    let src = args.first().ok_or(USO)?;
    let mut a = Arena::new();
    let e = parse(&mut a, src)?;
    let mut env = Env::new();
    for kv in &args[1..] {
        let (k, v) = kv
            .split_once('=')
            .ok_or_else(|| format!("se esperaba var=valor: {kv}"))?;
        let idx = a.var_index(k.trim()).ok_or("demasiadas variables")?;
        env.set(idx, parse_value(v)?);
    }
    match eval(&a, e, &mut env) {
        Ok(q) => println!("{q}"),
        Err(err) => println!("error: {err}"),
    }
    Ok(())
}

fn cmd_canon(args: &[String]) -> Result<(), String> {
    let src = args.first().ok_or(USO)?;
    let mut a = Arena::new();
    let e = parse(&mut a, src)?;
    let c = canon(&mut a, e);
    println!("entrada : {}   ({} nodos)", a.show(e), a.size(e));
    println!("canónica: {}   ({} nodos)", a.show(c), a.size(c));
    Ok(())
}

fn cmd_selftest(args: &[String]) -> Result<bool, String> {
    let count: u64 = args
        .first()
        .map(|s| s.replace('_', "").parse())
        .transpose()
        .map_err(|_| "cantidad no válida")?
        .unwrap_or(1_000_000);
    let seed: u64 = args
        .get(1)
        .map(|s| s.parse())
        .transpose()
        .map_err(|_| "semilla no válida")?
        .unwrap_or(0xB4_0127);
    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    println!("Bforthen · fase 0.1 · comprobación masiva");
    println!("expresiones: {count}   semilla: {seed}   hilos: {threads}\n");
    let r = selftest::run(count, seed, threads);
    let secs = r.elapsed.as_secs_f64();
    let pct = |x: u64| 100.0 * x as f64 / r.evals.max(1) as f64;
    println!("expresiones generadas        {:>12}", r.exprs);
    println!("evaluaciones comparadas      {:>12}", r.evals);
    println!(
        "  mismo valor exacto         {:>12}  ({:.2} %)",
        r.same_value,
        pct(r.same_value)
    );
    println!(
        "  mismo error matemático     {:>12}  ({:.2} %)",
        r.same_error,
        pct(r.same_error)
    );
    println!(
        "  desbordamiento (no compar.){:>12}  ({:.2} %)",
        r.overflow_skip,
        pct(r.overflow_skip)
    );
    println!(
        "  canon evita desbordamiento {:>12}  ({:.2} %)",
        r.canon_rescued,
        pct(r.canon_rescued)
    );
    println!(
        "fuera de rango i64 (sin comprobar canonicidad) {:>6}  ({:.4} % de las expresiones)",
        r.out_of_range,
        100.0 * r.out_of_range as f64 / r.exprs.max(1) as f64
    );
    println!(
        "tamaño medio  entrada → canónica   {:.2} → {:.2} nodos",
        r.nodes_in as f64 / r.exprs.max(1) as f64,
        r.nodes_out as f64 / r.exprs.max(1) as f64
    );
    println!(
        "tiempo  {secs:.2} s   ·   {:.0} expresiones/s\n",
        r.exprs as f64 / secs
    );
    println!(
        "FALLOS  valor: {}   idempotencia: {}   canonicidad: {}",
        r.value_fail, r.idempotence_fail, r.variant_fail
    );
    for ex in &r.examples {
        println!("  · {ex}");
    }
    let ok = r.failures() == 0;
    println!(
        "\n{}",
        if ok {
            "RESULTADO: SUPERADO (0 discrepancias)"
        } else {
            "RESULTADO: FALLIDO"
        }
    );
    Ok(ok)
}

fn cmd_enumerar(args: &[String]) -> Result<bool, String> {
    let max = arg_u64(args, 0, 7)?.clamp(1, 20) as u8;
    let mem_mb = arg_u64(args, 1, 1200)?;
    let seed = arg_u64(args, 2, 0xB4_0303)?;
    let th = threads();
    println!("Bforthen · fase 0.3 · enumeración ascendente con equivalencia observacional");
    println!("tamaño máximo: {max}   memoria máx.: {mem_mb} MB   hilos: {th}");
    println!("hojas: n 1 2 3 · unarias: -x x! fib Σ₀ Σ₁ · binarias: + - * / ^ C\n");
    println!(
        "{:>4} {:>15} {:>13} {:>12} {:>15} {:>13} {:>13} {:>9} {:>12}",
        "tam",
        "candidatas",
        "desconocidas",
        "indefinidas",
        "ya existían",
        "repetidas",
        "clases nuevas",
        "tiempo",
        "cand./s"
    );
    let t0 = std::time::Instant::now();
    let rep = enumerate::run(max, th, (mem_mb as usize) << 20, seed, |s| {
        println!(
            "{:>4} {:>15} {:>13} {:>12} {:>15} {:>13} {:>13} {:>8.2}s {:>12.0}",
            s.size,
            s.candidates,
            s.unknown,
            s.all_undef,
            s.dup_old,
            s.dup_same,
            s.new_classes,
            s.elapsed.as_secs_f64(),
            s.candidates as f64 / s.elapsed.as_secs_f64().max(1e-9)
        );
    });
    let total_secs = t0.elapsed().as_secs_f64();
    let cand: u64 = rep.sizes.iter().map(|s| s.candidates).sum();
    let done = rep.classes.by_size.len() - 1;
    println!(
        "\ntotal: {cand} candidatas en {total_secs:.2} s ({:.0}/s) · {} clases distintas · memoria ~{} MB",
        cand as f64 / total_secs,
        rep.classes.len(),
        rep.memory_bytes >> 20
    );
    match &rep.stopped {
        Some(why) => println!("DETENIDO por memoria en {why}. Tamaños completos: 1..{done}"),
        None => println!("Tamaños completos: 1..{done}"),
    }

    println!("\nEjemplos de igualdades encontradas (candidata ≡ clase más pequeña ya existente):");
    let mut shown = 0;
    for &(g, old) in rep.samples.iter().rev() {
        let (cand_s, old_s) = (
            enumerate::show_gen(&rep.classes, g),
            enumerate::show_class(&rep.classes, old),
        );
        if shown < 8 && cand_s.len() > old_s.len() + 4 {
            println!("  {cand_s}  ≡  {old_s}");
            shown += 1;
        }
    }

    if let Some(last) = rep.classes.by_size.get(done) {
        println!("\nAlgunas clases de tamaño {done}:");
        let step = (last.len() / 6).max(1);
        for id in last.clone().step_by(step).take(6) {
            println!("  {}", enumerate::show_class(&rep.classes, id));
        }
    }

    let v = selftest_enum::validate(&rep, 20_000, seed);
    println!("\nVALIDACIÓN CRUZADA con el evaluador independiente de la fase 0.2:");
    println!(
        "  clases {}   puntos {}   referencia desconocida {}   discrepancias {}",
        v.classes, v.points, v.unknown_ref, v.mismatches
    );
    for ex in &v.examples {
        println!("  · {ex}");
    }
    let ok = v.mismatches == 0;
    println!(
        "\n{}",
        if ok {
            "RESULTADO: SUPERADO (0 discrepancias)"
        } else {
            "RESULTADO: FALLIDO"
        }
    );
    Ok(ok)
}

fn cmd_verificar(args: &[String]) -> Result<bool, String> {
    let (l, r) = (args.first().ok_or(USO)?, args.get(1).ok_or(USO)?);
    let mut a = Arena::new();
    let n = a.var_index("n").ok_or("variables")?;
    let (el, er) = (parse(&mut a, l)?, parse(&mut a, r)?);
    println!("L = {}", a.show(el));
    println!("R = {}", a.show(er));
    let ord = |e| match prove::order(&a, e, n) {
        Some(o) => format!("C-finita, orden ≤ {} desde n = {}", o.r, o.start),
        None => "no C-finita según las reglas (no demostrable por este método)".into(),
    };
    println!("  L: {}", ord(el));
    println!("  R: {}", ord(er));
    let v = prove::verify(&a, el, er, n);
    println!("{v}");
    Ok(!matches!(v, prove::Verdict::Refuted { .. }))
}

/// Busca la carpeta `discoveries/` en el directorio actual o en sus padres.
fn discoveries_dir() -> Option<std::path::PathBuf> {
    let mut d = std::env::current_dir().ok()?;
    loop {
        let c = d.join("discoveries");
        if c.is_dir() {
            return Some(c);
        }
        if !d.pop() {
            return None;
        }
    }
}

fn cmd_minar(args: &[String]) -> Result<bool, String> {
    let max = arg_u64(args, 0, 8)?.clamp(2, 12) as u8;
    let mem_mb = arg_u64(args, 1, 1200)?;
    let max_verify = arg_u64(args, 2, 3000)? as usize;
    let seed = arg_u64(args, 3, 0xB4_0404)?;
    let th = threads();
    println!("Bforthen · fase 0.4 · minería de identidades");
    println!(
        "tamaño máximo: {max}   memoria máx.: {mem_mb} MB   verificar hasta: {max_verify}   hilos: {th}\n"
    );
    let t0 = std::time::Instant::now();
    let r = mine::mine(max, th, (mem_mb as usize) << 20, seed, max_verify, |s| {
        println!(
            "  enumerado tamaño {:>2}: {:>11} candidatas, {:>9} clases nuevas",
            s.size, s.candidates, s.new_classes
        );
    });
    let f = &r.funnel;
    println!("\nEMBUDO DE FILTROS");
    println!("  igualdades registradas                 {:>10}", f.pairs);
    println!("  − débiles (pocos puntos o constantes)  {:>10}", f.weak);
    println!(
        "  − álgebra escolar (+ − × ÷ ^)          {:>10}",
        f.algebraic
    );
    println!(
        "  − plegado de constantes                {:>10}",
        f.const_fold
    );
    println!("  − casos de una ley genérica            {:>10}", f.generic);
    println!(
        "  = supervivientes                       {:>10}",
        f.survivors
    );
    println!(
        "  → una por función (la más pequeña)     {:>10}",
        f.distinct
    );
    println!(
        "  → verificadas (las más pequeñas)       {:>10}",
        f.verified
    );
    let count = |tag: &str| {
        r.identities
            .iter()
            .filter(|i| i.verdict.tag() == tag)
            .count()
    };
    println!(
        "\nVERIFICACIÓN EXACTA: {} DEMOSTRADAS · {} CONJETURAS · {} INDECIDIDAS · {} DESCARTADAS",
        count("PROVED"),
        count("CONJECTURE"),
        count("UNDECIDED"),
        count("REFUTED")
    );
    println!(
        "tiempos: filtros {:.2} s · verificación {:.2} s · total {:.2} s",
        r.filter_time.as_secs_f64(),
        r.verify_time.as_secs_f64(),
        t0.elapsed().as_secs_f64()
    );
    for tag in ["PROVED", "CONJECTURE", "REFUTED"] {
        let list: Vec<_> = r
            .identities
            .iter()
            .filter(|i| i.verdict.tag() == tag)
            .collect();
        if list.is_empty() {
            continue;
        }
        println!(
            "\n{tag} (las {} más pequeñas de {}):",
            list.len().min(25),
            list.len()
        );
        for i in list.iter().take(25) {
            println!("  {}  =  {}", i.lhs, i.rhs);
        }
    }

    println!("\nIDENTIDADES DE CONTROL");
    for c in &r.controls {
        println!("  {}", c.name);
        println!("    verificación: {}", c.verdict);
        match &c.rediscovered {
            Some(s) => println!("    redescubierta por la minería como:  {s}"),
            None => println!("    no redescubierta (fuera de la gramática o del tamaño {max})"),
        }
    }

    if let Some(dir) = discoveries_dir() {
        let path = dir.join("identities.log");
        let existing = std::fs::read_to_string(&path).unwrap_or_default();
        let date = mine::utc_now();
        let mut added = 0;
        let mut text = String::new();
        for i in r.identities.iter().filter(|i| i.verdict.tag() != "REFUTED") {
            let key = format!("identity  {} = {}  ", i.lhs, i.rhs);
            if !existing.contains(&key) {
                text.push_str(&mine::log_line(&date, i));
                text.push('\n');
                added += 1;
            }
        }
        use std::io::Write as _;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| e.to_string())?;
        file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        println!("\n{added} identidades nuevas añadidas a {}", path.display());
    }
    let refuted = count("REFUTED");
    println!(
        "\n{}",
        if refuted == 0 {
            "RESULTADO: todas las supervivientes resistieron la verificación exacta"
        } else {
            "ATENCIÓN: algunas igualdades de la huella no resistieron la verificación exacta"
        }
    );
    Ok(true)
}

fn cmd_sucesiones(args: &[String]) -> Result<bool, String> {
    let show = arg_u64(args, 0, 12)? as usize;
    let cat = ck::catalog();
    println!(
        "Bforthen · fase 0.5 · biblioteca C de algoritmos clásicos ({} sucesiones)\n",
        cat.len()
    );
    for s in &cat {
        let t = ck::terms(s.id, show)?;
        let shown: Vec<String> = t.iter().map(|x| x.to_string()).collect();
        let ord = match s.order {
            Some((r, st)) => format!("recurrencia orden {r} (n ≥ {st})"),
            None => "—".into(),
        };
        println!("{:<19} {:<12} {:<30} {}", s.name, s.family, ord, s.desc);
        println!("{:<19} {}", "", shown.join(", "));
    }
    Ok(true)
}

fn cmd_comparar(args: &[String]) -> Result<bool, String> {
    let (name, formula) = (args.first().ok_or(USO)?, args.get(1).ok_or(USO)?);
    let count = arg_u64(args, 2, fit::DEFAULT_TERMS as u64)? as usize;
    let seq = ck::find(name)
        .ok_or_else(|| format!("no hay ninguna sucesión «{name}» (ver `bforthen sequences`)"))?;
    let terms = ck::terms(seq.id, count)?;
    println!("{}: {}", seq.name, seq.desc);
    println!(
        "a(n) = {formula}   ({} términos del algoritmo C)",
        terms.len()
    );
    let v = fit::verify_formula(&seq, &terms, formula)?;
    match &v {
        prove::Verdict::Proved { .. } => {
            println!("{v}\n  (usando la recurrencia declarada por el algoritmo C)")
        }
        prove::Verdict::Refuted { n, lhs, rhs } => {
            println!("REFUTED: at n = {n} the algorithm gives {lhs} and the formula {rhs}")
        }
        _ => println!("{v}"),
    }
    Ok(!matches!(v, prove::Verdict::Refuted { .. }))
}

fn cmd_ajustar(args: &[String]) -> Result<bool, String> {
    let max = arg_u64(args, 0, 9)?.clamp(2, 12) as u8;
    let mem_mb = arg_u64(args, 1, 1200)?;
    let count = arg_u64(args, 2, fit::DEFAULT_TERMS as u64)? as usize;
    let seed = arg_u64(args, 3, 0xB4_0505)?;
    let th = threads();
    println!("Bforthen · fase 0.5 · fórmulas cerradas para sucesiones de algoritmos");
    let targets = fit::load_targets(count)?;
    println!(
        "{} sucesiones (biblioteca C) · {count} términos cada una · tamaño máximo {max} · {th} hilos\n",
        targets.len()
    );
    let r = fit::fit_all(targets, max, th, (mem_mb as usize) << 20, seed, |s| {
        println!(
            "  enumerado tamaño {:>2}: {:>11} candidatas, {:>9} clases nuevas",
            s.size, s.candidates, s.new_classes
        );
    });
    if let Some(why) = &r.stopped {
        println!("  (enumeración detenida: {why})");
    }
    println!(
        "\n{} clases · enumeración {:.1} s · búsqueda {:.2} s · verificación {:.2} s\n",
        r.classes,
        r.enum_time.as_secs_f64(),
        r.match_time.as_secs_f64(),
        r.verify_time.as_secs_f64()
    );
    let mut fam = String::new();
    for f in &r.fits {
        let s = &f.target.seq;
        if s.family != fam {
            fam = s.family.clone();
            println!("[{fam}]");
        }
        match &f.outcome {
            fit::Outcome::Found {
                formula,
                size,
                verdict,
            } => {
                let ev = match verdict {
                    prove::Verdict::Proved { order, checked, .. } => {
                        format!("orden ≤ {order}, {checked} términos")
                    }
                    prove::Verdict::Conjecture { checked, .. } => {
                        format!("{checked} términos exactos")
                    }
                    prove::Verdict::Refuted { n, .. } => format!("falla en n = {n}"),
                    prove::Verdict::Undecided { checked } => format!("{checked} términos"),
                };
                println!(
                    "  {:<19} {:<10} a(n) = {formula}   (tamaño {size}; {ev})",
                    s.name,
                    verdict.tag()
                );
            }
            fit::Outcome::NotFound => {
                println!(
                    "  {:<19} {:<10} ninguna fórmula de tamaño ≤ {max}",
                    s.name, "NO-FORMULA"
                )
            }
            fit::Outcome::TooFewTerms => {
                println!("  {:<19} {:<10} menos de 24 términos", s.name, "—")
            }
        }
    }
    let count_tag = |tag: &str| {
        r.fits
            .iter()
            .filter(|f| matches!(&f.outcome, fit::Outcome::Found { verdict, .. } if verdict.tag() == tag))
            .count()
    };
    let none = r
        .fits
        .iter()
        .filter(|f| !matches!(f.outcome, fit::Outcome::Found { .. }))
        .count();
    println!(
        "\nRESUMEN: {} DEMOSTRADAS · {} CONJETURAS · {} DESCARTADAS · {} INDECIDIDAS · {} sin fórmula de tamaño ≤ {max}",
        count_tag("PROVED"),
        count_tag("CONJECTURE"),
        count_tag("REFUTED"),
        count_tag("UNDECIDED"),
        none
    );

    if let Some(dir) = discoveries_dir() {
        let path = dir.join("sequences.log");
        let existing = std::fs::read_to_string(&path).unwrap_or_default();
        let date = mine::utc_now();
        let mut text = String::new();
        let mut added = 0;
        for f in &r.fits {
            let Some(line) = fit::log_line(&date, f) else {
                continue;
            };
            // clave sin fecha: sucesión + fórmula + estado
            let key = &line[date.len()..];
            let key = key.split("  [").next().unwrap_or(key);
            if !existing.contains(key) {
                text.push_str(&line);
                text.push('\n');
                added += 1;
            }
        }
        use std::io::Write as _;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| e.to_string())?;
        file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        println!("{added} resultados nuevos añadidos a {}", path.display());
    }
    Ok(count_tag("REFUTED") == 0)
}

fn show_cf_finding(f: &cf::Finding) {
    let z = f.zig.as_ref();
    println!(
        "  {:<10} a(n) = {:<26} b(n) = {:<18} →  x = {}",
        f.tag(),
        cf::show_poly(&f.cf.a),
        cf::show_poly(&f.cf.b),
        f.identity()
    );
    println!(
        "             {:.1} cifras  (Zig f128 {:.1} · Fortran real(16) {})  x ≈ {}{}",
        f.digits(),
        z.map_or(0.0, |c| c.digits),
        f.fortran.map_or("—".to_string(), |d| format!("{d:.1}")),
        z.map_or("?", |c| c.value.as_str()),
        f.known
            .map_or(String::new(), |k| format!("   [conocida: {k}]"))
    );
    if let Some(p) = &f.euler {
        println!("             {}", p.describe());
    }
}

fn cmd_fracciones(args: &[String]) -> Result<bool, String> {
    let k = arg_u64(args, 0, 5)?.clamp(1, 8) as i64;
    let th = threads();
    println!("Bforthen · fase 0.6 · fracciones continuas polinómicas para constantes");
    println!(
        "constantes: e, π, ζ(2), ζ(3), ζ(5), ln 2, ln 3, G (Catalan) · transformaciones (p + q·c)/(r + s·c) con |p|,|q|,|r|,|s| ≤ {} · {th} hilos",
        cf::MOBIUS_BOUND
    );
    if cf::fortran_path().is_none() {
        println!("AVISO: verificador Fortran no disponible; solo se confirmará con Zig f128");
    }
    let r = cf::search(k, th);
    println!("tabla de transformaciones: {} valores\n", r.table);
    for s in &r.families {
        println!("familia {}: {}", s.name, s.desc);
        println!(
            "  {} fracciones · {} convergen · {} lentas · {} divergen · {} identificadas",
            s.members, s.converged, s.slow, s.diverged, s.hits
        );
    }
    println!(
        "\nbúsqueda {:.2} s · confirmación (Zig f128 + Fortran real(16)) {:.2} s",
        r.search_time.as_secs_f64(),
        r.confirm_time.as_secs_f64()
    );
    println!(
        "\n{} identidades primarias (sin contar colas desplazadas ni fracciones equivalentes a otra más sencilla):",
        r.findings.len()
    );
    let mut last = -1;
    for f in &r.findings {
        if f.constant.id != last {
            last = f.constant.id;
            let n = r.findings.iter().filter(|x| x.constant.id == last).count();
            println!("\n[{}] {n}", f.constant.symbol);
        }
        show_cf_finding(f);
    }
    let count = |t: &str| r.findings.iter().filter(|f| f.tag() == t).count();
    println!(
        "\nSUMMARY: {} PROVED · {} CONJECTURES · {} UNDECIDED · {} REFUTED",
        count("PROVED"),
        count("CONJECTURE"),
        count("UNDECIDED"),
        count("REFUTED")
    );
    let euler = r.findings.iter().filter(|f| f.euler.is_some()).count();
    let candidates: Vec<&cf::Finding> = r
        .findings
        .iter()
        .filter(|f| f.euler.is_none() && f.known.is_none() && f.tag() == "CONJECTURE")
        .collect();
    println!(
        "{euler} of {} are Euler fractions (a series in disguise); {} are neither Euler fractions nor known: the candidates for something new",
        r.findings.len(),
        candidates.len()
    );
    for f in &candidates {
        println!(
            "  a(n) = {:<26} b(n) = {:<18} →  x = {}",
            cf::show_poly(&f.cf.a),
            cf::show_poly(&f.cf.b),
            f.identity()
        );
    }
    println!("\nFRACCIONES CLÁSICAS DE CONTROL");
    for (name, a, b) in cf::KNOWN {
        let found = r
            .findings
            .iter()
            .find(|f| f.cf.a == a && f.cf.b == b && matches!(f.tag(), "CONJECTURE" | "PROVED"));
        match found {
            Some(f) => println!(
                "  {name}: REDESCUBIERTA ({:.1} cifras, x = {})",
                f.digits(),
                f.identity()
            ),
            None => println!("  {name}: no redescubierta"),
        }
    }
    if let Some(dir) = discoveries_dir() {
        let path = dir.join("fractions.log");
        let existing = std::fs::read_to_string(&path).unwrap_or_default();
        let date = mine::utc_now();
        let mut text = String::new();
        let mut added = 0;
        for f in &r.findings {
            let line = cf::log_line(&date, f);
            let key = line[date.len()..]
                .split("  [")
                .next()
                .unwrap_or("")
                .to_string();
            if !existing.contains(&key) {
                text.push_str(&line);
                text.push('\n');
                added += 1;
            }
        }
        use std::io::Write as _;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|e| e.to_string())?;
        file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        println!("\n{added} resultados nuevos añadidos a {}", path.display());
    }
    Ok(true)
}

fn cmd_fraccion(args: &[String]) -> Result<bool, String> {
    let (ta, tb) = (args.first().ok_or(USO)?, args.get(1).ok_or(USO)?);
    let c = cf::Cf::new(cf::poly_coeffs(ta)?, cf::poly_coeffs(tb)?);
    println!(
        "x = a(0) + b(1)/(a(1) + b(2)/(a(2) + …)),  a(n) = {},  b(n) = {}",
        cf::show_poly(&c.a),
        cf::show_poly(&c.b)
    );
    let (fast, found) = cf::identify(&c, threads());
    match fast {
        bforthen::zk::Fast::Diverged => {
            println!("no se puede evaluar: algún convergente no es finito")
        }
        bforthen::zk::Fast::Slow(x, e) => {
            println!("converge demasiado despacio: x ≈ {x} (error relativo estimado {e:.1e})")
        }
        bforthen::zk::Fast::Converged(x, _) => match &found {
            None => println!(
                "x ≈ {x:.15}: no coincide con (p + q·c)/(r + s·c), |p|,|q|,|r|,|s| ≤ 12, para e, π, ζ(2), ζ(3), ln 2"
            ),
            Some(f) => show_cf_finding(f),
        },
    }
    // without a table match, an Euler fraction can still be proved in closed form
    if found.is_none()
        && let Some(p) = bforthen::euler::prove(&c.a, &c.b)
    {
        match p.closed_form() {
            Some(x) if p.checked => println!("PROVED: x = {x}\n  {}", p.describe()),
            Some(x) => println!(
                "closed form x = {x} (numeric check failed)\n  {}",
                p.describe()
            ),
            None => println!("{}", p.describe()),
        }
    }
    Ok(found.is_none_or(|f| f.tag() != "REFUTED"))
}

fn cmd_selftest_spark(args: &[String]) -> Result<bool, String> {
    let n = arg_u64(args, 0, 2_000_000)? as usize;
    let seed = arg_u64(args, 1, 0x5_9A4C)?;
    println!(
        "Bforthen · fase 0.7 · kernel {} contra la referencia Ada/SPARK demostrada",
        arch::KERNEL
    );
    let exe = bforthen::spark::reference_path()
        .ok_or("referencia SPARK no disponible: instala GNAT y recompila")?;
    println!("referencia: {exe}");
    let r = bforthen::spark::cross_check(n, seed, threads())?;
    let total: u64 = r.cases.iter().sum();
    for (name, c) in bforthen::spark::OPS.iter().zip(r.cases) {
        println!("  {name:<29} {c:>10} casos");
    }
    println!(
        "  total                         {total:>10} casos en {:.2} s",
        r.elapsed.as_secs_f64()
    );
    for f in &r.failures {
        println!("  FALLO {f}");
    }
    println!(
        "\nRESULTADO: {}",
        if r.mismatches == 0 {
            "0 discrepancias".to_string()
        } else {
            format!("{} DISCREPANCIAS", r.mismatches)
        }
    );
    Ok(r.mismatches == 0)
}

/// Si un algoritmo demostrado baja del mejor conocido, lo anota en `possible-records.log` y avisa:
/// es un récord **posible**, que hay que contrastar con el catálogo público antes de anunciarlo.
fn flag_possible_record(n: usize, m: usize, p: usize, rank: usize) -> Result<(), String> {
    use bforthen::autonomous::{POSSIBLE_RECORDS, possible_record};
    if let Some(l) = possible_record(&mine::utc_now(), n, m, p, rank) {
        append_log(POSSIBLE_RECORDS, &[l])?;
        println!(
            "POSIBLE RÉCORD: {rank} productos, menos que el mejor conocido; anotado en discoveries/{POSSIBLE_RECORDS}. Contrastarlo con fmm.univ-lille.fr antes de anunciarlo"
        );
    }
    Ok(())
}

fn append_log(name: &str, lines: &[String]) -> Result<usize, String> {
    let Some(dir) = discoveries_dir() else {
        return Ok(0);
    };
    let path = dir.join(name);
    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    let mut text = String::new();
    let mut added = 0;
    for l in lines {
        // clave: la línea sin la fecha (primer campo)
        let key = l.split_once("  ").map_or(l.as_str(), |x| x.1);
        if !existing.contains(key) {
            text.push_str(l);
            text.push('\n');
            added += 1;
        }
    }
    use std::io::Write as _;
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| e.to_string())?;
    Ok(added)
}

fn cmd_simetrica(args: &[String]) -> Result<bool, String> {
    use bforthen::tensor;
    let n = arg_u64(args, 0, 3)?.clamp(2, 5) as usize;
    let secs = arg_u64(args, 1, 60)?;
    let known = tensor::best_known(n, n, n).unwrap_or(1);
    let target = arg_u64(args, 2, known as u64)? as usize;
    let seed = arg_u64(args, 3, 0xB4_0808)?;
    let part = tensor::sym_partition(n);
    println!("Bforthen · fase 0.8 · grafo de flips con simetría cíclica (Z₃)");
    println!(
        "{n}×{n} por {n}×{n}: órbitas de 3 productos y términos fijos X⊗X⊗X; partición de la diagonal {part:?}; módulo 2 y levantamiento; objetivo {target}, {secs} s"
    );
    let t0 = std::time::Instant::now();
    let r = tensor::search_sym(
        n,
        &part,
        target,
        seed,
        t0 + std::time::Duration::from_secs(secs),
        std::time::Duration::from_secs(secs),
        threads(),
    );
    println!(
        "{:.1} s · {} flips de órbitas · mejor mod 2: {} productos · {} de {} levantados, {} por Hensel",
        t0.elapsed().as_secs_f64(),
        r.flips,
        r.best_mod2,
        r.lifted,
        r.candidates,
        r.hensel
    );
    let Some(mut s) = r.best.clone() else {
        if let Some(q) = &r.best_q {
            println!("solo con coeficientes racionales: {} productos", q.rank());
        } else {
            println!("ningún esquema levantado a los enteros");
        }
        return Ok(true);
    };
    s.normalize();
    let (ok, total) = s.brent();
    let fortran = tensor::fortran_check(&s);
    let proved = ok == total && fortran != Some(false);
    println!(
        "mejor algoritmo entero: {} productos · ecuaciones de Brent {ok}/{total} · Fortran: {}",
        s.rank(),
        match fortran {
            Some(true) => "todas",
            Some(false) => "REFUTA",
            None => "no disponible",
        }
    );
    let prev = bforthen::autonomous::matrix_records()
        .get(&(n, n, n))
        .copied();
    if proved && s.rank() < n * n * n && prev.is_none_or(|p| s.rank() < p) {
        let line = tensor::log_line(&mine::utc_now(), &s);
        let added = append_log("algorithms.log", &[line])?;
        println!("{added} resultado nuevo añadido a discoveries/algorithms.log");
        flag_possible_record(n, n, n, s.rank())?;
    } else if proved && bforthen::autonomous::save_variant(&s)? {
        // mismo número de productos que el récord, pero otro algoritmo: punto de partida distinto
        // para la restricción de las formas menores
        println!(
            "variante nueva del récord ({} productos) añadida a discoveries/{}",
            s.rank(),
            bforthen::autonomous::VARIANTS
        );
    }
    Ok(proved)
}

/// `variantes n m p [cuántas] [flips] [sem]`: paseos aleatorios de flips (enteros) desde los
/// algoritmos registrados de n×m×p; guarda en `variants.log` los distintos que conservan los
/// productos del récord (puntos de partida nuevos para la restricción de las formas menores).
/// Términos de OEIS A198683 ya publicados (a(12) confirmado en 2026-11).
const A198683: [usize; 12] = [1, 1, 2, 3, 7, 15, 34, 77, 187, 462, 1152, 2926];

/// `powers <base> [n]`: distinct values of a^a^…^a with exact forms (A002845, A003018, …).
fn cmd_powers(args: &[String]) -> Result<bool, String> {
    let a = arg_u64(args, 0, 3)?.clamp(2, 9) as u8;
    let nmax = arg_u64(args, 1, 18)?.clamp(1, 40) as usize;
    let oeis = match a {
        2 => "A002845",
        3 => "A003018",
        4 => "A003019",
        5 => "A145545",
        6 => "A145546",
        7 => "A145547",
        8 => "A145548",
        _ => "A145549",
    };
    println!("Bforthen · {oeis} · distinct values of {a}^{a}^…^{a} over every parenthesisation");
    println!(
        "exact canonical forms in base {a} (no numeric arithmetic): every equality is a proof\n"
    );
    let t0 = std::time::Instant::now();
    let (t, failure) = bforthen::powers::compute(a, nmax, 30_000_000);
    let known = bforthen::powers::known(a);
    println!("   n          a(n)     candidates         forms            OEIS   state");
    let mut ok = true;
    for x in &t {
        let w = known.get(x.n - 1).copied();
        let state = match w {
            Some(v) if v == x.value as u64 => "matches",
            Some(_) => "DIFFERS",
            None => "NEW",
        };
        ok &= state != "DIFFERS";
        println!(
            "{:>4} {:>13} {:>14} {:>13} {:>15}   {state}",
            x.n,
            x.value,
            x.candidates,
            x.forms,
            w.map_or("?".to_string(), |v| v.to_string())
        );
    }
    if let Some(f) = failure {
        println!("\nstopped: {f}");
    }
    println!("\n{:.2} s", t0.elapsed().as_secs_f64());
    Ok(ok)
}

/// `bforthen bluenoise [pasadas] [semilla]`: tabla de semillas de píxel para Edilpir (ver `azul.rs`).
fn cmd_azul(args: &[String]) -> Result<bool, String> {
    use bforthen::bluenoise;
    use std::time::Instant;
    let pasadas = arg_u64(args, 0, 400)?.clamp(1, 100_000) as usize;
    let semilla = arg_u64(args, 1, 1)?;
    let th = threads();
    let lado = bluenoise::LADO;
    let n = lado * lado;
    println!(
        "Bforthen · ruido azul para Edilpir · mosaico {lado}×{lado} · {pasadas} pasadas · semilla {semilla} · {th} hilos"
    );
    println!(
        "las semillas son las de hoy (el hash de (x, y) de trace.zig), solo cambiadas de sitio\n"
    );
    let semillas = bluenoise::semillas_de_hoy(lado);
    let t0 = Instant::now();
    let ent = bluenoise::entrenamiento(semilla);
    let filas = bluenoise::errores(&semillas, &ent, &bluenoise::MUESTRAS_ENTRENAMIENTO, th);
    let mut r = bluenoise::Reparto::new(lado, &filas);
    let e0 = r.energia();
    println!(
        "entrenamiento: {} integrales × {} números de muestras ({:?}) = {} columnas, en {:.1} s",
        ent.len(),
        bluenoise::MUESTRAS_ENTRENAMIENTO.len(),
        bluenoise::MUESTRAS_ENTRENAMIENTO,
        filas[0].len(),
        t0.elapsed().as_secs_f64()
    );
    let t1 = Instant::now();
    let aceptados = r.optimizar(pasadas, bluenoise::scatter(semilla), |p, _| {
        if (p + 1) % 50 == 0 || p + 1 == pasadas {
            eprint!("\r  pasada {}/{pasadas}", p + 1);
        }
    });
    eprintln!();
    let e1 = r.energia();
    println!(
        "energía de baja frecuencia: {e0:.0} → {e1:.0} ({:+.1} %), {aceptados} intercambios, {:.1} s",
        100.0 * (e1 / e0 - 1.0),
        t1.elapsed().as_secs_f64()
    );

    // comprobación con integrales que no se usaron para optimizar
    let comp = bluenoise::comprobacion(semilla.wrapping_add(1_000_003));
    let filas_c = bluenoise::errores(&semillas, &comp, &bluenoise::MUESTRAS_COMPROBACION, th);
    let hoy: Vec<u32> = (0..n as u32).collect();
    let nm = bluenoise::MUESTRAS_COMPROBACION.len();
    let a = bluenoise::informe(lado, &filas_c, &hoy, nm);
    let b = bluenoise::informe(lado, &filas_c, &r.perm, nm);
    println!(
        "\ncomprobación: {} integrales nuevas (bordes, luces suaves, bordes en el disco, productos de 2 y 3 usos)",
        comp.len()
    );
    println!(
        "error que queda tras difuminar (σ en píxeles), de hoy → con la tabla; el error por píxel no cambia\n"
    );
    println!("  muestras   por píxel     σ = 1                         σ = 2");
    let mut lineas = Vec::new();
    for (m, (x, y)) in bluenoise::MUESTRAS_COMPROBACION
        .iter()
        .zip(a.iter().zip(&b))
    {
        let linea = format!(
            "  {m:>8}   {:.5}      {:.5} → {:.5} ({:+.1} %)    {:.5} → {:.5} ({:+.1} %)",
            x[0],
            x[1],
            y[1],
            100.0 * (y[1] / x[1] - 1.0),
            x[2],
            y[2],
            100.0 * (y[2] / x[2] - 1.0)
        );
        println!("{linea}");
        lineas.push(format!(
            "{m}: {:+.1} % / {:+.1} %",
            100.0 * (y[1] / x[1] - 1.0),
            100.0 * (y[2] / x[2] - 1.0)
        ));
    }

    if let Some(dir) = discoveries_dir() {
        let fecha = bforthen::mine::utc_now();
        let cabecera = format!(
            "// SPDX-License-Identifier: GPL-3.0-or-later\n\
             // Generado por `bforthen bluenoise {pasadas} {semilla}` (Bforthen), {fecha}.\n\
             // Semillas de píxel para Edilpir (`Random.pixel` de trace.zig): el píxel (x, y) usa\n\
             // claves[(y % lado) * lado + x % lado]. Son las 4096 semillas que da hoy el hash para\n\
             // x, y < {lado}, cambiadas de sitio para que el error de píxeles vecinos se compense.\n\
             // Energía de baja frecuencia {e0:.0} → {e1:.0}.\n"
        );
        // la tabla va a resultados/ (fuera de git): medida en Edilpir, no mejoró (ver bluenoise.log)
        let zig = bluenoise::tabla_zig(lado, &semillas, &r.perm, &cabecera);
        let carpeta = dir.parent().map_or(dir.clone(), |p| p.join("results"));
        std::fs::create_dir_all(&carpeta).map_err(|e| e.to_string())?;
        let ruta = carpeta.join("edilpir_bluenoise64.zig");
        std::fs::write(&ruta, zig).map_err(|e| e.to_string())?;
        let log = format!(
            "{fecha}  azul {lado}×{lado}  pasadas {pasadas}  semilla {semilla}  energía {e0:.0} → {e1:.0}  tras σ = 1 / σ = 2 por muestras: {}\n",
            lineas.join(", ")
        );
        use std::io::Write as _;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("bluenoise.log"))
            .and_then(|mut f| f.write_all(log.as_bytes()))
            .map_err(|e| e.to_string())?;
        println!("\ntabla escrita en {}", ruta.display());
    }
    Ok(true)
}

/// Clasifica una torre y sus subtorres (diagnóstico de `torres`).
fn cmd_torre(args: &[String]) -> Result<bool, String> {
    let t = args.first().ok_or("uso: bforthen tower <prefija> [bits]")?;
    let p = arg_u64(args, 1, 256)?.clamp(64, 8192);
    for (s, que) in bforthen::towers::diagnosticar(t, p)? {
        println!("{s}\n    {que}");
    }
    Ok(true)
}

// ---- barra de avance y pausa de `torres` -------------------------------------------------------

/// Pasada en curso (1 o 2) y su precisión, para la barra.
static AV_PASADA: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static AV_BITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// La pasada pausada ya guardó su avance: el proceso puede acabar.
static PAUSA_GUARDADA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// `true` si la barra está dibujada en la línea actual (hay que borrarla antes de escribir).
static BARRA_EN_PANTALLA: std::sync::Mutex<bool> = std::sync::Mutex::new(false);

/// Ctrl+C (o cerrar la ventana) pide una pausa: el cálculo guarda su avance y acaba. Un segundo
/// Ctrl+C lo corta sin esperar.
#[cfg(windows)]
fn instalar_pausa() {
    unsafe extern "system" fn manejador(tipo: u32) -> i32 {
        use std::sync::atomic::Ordering::Relaxed;
        let ya = bforthen::towers::PAUSA.swap(true, Relaxed);
        match tipo {
            // Ctrl+C, Ctrl+Pausa
            0 | 1 => i32::from(!ya),
            // cerrar la ventana, cerrar sesión, apagar: Windows da unos 5 s
            _ => {
                for _ in 0..48 {
                    if PAUSA_GUARDADA.load(Relaxed) {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                1
            }
        }
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(h: Option<unsafe extern "system" fn(u32) -> i32>, add: i32)
        -> i32;
    }
    // SAFETY: registra una función sin estado que solo toca atómicos.
    unsafe {
        SetConsoleCtrlHandler(Some(manejador), 1);
    }
}

#[cfg(not(windows))]
fn instalar_pausa() {}

/// Columnas de la ventana de la consola (stderr), o `None` si no es una consola.
#[cfg(windows)]
fn ancho_consola() -> Option<usize> {
    #[repr(C)]
    struct Info {
        tam: [i16; 2],
        cursor: [i16; 2],
        atrib: u16,
        ventana: [i16; 4],
        max: [i16; 2],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetStdHandle(n: u32) -> isize;
        fn GetConsoleScreenBufferInfo(h: isize, info: *mut Info) -> i32;
    }
    // SAFETY: consulta de solo lectura sobre el manejador de stderr, con una estructura del tamaño
    // que pide Windows (CONSOLE_SCREEN_BUFFER_INFO).
    unsafe {
        let h = GetStdHandle(-12i32 as u32);
        let mut i = std::mem::zeroed::<Info>();
        if GetConsoleScreenBufferInfo(h, &mut i) == 0 {
            return None;
        }
        let w = i.ventana[2] as i32 - i.ventana[0] as i32 + 1;
        (w > 20).then_some(w as usize)
    }
}

#[cfg(not(windows))]
fn ancho_consola() -> Option<usize> {
    None
}

fn duracion(s: f64) -> String {
    let s = s.max(0.0).round() as u64;
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{} min", (s + 30) / 60),
        _ => format!("{} h {:02} min", s / 3600, (s % 3600 + 30) / 60),
    }
}

/// Estimación del tiempo que queda. El trabajo no va parejo entre candidatos (en n = 16, un solo par
/// gigante se lleva 99 de los 110 s de separar normales), así que se combina:
/// - lo que tardó cada fase en el nivel anterior, por 6 (lo que creció cada nivel hasta n = 17);
/// - el ritmo de la fase en curso, solo cuando ya va por la mitad.
///
/// La pasada de 512 bits tarda unas 1,6 veces la de 256, y el último nivel es el 82 % de la pasada.
struct Estimador {
    clave: (usize, usize, usize),
    desde: std::time::Instant,
    hecho0: usize,
}

impl Estimador {
    const CRECE: f64 = 6.0;

    /// (lo que lleva la fase, lo que queda en total), si se puede estimar.
    #[allow(clippy::too_many_arguments)]
    fn estimar(
        &mut self,
        pasada: usize,
        n: usize,
        nmax: usize,
        fase: usize,
        hecho: usize,
        total: usize,
        previo: [f64; 3],
    ) -> (f64, Option<f64>) {
        if self.clave != (pasada, n, fase) || hecho < self.hecho0 {
            self.clave = (pasada, n, fase);
            self.desde = std::time::Instant::now();
            self.hecho0 = hecho;
        }
        let lleva = self.desde.elapsed().as_secs_f64();
        if !(1..=3).contains(&fase) || previo.iter().sum::<f64>() <= 0.0 {
            return (lleva, None);
        }
        // lo previsto para cada fase de este nivel
        let prevista = previo.map(|s| s * Self::CRECE);
        let frac = hecho as f64 / total.max(1) as f64;
        let hechos = (hecho - self.hecho0) as f64;
        let por_ritmo = (frac >= 0.5 && hechos > 0.0 && lleva > 15.0)
            .then(|| (total - hecho) as f64 * lleva / hechos);
        let fase_resto = por_ritmo.unwrap_or((prevista[fase - 1] - lleva).max(0.0));
        let mut resto = fase_resto + prevista[fase..].iter().sum::<f64>();
        let mut nivel: f64 = prevista.iter().sum();
        for _ in n + 1..=nmax {
            nivel *= Self::CRECE;
            resto += nivel;
        }
        if pasada == 1 {
            resto += 1.6 * nivel / 0.82;
        }
        (lleva, Some(resto))
    }
}

/// Dibuja la barra en la consola (si la hay) y la escribe en `progress.txt` de la carpeta del guardado,
/// hasta que `fin` se pone a `true`.
fn barra(nmax: usize, dir: Option<std::path::PathBuf>, fin: &std::sync::atomic::AtomicBool) {
    use std::io::{IsTerminal, Write};
    use std::sync::atomic::Ordering::Relaxed;
    let consola = std::io::stderr().is_terminal();
    let t0 = std::time::Instant::now();
    let mut est = Estimador {
        clave: (0, 0, 0),
        desde: t0,
        hecho0: 0,
    };
    let mut ultimo_archivo = t0 - std::time::Duration::from_secs(60);
    let mut lejana_desde: Option<std::time::Instant> = None;
    while !fin.load(Relaxed) {
        let pasada = AV_PASADA.load(Relaxed);
        let bits = AV_BITS.load(Relaxed);
        let n = bforthen::towers::AV_N.load(Relaxed);
        let fase = bforthen::towers::AV_FASE.load(Relaxed);
        let total = bforthen::towers::AV_TOTAL.load(Relaxed).max(1);
        let hecho = bforthen::towers::AV_HECHO.load(Relaxed).min(total);
        let previo = bforthen::towers::AV_PREVIO
            .each_ref()
            .map(|a| f64::from_bits(a.load(Relaxed)));
        let lejana = bforthen::towers::AV_LEJANA.load(Relaxed);
        lejana_desde = match (lejana, lejana_desde) {
            (0, _) => None,
            (_, None) => Some(std::time::Instant::now()),
            (_, d) => d,
        };
        let linea = if bforthen::towers::PAUSA.load(Relaxed) {
            "pausando: guardando el avance… (otro Ctrl+C corta sin guardar)".to_string()
        } else if fase == 0 || pasada == 0 {
            "preparando (o leyendo el avance guardado)…".to_string()
        } else {
            let frac = hecho as f64 / total as f64;
            let llenos = ((frac * 20.0).floor() as usize).min(20);
            let nombre = ["generando", "normales", "monstruos"][fase - 1];
            let (lleva, resto) = est.estimar(pasada, n, nmax, fase, hecho, total, previo);
            let resto = resto.map_or(String::new(), |t| format!(" · quedan ≈ {}", duracion(t)));
            let gigante = match lejana_desde {
                Some(d) if d.elapsed().as_secs() >= 5 => format!(
                    " · par gigante a {lejana} bits ({})",
                    duracion(d.elapsed().as_secs_f64())
                ),
                _ => String::new(),
            };
            format!(
                "pasada {pasada}/2 ({bits} bits) · n = {n} de {nmax} · fase {fase}/3 {nombre} [{}{}] {} %{resto} · lleva {}{gigante}",
                "█".repeat(llenos),
                "░".repeat(20 - llenos),
                format!("{:.1}", 100.0 * frac).replace('.', ","),
                duracion(lleva)
            )
        };
        if consola && let Ok(mut en) = BARRA_EN_PANTALLA.lock() {
            // una sola línea, del ancho de la ventana (una columna menos, para que no salte de
            // línea): lo que no quepa se corta, y lo importante va delante
            let ancho = ancho_consola().map_or(119, |w| w - 1);
            let corta: String = linea.chars().take(ancho).collect();
            eprint!("\r{corta:<ancho$}");
            let _ = std::io::stderr().flush();
            *en = true;
        }
        if let Some(d) = &dir
            && ultimo_archivo.elapsed().as_secs() >= 10
        {
            let texto = format!(
                "{linea}\n(en marcha desde hace {}; se actualiza cada 10 s)\n",
                duracion(t0.elapsed().as_secs_f64())
            );
            let _ = std::fs::write(d.join("progress.txt"), texto);
            ultimo_archivo = std::time::Instant::now();
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    if let Some(d) = &dir {
        let estado = if bforthen::towers::PAUSA.load(Relaxed) {
            "en pausa: el avance está guardado; para seguir, el mismo comando"
        } else {
            "terminado"
        };
        let _ = std::fs::write(
            d.join("progress.txt"),
            format!("{estado} (tras {})\n", duracion(t0.elapsed().as_secs_f64())),
        );
    }
    borrar_barra();
}

/// Quita la barra de la línea actual, para escribir otra cosa.
fn borrar_barra() {
    if let Ok(mut en) = BARRA_EN_PANTALLA.lock()
        && *en
    {
        eprint!("\r{:119}\r", "");
        *en = false;
    }
}

/// Resultado de una pasada (n ≥ 13), escrito y volcado en cuanto termina.
fn avance_de_pasada(t: &[bforthen::towers::Termino], p: u64, segundos: f64) {
    // con la barra parada mientras se escribe
    let mut en = BARRA_EN_PANTALLA.lock().unwrap_or_else(|e| e.into_inner());
    if *en {
        eprint!("\r{:119}\r", "");
        *en = false;
    }
    use std::io::Write;
    println!(
        "pasada de {p} bits terminada a los {:.0} min:",
        segundos / 60.0
    );
    for x in t.iter().filter(|x| x.n >= 13) {
        println!(
            "  n = {}: {} clases (cota demostrada {}), {} candidatos, {} monstruos",
            x.n, x.valor, x.cota, x.candidatos, x.monstruos
        );
    }
    let _ = std::io::stdout().flush();
}

/// Escribe las clases de cada nivel para que se puedan comprobar con otro programa: por nivel, a(n) y
/// su horquilla; por clase, el tipo, la torre en notación prefija y E aproximado (los normales).
fn exportar_clases(ruta: &str, t: &[bforthen::towers::Termino], p: u64) -> std::io::Result<usize> {
    use std::io::Write;
    let mut f = std::io::BufWriter::new(std::fs::File::create(ruta)?);
    writeln!(
        f,
        "# Bforthen · OEIS A198683: valores distintos de i^i^…^i con todos los paréntesis"
    )?;
    writeln!(
        f,
        "# Cada valor es exp(iπ/2·E); dos valores son iguales si y solo si E₁ − E₂ es múltiplo de 4."
    )?;
    writeln!(
        f,
        "# Torres en notación prefija: «i» es la letra, «^zw» es z^w (potencia principal)."
    )?;
    writeln!(
        f,
        "# Por nivel: «n <n> <a(n)> <cota inferior demostrada>»; por clase: «<n> <tipo> <torre> [Re E] [Im E]»."
    )?;
    writeln!(
        f,
        "# Los monstruos (tipo distinto de «normal») no tienen E en coma flotante: exceden su rango."
    )?;
    writeln!(
        f,
        "# Para comprobar: evaluar cada torre de forma independiente, ver que las clases de un nivel son"
    )?;
    writeln!(
        f,
        "# distintas dos a dos y que toda torre z^w con z, w de niveles anteriores cae en una clase."
    )?;
    writeln!(
        f,
        "# E va en coma flotante (17 cifras) solo como pista: hay clases que coinciden en más de 1000"
    )?;
    writeln!(f, "# cifras. El dato exacto es la torre.")?;
    writeln!(f, "# Calculado con bolas de {p} bits.")?;
    let mut k = 0;
    for x in t {
        writeln!(f, "n {} {} {}", x.n, x.valor, x.cota)?;
        if x.n == 1 {
            writeln!(f, "1 normal i 1e0 0e0")?;
            k += 1;
        }
        for (s, tipo, e) in &x.representantes {
            match e {
                Some((re, im)) => {
                    writeln!(f, "{} {} {s} {re:e} {im:e}", x.n, tipo.replace(' ', "_"))?
                }
                None => writeln!(f, "{} {} {s}", x.n, tipo.replace(' ', "_"))?,
            }
            k += 1;
        }
    }
    f.flush()?;
    Ok(k)
}

fn cmd_torres(args: &[String]) -> Result<bool, String> {
    let nmax = arg_u64(args, 0, 12)?.clamp(1, 18) as usize;
    let p = arg_u64(args, 1, 256)?.clamp(64, 8192);
    println!("Bforthen · OEIS A198683 · valores distintos de i^i^…^i con todos los paréntesis");
    println!("bolas de {p} bits y, para comprobar, de {} bits\n", 2 * p);
    let t0 = std::time::Instant::now();
    let con_contraste = args.iter().skip(2).any(|a| a == "crosscheck");
    let exportar = args
        .iter()
        .skip(2)
        .find_map(|a| a.strip_prefix("export="))
        .map(str::to_string);
    if exportar.is_some() {
        bforthen::towers::EXPORTAR.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    // las dos precisiones y el contraste son independientes: un hilo para cada uno, o uno tras otro
    // (un tercio de la memoria) desde n = 18 o con «secuencial»
    // guardar=carpeta: el avance de cada pasada en un archivo, para retomarla si se corta
    let guardar = args
        .iter()
        .skip(2)
        .find_map(|a| a.strip_prefix("save="))
        .map(std::path::PathBuf::from);
    let secuencial =
        nmax >= 18 || guardar.is_some() || args.iter().skip(2).any(|a| a == "sequential");
    let bits0 = p;
    let pasada = |p: u64| -> Result<(Vec<bforthen::towers::Termino>, Option<String>), String> {
        let Some(dir) = &guardar else {
            return Ok(bforthen::towers::calcular(nmax, p));
        };
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let g = bforthen::towers::Guardado {
            ruta: dir.join(format!("a198683-p{p}.state")),
            cada: std::time::Duration::from_secs(
                std::env::var("BF_SAVE_EVERY")
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(600),
            ),
            parar_tras: None,
        };
        if g.ruta.exists() {
            borrar_barra();
            let texto = format!(
                "(retomando la pasada de {p} bits desde {})",
                g.ruta.display()
            );
            println!("{texto}");
            if std::io::IsTerminal::is_terminal(&std::io::stderr())
                && !std::io::IsTerminal::is_terminal(&std::io::stdout())
            {
                eprintln!("{texto}");
            }
        }
        AV_PASADA.store(
            if p == bits0 { 1 } else { 2 },
            std::sync::atomic::Ordering::Relaxed,
        );
        AV_BITS.store(p, std::sync::atomic::Ordering::Relaxed);
        bforthen::towers::AV_FASE.store(0, std::sync::atomic::Ordering::Relaxed);
        bforthen::towers::calcular_guardando(nmax, p, 16384, Some(&g))
    };
    if secuencial {
        println!("(pasadas una tras otra, para no triplicar la memoria)\n");
    }
    // barra de avance (en la consola y en progress.txt) y Ctrl+C para pausar, si se guarda el avance
    static BARRA_FIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let hilo_barra = guardar.clone().map(|dir| {
        instalar_pausa();
        let aviso = "(Ctrl+C o cerrar la ventana: pausa, guarda el avance y sale; para seguir, el mismo comando)";
        println!("{aviso}\n");
        if std::io::IsTerminal::is_terminal(&std::io::stderr()) && !std::io::IsTerminal::is_terminal(&std::io::stdout()) {
            eprintln!("{aviso}\n");
        }
        std::thread::spawn(move || barra(nmax, Some(dir), &BARRA_FIN))
    });
    let parar_barra = || {
        BARRA_FIN.store(true, std::sync::atomic::Ordering::Relaxed);
    };
    let pasada = |p: u64| match pasada(p) {
        Err(e) if e == bforthen::towers::PAUSADO => {
            PAUSA_GUARDADA.store(true, std::sync::atomic::Ordering::Relaxed);
            parar_barra();
            borrar_barra();
            Err(format!(
                "en pausa: el avance está guardado en {}. Para seguir, lanza otra vez el mismo comando.",
                guardar
                    .as_ref()
                    .map_or(String::new(), |d| d.display().to_string())
            ))
        }
        r => r,
    };
    let ((a, fa), t1, (b, _), contraste) = if secuencial {
        let a = pasada(p)?;
        let t1 = t0.elapsed().as_secs_f64();
        // en cuanto acaba una pasada, su resultado: si después se corta la ejecución, no se pierde
        avance_de_pasada(&a.0, p, t1);
        let b = pasada(2 * p)?;
        avance_de_pasada(&b.0, 2 * p, t0.elapsed().as_secs_f64());
        parar_barra();
        if let Some(h) = hilo_barra {
            let _ = h.join();
        }
        let c = con_contraste.then(|| {
            let t = std::time::Instant::now();
            let r = bforthen::towers::contrastar(nmax, p, 16384);
            (r, t.elapsed().as_secs_f64())
        });
        (a, t1, b, c)
    } else {
        std::thread::scope(|s| {
            let hb = s.spawn(|| bforthen::towers::calcular(nmax, 2 * p));
            let hc = con_contraste.then(|| {
                s.spawn(|| {
                    let t = std::time::Instant::now();
                    let r = bforthen::towers::contrastar(nmax, p, 16384);
                    (r, t.elapsed().as_secs_f64())
                })
            });
            let a = bforthen::towers::calcular(nmax, p);
            let t1 = t0.elapsed().as_secs_f64();
            let b = hb.join().map_err(|_| "falló el hilo de 2p bits")?;
            let c = match hc {
                Some(h) => Some(h.join().map_err(|_| "falló el hilo del contraste")?),
                None => None,
            };
            Ok::<_, String>((a, t1, b, c))
        })?
    };
    println!(
        "   n   a(n)   candidatos   iguales: demostradas    sin separar  casi-iguales   monstruos   OEIS    estado"
    );
    let mut ok = true;
    for (x, y) in a.iter().zip(&b) {
        let known = A198683.get(x.n - 1).copied();
        let same = x.valor == y.valor;
        if x.contradicciones > 0 {
            println!(
                "  ERROR: {} formas iguales con bolas separadas en n = {}",
                x.contradicciones, x.n
            );
        }
        ok &= same;
        let estado = match (same, x.supuestos.is_empty(), known) {
            // las dos cuentas son cotas superiores (solo se funde lo demostrado): vale la menor
            (false, _, _) => format!(
                "INESTABLE: entre {} y {} (cambia con la precisión)",
                x.cota.max(y.cota),
                x.valor.min(y.valor)
            ),
            (true, true, Some(k)) if k == x.valor => "coincide".to_string(),
            (true, true, Some(_)) => "DIFIERE de OEIS".to_string(),
            (true, true, None) => "NUEVO (iguales a la precisión usada)".to_string(),
            (true, false, _) => format!("CONJETURA: entre {} y {}", x.cota.max(y.cota), x.valor),
        };
        println!(
            "{:>4} {:>6} {:>12} {:>21} {:>14} {:>13} {:>11}   {:>5}   {estado}",
            x.n,
            x.valor,
            x.candidatos,
            x.iguales_demostradas,
            x.iguales_numericas,
            x.separadas_con_mas_bits,
            x.monstruos,
            known.map_or("?".to_string(), |k| k.to_string())
        );
    }
    for (x, y) in a.iter().zip(&b) {
        if x.valor != y.valor || x.iguales_numericas != y.iguales_numericas {
            let libres =
                |t: &bforthen::towers::Termino| t.tipos.iter().filter(|&&k| k == "libre").count();
            for (q, t) in [(p, x), (2 * p, y)] {
                println!(
                    "  n = {} con {q} bits: {} clases, {} normales sin separar, {} monstruos ({} libres)",
                    x.n,
                    t.valor,
                    t.iguales_numericas,
                    t.monstruos,
                    libres(t)
                );
            }
        }
        for s in y.sin_separar.iter().take(12) {
            println!("  sin separar en n = {} ({} bits): {s}", x.n, 2 * p);
        }
    }
    if std::env::var_os("BF_PROFILE").is_some() {
        use std::sync::atomic::Ordering::Relaxed;
        for (i, nombre) in ["más bits", "partición E₀ + δ", "evaluación lejana"]
            .iter()
            .enumerate()
        {
            let c = &bforthen::towers::PERFIL[i];
            println!(
                "  perfil {nombre}: {} llamadas, {} separan, {:.1} s",
                c[0].load(Relaxed),
                c[1].load(Relaxed),
                c[2].load(Relaxed) as f64 / 1e9
            );
        }
        println!(
            "  perfil libres decididos con más bits: {}",
            bforthen::towers::RECALCULADAS.load(Relaxed)
        );
    }
    for x in a.iter().filter(|x| x.n >= 12) {
        let [g, nn, m] = x.segundos;
        println!(
            "  tiempo en n = {} ({p} bits): generar {g:.1} s, normales {nn:.1} s, monstruos {m:.1} s",
            x.n
        );
    }
    for x in &a {
        if !x.tipos.is_empty() {
            let mut cuenta: std::collections::BTreeMap<&str, usize> = Default::default();
            for t in &x.tipos {
                *cuenta.entry(t).or_default() += 1;
            }
            let lista: Vec<String> = cuenta.iter().map(|(t, k)| format!("{k} {t}")).collect();
            println!("  monstruos nuevos en n = {}: {}", x.n, lista.join(", "));
            if x.por_rama > 0 {
                println!(
                    "  n = {}: {} pares de monstruos separados por un entero de rama no nulo (i^i trascendente)",
                    x.n, x.por_rama
                );
            }
            if !x.sospechosas.is_empty() {
                println!(
                    "  AVISO en n = {}: {} pares de monstruos que los números no distinguen, sin demostrar",
                    x.n,
                    x.sospechosas.len()
                );
                for s in x.sospechosas.iter().take(12) {
                    println!("    {s}");
                }
            }
        }
    }
    for x in &a {
        // los motivos de los libres primero (resumen), luego como mucho 12 líneas por nivel
        let (libres, resto): (Vec<&String>, Vec<&String>) = x
            .supuestos
            .iter()
            .partition(|s| s.contains("candidatos libres"));
        for s in libres.iter().chain(resto.iter().take(12)) {
            println!("  supuesto en n = {}: {s}", x.n);
        }
        if resto.len() > 12 {
            println!(
                "  supuesto en n = {}: … y {} monstruos indecisos más",
                x.n,
                resto.len() - 12
            );
        }
    }
    if let Some(f) = fa {
        println!("\nparada: {f}");
    }
    // tercera vía, en otro lenguaje y otra aritmética: Fortran complex(16), hasta n = 11
    let nf = nmax.min(11);
    match bforthen::fortran::towers(nf) {
        Some((t, gap, dud)) => {
            let iguales = t.iter().zip(&a).all(|(f, x)| *f == x.valor);
            ok &= iguales && dud == 0;
            println!(
                "\ntercera vía (Fortran complex(16), sin bolas ni formas): a(1..{nf}) = {}; {}; \
                 separación mínima {gap:.1e}, dudosos {dud}",
                t.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(", "),
                if iguales { "coincide" } else { "NO COINCIDE" }
            );
        }
        None => println!("\ntercera vía (Fortran): no disponible (falta gfortran)"),
    }
    // los monstruos, con reglas y aritmética independientes (Ada); si alguna cuenta cambia con la
    // precisión, también la pasada de 2p bits
    let cambia = a.iter().zip(&b).any(|(x, y)| x.valor != y.valor);
    let pasadas = if cambia {
        vec![(p, &a), (2 * p, &b)]
    } else {
        vec![(p, &a)]
    };
    for (q, t) in pasadas {
        let rotulo = if cambia {
            format!(" ({q} bits)")
        } else {
            String::new()
        };
        match bforthen::ada::contrastar(t) {
            Ok(cs) => {
                for c in &cs {
                    println!(
                        "monstruos en Ada{rotulo}, n = {}: {} candidatos, {} clases (Rust: {}), {} fusiones confirmadas por sustitución; {}",
                        c.n,
                        c.candidatos,
                        c.clases_ada,
                        c.clases_rust,
                        c.por_sustitucion,
                        if c.coincide() {
                            "coinciden".to_string()
                        } else if c.solo_ada.is_empty() && c.evaluables.is_empty() {
                            // Ada solo sube hasta 1024 bits: no confirmar no es contradecir
                            format!(
                                "Ada no llega a confirmar {} fusiones de Rust (no las contradice)",
                                c.solo_rust.len()
                            )
                        } else {
                            "DIFIEREN".to_string()
                        }
                    );
                    for (que, l) in [("Rust", &c.solo_rust), ("Ada", &c.solo_ada)] {
                        for (x, y) in l.iter().take(12) {
                            println!("    iguales solo para {que}: {x} y {y}");
                        }
                    }
                    for t in c.evaluables.iter().take(12) {
                        println!("    monstruo para Rust, normal para Ada: {t}");
                    }
                    ok &= c.coincide();
                }
            }
            Err(e) => println!("monstruos en Ada: {e}"),
        }
    }
    // miles de pruebas: muestras de fusiones y separaciones de valores normales, en Ada
    match bforthen::ada::pruebas(&a) {
        Ok(ps) => {
            for x in &ps {
                println!(
                    "pruebas en Ada, n = {}: fusiones {} iguales / {} no / {} sin evaluar; vecinas {} distintas / {} no / {} sin evaluar; casi-iguales {} distintas / {} más allá de 1024 bits / {} sin evaluar",
                    x.n,
                    x.fusiones[0],
                    x.fusiones[1],
                    x.fusiones[2],
                    x.vecinas[0],
                    x.vecinas[1],
                    x.vecinas[2],
                    x.casi[0],
                    x.casi[1],
                    x.casi[2]
                );
                for c in x.conflictos.iter().take(12) {
                    println!("    CONFLICTO {c}");
                }
                ok &= x.conflictos.is_empty();
            }
        }
        Err(e) => println!("pruebas en Ada: {e}"),
    }
    println!(
        "\n{:.2} s con {p} bits; {:.2} s en total",
        t1,
        t0.elapsed().as_secs_f64()
    );
    if let Some(ruta) = &exportar {
        match exportar_clases(ruta, &a, p) {
            Ok(k) => println!("\nexportadas {k} clases a {ruta}"),
            Err(e) => println!("\nno se pudo exportar a {ruta}: {e}"),
        }
    }
    if let Some(((c, fc), t2)) = contraste {
        println!(
            "\ncontraste independiente (clases por clave exacta, evaluadas desde la forma con 1024 bits):"
        );
        println!(
            "   n   a(n)   claves   vecinas separadas con más bits   sin separar   sin evaluar   ¿igual que arriba?"
        );
        for (x, y) in c.iter().zip(a.iter().skip(1)) {
            // los pares sin separar deben ser los mismos indecisos que el cálculo principal
            // cuenta como distintos (iguales_numericas), no fusiones nuevas
            let iguales = x.valor == y.valor && x.sin_separar == y.iguales_numericas;
            ok &= iguales;
            println!(
                "{:>4} {:>6} {:>8} {:>32} {:>13} {:>13}   {}",
                x.n,
                x.valor,
                x.claves,
                x.separadas_con_mas_bits,
                x.sin_separar,
                x.sin_evaluar,
                if iguales { "sí" } else { "NO" }
            );
        }
        if let Some(f) = fc {
            println!("parada del contraste: {f}");
        }
        println!(
            "contraste: {t2:.2} s{}",
            if secuencial { "" } else { " (en paralelo)" }
        );
    }
    Ok(ok)
}

fn cmd_variantes(args: &[String]) -> Result<bool, String> {
    use bforthen::{autonomous, tensor};
    let n = arg_u64(args, 0, 5)?.clamp(1, 5) as usize;
    let m = arg_u64(args, 1, 5)?.clamp(1, 5) as usize;
    let p = arg_u64(args, 2, 5)?.clamp(1, 5) as usize;
    let count = arg_u64(args, 3, 8)?;
    let flips = arg_u64(args, 4, 100_000)?;
    let seed = arg_u64(args, 5, 0xB4_0808)?;
    println!("Bforthen · fase 0.8 · variantes de un récord (paseo aleatorio de flips)");
    let known = autonomous::integer_schemes(n, m, p);
    let Some(first) = known.first() else {
        println!("{n}×{m}·{m}×{p}: no hay ningún algoritmo entero registrado");
        return Ok(true);
    };
    println!(
        "{n}×{m}·{m}×{p}: {} algoritmos registrados con {} productos; {count} paseos de {flips} flips",
        known.len(),
        first.rank()
    );
    let (mut saved, mut ok) = (0, true);
    for k in 0..count {
        let from = &known[k as usize % known.len()];
        let Some(s) = tensor::wander(from, seed ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15), flips)
        else {
            return Err("las dimensiones no caben en el kernel".into());
        };
        let correct = s.is_correct() && tensor::fortran_check(&s) != Some(false);
        ok &= correct;
        let new = correct && autonomous::save_variant(&s)?;
        saved += usize::from(new);
        println!(
            "  paseo {}: {} productos · {} · {}",
            k + 1,
            s.rank(),
            if correct {
                "correcto (Brent y Fortran)"
            } else {
                "INCORRECTO"
            },
            if new {
                "variante nueva"
            } else if s.rank() < first.rank() {
                "¡menos productos que el récord! (búscalo con restringir o matrices)"
            } else {
                "repetido o con más productos"
            }
        );
        if correct && s.rank() < first.rank() {
            let line = tensor::log_line(&mine::utc_now(), &s);
            append_log("algorithms.log", &[line])?;
            flag_possible_record(n, m, p, s.rank())?;
        }
    }
    println!(
        "{saved} variantes nuevas en discoveries/{}",
        autonomous::VARIANTS
    );
    Ok(ok)
}

fn cmd_restringir(args: &[String]) -> Result<bool, String> {
    use bforthen::tensor;
    let n = arg_u64(args, 0, 4)?.clamp(1, 5) as usize;
    let m = arg_u64(args, 1, 5)?.clamp(1, 5) as usize;
    let p = arg_u64(args, 2, 5)?.clamp(1, 5) as usize;
    let secs = arg_u64(args, 3, 120)?;
    let seed = arg_u64(args, 4, 0xB4_0808)?;
    // «compuesto»: partir del algoritmo compuesto en lugar de la restricción (para comparar);
    // un número k: partir de la k-ésima restricción (de menos a más productos; récords y variantes)
    let composed_start = args.get(5).map(String::as_str) == Some("composed");
    let which: usize = args.get(5).and_then(|x| x.parse().ok()).unwrap_or(1).max(1);
    let known = tensor::best_known(n, m, p).unwrap_or(1);
    println!("Bforthen · fase 0.8 · restricción de récords mayores (Kauers y Wood)");
    let restricted = if composed_start {
        tensor::seed_scheme(n, m, p, seed, threads())
    } else {
        let seeds = bforthen::autonomous::restricted_seeds(n, m, p);
        if !seeds.is_empty() {
            println!(
                "restricción {} de {} (récords y variantes de las formas mayores)",
                (which - 1) % seeds.len() + 1,
                seeds.len()
            );
        }
        seeds.into_iter().cycle().nth(which - 1)
    };
    let Some(start) = restricted else {
        println!("{n}×{m}·{m}×{p}: no hay ningún récord entero de una forma mayor que restringir");
        return Ok(true);
    };
    let composed = tensor::seed_scheme(n, m, p, seed, threads()).map(|s| s.rank());
    println!(
        "{n}×{m}·{m}×{p}: restricción con {} productos (compuesto: {}; escolar {}; mejor conocido {known}); búsqueda mod 2 {secs} s",
        start.rank(),
        composed.map_or("—".into(), |r| r.to_string()),
        n * m * p
    );
    let t0 = std::time::Instant::now();
    let r = tensor::search_gf2(
        n,
        m,
        p,
        known,
        seed,
        t0 + std::time::Duration::from_secs(secs),
        std::time::Duration::from_secs(60),
        threads(),
        Some(&start),
    );
    let mut s = [r.best.clone(), Some(start)]
        .into_iter()
        .flatten()
        .min_by_key(tensor::Scheme::rank)
        .expect("hay punto de partida");
    s.normalize();
    let (ok, total) = s.brent();
    let fortran = tensor::fortran_check(&s);
    let proved = ok == total && fortran != Some(false);
    println!(
        "{:.1} s · {} flips mod 2 · mejor mod 2 {} · {} de {} levantados, {} por Hensel\nmejor algoritmo: {} productos · Brent {ok}/{total} · Fortran: {}",
        t0.elapsed().as_secs_f64(),
        r.flips,
        r.best_mod2,
        r.lifted,
        r.candidates,
        r.hensel,
        s.rank(),
        match fortran {
            Some(true) => "todas",
            Some(false) => "REFUTA",
            None => "no disponible",
        }
    );
    let prev = bforthen::autonomous::matrix_records()
        .get(&(n, m, p))
        .copied();
    if proved && s.rank() < n * m * p && prev.is_none_or(|x| s.rank() < x) {
        let line = tensor::log_line(&mine::utc_now(), &s);
        let added = append_log("algorithms.log", &[line])?;
        println!("{added} resultado nuevo añadido a discoveries/algorithms.log");
        flag_possible_record(n, m, p, s.rank())?;
    }
    Ok(proved)
}

fn cmd_matrices(args: &[String]) -> Result<bool, String> {
    use bforthen::tensor::{self, Scheme};
    let n = arg_u64(args, 0, 2)?.clamp(1, 5) as usize;
    let m = arg_u64(args, 1, n as u64)?.clamp(1, 5) as usize;
    let p = arg_u64(args, 2, n as u64)?.clamp(1, 5) as usize;
    let target = arg_u64(args, 3, if (n, m, p) == (2, 2, 2) { 7 } else { 1 })? as usize;
    let seed = arg_u64(args, 4, 0xB4_0808)?;
    let max_flips = arg_u64(args, 5, 20_000_000)?;
    println!("Bforthen · fase 0.8 · algoritmos de multiplicación de matrices");
    println!(
        "{n}×{m} por {m}×{p}: algoritmo trivial con {} productos; objetivo {target} · grafo de flips, coeficientes en {{−1, 0, 1}}",
        n * m * p
    );
    let t0 = std::time::Instant::now();
    let start = tensor::seed_scheme(n, m, p, seed, threads());
    if let Some(s) = &start {
        println!(
            "punto de partida: algoritmo compuesto (Kronecker o bloques) con {} productos, comprobado",
            s.rank()
        );
    }
    let r = tensor::walk_from(
        n,
        m,
        p,
        target,
        seed,
        max_flips,
        200_000,
        None,
        threads(),
        start.as_ref(),
    );
    let mut best = r.best.clone();
    best.normalize();
    let s: &Scheme = &best;
    let (ok, total) = s.brent();
    println!(
        "\nmejor algoritmo: {} productos ({} flips, {} reinicios, {:.2} s)",
        s.rank(),
        r.flips,
        r.restarts,
        t0.elapsed().as_secs_f64()
    );
    println!("ecuaciones de Brent: {ok}/{total} exactas");
    let fortran = bforthen::tensor::fortran_check(s);
    println!(
        "verificador Fortran (otro proceso): {}",
        match fortran {
            Some(true) => "todas las ecuaciones se cumplen",
            Some(false) => "REFUTA el algoritmo",
            None => "no disponible",
        }
    );
    // prueba adicional con matrices aleatorias
    let mut rng = bforthen::rng::Rng::new(seed ^ 77);
    let mut agree = true;
    for _ in 0..1000 {
        let a: Vec<i64> = (0..n * m).map(|_| rng.range(-1000, 1000)).collect();
        let b: Vec<i64> = (0..m * p).map(|_| rng.range(-1000, 1000)).collect();
        let mut c = vec![0i64; n * p];
        for i in 0..n {
            for j in 0..p {
                c[i * p + j] = (0..m).map(|k| a[i * m + k] * b[k * p + j]).sum();
            }
        }
        agree &= s.multiply(&a, &b) == c;
    }
    let proved = ok == total && fortran != Some(false);
    println!(
        "1000 pares de matrices aleatorias: {}",
        if agree {
            "iguales al producto directo"
        } else {
            "DIFERENCIAS"
        }
    );
    println!(
        "\n{}: el algoritmo multiplica correctamente cualquier par de matrices {n}×{m} y {m}×{p}\n",
        if proved { "PROVED" } else { "INCORRECT" }
    );
    for l in s.show() {
        println!("  {l}");
    }
    // Solo se registra si mejora el método escolar y lo ya registrado para esa forma.
    let prev = bforthen::autonomous::matrix_records()
        .get(&(n, m, p))
        .copied();
    if proved && s.rank() < n * m * p && prev.is_none_or(|r| s.rank() < r) {
        let line = bforthen::tensor::log_line(&mine::utc_now(), s);
        let added = append_log("algorithms.log", &[line])?;
        println!("\n{added} resultado nuevo añadido a discoveries/algorithms.log");
        flag_possible_record(n, m, p, s.rank())?;
    }
    Ok(proved && agree)
}

fn cmd_ordenacion(args: &[String]) -> Result<bool, String> {
    use bforthen::sortnet;
    let n_max = arg_u64(args, 0, 8)?.clamp(2, sortnet::MAX_N as u64) as usize;
    let width = arg_u64(args, 1, 2000)? as usize;
    let seeds = arg_u64(args, 2, 6)?;
    println!("Bforthen · fase 0.8 · redes de ordenación");
    println!(
        "búsqueda en haz (ancho {width}, hasta {seeds} semillas) sobre conjuntos de salidas 0/1, kernel Zig\n"
    );
    let res = sortnet::search(n_max, width, seeds, threads());
    println!(
        "  n  comparadores  óptimo  profundidad  óptima   verificación                  tiempo"
    );
    let mut lines = Vec::new();
    let mut all_opt = true;
    // Solo se registra una red si tiene menos comparadores que la mejor registrada para ese n.
    let records = bforthen::autonomous::network_records();
    for r in &res {
        let opt = sortnet::OPTIMAL_SIZE[r.n];
        all_opt &= r.size == opt && r.proved;
        println!(
            "  {:<2} {:>12} {:>7} {:>12} {:>7}   {:<29} {:.2} s",
            r.n,
            r.size,
            opt,
            r.depth,
            sortnet::OPTIMAL_DEPTH[r.n],
            if r.proved {
                format!("PROVED (2^{} 0/1 inputs)", r.n)
            } else {
                "DOES NOT SORT".to_string()
            },
            r.elapsed.as_secs_f64()
        );
        if r.proved && records.get(&r.n).is_none_or(|&b| r.size < b) {
            lines.push(sortnet::log_line(&mine::utc_now(), r));
        }
    }
    if let Some(r) = res.last() {
        println!(
            "\nred para n = {} ({} comparadores, {} capas):",
            r.n, r.size, r.depth
        );
        for (k, l) in sortnet::layers(r.n, &r.net).iter().enumerate() {
            let s: Vec<String> = l.iter().map(|(i, j)| format!("({i},{j})")).collect();
            println!("  capa {}: {}", k + 1, s.join(" "));
        }
    }
    let added = append_log("algorithms.log", &lines)?;
    println!(
        "\n{}\n{added} resultados nuevos añadidos a discoveries/algorithms.log",
        if all_opt {
            "RESULTADO: todas las redes alcanzan el tamaño óptimo conocido"
        } else {
            "RESULTADO: alguna red no alcanza el óptimo conocido"
        }
    );
    Ok(res.iter().all(|r| r.proved))
}

fn cmd_evolucionar(args: &[String]) -> Result<bool, String> {
    use bforthen::gp;
    let which = args.first().map(String::as_str).unwrap_or("all");
    let secs = arg_u64(args, 1, 60)?;
    let seed = arg_u64(args, 2, 0xB4_0909)?;
    let th = threads();
    println!("Bforthen · fase 0.9 · búsqueda evolutiva de fórmulas (sumas de dos variables)");
    let cat = ck::catalog();
    let names: Vec<String> = if which == "all" {
        println!(
            "objetivos: sucesiones de la biblioteca C sin fórmula de tamaño ≤ 9 (enumeración completa)…"
        );
        let targets = fit::load_targets(fit::DEFAULT_TERMS)?;
        let r = fit::fit_all(targets, 9, th, 1200 << 20, 0xB4_0505, |_| {});
        r.fits
            .iter()
            .filter(|f| !matches!(f.outcome, fit::Outcome::Found { .. }))
            .map(|f| f.target.seq.name.clone())
            .collect()
    } else {
        which.split(',').map(str::to_string).collect()
    };
    println!(
        "{} objetivos · {secs} s por objetivo · {th} islas de 3000 individuos\n",
        names.len()
    );
    let mut lines = Vec::new();
    let mut big = 0;
    for name in &names {
        let seq = cat
            .iter()
            .find(|s| &s.name == name)
            .ok_or_else(|| format!("no hay ninguna sucesión «{name}»"))?;
        let terms = ck::terms(seq.id, fit::DEFAULT_TERMS)?;
        let target: gp::Target = std::array::from_fn(|i| terms.get(i).and_then(|t| t.to_i128()));
        let prm = gp::Params {
            population: 3000,
            islands: th,
            time_limit: std::time::Duration::from_secs(secs),
            seed: seed ^ seq.id as u64,
        };
        let o = gp::evolve_all(&target, &prm, 0.75);
        let text = gp::to_text(&o.best);
        let mut a = bforthen::expr::Arena::new();
        let shown = bforthen::parse::parse(&mut a, &text)
            .map(|e| a.show(e))
            .unwrap_or(text.clone());
        if o.solved() {
            let v = fit::verify_formula(seq, &terms, &text)?;
            let size = o.best.len();
            if size > 15 && v.tag() != "REFUTED" {
                big += 1;
            }
            println!(
                "  {:<14} {:<10} a(n) = {shown}   [especie {}]",
                seq.name,
                v.tag(),
                o.species
            );
            println!(
                "  {:<14} tamaño {size} · {} generaciones · {:.1}·10⁶ evaluaciones · {:.1} s · {v}",
                "",
                o.generations,
                o.evaluations as f64 / 1e6,
                o.elapsed.as_secs_f64()
            );
            let proof = (v.tag() == "CONJECTURE")
                .then(|| bforthen::zeil::prove_sequence(&seq.name, &shown).ok())
                .flatten();
            if let Some(p) = &proof {
                println!(
                    "  {:<14} PROVED by Zeilberger: {} · {}",
                    "", p.recurrence, p.certificate
                );
                lines.push(bforthen::zeil::log_line(
                    &mine::utc_now(),
                    &seq.name,
                    &shown,
                    p,
                ));
            } else if v.tag() != "REFUTED" {
                lines.push(format!(
                    "{}  {:<10}  evolutionary  {}  a(n) = {shown}  [size {size}; {v}]",
                    mine::utc_now(),
                    v.tag(),
                    seq.name
                ));
            }
        } else {
            println!(
                "  {:<14} {:<10} mejor: {}/{} puntos con {shown} (tamaño {}, {:.0} s)",
                seq.name,
                "NO-FORMULA",
                o.hits,
                o.points,
                o.best.len(),
                o.elapsed.as_secs_f64()
            );
        }
    }
    let added = append_log("evolutionary.log", &lines)?;
    println!(
        "\n{} fórmulas verificadas, {big} de tamaño > 15 · {added} resultados nuevos en discoveries/evolutionary.log",
        lines.len()
    );
    Ok(true)
}

fn cmd_autonomo(args: &[String]) -> Result<bool, String> {
    use bforthen::autonomous::{Config, Run};
    let resume = args.first().map(String::as_str) == Some("resume");
    let hours: f64 = if resume {
        0.0
    } else {
        args.first()
            .map(|s| {
                s.replace(',', ".")
                    .parse()
                    .map_err(|_| format!("horas no válidas: {s}"))
            })
            .transpose()?
            .unwrap_or(24.0)
    };
    let parse_h = |i: usize| -> Result<Option<f64>, String> {
        args.get(i)
            .map(|s| {
                s.replace(',', ".")
                    .parse::<f64>()
                    .map_err(|_| format!("horas no válidas: {s}"))
            })
            .transpose()
    };
    // autonomo <horas> [horas de esta sesión] [s por tarea] [semilla]
    // autonomo reanudar [horas de esta sesión]
    let session_hours = parse_h(1)?;
    let task_secs = if resume {
        600
    } else {
        arg_u64(args, 2, 600)?.max(10)
    };
    let now_ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    let seed = if resume {
        0
    } else {
        arg_u64(args, 3, now_ns ^ 0xB4_1000)?
    };
    let cfg = Config {
        hours,
        threads: threads(),
        mem_mb: 1200,
        seed,
        task_secs,
        session_hours,
    };
    let mut run = if resume {
        Run::resume(cfg)
            .ok_or("no hay ninguna ejecución guardada (discoveries/autonomous.state)")?
    } else {
        Run::new(cfg)
    };
    println!("Bforthen · fase 1.0 · ejecución autónoma");
    let low = bforthen::system::lower_priority();
    println!(
        "{} hilos · prioridad {} (BF_THREADS=n limita los hilos; BF_PRIORITY=normal la deja normal)",
        threads(),
        if low {
            "baja: cede la CPU a los demás programas"
        } else {
            "normal"
        }
    );
    println!(
        "{} · esta sesión: {:.2} h · trabajado: {:.2} h de {} h · ciclo {} · semilla {}",
        if resume { "reanudación" } else { "inicio" },
        run.state().end_unix.saturating_sub(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs())
        ) as f64
            / 3600.0,
        run.state().done_secs as f64 / 3600.0,
        run.state().hours,
        run.state().cycle,
        run.state().seed
    );
    println!("registro: discoveries/autonomous.log · informe: discoveries/autonomous-report.md\n");
    let session = run.state().end_unix.saturating_sub(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    );
    let total = (run.state().hours * 3600.0) as u64;
    let bar = bforthen::progress::Bar::new(session, run.state().done_secs, total);
    let r = run.run(|s| {
        // "[ciclo N] tarea (parámetros)…" abre una tarea; "    FIN …" o "    ERROR …" la cierra
        if let Some(rest) = s.strip_prefix("[ciclo ") {
            let name = rest
                .split_once("] ")
                .map(|(_, t)| t.split(" (").next().unwrap_or(t));
            bar.task(name);
        } else if s.starts_with("    ") {
            bar.task(None);
        }
        bar.println(s);
    });
    bar.finish();
    r?;
    let left = run.state().total_left();
    if left > 0 {
        println!(
            "\nsesión terminada: faltan {:.2} h. Para continuar otro día: bforthen autonomous resume [horas]",
            left as f64 / 3600.0
        );
    } else {
        println!("\nejecución completa: informe en discoveries/autonomous-report.md");
    }
    Ok(true)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or(&[]);
    let result = match args.first().map(String::as_str) {
        Some("eval") => cmd_eval(rest).map(|_| true),
        Some("canon") => cmd_canon(rest).map(|_| true),
        Some("selftest") => cmd_selftest(rest),
        Some("fingerprint") => cmd_huella(rest).map(|_| true),
        Some("equal") => cmd_igual(rest),
        Some("selftest-fingerprints") => cmd_selftest_huellas(rest),
        Some("selftest-spark") => cmd_selftest_spark(rest),
        Some("selftest-asm") => cmd_selftest_asm(rest),
        Some("bench") => cmd_medir(rest),
        Some("zeilberger") => cmd_zeilberger(rest),
        Some("catalog") => cmd_catalogo(),
        Some("selftest-zeilberger") => cmd_selftest_zeilberger(rest),
        Some("enumerate") => cmd_enumerar(rest),
        Some("verify") => cmd_verificar(rest),
        Some("mine") => cmd_minar(rest),
        Some("sequences") => cmd_sucesiones(rest),
        Some("fit") => cmd_ajustar(rest),
        Some("compare") => cmd_comparar(rest),
        Some("fractions") => cmd_fracciones(rest),
        Some("fraction") => cmd_fraccion(rest),
        Some("matrices") => cmd_matrices(rest),
        Some("symmetric") => cmd_simetrica(rest),
        Some("restrict") => cmd_restringir(rest),
        Some("variants") => cmd_variantes(rest),
        Some("towers") => cmd_torres(rest),
        Some("tower") => cmd_torre(rest),
        Some("bluenoise") => cmd_azul(rest),
        Some("powers") => cmd_powers(rest),
        Some("sorting") => cmd_ordenacion(rest),
        Some("evolve") => cmd_evolucionar(rest),
        Some("autonomous") => cmd_autonomo(rest),
        _ => Err(USO.to_string()),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

fn cmd_selftest_asm(args: &[String]) -> Result<bool, String> {
    let n = arg_u64(args, 0, 20_000_000)?;
    let seed = arg_u64(args, 1, 0xA5_3B)?;
    println!("Bforthen · kernels ASM ({})", arch::KERNEL);
    println!(
        "bf_gcd_u64 (kernels/asm/bf_x86_64.S) contra Stein en Rust y Euclides con divisiones\n"
    );
    let r = bforthen::selftest_asm::check(n, seed);
    println!("  casos            {:>12}", r.cases);
    println!("  discrepancias    {:>12}", r.mismatches);
    for f in &r.failures {
        println!("  FALLO {f}");
    }
    println!("\n  tiempo por llamada:");
    println!("    ASM bf_gcd_u64     {:>6.1} ns", r.ns[0]);
    println!("    Rust (Stein)       {:>6.1} ns", r.ns[1]);
    println!("    Rust (Euclides)    {:>6.1} ns", r.ns[2]);
    println!(
        "\nRESULTADO: {}",
        if r.mismatches == 0 {
            "0 discrepancias".to_string()
        } else {
            format!("{} DISCREPANCIAS", r.mismatches)
        }
    );
    Ok(r.mismatches == 0)
}

fn cmd_zeilberger(args: &[String]) -> Result<bool, String> {
    use bforthen::zeil;
    println!("Bforthen · demostrador de Zeilberger (creative telescoping)\n");
    if args.first().map(String::as_str) == Some("log") {
        return zeilberger_registro();
    }
    let (Some(target), Some(sum)) = (args.first(), args.get(1)) else {
        return Err(
            "uso: bforthen zeilberger <sucesión|\"T(n)\"> \"sum(k, lo, hi, F(n,k))\"".into(),
        );
    };
    let t = std::time::Instant::now();
    let r = if bforthen::ck::find(target).is_some() {
        zeil::prove_sequence(target, sum)
    } else {
        zeil::prove_closed(sum, target)
    };
    match r {
        Ok(p) => {
            println!("PROVED: {sum} = {target} for every n ≥ 0\n");
            println!("  recurrencia común   {}", p.recurrence);
            println!("  certificado         {}", p.certificate);
            println!(
                "  identidades         {} puntos evaluados (principal y frontera)",
                p.points
            );
            println!(
                "  válido desde        n₀ = {} (antes, {} valores iniciales comprobados)",
                p.n0, p.initial
            );
            println!("  tiempo              {:.2} s", t.elapsed().as_secs_f64());
            Ok(true)
        }
        Err(e) => {
            println!("SIN DEMOSTRAR: {e}");
            Ok(false)
        }
    }
}

/// Intenta demostrar las CONJETURAS de `discoveries/evolutionary.log` y añade las demostradas.
fn zeilberger_registro() -> Result<bool, String> {
    use bforthen::{registry, zeil};
    let mut lines = Vec::new();
    for l in registry::read_lines("evolutionary.log") {
        let f = registry::fields(&l);
        if f.len() < 5 || f[1] != "CONJECTURE" {
            continue;
        }
        let name = f[3];
        let Some(formula) = f[4].strip_prefix("a(n) = ") else {
            continue;
        };
        let t = std::time::Instant::now();
        match zeil::prove_sequence(name, formula) {
            Ok(p) => {
                println!(
                    "  PROVED       {name:<14} {formula}\n               {}\n               {}  (n₀ = {}, {:.2} s)",
                    p.recurrence,
                    p.certificate,
                    p.n0,
                    t.elapsed().as_secs_f64()
                );
                lines.push(zeil::log_line(&mine::utc_now(), name, formula, &p));
            }
            Err(e) => println!("  not proved   {name:<14} {e}"),
        }
    }
    let added = bforthen::registry::append_unique("evolutionary.log", &lines)?;
    println!("\n{added} new proofs added to discoveries/evolutionary.log");
    Ok(true)
}

fn cmd_selftest_zeilberger(args: &[String]) -> Result<bool, String> {
    let n = arg_u64(args, 0, 3000)?;
    let seed = arg_u64(args, 1, 0x2E11)?;
    println!("Bforthen · solidez del demostrador de Zeilberger");
    println!(
        "{n} afirmaciones (verdaderas conocidas, alteradas y aleatorias); cada demostrada se\ncontrasta después con 60 valores exactos, sin usar la demostración\n"
    );
    let t = std::time::Instant::now();
    let r = bforthen::zeil::soundness(n, seed);
    println!("  afirmaciones           {:>8}", r.tried);
    println!("  demostradas            {:>8}", r.proved);
    println!("  demostradas y falsas   {:>8}", r.wrong);
    for e in &r.examples {
        println!("  FALLO {e}");
    }
    println!(
        "  tiempo                 {:>8.1} s",
        t.elapsed().as_secs_f64()
    );
    println!(
        "\nRESULTADO: {}",
        if r.wrong == 0 {
            "ninguna afirmación falsa demostrada".to_string()
        } else {
            format!("{} AFIRMACIONES FALSAS DEMOSTRADAS", r.wrong)
        }
    );
    Ok(r.wrong == 0)
}

fn cmd_catalogo() -> Result<bool, String> {
    let t = std::time::Instant::now();
    let path = bforthen::catalog::write(&mine::utc_now())?;
    let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    println!(
        "Catalog written to {} ({:.1} KB, {:.2} s)",
        path.display(),
        size as f64 / 1024.0,
        t.elapsed().as_secs_f64()
    );
    Ok(true)
}

fn cmd_medir(args: &[String]) -> Result<bool, String> {
    let scale = arg_u64(args, 0, 1)?;
    println!("Bforthen · medición de kernels (1 hilo, entradas fijas)");
    println!("Para comparar dos versiones: mismo comando en ambas; la huella debe coincidir.\n");
    let rows = bforthen::bench::run(scale);
    print!("{}", bforthen::bench::table(&rows));
    Ok(true)
}
