// SPDX-License-Identifier: GPL-3.0-or-later
//! Generador pseudoaleatorio propio (xorshift64*), sin dependencias.
//!
//! Determinista a partir de una semilla: misma semilla, misma secuencia.
//! No es criptográfico; sirve para pruebas y para elegir la base de las huellas.

pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng((seed ^ 0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Entero uniforme en `0..n` (sesgo despreciable para `n` mucho menor que 2⁶⁴).
    pub fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }

    /// Entero uniforme en `lo..=hi`.
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.below((hi - lo + 1) as u64) as i64
    }
}

impl crate::checkpoint::Bin for Rng {
    fn put(&self, w: &mut Vec<u8>) {
        self.0.put(w);
    }
    fn get(r: &mut crate::checkpoint::Lector) -> Option<Self> {
        Some(Rng(u64::get(r)?))
    }
}
