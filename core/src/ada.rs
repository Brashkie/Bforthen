// SPDX-License-Identifier: GPL-3.0-or-later
//! Contraste de los monstruos de OEIS A198683 en Ada (`verify/ada/bforthen_torres.adb`).
//!
//! [`crate::torres::contrastar`] comparte con el cálculo principal las reglas de los valores no
//! normales, así que no puede detectar un error en ellas (dejó pasar varios repetidos). Este
//! programa no comparte nada: recibe solo las torres escritas, las evalúa desde cero con coma
//! flotante de 1024 bits propia y las agrupa por huella numérica en lugar de por forma exacta. Aquí
//! se comparan las dos particiones. Es opcional: sin GNAT, [`contrastar`] da `Err`.

use std::collections::HashMap;

use crate::torres::Termino;

/// Ruta del verificador compilado por `build.rs` (`None` si no hay GNAT).
pub fn path() -> Option<&'static str> {
    let p = env!("BFORTHEN_ADA_TORRES");
    (!p.is_empty() && std::path::Path::new(p).exists()).then_some(p)
}

/// Tipo y clase de cada torre (notación prefija) según Ada.
pub fn clasificar(torres: &[String]) -> Result<Vec<(String, usize)>, String> {
    let exe = path().ok_or("contraste Ada no disponible (falta GNAT)")?;
    // un solo proceso: los números de clase solo valen dentro de él
    crate::spark::query_exe(exe, torres, 1)?
        .iter()
        .map(|l| {
            let (t, c) = l
                .split_once(' ')
                .ok_or_else(|| format!("respuesta «{l}»"))?;
            Ok((
                t.to_string(),
                c.trim().parse().map_err(|_| format!("clase «{l}»"))?,
            ))
        })
        .collect()
}

/// Comparación de las dos particiones en un nivel.
#[derive(Clone, Debug)]
pub struct Contraste {
    pub n: usize,
    pub candidatos: usize,
    pub clases_rust: usize,
    pub clases_ada: usize,
    /// Pares iguales para Rust y distintos para Ada.
    pub solo_rust: Vec<(String, String)>,
    /// Pares iguales para Ada y distintos para Rust (posibles repetidos).
    pub solo_ada: Vec<(String, String)>,
}

impl Contraste {
    pub fn coincide(&self) -> bool {
        self.solo_rust.is_empty() && self.solo_ada.is_empty()
    }
}

/// Reparte en clases por `a`; de cada clase da los que no comparten la clase `b` del primero.
fn discrepancias(t: &[String], a: &[usize], b: &[usize]) -> (usize, Vec<(String, String)>) {
    let mut primero: HashMap<usize, usize> = HashMap::new();
    let mut malos = vec![];
    for i in 0..t.len() {
        let j = *primero.entry(a[i]).or_insert(i);
        if b[i] != b[j] {
            malos.push((t[j].clone(), t[i].clone()));
        }
    }
    (primero.len(), malos)
}

/// Contrasta con Ada los monstruos de todos los niveles calculados.
pub fn contrastar(terminos: &[Termino]) -> Result<Vec<Contraste>, String> {
    let todas: Vec<String> = terminos
        .iter()
        .flat_map(|x| x.candidatos_monstruo.iter().map(|c| c.0.clone()))
        .collect();
    let mut ada = clasificar(&todas)?.into_iter().map(|x| x.1);
    Ok(terminos
        .iter()
        .filter(|x| !x.candidatos_monstruo.is_empty())
        .map(|x| {
            let (t, r): (Vec<String>, Vec<usize>) = x.candidatos_monstruo.iter().cloned().unzip();
            let a: Vec<usize> = ada.by_ref().take(t.len()).collect();
            let (clases_rust, solo_rust) = discrepancias(&t, &r, &a);
            let (clases_ada, solo_ada) = discrepancias(&t, &a, &r);
            Contraste {
                n: x.n,
                candidatos: t.len(),
                clases_rust,
                clases_ada,
                solo_rust,
                solo_ada,
            }
        })
        .collect())
}
