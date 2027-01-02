// SPDX-License-Identifier: GPL-3.0-or-later
//! Ruido azul para Edilpir: cómo repartir las semillas de píxel de un mosaico de 64×64 para que
//! el error de Monte Carlo de píxeles vecinos se compense (Georgiev y Fajardo, 2016; Heitz y
//! Belcour, 2019).
//!
//! Edilpir (`crates/kernels/native/trace.zig`) saca los números de cada muestra de una sucesión de
//! Sobol revuelta a la manera de Owen, la misma en todos los píxeles, y la mueve en cada píxel
//! con un XOR que sale de una semilla de 64 bits (`Random.pixel`, hoy un hash de (x, y)). Aquí se
//! copia ese muestreo bit a bit y se busca una permutación de las 4096 semillas del mosaico que
//! minimice la energía de baja frecuencia del error, E = Σ_d eᵀ·K·e con K gaussiano (σ = 1,5 px,
//! en el toro). Como solo se cambian de sitio, el error de cada semilla no cambia: la varianza
//! por píxel es la misma y solo cambia cómo se agrupa en la pantalla. Lo que gana se ve al
//! difuminar (un quitarruido, o el ojo).

use crate::rng::Rng;

/// Lado del mosaico.
pub const LADO: usize = 64;

/// Los usos de `trace.zig` (`enum Use`), en su orden.
pub mod uso {
    pub const FILM: u32 = 0;
    pub const LENS: u32 = 1;
    pub const SUN: u32 = 2;
    pub const LAMP: u32 = 3;
    pub const SPOT: u32 = 4;
    pub const FAINT: u32 = 5;
    pub const GLASS: u32 = 6;
    pub const LOBE: u32 = 7;
    pub const WAY: u32 = 8;
    pub const SIDE: u32 = 9;
    pub const KEEP: u32 = 10;
}

// ---- el muestreo de Edilpir, bit a bit ------------------------------------------------------

/// splitmix64 (`scatter`).
pub fn scatter(key: u64) -> u64 {
    let mut z = key.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Revuelto de Owen de Laine y Karras con las constantes de Vegdahl (`Points.stir`).
fn stir(value: u32, key: u32) -> u32 {
    let mut x = value;
    x ^= x.wrapping_mul(0x3d20_adea);
    x = x.wrapping_add(key);
    x = x.wrapping_mul((key >> 16) | 1);
    x ^= x.wrapping_mul(0x0552_6c56);
    x ^= x.wrapping_mul(0x53a2_2864);
    x.reverse_bits()
}

/// `Points.init(sample).at[bounce][use]`: el punto de Sobol revuelto, igual en todos los píxeles.
pub fn punto(sample: u32, bounce: u32, uso: u32) -> [u32; 2] {
    let key = scatter(bounce as u64 * 16 + uso as u64);
    let more = scatter(key);
    let place = stir(sample.reverse_bits(), key as u32);
    // segunda coordenada de Sobol: el triángulo de Pascal en binario, por mitades
    let mut other = place;
    for (i, mask) in [
        0x5555_5555u32,
        0x3333_3333,
        0x0F0F_0F0F,
        0x00FF_00FF,
        0x0000_FFFF,
    ]
    .into_iter()
    .enumerate()
    {
        other ^= (other >> (1 << i)) & mask;
    }
    [stir(place, (key >> 32) as u32), stir(other, more as u32)]
}

/// `Random.init(x, y, ..).pixel`: la semilla de hoy, un hash de (x, y).
pub fn semilla_hash(x: u32, y: u32) -> u64 {
    let key = ((y as u64) << 46) ^ ((x as u64) << 32);
    scatter(!key)
}

/// `Random.place`: el punto movido con el XOR que sale de la semilla del píxel.
pub fn mover(semilla: u64, bounce: u32, uso: u32, p: [u32; 2]) -> [u32; 2] {
    let i = bounce as u64 * 16 + uso as u64;
    let z = semilla
        .wrapping_add(i.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .wrapping_mul(0xD6E8_FEB8_6659_FD93);
    let key = (z ^ (z >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    [p[0] ^ (key >> 32) as u32, p[1] ^ (key >> 8) as u32]
}

/// `Random.part`: en [0, 1), con 24 bits.
pub fn parte(bits: u32) -> f64 {
    (bits >> 8) as f64 / 16_777_216.0
}

// ---- integrales de prueba ------------------------------------------------------------------

/// Una función de [0, 1)² (o de [0, 1) si es de un uso de un solo número).
#[derive(Clone, Debug)]
pub enum Forma {
    /// [nx·u + ny·v < c]: un borde recto (sombras, siluetas).
    Semiplano { nx: f64, ny: f64, c: f64 },
    /// `[u < c]`, para los usos de un número (`one`, `all`).
    Umbral { c: f64 },
    /// exp(−|p − c|²/s²): una luz suave.
    Bulto { cx: f64, cy: f64, s: f64 },
    /// Un semiplano después de llevar el punto al disco (`disk` de `trace.zig`).
    Disco { nx: f64, ny: f64, c: f64 },
}

impl Forma {
    fn eval(&self, u: f64, v: f64) -> f64 {
        match *self {
            Forma::Semiplano { nx, ny, c } => f64::from(u8::from(nx * u + ny * v < c)),
            Forma::Umbral { c } => f64::from(u8::from(u < c)),
            Forma::Bulto { cx, cy, s } => {
                let (dx, dy) = (u - cx, v - cy);
                (-(dx * dx + dy * dy) / (s * s)).exp()
            }
            Forma::Disco { nx, ny, c } => {
                let (r, a) = (u.sqrt(), v * std::f64::consts::TAU);
                f64::from(u8::from(nx * r * a.cos() + ny * r * a.sin() < c))
            }
        }
    }
    fn semiplano(rng: &mut Rng) -> Forma {
        let a = unif(rng) * std::f64::consts::TAU;
        let (px, py) = (0.1 + 0.8 * unif(rng), 0.1 + 0.8 * unif(rng));
        let (nx, ny) = (a.cos(), a.sin());
        Forma::Semiplano {
            nx,
            ny,
            c: nx * px + ny * py,
        }
    }
}

/// Un producto de formas, cada una sobre un (rebote, uso).
#[derive(Clone, Debug)]
pub struct Integrando {
    pub factores: Vec<(u32, u32, Forma)>,
}

fn unif(rng: &mut Rng) -> f64 {
    (rng.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

/// Las de entrenamiento: bordes en los usos que más ruido dejan en el primer rebote (película,
/// sol, punto de la lámpara, dirección) y en la dirección del segundo, umbrales en la elección
/// de lóbulo y de lámpara, y productos de dos usos.
pub fn entrenamiento(semilla: u64) -> Vec<Integrando> {
    use uso::*;
    let mut rng = Rng::new(semilla);
    let mut out = Vec::new();
    for (b, u) in [(0, FILM), (0, SUN), (0, SPOT), (0, WAY), (1, WAY)] {
        for _ in 0..12 {
            out.push(Integrando {
                factores: vec![(b, u, Forma::semiplano(&mut rng))],
            });
        }
    }
    for u in [LOBE, LAMP] {
        for _ in 0..6 {
            let c = 0.1 + 0.8 * unif(&mut rng);
            out.push(Integrando {
                factores: vec![(0, u, Forma::Umbral { c })],
            });
        }
    }
    for (x, y) in [
        ((0, WAY), (0, SUN)),
        ((0, WAY), (0, SPOT)),
        ((0, FILM), (0, WAY)),
        ((0, WAY), (1, WAY)),
    ] {
        for _ in 0..6 {
            out.push(Integrando {
                factores: vec![
                    (x.0, x.1, Forma::semiplano(&mut rng)),
                    (y.0, y.1, Forma::semiplano(&mut rng)),
                ],
            });
        }
    }
    out
}

/// Las de comprobación, con otra semilla y formas que no se usan para optimizar: luces suaves,
/// bordes vistos en el disco y productos de tres usos.
pub fn comprobacion(semilla: u64) -> Vec<Integrando> {
    use uso::*;
    let mut rng = Rng::new(scatter(semilla));
    let mut out = entrenamiento(semilla);
    for (b, u) in [
        (0, FILM),
        (0, SUN),
        (0, SPOT),
        (0, WAY),
        (1, WAY),
        (1, SPOT),
    ] {
        for _ in 0..6 {
            let (cx, cy) = (unif(&mut rng), unif(&mut rng));
            let s = 0.1 + 0.3 * unif(&mut rng);
            out.push(Integrando {
                factores: vec![(b, u, Forma::Bulto { cx, cy, s })],
            });
        }
    }
    for (b, u) in [(0, SUN), (0, WAY), (0, LENS)] {
        for _ in 0..6 {
            let a = unif(&mut rng) * std::f64::consts::TAU;
            let c = 0.8 * unif(&mut rng) - 0.4;
            out.push(Integrando {
                factores: vec![(
                    b,
                    u,
                    Forma::Disco {
                        nx: a.cos(),
                        ny: a.sin(),
                        c,
                    },
                )],
            });
        }
    }
    for _ in 0..8 {
        out.push(Integrando {
            factores: vec![
                (0, FILM, Forma::semiplano(&mut rng)),
                (0, WAY, Forma::semiplano(&mut rng)),
                (0, SPOT, Forma::semiplano(&mut rng)),
            ],
        });
    }
    out
}

/// Cuántas muestras por píxel se miran al optimizar.
pub const MUESTRAS_ENTRENAMIENTO: [usize; 5] = [1, 2, 4, 8, 16];
/// Y al comprobar.
pub const MUESTRAS_COMPROBACION: [usize; 8] = [1, 2, 3, 4, 8, 16, 32, 64];

/// Error de cada semilla en cada integral y cada número de muestras: fila k = semilla k,
/// columna = integral·|muestras| + índice de muestras. Centrado (se resta la media de todas las
/// semillas: una constante no cambia con la permutación).
pub fn errores(
    semillas: &[u64],
    ints: &[Integrando],
    muestras: &[usize],
    hilos: usize,
) -> Vec<Vec<f64>> {
    let nmax = *muestras.iter().max().unwrap_or(&1);
    let rebotes = ints
        .iter()
        .flat_map(|i| i.factores.iter().map(|f| f.0))
        .max()
        .unwrap_or(0) as usize
        + 1;
    // puntos de la sucesión, iguales para todos los píxeles
    let pts: Vec<Vec<[[u32; 2]; 11]>> = (0..nmax)
        .map(|s| {
            (0..rebotes)
                .map(|b| std::array::from_fn(|u| punto(s as u32, b as u32, u as u32)))
                .collect()
        })
        .collect();
    let mut filas = crate::mine::parallel(semillas.len(), hilos, |k| {
        let sem = semillas[k];
        let mut fila = Vec::with_capacity(ints.len() * muestras.len());
        for int in ints {
            let mut suma = 0.0;
            let mut m = 0;
            for (s, pt) in pts.iter().enumerate() {
                let mut f = 1.0;
                for (b, u, forma) in &int.factores {
                    let q = mover(sem, *b, *u, pt[*b as usize][*u as usize]);
                    f *= forma.eval(parte(q[0]), parte(q[1]));
                }
                suma += f;
                while m < muestras.len() && muestras[m] == s + 1 {
                    fila.push(suma / (s + 1) as f64);
                    m += 1;
                }
            }
        }
        fila
    });
    let d = ints.len() * muestras.len();
    for c in 0..d {
        let media = filas.iter().map(|f| f[c]).sum::<f64>() / filas.len() as f64;
        for f in &mut filas {
            f[c] -= media;
        }
    }
    filas
}

// ---- la búsqueda ---------------------------------------------------------------------------

/// Radio y anchura del núcleo de la energía.
const RADIO: i32 = 4;
const SIGMA: f64 = 1.5;

/// Reparto de semillas sobre el mosaico con su energía E = Σ_d eᵀ·K·e. Mantiene C = K·e para
/// saber en O(d) cuánto cambia E al intercambiar dos píxeles:
///   ΔE = Σ_d 2·δ_d·(C_d(i) − C_d(j)) + 2·δ_d²·(K(0) − K(i − j)),  δ = e(j) − e(i).
pub struct Reparto {
    pub lado: usize,
    d: usize,
    /// error normalizado de cada semilla (semilla × d)
    e: Vec<f32>,
    /// píxel → semilla
    pub perm: Vec<u32>,
    /// C = K·e (píxel × d)
    c: Vec<f32>,
    kern: Vec<f32>,
}

fn nucleo() -> Vec<f32> {
    let w = (2 * RADIO + 1) as usize;
    let mut k = vec![0f32; w * w];
    for dy in -RADIO..=RADIO {
        for dx in -RADIO..=RADIO {
            let r2 = (dx * dx + dy * dy) as f64;
            k[(dy + RADIO) as usize * w + (dx + RADIO) as usize] =
                (-r2 / (2.0 * SIGMA * SIGMA)).exp() as f32;
        }
    }
    k
}

impl Reparto {
    /// `filas`: error de cada semilla (de [`errores`]); cada columna se divide por su valor
    /// cuadrático medio para que todas pesen igual.
    pub fn new(lado: usize, filas: &[Vec<f64>]) -> Reparto {
        assert_eq!(filas.len(), lado * lado);
        let d = filas[0].len();
        let mut e = vec![0f32; filas.len() * d];
        for c in 0..d {
            let rms = (filas.iter().map(|f| f[c] * f[c]).sum::<f64>() / filas.len() as f64).sqrt();
            let esc = if rms > 1e-12 { 1.0 / rms } else { 0.0 };
            for (k, f) in filas.iter().enumerate() {
                e[k * d + c] = (f[c] * esc) as f32;
            }
        }
        let mut r = Reparto {
            lado,
            d,
            e,
            perm: (0..(lado * lado) as u32).collect(),
            c: Vec::new(),
            kern: nucleo(),
        };
        r.rehacer();
        r
    }

    fn envolver(&self, p: usize, dx: i32, dy: i32) -> usize {
        let l = self.lado as i32;
        let (x, y) = ((p % self.lado) as i32, (p / self.lado) as i32);
        ((y + dy).rem_euclid(l) * l + (x + dx).rem_euclid(l)) as usize
    }

    /// K entre dos píxeles del toro.
    fn k(&self, i: usize, j: usize) -> f32 {
        let l = self.lado as i32;
        let w = |a: i32| {
            let a = a.rem_euclid(l);
            if a > l / 2 { a - l } else { a }
        };
        let dx = w((j % self.lado) as i32 - (i % self.lado) as i32);
        let dy = w((j / self.lado) as i32 - (i / self.lado) as i32);
        if dx.abs() > RADIO || dy.abs() > RADIO {
            0.0
        } else {
            self.kern[(dy + RADIO) as usize * (2 * RADIO + 1) as usize + (dx + RADIO) as usize]
        }
    }

    /// Recalcula C = K·e desde cero (corrige lo que se acumula de redondeo).
    pub fn rehacer(&mut self) {
        let (n, d) = (self.lado * self.lado, self.d);
        let mut c = vec![0f32; n * d];
        for p in 0..n {
            let fila = &mut c[p * d..(p + 1) * d];
            for dy in -RADIO..=RADIO {
                for dx in -RADIO..=RADIO {
                    let w = self.kern
                        [(dy + RADIO) as usize * (2 * RADIO + 1) as usize + (dx + RADIO) as usize];
                    let q = self.envolver(p, dx, dy);
                    let s = self.perm[q] as usize;
                    for (x, &ev) in fila.iter_mut().zip(&self.e[s * d..(s + 1) * d]) {
                        *x += w * ev;
                    }
                }
            }
        }
        self.c = c;
    }

    /// E = Σ_p e(p)·C(p).
    pub fn energia(&self) -> f64 {
        let d = self.d;
        (0..self.lado * self.lado)
            .map(|p| {
                let s = self.perm[p] as usize;
                self.e[s * d..(s + 1) * d]
                    .iter()
                    .zip(&self.c[p * d..(p + 1) * d])
                    .map(|(&a, &b)| a as f64 * b as f64)
                    .sum::<f64>()
            })
            .sum()
    }

    /// Cuánto cambiaría E al intercambiar las semillas de los píxeles i y j.
    pub fn delta(&self, i: usize, j: usize) -> f64 {
        let d = self.d;
        let (a, b) = (self.perm[i] as usize, self.perm[j] as usize);
        let (ea, eb) = (&self.e[a * d..(a + 1) * d], &self.e[b * d..(b + 1) * d]);
        let (ci, cj) = (&self.c[i * d..(i + 1) * d], &self.c[j * d..(j + 1) * d]);
        let q = self.kern[(RADIO * (2 * RADIO + 1) + RADIO) as usize] - self.k(i, j);
        let (mut lin, mut cuad) = (0f32, 0f32);
        for t in 0..d {
            let dl = eb[t] - ea[t];
            lin += dl * (ci[t] - cj[t]);
            cuad += dl * dl;
        }
        2.0 * lin as f64 + 2.0 * (cuad * q) as f64
    }

    /// Intercambia las semillas de i y j y pone C al día.
    pub fn cambiar(&mut self, i: usize, j: usize) {
        let d = self.d;
        let (a, b) = (self.perm[i] as usize, self.perm[j] as usize);
        let dl: Vec<f32> = (0..d)
            .map(|t| self.e[b * d + t] - self.e[a * d + t])
            .collect();
        for dy in -RADIO..=RADIO {
            for dx in -RADIO..=RADIO {
                let w = self.kern
                    [(dy + RADIO) as usize * (2 * RADIO + 1) as usize + (dx + RADIO) as usize];
                let p = self.envolver(i, dx, dy);
                for (x, &v) in self.c[p * d..(p + 1) * d].iter_mut().zip(&dl) {
                    *x += w * v;
                }
                let p = self.envolver(j, dx, dy);
                for (x, &v) in self.c[p * d..(p + 1) * d].iter_mut().zip(&dl) {
                    *x -= w * v;
                }
            }
        }
        self.perm.swap(i, j);
    }

    /// Recocido simulado: `pasadas` vueltas de un intercambio propuesto por píxel, con la
    /// temperatura bajando a 0 en el primer 80 % y el resto solo con mejoras. Devuelve cuántos
    /// intercambios se aceptaron.
    pub fn optimizar(
        &mut self,
        pasadas: usize,
        semilla: u64,
        mut avance: impl FnMut(usize, f64),
    ) -> usize {
        let n = self.lado * self.lado;
        let mut rng = Rng::new(semilla);
        // escala de ΔE al empezar, para la temperatura
        let muestra: Vec<f64> = (0..2000)
            .map(|_| {
                let (i, j) = (rng.below(n as u64) as usize, rng.below(n as u64) as usize);
                if i == j { 0.0 } else { self.delta(i, j).abs() }
            })
            .collect();
        let t0 = 0.02 * muestra.iter().sum::<f64>() / muestra.len() as f64;
        let mut aceptados = 0;
        for pasada in 0..pasadas {
            let f = pasada as f64 / (0.8 * pasadas as f64);
            let t = if f < 1.0 {
                t0 * (1.0 - f) * (1.0 - f)
            } else {
                0.0
            };
            for i in 0..n {
                let j = rng.below(n as u64) as usize;
                if j == i {
                    continue;
                }
                let dl = self.delta(i, j);
                if dl < 0.0 || (t > 0.0 && unif(&mut rng) < (-dl / t).exp()) {
                    self.cambiar(i, j);
                    aceptados += 1;
                }
            }
            if pasada % 25 == 24 {
                self.rehacer();
            }
            avance(pasada, t);
        }
        self.rehacer();
        aceptados
    }
}

// ---- comprobación --------------------------------------------------------------------------

/// Valor cuadrático medio del error en el mosaico, antes y después de difuminarlo con una
/// gaussiana de anchura `sigma` (normalizada, en el toro). Lo segundo es lo que queda después de
/// un quitarruido sencillo.
pub fn rms_difuminado(lado: usize, img: &[f64], sigma: f64) -> (f64, f64) {
    let rms = (img.iter().map(|x| x * x).sum::<f64>() / img.len() as f64).sqrt();
    let r = (3.0 * sigma).ceil() as i32;
    let mut w = Vec::new();
    for dy in -r..=r {
        for dx in -r..=r {
            w.push((
                dx,
                dy,
                (-((dx * dx + dy * dy) as f64) / (2.0 * sigma * sigma)).exp(),
            ));
        }
    }
    let total: f64 = w.iter().map(|x| x.2).sum();
    let l = lado as i32;
    let mut s2 = 0.0;
    for y in 0..l {
        for x in 0..l {
            let v: f64 = w
                .iter()
                .map(|&(dx, dy, k)| {
                    k * img[((y + dy).rem_euclid(l) * l + (x + dx).rem_euclid(l)) as usize]
                })
                .sum::<f64>()
                / total;
            s2 += v * v;
        }
    }
    (rms, (s2 / img.len() as f64).sqrt())
}

/// Para cada número de muestras: (rms, rms tras σ = 1, rms tras σ = 2), como media cuadrática
/// de todas las integrales, con las semillas puestas según `perm`.
pub fn informe(lado: usize, filas: &[Vec<f64>], perm: &[u32], nmuestras: usize) -> Vec<[f64; 3]> {
    let nint = filas[0].len() / nmuestras;
    (0..nmuestras)
        .map(|m| {
            let mut acc = [0.0; 3];
            for i in 0..nint {
                let col = i * nmuestras + m;
                let img: Vec<f64> = perm.iter().map(|&s| filas[s as usize][col]).collect();
                let (r, b1) = rms_difuminado(lado, &img, 1.0);
                let (_, b2) = rms_difuminado(lado, &img, 2.0);
                acc[0] += r * r;
                acc[1] += b1 * b1;
                acc[2] += b2 * b2;
            }
            acc.map(|x| (x / nint as f64).sqrt())
        })
        .collect()
}

/// Las semillas de hoy del mosaico (el hash de (x, y) para x, y < lado), en orden de píxel.
pub fn semillas_de_hoy(lado: usize) -> Vec<u64> {
    (0..lado * lado)
        .map(|p| semilla_hash((p % lado) as u32, (p / lado) as u32))
        .collect()
}

/// La tabla para Edilpir, en Zig.
pub fn tabla_zig(lado: usize, semillas: &[u64], perm: &[u32], cabecera: &str) -> String {
    let mut s = String::new();
    s.push_str(cabecera);
    s.push_str(&format!(
        "pub const lado = {lado};\npub const claves = [{}]u64{{\n",
        lado * lado
    ));
    for fila in perm.chunks(4) {
        s.push_str("   ");
        for &k in fila {
            s.push_str(&format!(" 0x{:016x},", semillas[k as usize]));
        }
        s.push('\n');
    }
    s.push_str("};\n");
    s
}
