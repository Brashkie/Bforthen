// SPDX-License-Identifier: GPL-3.0-or-later
//! Fracciones continuas de cuatro en cuatro (`zk_cf_f64_x4`, base y AVX2): mismo resultado, bit
//! a bit, que una a una (`zk_cf_f64`), también con polinomios de grados distintos en cada carril,
//! fracciones que divergen y grupos de menos de cuatro.

use bforthen::zk::{self, Fast};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % (hi - lo + 1) as u64) as i64
    }
}

fn bits(f: Fast) -> (u8, u64, u64) {
    match f {
        Fast::Converged(v, e) => (0, v.to_bits(), e.to_bits()),
        Fast::Diverged => (1, 0, 0),
        Fast::Slow(v, e) => (2, v.to_bits(), e.to_bits()),
    }
}

#[test]
fn cuatro_a_la_vez_igual_que_una_a_una() {
    let mut rng = Rng(0x05ee_dcf4);
    let cfs: Vec<(Vec<i64>, Vec<i64>)> = (0..1203)
        .map(|_| {
            let da = rng.range(1, 4) as usize;
            let db = rng.range(1, 5) as usize;
            let a = (0..da).map(|_| rng.range(-7, 7)).collect();
            let b = (0..db).map(|_| rng.range(-7, 7)).collect();
            (a, b)
        })
        .collect();
    let uno: Vec<_> = cfs.iter().map(|(a, b)| bits(zk::cf_f64(a, b))).collect();
    let mut tipos = [0usize; 3];
    for &(t, _, _) in &uno {
        tipos[t as usize] += 1;
    }
    // la muestra tiene de los tres casos
    assert!(tipos.iter().all(|&n| n > 0), "{tipos:?}");
    for avx2 in [false, true] {
        zk::usar_avx2(avx2);
        // 1203 = 300·4 + 3: el último grupo tiene tres
        let cuatro: Vec<_> = cfs
            .chunks(4)
            .flat_map(|c| {
                let p: Vec<(&[i64], &[i64])> = c.iter().map(|(a, b)| (&a[..], &b[..])).collect();
                zk::cf_f64_x4(&p)
            })
            .map(bits)
            .collect();
        assert_eq!(uno, cuatro, "avx2 = {avx2}");
    }
    zk::usar_avx2(true);
}
