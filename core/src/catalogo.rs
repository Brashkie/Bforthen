// SPDX-License-Identifier: GPL-3.0-or-later
//! Catálogo de hallazgos (`discoveries/catalogo.md`): todos los registros reunidos en un solo
//! documento Markdown con notación matemática de GitHub (`$…$`, `$$…$$`).
//!
//! Se regenera entero a partir de los registros (que solo crecen), así que siempre refleja su
//! estado. Los teoremas demostrados por Zeilberger se vuelven a demostrar al generarlo (son
//! milisegundos) para escribir su certificado completo.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::{ck, latex, registro, sortnet, tensor, zeil};

/// Campos de una línea de registro (separados por dos o más espacios).
fn fields(l: &str) -> Vec<String> {
    l.split("  ")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

/// Texto entre `[` y `]` del final de una línea (la evidencia).
fn evidence(l: &str) -> String {
    l.rsplit_once("  [")
        .map(|(_, e)| e.trim_end_matches(']').to_string())
        .unwrap_or_default()
}

/// Fórmula `a(n) = …` de una línea de sucesión (sin la evidencia).
fn formula_of(l: &str) -> Option<String> {
    let start = l.find("a(n) = ")? + 7;
    let rest = &l[start..];
    Some(rest.split("  [").next().unwrap_or(rest).trim().to_string())
}

fn state_badge(s: &str) -> &'static str {
    match s {
        "DEMOSTRADO" => "**DEMOSTRADO**",
        "CONJETURA" => "CONJETURA",
        "DESCARTADO" => "DESCARTADO",
        _ => "INDECIDIDO",
    }
}

struct Theorem {
    name: String,
    formula: String,
    proof: zeil::Proof,
}

/// Genera el catálogo completo.
pub fn build(date: &str) -> String {
    let mut s = String::new();
    let identidades = registro::read_lines("identidades.log");
    let sucesiones = registro::read_lines("sucesiones.log");
    let evolutiva = registro::read_lines("evolutiva.log");
    let fracciones = registro::read_lines("fracciones.log");
    let algoritmos = registro::read_lines("algoritmos.log");

    // --- teoremas de Zeilberger (se vuelven a demostrar para escribir el certificado)
    let mut theorems: Vec<Theorem> = Vec::new();
    for l in &evolutiva {
        let f = fields(l);
        if f.get(1).map(String::as_str) != Some("DEMOSTRADO") {
            continue;
        }
        let (Some(name), Some(formula)) = (f.get(3), formula_of(l)) else {
            continue;
        };
        if theorems
            .iter()
            .any(|t| &t.name == name && t.formula == formula)
        {
            continue;
        }
        if let Ok(proof) = zeil::prove_sequence(name, &formula) {
            theorems.push(Theorem {
                name: name.clone(),
                formula,
                proof,
            });
        }
    }

    let count = |lines: &[String], tag: &str| {
        lines
            .iter()
            .filter(|l| fields(l).get(1).map(String::as_str) == Some(tag))
            .count()
    };

    // --- cabecera
    s.push_str("# Catálogo de hallazgos de Bforthen\n\n");
    let _ = writeln!(
        s,
        "> Generado por `bforthen catalogo` el {date} a partir de los registros de `discoveries/`,\n\
         > que solo crecen. Para regenerarlo: `bforthen catalogo` desde la raíz del proyecto.\n"
    );
    s.push_str("| Estado | Significado |\n|---|---|\n");
    s.push_str(
        "| **DEMOSTRADO** | Hay una demostración para todo $n$, comprobada por el motor. |\n",
    );
    s.push_str("| CONJETURA | Coincide en todos los valores comprobados (exactos o con las cifras indicadas), pero no hay demostración. |\n");
    s.push_str("| DESCARTADO | Hay un contraejemplo. |\n\n");

    s.push_str(
        "## Resumen\n\n| Registro | Demostrados | Conjeturas | Otros |\n|---|---:|---:|---:|\n",
    );
    for (name, lines) in [
        ("Identidades (minería)", &identidades),
        ("Fórmulas para sucesiones", &sucesiones),
        ("Búsqueda evolutiva", &evolutiva),
        ("Fracciones continuas", &fracciones),
        ("Algoritmos", &algoritmos),
    ] {
        let (d, c) = (count(lines, "DEMOSTRADO"), count(lines, "CONJETURA"));
        let _ = writeln!(s, "| {name} | {d} | {c} | {} |", lines.len() - d - c);
    }
    s.push_str(
        "\nContenido: [Teoremas](#teoremas) · [Sucesiones](#fórmulas-para-sucesiones) · \
                [Identidades](#identidades) · [Fracciones continuas](#fracciones-continuas) · \
                [Algoritmos](#algoritmos)\n\n",
    );

    // --- 1. teoremas
    s.push_str("## Teoremas\n\n");
    s.push_str(
        "Fórmulas encontradas por la búsqueda evolutiva y **demostradas para todo $n$** con el \
         método de Zeilberger ([detalle](../docs/VERIFICACION.md)). La recurrencia es la que el \
         algoritmo C implementa literalmente; el certificado $G(n,k)$ se puede comprobar a mano.\n\n",
    );
    for (i, t) in theorems.iter().enumerate() {
        let desc = ck::find(&t.name).map(|q| q.desc).unwrap_or_default();
        let p = &t.proof;
        let _ = writeln!(s, "### Teorema {} · {}\n", i + 1, t.name);
        let _ = writeln!(s, "*{desc}* (algoritmo C). Para todo $n \\ge 0$:\n");
        let _ = writeln!(s, "$$a(n) = {}$$\n", latex::formula(&t.formula));
        let _ = writeln!(
            s,
            "**Demostración.** El algoritmo cumple, para $n \\ge 0$,\n"
        );
        let _ = writeln!(s, "$${}$$\n", p.recurrence_tex);
        if p.certificate_tex == "G(n,k) = 0" {
            s.push_str(
                "Sea $F(n,k)$ el sumando. La misma recurrencia se cumple **término a término**: \
                 $\\sum_j p_j(n)\\,F(n+j,k) = 0$ para cada $k$ ",
            );
        } else {
            let _ = writeln!(
                s,
                "Sea $F(n,k)$ el sumando. Con el certificado\n\n$${}$$\n",
                p.certificate_tex
            );
            s.push_str("se cumple $\\sum_j p_j(n)\\,F(n+j,k) = G(n,k+1) - G(n,k)$ ");
        }
        let _ = writeln!(
            s,
            "(identidad de polinomios comprobada en {} puntos, junto con los términos de frontera). \
             Sumando en $k$, la fórmula cumple la misma recurrencia para $n \\ge {}$, donde su \
             coeficiente principal no se anula, y coincide con el algoritmo en \
             $n = 0, \\dots, {}$. Por inducción, coinciden para todo $n$. $\\blacksquare$\n",
            p.points,
            p.n0,
            p.initial - 1
        );
    }
    if theorems.is_empty() {
        s.push_str("*Todavía no hay teoremas.*\n\n");
    }

    // --- 2. sucesiones
    s.push_str("## Fórmulas para sucesiones\n\n");
    s.push_str(
        "Sucesiones generadas por algoritmos de la biblioteca C (`kernels/c`) y la fórmula cerrada \
         que encontró el motor.\n\n| Sucesión | Fórmula | Estado | Evidencia |\n|---|---|---|---|\n",
    );
    let mut rows: Vec<(String, String, String, String)> = Vec::new();
    for l in &sucesiones {
        let f = fields(l);
        let (Some(state), Some(name), Some(formula)) = (f.get(1), f.get(3), formula_of(l)) else {
            continue;
        };
        let ev = evidence(l);
        let short = if let Some(o) = ev.split("orden ≤ ").nth(1) {
            format!(
                "C-finita, orden ≤ {}",
                o.split_whitespace().next().unwrap_or("?")
            )
        } else {
            ev.split(';').next().unwrap_or("").to_string()
        };
        rows.push((name.clone(), formula, state.clone(), short));
    }
    for l in &evolutiva {
        let f = fields(l);
        let (Some(state), Some(name), Some(formula)) = (f.get(1), f.get(3), formula_of(l)) else {
            continue;
        };
        let proved = theorems
            .iter()
            .position(|t| &t.name == name && t.formula == formula);
        if state != "DEMOSTRADO" && proved.is_some() {
            continue; // la conjetura ya está demostrada
        }
        if rows
            .iter()
            .any(|r| &r.0 == name && r.1 == formula && &r.2 == state)
        {
            continue;
        }
        let ev = match proved {
            Some(i) => format!(
                "Zeilberger ([teorema {}](#teorema-{}--{name}))",
                i + 1,
                i + 1
            ),
            None => "búsqueda evolutiva, 120 términos".into(),
        };
        rows.push((name.clone(), formula, state.clone(), ev));
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0).then(b.2.cmp(&a.2)));
    for (name, formula, state, ev) in &rows {
        let _ = writeln!(
            s,
            "| {name} | $a(n) = {}$ | {} | {ev} |",
            latex::formula(formula),
            state_badge(state)
        );
    }
    s.push('\n');

    // --- 3. identidades
    s.push_str("## Identidades\n\n");
    let (d, c) = (
        count(&identidades, "DEMOSTRADO"),
        count(&identidades, "CONJETURA"),
    );
    let _ = writeln!(
        s,
        "La minería enumera fórmulas, agrupa las que valen lo mismo y verifica las igualdades: \
         **{d} demostradas** y {c} conjeturas. Aquí, las más pequeñas de cada grupo; la lista \
         completa está en [`identidades.log`](identidades.log).\n"
    );
    let mut by_state: BTreeMap<&str, Vec<(String, String)>> = BTreeMap::new();
    for l in &identidades {
        let f = fields(l);
        let (Some(state), Some(eq)) = (f.get(1), f.get(3)) else {
            continue;
        };
        let Some((lhs, rhs)) = eq.split_once(" = ") else {
            continue;
        };
        let how = f.get(4).cloned().unwrap_or_default();
        let how = if let Some(o) = how.split("orden≤").nth(1) {
            format!(
                "C-finita, orden ≤ {}",
                o.split_whitespace().next().unwrap_or("?")
            )
        } else if let Some(v) = how.strip_prefix("valores_exactos=") {
            format!(
                "valores exactos {}",
                v.split_whitespace().next().unwrap_or("").replace("..", "…")
            )
        } else {
            how
        };
        let key = match state.as_str() {
            "DEMOSTRADO" => "1",
            "CONJETURA" => "2",
            _ => continue,
        };
        by_state.entry(key).or_default().push((
            format!("${} = {}$", latex::formula(lhs), latex::formula(rhs)),
            how,
        ));
    }
    for (key, title, take) in [
        ("1", "Demostradas (las 40 más pequeñas)", 40),
        ("2", "Conjeturas (las 20 más pequeñas)", 20),
    ] {
        let Some(v) = by_state.get_mut(key) else {
            continue;
        };
        v.sort_by_key(|(e, _)| e.len());
        let _ = writeln!(s, "### {title}\n\n| Identidad | Evidencia |\n|---|---|");
        for (e, how) in v.iter().take(take) {
            let _ = writeln!(s, "| {e} | {how} |");
        }
        s.push('\n');
    }

    // --- 4. fracciones continuas
    s.push_str("## Fracciones continuas\n\n");
    s.push_str(
        "Cada fila es una fracción continua con coeficientes polinómicos\n\n\
         $$x = a(0) + \\cfrac{b(1)}{a(1) + \\cfrac{b(2)}{a(2) + \\cdots}}$$\n\n\
         confirmada con aritmética de 128 bits en Zig y, de forma independiente, en Fortran \
         `real(16)`. Son CONJETURAS: coinciden en las cifras indicadas.\n\n\
         | Constante | $a(n)$ | $b(n)$ | Cifras | Nota |\n|---|---|---|---:|---|\n",
    );
    let mut fr: Vec<(bool, String)> = Vec::new();
    for l in &fracciones {
        let f = fields(l);
        let get = |i: usize| f.get(i).cloned().unwrap_or_default();
        let (a, b, x) = (get(3), get(4), get(6));
        let (Some(a), Some(b)) = (a.strip_prefix("a(n) = "), b.strip_prefix("b(n) = ")) else {
            continue;
        };
        let ev = evidence(l);
        let digits = ev.split(" cifras").next().unwrap_or("").to_string();
        let note = ev.rsplit("; ").next().unwrap_or("").to_string();
        let known = !note.contains("literatura");
        let note = if known {
            let (who, val) = note.split_once(": ").unwrap_or((&note, ""));
            format!("{who}: ${}$", latex::plain(val))
        } else {
            "nueva para el motor, por revisar en la literatura".into()
        };
        fr.push((
            !known,
            format!(
                "| ${}$ | ${}$ | ${}$ | {digits} | {note} |",
                latex::plain(&x),
                latex::plain(a),
                latex::plain(b)
            ),
        ));
    }
    fr.sort_by_key(|r| r.0);
    for (_, row) in &fr {
        s.push_str(row);
        s.push('\n');
    }
    s.push('\n');

    // --- 5. algoritmos
    s.push_str("## Algoritmos\n\n");
    s.push_str(
        "### Multiplicación de matrices\n\nUn algoritmo para multiplicar una matriz $n \\times m$ por \
         una $m \\times p$ con menos productos que el método escolar ($nmp$). Cada uno está \
         **demostrado** con las ecuaciones de Brent (comprobación exacta de todos los coeficientes).\n\n\
         | Forma | Productos | Método escolar | Mejor conocido |\n|---|---:|---:|---:|\n",
    );
    // por forma: (productos, algoritmo, ¿es racional?)
    let mut best_mat: BTreeMap<(usize, usize, usize), (usize, String, bool)> = BTreeMap::new();
    let mut best_net: BTreeMap<usize, (usize, usize, String)> = BTreeMap::new();
    for l in &algoritmos {
        let f = fields(l);
        let (Some(kind), Some(size)) = (f.get(2), f.get(3)) else {
            continue;
        };
        let algo = l
            .rsplit_once("]  ")
            .map(|x| x.1.to_string())
            .unwrap_or_default();
        let first = |t: &str| {
            t.split_whitespace()
                .next()
                .and_then(|x| x.parse::<usize>().ok())
        };
        if let Some(shape) = kind.strip_prefix("matrices ") {
            let d: Vec<usize> = shape.split('x').filter_map(|x| x.parse().ok()).collect();
            if let ([a, b, c], Some(r)) = (d.as_slice(), first(size)) {
                let e = best_mat
                    .entry((*a, *b, *c))
                    .or_insert((usize::MAX, String::new(), true));
                // a igualdad de productos, la versión con coeficientes enteros; entre racionales,
                // la última (solo se registra otra si es más simple)
                let integer = !l.contains("coeficientes racionales");
                let shown_rational = e.2;
                if r < e.0 || (r == e.0 && shown_rational) {
                    *e = (r, algo, !integer);
                }
            }
        } else if let Some(n) = kind
            .strip_prefix("red-ordenacion n=")
            .and_then(|x| x.parse().ok())
        {
            let depth = size
                .split("profundidad ")
                .nth(1)
                .and_then(|x| x.trim().parse().ok())
                .unwrap_or(0);
            if let Some(c) = first(size) {
                let e = best_net.entry(n).or_insert((usize::MAX, 0, String::new()));
                if c < e.0 {
                    *e = (c, depth, algo);
                }
            }
        }
    }
    for (&(a, b, c), (r, _, _)) in &best_mat {
        let known = tensor::best_known(a, b, c).map_or("—".into(), |k| k.to_string());
        let _ = writeln!(
            s,
            "| ${a} \\times {b} \\cdot {b} \\times {c}$ | **{r}** | {} | {known} |",
            a * b * c
        );
    }
    s.push('\n');
    for (&(a, b, c), (r, algo, _)) in &best_mat {
        let _ = writeln!(
            s,
            "<details><summary>{a}×{b} · {b}×{c} con {r} productos</summary>\n\n```\n{}\n```\n</details>\n",
            algo.replace("; ", "\n")
        );
    }
    s.push_str(
        "### Redes de ordenación\n\nRedes de comparadores que ordenan cualquier entrada de $n$ \
         elementos, **demostradas** por el principio 0-1 (se comprueban las $2^n$ entradas de ceros y unos).\n\n\
         | $n$ | Comparadores | Óptimo conocido | Profundidad |\n|---:|---:|---:|---:|\n",
    );
    for (&n, (c, d, _)) in &best_net {
        let opt = sortnet::OPTIMAL_SIZE.get(n).copied().unwrap_or(0);
        let mark = if *c == opt { " ✓" } else { "" };
        let _ = writeln!(s, "| {n} | **{c}**{mark} | {opt} | {d} |");
    }
    s.push('\n');
    for (&n, (c, _, algo)) in &best_net {
        if n >= 9 {
            let _ = writeln!(
                s,
                "<details><summary>Red para n = {n} ({c} comparadores, por capas)</summary>\n\n```\n{}\n```\n</details>\n",
                algo.replace(" | ", "\n")
            );
        }
    }
    s
}

/// Escribe `discoveries/catalogo.md`. Devuelve la ruta.
pub fn write(date: &str) -> Result<std::path::PathBuf, String> {
    let dir = registro::discoveries_dir().ok_or("no se encontró la carpeta discoveries/")?;
    let path = dir.join("catalogo.md");
    std::fs::write(&path, build(date)).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}
