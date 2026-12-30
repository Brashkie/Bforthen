// SPDX-License-Identifier: GPL-3.0-or-later
//! Enlace con los kernels Zig (`kernels/zig/zk.zig`, prefijo `zk_`).
//!
//! Zig evalúa fracciones continuas polinómicas con aceleración de convergencia, en `f64`
//! (búsqueda) y en `f128` (confirmación, ~34 cifras), y calcula las constantes de
//! referencia en `f128`. La frontera solo usa enteros, `f64` y búferes de texto.

use std::ffi::{CStr, c_char, c_int};

unsafe extern "C" {
    fn zk_const_count() -> c_int;
    fn zk_const_name(id: c_int) -> *const c_char;
    fn zk_const_f64(id: c_int) -> f64;
    fn zk_cf_f64(
        a: *const i64,
        na: usize,
        b: *const i64,
        nb: usize,
        out: *mut f64,
        rel_err: *mut f64,
    ) -> c_int;
    fn zk_cf_f64_x4(
        a: *const i64,
        na: *const usize,
        b: *const i64,
        nb: *const usize,
        out: *mut f64,
        rel_err: *mut f64,
        st: *mut c_int,
    );
}

// Misma firma, compilada para x86-64-v3 (AVX2) en `libzk_v3` (kernels/zig/zk_v3.zig).
#[cfg(target_arch = "x86_64")]
unsafe extern "C" {
    fn zk_cf_f64_x4_v3(
        a: *const i64,
        na: *const usize,
        b: *const i64,
        nb: *const usize,
        out: *mut f64,
        rel_err: *mut f64,
        st: *mut c_int,
    );
}

unsafe extern "C" {
    #[allow(clippy::too_many_arguments)]
    fn zk_cf_f128_check(
        a: *const i64,
        na: usize,
        b: *const i64,
        nb: usize,
        const_id: c_int,
        p: i64,
        q: i64,
        r: i64,
        s: i64,
        digits: *mut f64,
        conv: *mut f64,
        buf: *mut c_char,
        cap: usize,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn zk_factor_ops(
        xp: u32,
        xn: u32,
        yp: u32,
        yn: u32,
        lambda: i32,
        slot: u32,
        r: u32,
        sign: *mut i32,
        rp: *mut u32,
        rn: *mut u32,
    ) -> c_int;
    fn zk_factor_ops_gf2(x: u32, y: u32, slot: u32, r: u32, same: *mut i32, sum: *mut u32)
    -> c_int;
    fn zk_transpose(x: u32, n: u32, out: *mut u32) -> c_int;
    fn zk_gp_arena_len() -> usize;
    fn zk_gp_values(tree: *const u8, len: usize, arena: *mut GpVal, out: *mut GpVal) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn zk_flip_walk(
        n: u32,
        m: u32,
        p: u32,
        target: u32,
        seed: u64,
        max_flips: u64,
        plateau: u64,
        start: *const i8,
        start_rank: u32,
        stop: *mut u32,
        out: *mut i8,
        out_flips: *mut u64,
        out_restarts: *mut u64,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn zk_flip_walk_sym(
        n: u32,
        part: *const u8,
        target: u32,
        seed: u64,
        max_flips: u64,
        plateau: u64,
        plus_every: u64,
        stop: *mut u32,
        out: *mut i8,
        out_flips: *mut u64,
        out_restarts: *mut u64,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn zk_flip_wander(
        n: u32,
        m: u32,
        p: u32,
        seed: u64,
        want: u64,
        start: *const i8,
        start_rank: u32,
        out: *mut i8,
        out_flips: *mut u64,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn zk_flip_wander_gf3(
        n: u32,
        m: u32,
        p: u32,
        seed: u64,
        want: u64,
        start: *const i8,
        start_rank: u32,
        out: *mut i8,
        out_flips: *mut u64,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn zk_flip_walk_gf2(
        n: u32,
        m: u32,
        p: u32,
        target: u32,
        seed: u64,
        max_flips: u64,
        plateau: u64,
        start: *const i8,
        start_rank: u32,
        stop: *mut u32,
        out: *mut i8,
        out_flips: *mut u64,
        out_restarts: *mut u64,
    ) -> c_int;
    #[allow(clippy::too_many_arguments)]
    fn zk_flip_walk_gf3(
        n: u32,
        m: u32,
        p: u32,
        target: u32,
        seed: u64,
        max_flips: u64,
        plateau: u64,
        start: *const i8,
        start_rank: u32,
        stop: *mut u32,
        out: *mut i8,
        out_flips: *mut u64,
        out_restarts: *mut u64,
    ) -> c_int;
}

/// Constantes de referencia del kernel: (id, nombre, valor en f64).
pub fn constants() -> Vec<(i32, String, f64)> {
    // SAFETY: funciones puras; los nombres son literales estáticos terminados en '\0'.
    unsafe {
        (0..zk_const_count())
            .map(|id| {
                let name = CStr::from_ptr(zk_const_name(id))
                    .to_string_lossy()
                    .into_owned();
                (id, name, zk_const_f64(id))
            })
            .collect()
    }
}

/// Resultado de la evaluación rápida en f64.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fast {
    /// Valor acelerado y error relativo estimado (≤ 10⁻¹⁰).
    Converged(f64, f64),
    /// Algún convergente no es finito (denominador nulo, desbordamiento).
    Diverged,
    /// No converge lo bastante con la profundidad de búsqueda.
    Slow(f64, f64),
}

fn nonempty(c: &[i64]) -> bool {
    !c.is_empty() && c.len() <= 16
}

/// Evalúa la fracción en f64. `a` y `b`: coeficientes en orden ascendente.
pub fn cf_f64(a: &[i64], b: &[i64]) -> Fast {
    assert!(nonempty(a) && nonempty(b));
    let (mut v, mut e) = (0.0, 0.0);
    // SAFETY: punteros válidos durante la llamada, con sus longitudes; la función no los guarda.
    let st = unsafe { zk_cf_f64(a.as_ptr(), a.len(), b.as_ptr(), b.len(), &mut v, &mut e) };
    match st {
        0 => Fast::Converged(v, e),
        1 => Fast::Diverged,
        _ => Fast::Slow(v, e),
    }
}

type Cf4 = unsafe extern "C" fn(
    *const i64,
    *const usize,
    *const i64,
    *const usize,
    *mut f64,
    *mut f64,
    *mut c_int,
);
const CF4_BASE: Cf4 = zk_cf_f64_x4;
#[cfg(target_arch = "x86_64")]
const CF4_V3: Cf4 = zk_cf_f64_x4_v3;
#[cfg(not(target_arch = "x86_64"))]
const CF4_V3: Cf4 = zk_cf_f64_x4;

/// 0: sin decidir, 1: versión base, 2: AVX2 (x86-64-v3).
static MODO_CF4: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Elige (o no) la versión AVX2 de [`cf_f64_x4`]. Solo se activa si la CPU tiene todo lo que pide
/// x86-64-v3; desactivarla sirve para medir. `BF_SIN_AVX2` la desactiva por defecto.
pub fn usar_avx2(on: bool) {
    #[cfg(target_arch = "x86_64")]
    let on = on && cpu_v3();
    #[cfg(not(target_arch = "x86_64"))]
    let on = false;
    MODO_CF4.store(if on { 2 } else { 1 }, std::sync::atomic::Ordering::Relaxed);
}

/// ¿Tiene la CPU todo lo que el compilador puede usar con `-mcpu=x86_64_v3`?
#[cfg(target_arch = "x86_64")]
fn cpu_v3() -> bool {
    use std::arch::is_x86_feature_detected as hay;
    hay!("avx")
        && hay!("avx2")
        && hay!("bmi1")
        && hay!("bmi2")
        && hay!("fma")
        && hay!("lzcnt")
        && hay!("movbe")
        && hay!("f16c")
}

fn usa_avx2() -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    if MODO_CF4.load(Relaxed) == 0 {
        usar_avx2(std::env::var_os("BF_SIN_AVX2").is_none());
    }
    MODO_CF4.load(Relaxed) == 2
}

/// Evalúa hasta 4 fracciones a la vez (kernel `zk_cf_f64_x4`): mismo resultado, bit a bit, que
/// llamar a [`cf_f64`] con cada una, pero las cuatro recurrencias avanzan en paralelo.
pub fn cf_f64_x4(cfs: &[(&[i64], &[i64])]) -> Vec<Fast> {
    assert!(!cfs.is_empty() && cfs.len() <= 4);
    let (mut a, mut b) = ([0i64; 64], [0i64; 64]);
    let (mut na, mut nb) = ([0usize; 4], [0usize; 4]);
    for j in 0..4 {
        // carriles sobrantes: copia del primero (se descartan)
        let (x, y) = cfs[j.min(cfs.len() - 1)];
        assert!(nonempty(x) && nonempty(y));
        a[16 * j..16 * j + x.len()].copy_from_slice(x);
        b[16 * j..16 * j + y.len()].copy_from_slice(y);
        na[j] = x.len();
        nb[j] = y.len();
    }
    let (mut v, mut e, mut st) = ([0.0f64; 4], [0.0f64; 4], [0 as c_int; 4]);
    let f = if usa_avx2() { CF4_V3 } else { CF4_BASE };
    // SAFETY: cuatro bloques de 16 coeficientes y salidas de 4, válidos durante la llamada; la
    // versión AVX2 solo se elige si la CPU la admite.
    unsafe {
        f(
            a.as_ptr(),
            na.as_ptr(),
            b.as_ptr(),
            nb.as_ptr(),
            v.as_mut_ptr(),
            e.as_mut_ptr(),
            st.as_mut_ptr(),
        )
    };
    (0..cfs.len())
        .map(|j| match st[j] {
            0 => Fast::Converged(v[j], e[j]),
            1 => Fast::Diverged,
            _ => Fast::Slow(v[j], e[j]),
        })
        .collect()
}

/// Confirmación en f128 de `fracción = (p + q·c) / (r + s·c)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Check128 {
    /// Cifras de coincidencia con la constante transformada.
    pub digits: f64,
    /// Cifras de convergencia de la propia fracción (estimación del error de aceleración).
    pub convergence: f64,
    /// Valor de la fracción en f128, 34 cifras.
    pub value: String,
}

pub fn cf_f128_check(a: &[i64], b: &[i64], const_id: i32, m: [i64; 4]) -> Option<Check128> {
    assert!(nonempty(a) && nonempty(b));
    let (mut d, mut c) = (0.0, 0.0);
    let mut buf = [0u8; 80];
    // SAFETY: punteros válidos durante la llamada; `buf` tiene `buf.len()` bytes y Zig
    // escribe como mucho `cap − 1` más el '\0'.
    let st = unsafe {
        zk_cf_f128_check(
            a.as_ptr(),
            a.len(),
            b.as_ptr(),
            b.len(),
            const_id,
            m[0],
            m[1],
            m[2],
            m[3],
            &mut d,
            &mut c,
            buf.as_mut_ptr().cast(),
            buf.len(),
        )
    };
    if st != 0 {
        return None;
    }
    let end = buf.iter().position(|&x| x == 0).unwrap_or(buf.len());
    Some(Check128 {
        digits: d,
        convergence: c,
        value: String::from_utf8_lossy(&buf[..end]).into_owned(),
    })
}

/// Un paseo por el grafo de flips en el kernel Zig (`kernels/zig/flips.zig`).
pub struct FlipWalk {
    /// Coeficientes del mejor esquema, término a término (u, v, w).
    pub coefs: Vec<i8>,
    pub rank: usize,
    pub flips: u64,
    pub restarts: u64,
}

/// Cuerpo de los coeficientes de un paseo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cuerpo {
    /// Enteros con coeficientes en {−1, 0, 1}: el resultado es un algoritmo de verdad.
    Z,
    /// Módulo 2 (coeficientes 0/1): hay que levantarlo.
    Gf2,
    /// Módulo 3 (coeficientes −1, 0, 1 leídos mod 3): hay que levantarlo.
    Gf3,
}

/// Paseo desde el algoritmo trivial n×m por m×p (o desde `start`, coeficientes término a término)
/// hasta `target` productos, `max_flips` o hasta
/// que `stop` sea ≠ 0 (compartido entre hilos; el kernel lo pone a 1 al llegar al objetivo).
/// Con `gf2`, la búsqueda es **módulo 2** (coeficientes 0/1, el esquema multiplica bien mod 2).
/// `None` si las dimensiones no caben en el kernel (factores ≤ 32 entradas, ≤ 128 términos).
#[allow(clippy::too_many_arguments)]
pub fn flip_walk(
    n: usize,
    m: usize,
    p: usize,
    target: usize,
    seed: u64,
    max_flips: u64,
    plateau: u64,
    start: Option<&[i8]>,
    stop: &std::sync::atomic::AtomicU32,
    gf2: bool,
) -> Option<FlipWalk> {
    let cuerpo = if gf2 { Cuerpo::Gf2 } else { Cuerpo::Z };
    flip_walk_en(
        n, m, p, target, seed, max_flips, plateau, start, stop, cuerpo,
    )
}

/// Como [`flip_walk`], en el cuerpo `cuerpo`.
#[allow(clippy::too_many_arguments)]
pub fn flip_walk_en(
    n: usize,
    m: usize,
    p: usize,
    target: usize,
    seed: u64,
    max_flips: u64,
    plateau: u64,
    start: Option<&[i8]>,
    stop: &std::sync::atomic::AtomicU32,
    cuerpo: Cuerpo,
) -> Option<FlipWalk> {
    let width = n * m + m * p + n * p;
    // sitio para el mayor esquema que puede escribir: el trivial o el de partida
    let terms = (n * m * p).max(start.map_or(0, |s| s.len() / width.max(1)));
    let mut coefs = vec![0i8; terms * width];
    let (mut flips, mut restarts) = (0u64, 0u64);
    let [n32, m32, p32, t32] = [n, m, p, target].map(|x| u32::try_from(x).unwrap_or(u32::MAX));
    // SAFETY: `coefs` tiene sitio para el esquema trivial (n·m·p términos), el mayor que el
    // kernel puede escribir; `stop` es un AtomicU32 vivo durante la llamada y el kernel solo
    // accede a él con operaciones atómicas.
    let walk = match cuerpo {
        Cuerpo::Z => zk_flip_walk,
        Cuerpo::Gf2 => zk_flip_walk_gf2,
        Cuerpo::Gf3 => zk_flip_walk_gf3,
    };
    let rank = unsafe {
        walk(
            n32,
            m32,
            p32,
            t32,
            seed,
            max_flips,
            plateau,
            start.map_or(std::ptr::null(), <[i8]>::as_ptr),
            start.map_or(0, |s| (s.len() / width) as u32),
            stop.as_ptr(),
            coefs.as_mut_ptr(),
            &mut flips,
            &mut restarts,
        )
    };
    let rank = usize::try_from(rank).ok()?;
    coefs.truncate(rank * width);
    Some(FlipWalk {
        coefs,
        rank,
        flips,
        restarts,
    })
}

/// Paseo por el grafo de flips **simétrico** (Z₃, Moosbauer y Poole) para n×n por n×n, módulo 2,
/// desde la partición `part` de la diagonal (grupo de cada índice, n valores). Devuelve el
/// esquema expandido (mismo formato que [`flip_walk`]) o `None` si n no cabe (n² ≤ 32).
#[allow(clippy::too_many_arguments)]
pub fn flip_walk_sym(
    n: usize,
    part: &[u8],
    target: usize,
    seed: u64,
    max_flips: u64,
    plateau: u64,
    plus_every: u64,
    stop: &std::sync::atomic::AtomicU32,
) -> Option<FlipWalk> {
    if part.len() != n {
        return None;
    }
    let width = 3 * n * n;
    // el kernel guarda hasta 128 órbitas y 64 términos fijos
    let mut coefs = vec![0i8; (3 * 128 + 64) * width];
    let (mut flips, mut restarts) = (0u64, 0u64);
    let [n32, t32] = [n, target].map(|x| u32::try_from(x).unwrap_or(u32::MAX));
    // SAFETY: `part` tiene n valores; `coefs` tiene sitio para el mayor esquema que el kernel
    // puede escribir (128 órbitas de 3 términos y 64 fijos); `stop` vive durante la llamada y
    // el kernel solo lo usa con operaciones atómicas.
    let rank = unsafe {
        zk_flip_walk_sym(
            n32,
            part.as_ptr(),
            t32,
            seed,
            max_flips,
            plateau,
            plus_every,
            stop.as_ptr(),
            coefs.as_mut_ptr(),
            &mut flips,
            &mut restarts,
        )
    };
    let rank = usize::try_from(rank).ok()?;
    coefs.truncate(rank * width);
    Some(FlipWalk {
        coefs,
        rank,
        flips,
        restarts,
    })
}

/// Valor del evaluador de `kernels/zig/gpeval.zig`: n/d, con d = 0 desbordamiento y d = −1
/// indefinido.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpVal {
    pub n: i128,
    pub d: i128,
}

/// Valores de memoria de trabajo que necesita [`gp_values`].
pub fn gp_arena_len() -> usize {
    // SAFETY: función pura sin argumentos
    unsafe { zk_gp_arena_len() }
}

/// Valores de un árbol (códigos de `gp::G`) en n = 0…23. `false` si está mal formado.
pub fn gp_values(tree: &[u8], arena: &mut [GpVal], out: &mut [GpVal; 24]) -> bool {
    assert!(arena.len() >= gp_arena_len());
    // SAFETY: `tree` se lee en sus `len` bytes; `arena` tiene al menos `zk_gp_arena_len()`
    // valores y `out` 24, los únicos que escribe el kernel.
    unsafe {
        zk_gp_values(
            tree.as_ptr(),
            tree.len(),
            arena.as_mut_ptr(),
            out.as_mut_ptr(),
        ) == 0
    }
}

/// Carril y número de términos de la columna de prueba del kernel SIMD, sacados de la
/// entrada: cada caso cae en un carril (y un bloque) distinto, de forma reproducible.
fn lane_of(h: u64) -> (u32, u32) {
    let h = h.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let slot = (h >> 40) as u32 % 128;
    let r = slot + 1 + (h >> 20) as u32 % (128 - slot);
    (slot, r)
}

/// Operaciones de factores del kernel de flips: (σ con X = σ·Y o 0, X + λ·Y si queda en
/// {−1, 0, 1}). Factores como (máscara +1, máscara −1). σ sale de la búsqueda SIMD de parejas
/// de la búsqueda real (2 si el kernel marca un carril que no toca). `None` si la entrada no
/// es válida.
pub fn factor_ops(x: (u32, u32), y: (u32, u32), lambda: i32) -> Option<(i32, Option<(u32, u32)>)> {
    let (mut s, mut p, mut n) = (0i32, 0u32, 0u32);
    let h = ((x.0 as u64) << 32 | x.1 as u64) ^ ((y.0 as u64) << 32 | y.1 as u64).rotate_left(17);
    let (slot, r) = lane_of(h ^ lambda as u64);
    // SAFETY: función pura; solo escribe en las tres variables locales
    let ret = unsafe { zk_factor_ops(x.0, x.1, y.0, y.1, lambda, slot, r, &mut s, &mut p, &mut n) };
    match ret {
        1 => Some((s, Some((p, n)))),
        0 => Some((s, None)),
        _ => None,
    }
}

/// Lo mismo módulo 2: (1 si X = Y según el carril SIMD, 0 si no; X + Y = X xor Y).
pub fn factor_ops_gf2(x: u32, y: u32) -> (i32, u32) {
    let (mut s, mut sum) = (0i32, 0u32);
    let (slot, r) = lane_of((x as u64) << 32 | y as u64);
    // SAFETY: función pura; slot < r ≤ 128 por construcción
    let ret = unsafe { zk_factor_ops_gf2(x, y, slot, r, &mut s, &mut sum) };
    debug_assert_eq!(ret, 1);
    (s, sum)
}

/// La traspuesta de la búsqueda simétrica (matriz n×n por filas en una máscara), o `None` si n
/// no está en 1..5.
pub fn transpose(x: u32, n: u32) -> Option<u32> {
    let mut out = 0u32;
    // SAFETY: función pura; `out` vive durante la llamada
    (unsafe { zk_transpose(x, n, &mut out) } == 0).then_some(out)
}

/// Paseo **aleatorio** de `want` flips sobre los enteros desde `start` (coeficientes término a
/// término, en {−1, 0, 1}), sin objetivo: devuelve el esquema donde termina, con los mismos
/// productos o menos. `None` si las dimensiones no caben o `start` no es válido.
pub fn flip_wander(
    n: usize,
    m: usize,
    p: usize,
    seed: u64,
    want: u64,
    start: &[i8],
) -> Option<FlipWalk> {
    flip_wander_en(n, m, p, seed, want, start, Cuerpo::Z)
}

/// Como [`flip_wander`], en el cuerpo `cuerpo` (enteros o módulo 3).
pub fn flip_wander_en(
    n: usize,
    m: usize,
    p: usize,
    seed: u64,
    want: u64,
    start: &[i8],
    cuerpo: Cuerpo,
) -> Option<FlipWalk> {
    let wander = match cuerpo {
        Cuerpo::Z => zk_flip_wander,
        Cuerpo::Gf3 => zk_flip_wander_gf3,
        Cuerpo::Gf2 => return None,
    };
    let width = n * m + m * p + n * p;
    let rank0 = start.len() / width.max(1);
    let mut coefs = vec![0i8; rank0 * width];
    let mut flips = 0u64;
    let [n32, m32, p32, r32] = [n, m, p, rank0].map(|x| u32::try_from(x).unwrap_or(u32::MAX));
    // SAFETY: `coefs` tiene sitio para `rank0` términos, y el paseo nunca aumenta el rango.
    let rank = unsafe {
        wander(
            n32,
            m32,
            p32,
            seed,
            want,
            start.as_ptr(),
            r32,
            coefs.as_mut_ptr(),
            &mut flips,
        )
    };
    let rank = usize::try_from(rank).ok()?;
    coefs.truncate(rank * width);
    Some(FlipWalk {
        coefs,
        rank,
        flips,
        restarts: 0,
    })
}
