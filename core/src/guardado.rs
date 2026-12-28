// SPDX-License-Identifier: GPL-3.0-or-later
//! Formato binario propio para guardar el avance de cálculos largos y retomarlos tras un corte.
//!
//! Cada tipo sabe escribirse ([`Bin::put`]) y leerse ([`Bin::get`]) en un búfer de bytes: enteros en
//! little endian de ancho fijo, longitudes como u64 delante de cada secuencia. Sin dependencias.
//! [`escribir_atomico`] escribe primero a un archivo temporal y luego lo renombra: si el equipo se
//! apaga a mitad, el guardado anterior queda intacto.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::Hash;

/// Lector: avanza sobre el búfer.
pub type Lector<'a> = &'a [u8];

pub trait Bin: Sized {
    fn put(&self, w: &mut Vec<u8>);
    fn get(r: &mut Lector) -> Option<Self>;
}

fn tomar<'a>(r: &mut Lector<'a>, n: usize) -> Option<&'a [u8]> {
    if r.len() < n {
        return None;
    }
    let (a, b) = r.split_at(n);
    *r = b;
    Some(a)
}

macro_rules! numero {
    ($($t:ty),*) => {$(
        impl Bin for $t {
            fn put(&self, w: &mut Vec<u8>) {
                w.extend_from_slice(&self.to_le_bytes());
            }
            fn get(r: &mut Lector) -> Option<Self> {
                let b = tomar(r, std::mem::size_of::<$t>())?;
                Some(<$t>::from_le_bytes(b.try_into().ok()?))
            }
        }
    )*};
}
numero!(u8, u32, u64, i64, i128, f64);

impl Bin for usize {
    fn put(&self, w: &mut Vec<u8>) {
        (*self as u64).put(w);
    }
    fn get(r: &mut Lector) -> Option<Self> {
        usize::try_from(u64::get(r)?).ok()
    }
}

impl Bin for bool {
    fn put(&self, w: &mut Vec<u8>) {
        u8::from(*self).put(w);
    }
    fn get(r: &mut Lector) -> Option<Self> {
        match u8::get(r)? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}

impl Bin for String {
    fn put(&self, w: &mut Vec<u8>) {
        self.len().put(w);
        w.extend_from_slice(self.as_bytes());
    }
    fn get(r: &mut Lector) -> Option<Self> {
        let n = usize::get(r)?;
        String::from_utf8(tomar(r, n)?.to_vec()).ok()
    }
}

impl<T: Bin> Bin for Vec<T> {
    fn put(&self, w: &mut Vec<u8>) {
        self.len().put(w);
        for x in self {
            x.put(w);
        }
    }
    fn get(r: &mut Lector) -> Option<Self> {
        let n = usize::get(r)?;
        // cada elemento ocupa al menos un byte: una longitud mayor que lo que queda es un archivo roto
        if n > r.len() {
            return None;
        }
        (0..n).map(|_| T::get(r)).collect()
    }
}

impl<T: Bin> Bin for Option<T> {
    fn put(&self, w: &mut Vec<u8>) {
        match self {
            None => 0u8.put(w),
            Some(x) => {
                1u8.put(w);
                x.put(w);
            }
        }
    }
    fn get(r: &mut Lector) -> Option<Self> {
        match u8::get(r)? {
            0 => Some(None),
            1 => Some(Some(T::get(r)?)),
            _ => None,
        }
    }
}

impl<A: Bin, B: Bin> Bin for (A, B) {
    fn put(&self, w: &mut Vec<u8>) {
        self.0.put(w);
        self.1.put(w);
    }
    fn get(r: &mut Lector) -> Option<Self> {
        Some((A::get(r)?, B::get(r)?))
    }
}

impl<A: Bin, B: Bin, C: Bin> Bin for (A, B, C) {
    fn put(&self, w: &mut Vec<u8>) {
        self.0.put(w);
        self.1.put(w);
        self.2.put(w);
    }
    fn get(r: &mut Lector) -> Option<Self> {
        Some((A::get(r)?, B::get(r)?, C::get(r)?))
    }
}

impl<T: Bin + Copy + Default, const N: usize> Bin for [T; N] {
    fn put(&self, w: &mut Vec<u8>) {
        for x in self {
            x.put(w);
        }
    }
    fn get(r: &mut Lector) -> Option<Self> {
        let mut a = [T::default(); N];
        for x in &mut a {
            *x = T::get(r)?;
        }
        Some(a)
    }
}

/// Las tablas y los conjuntos se escriben ordenados: el mismo contenido da los mismos bytes (el orden
/// de recorrido de `HashMap` cambia de un proceso a otro).
impl<K: Bin + Eq + Hash + Ord, V: Bin> Bin for HashMap<K, V> {
    fn put(&self, w: &mut Vec<u8>) {
        self.len().put(w);
        let mut v: Vec<_> = self.iter().collect();
        v.sort_unstable_by(|a, b| a.0.cmp(b.0));
        for (k, v) in v {
            k.put(w);
            v.put(w);
        }
    }
    fn get(r: &mut Lector) -> Option<Self> {
        let n = usize::get(r)?;
        if n > r.len() {
            return None;
        }
        (0..n).map(|_| Some((K::get(r)?, V::get(r)?))).collect()
    }
}

impl<K: Bin + Ord, V: Bin> Bin for BTreeMap<K, V> {
    fn put(&self, w: &mut Vec<u8>) {
        self.len().put(w);
        for (k, v) in self {
            k.put(w);
            v.put(w);
        }
    }
    fn get(r: &mut Lector) -> Option<Self> {
        let n = usize::get(r)?;
        if n > r.len() {
            return None;
        }
        (0..n).map(|_| Some((K::get(r)?, V::get(r)?))).collect()
    }
}

impl<T: Bin + Eq + Hash + Ord> Bin for HashSet<T> {
    fn put(&self, w: &mut Vec<u8>) {
        self.len().put(w);
        let mut v: Vec<_> = self.iter().collect();
        v.sort_unstable();
        for x in v {
            x.put(w);
        }
    }
    fn get(r: &mut Lector) -> Option<Self> {
        let n = usize::get(r)?;
        if n > r.len() {
            return None;
        }
        (0..n).map(|_| T::get(r)).collect()
    }
}

impl<T: Bin + Ord> Bin for BTreeSet<T> {
    fn put(&self, w: &mut Vec<u8>) {
        self.len().put(w);
        for x in self {
            x.put(w);
        }
    }
    fn get(r: &mut Lector) -> Option<Self> {
        let n = usize::get(r)?;
        if n > r.len() {
            return None;
        }
        (0..n).map(|_| T::get(r)).collect()
    }
}

/// Escribe `datos` en `ruta` sin dejarla nunca a medias: primero `ruta.tmp`, luego renombra.
pub fn escribir_atomico(ruta: &std::path::Path, datos: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = ruta.with_extension("tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(datos)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, ruta)
}

/// Escritura por partes: los datos pasan por un búfer que se vuelca al archivo cada 8 MB, en vez de
/// montar todo el estado en memoria antes de escribirlo (en n = 18 ocupa más de 500 MB). Mismo
/// formato que [`Bin::put`].
pub struct Volcado<W: std::io::Write> {
    buf: Vec<u8>,
    f: W,
}

impl<W: std::io::Write> Volcado<W> {
    const BLOQUE: usize = 8 << 20;

    fn vaciar(&mut self, todo: bool) -> std::io::Result<()> {
        if todo || self.buf.len() >= Self::BLOQUE {
            self.f.write_all(&self.buf)?;
            self.buf.clear();
        }
        Ok(())
    }

    /// Un valor entero (para los pequeños).
    pub fn put<T: Bin>(&mut self, x: &T) -> std::io::Result<()> {
        x.put(&mut self.buf);
        self.vaciar(false)
    }

    /// Un vector, elemento a elemento (igual que `Vec<T>::put`).
    pub fn put_vec<T: Bin>(&mut self, v: &[T]) -> std::io::Result<()> {
        v.len().put(&mut self.buf);
        for x in v {
            x.put(&mut self.buf);
            self.vaciar(false)?;
        }
        Ok(())
    }
}

/// Como [`escribir_atomico`], escribiendo por partes con `escribir`.
pub fn escribir_atomico_con(
    ruta: &std::path::Path,
    escribir: impl FnOnce(&mut Volcado<std::io::BufWriter<std::fs::File>>) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let tmp = ruta.with_extension("tmp");
    {
        let mut v = Volcado {
            buf: Vec::new(),
            f: std::io::BufWriter::new(std::fs::File::create(&tmp)?),
        };
        escribir(&mut v)?;
        v.vaciar(true)?;
        let f = v.f.into_inner().map_err(|e| e.into_error())?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, ruta)
}
