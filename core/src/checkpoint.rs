// SPDX-License-Identifier: GPL-3.0-or-later
//! Own binary format for saving the progress of long computations and resuming them after a cut.
//!
//! Each type knows how to write itself ([`Bin::put`]) and read itself ([`Bin::get`]) in a byte
//! buffer: fixed-width little-endian integers, lengths as u64 in front of each sequence. No
//! dependencies. [`write_atomic`] writes to a temporary file first and then renames it: if the
//! machine shuts down halfway, the previous save stays intact.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::Hash;

/// Reader: advances over the buffer.
pub type Reader<'a> = &'a [u8];

pub trait Bin: Sized {
    fn put(&self, w: &mut Vec<u8>);
    fn get(r: &mut Reader) -> Option<Self>;
}

fn take<'a>(r: &mut Reader<'a>, n: usize) -> Option<&'a [u8]> {
    if r.len() < n {
        return None;
    }
    let (a, b) = r.split_at(n);
    *r = b;
    Some(a)
}

macro_rules! number {
    ($($t:ty),*) => {$(
        impl Bin for $t {
            fn put(&self, w: &mut Vec<u8>) {
                w.extend_from_slice(&self.to_le_bytes());
            }
            fn get(r: &mut Reader) -> Option<Self> {
                let b = take(r, std::mem::size_of::<$t>())?;
                Some(<$t>::from_le_bytes(b.try_into().ok()?))
            }
        }
    )*};
}
number!(u8, u32, u64, i64, i128, f64);

impl Bin for usize {
    fn put(&self, w: &mut Vec<u8>) {
        (*self as u64).put(w);
    }
    fn get(r: &mut Reader) -> Option<Self> {
        usize::try_from(u64::get(r)?).ok()
    }
}

impl Bin for bool {
    fn put(&self, w: &mut Vec<u8>) {
        u8::from(*self).put(w);
    }
    fn get(r: &mut Reader) -> Option<Self> {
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
    fn get(r: &mut Reader) -> Option<Self> {
        let n = usize::get(r)?;
        String::from_utf8(take(r, n)?.to_vec()).ok()
    }
}

impl<T: Bin> Bin for Vec<T> {
    fn put(&self, w: &mut Vec<u8>) {
        self.len().put(w);
        for x in self {
            x.put(w);
        }
    }
    fn get(r: &mut Reader) -> Option<Self> {
        let n = usize::get(r)?;
        // each element takes at least one byte: a length larger than what is left is a broken file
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
    fn get(r: &mut Reader) -> Option<Self> {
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
    fn get(r: &mut Reader) -> Option<Self> {
        Some((A::get(r)?, B::get(r)?))
    }
}

impl<A: Bin, B: Bin, C: Bin> Bin for (A, B, C) {
    fn put(&self, w: &mut Vec<u8>) {
        self.0.put(w);
        self.1.put(w);
        self.2.put(w);
    }
    fn get(r: &mut Reader) -> Option<Self> {
        Some((A::get(r)?, B::get(r)?, C::get(r)?))
    }
}

impl<T: Bin + Copy + Default, const N: usize> Bin for [T; N] {
    fn put(&self, w: &mut Vec<u8>) {
        for x in self {
            x.put(w);
        }
    }
    fn get(r: &mut Reader) -> Option<Self> {
        let mut a = [T::default(); N];
        for x in &mut a {
            *x = T::get(r)?;
        }
        Some(a)
    }
}

/// Maps and sets are written sorted: the same contents give the same bytes (the iteration order of
/// `HashMap` changes from one process to another).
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
    fn get(r: &mut Reader) -> Option<Self> {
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
    fn get(r: &mut Reader) -> Option<Self> {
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
    fn get(r: &mut Reader) -> Option<Self> {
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
    fn get(r: &mut Reader) -> Option<Self> {
        let n = usize::get(r)?;
        if n > r.len() {
            return None;
        }
        (0..n).map(|_| T::get(r)).collect()
    }
}

/// Writes `data` to `path` without ever leaving it half written: first `path.tmp`, then rename.
pub fn write_atomic(path: &std::path::Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = path.with_extension("tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)
}

/// Writing in chunks: the data go through a buffer that is flushed to the file every 8 MB, instead
/// of building the whole state in memory before writing it (at n = 18 it takes more than 500 MB).
/// Same format as [`Bin::put`].
pub struct Chunked<W: std::io::Write> {
    buf: Vec<u8>,
    f: W,
}

impl<W: std::io::Write> Chunked<W> {
    const CHUNK: usize = 8 << 20;

    fn flush(&mut self, all: bool) -> std::io::Result<()> {
        if all || self.buf.len() >= Self::CHUNK {
            self.f.write_all(&self.buf)?;
            self.buf.clear();
        }
        Ok(())
    }

    /// A whole value (for the small ones).
    pub fn put<T: Bin>(&mut self, x: &T) -> std::io::Result<()> {
        x.put(&mut self.buf);
        self.flush(false)
    }

    /// A vector, element by element (the same bytes as `Vec<T>::put`).
    pub fn put_vec<T: Bin>(&mut self, v: &[T]) -> std::io::Result<()> {
        v.len().put(&mut self.buf);
        for x in v {
            x.put(&mut self.buf);
            self.flush(false)?;
        }
        Ok(())
    }
}

/// Like [`write_atomic`], writing in chunks with `write`.
pub fn write_atomic_with(
    path: &std::path::Path,
    write: impl FnOnce(&mut Chunked<std::io::BufWriter<std::fs::File>>) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut v = Chunked {
            buf: Vec::new(),
            f: std::io::BufWriter::new(std::fs::File::create(&tmp)?),
        };
        write(&mut v)?;
        v.flush(true)?;
        let f = v.f.into_inner().map_err(|e| e.into_error())?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path)
}
