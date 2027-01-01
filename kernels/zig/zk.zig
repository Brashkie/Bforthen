// SPDX-License-Identifier: GPL-3.0-or-later
//! zk.zig: kernels numéricos de Bforthen (fase 0.6).
//!
//! Fracciones continuas polinómicas
//!
//!     x = a(0) + b(1) / (a(1) + b(2) / (a(2) + b(3) / (a(3) + ...)))
//!
//! con a(n), b(n) polinomios de coeficientes enteros (en orden ascendente: c[0] + c[1]·n + ...).
//!
//! Evaluación: recurrencia hacia delante de los convergentes p_n / q_n, con reescalado por
//! potencias de 2 (exacto). Aceleración de convergencia, para que también se identifiquen
//! fracciones lentas como la de Brouncker (error ~ 1/n):
//!
//! 1. **Promediado repetido** de `win + 1` convergentes consecutivos: elimina la parte
//!    alternante del error (convergentes que oscilan alrededor del límite).
//! 2. **Extrapolación de Richardson** sobre profundidades n0, 2·n0, 4·n0, ...: elimina la
//!    parte suave c₁/n + c₂/n² + ...
//!
//! Precisiones: `f64` para la búsqueda masiva y `f128` (113 bits, ~34 cifras) para confirmar.
//! Sin dependencias: solo el lenguaje (las operaciones `f128` las aporta compiler-rt de Zig).
//! Todos los símbolos exportados llevan el prefijo zk_.

const MAX_LEVELS = 12;
const MAX_WIN = 48;

fn poly(comptime T: type, c: [*]const i64, nc: usize, n: T) T {
    var acc: T = 0;
    var i = nc;
    while (i > 0) {
        i -= 1;
        acc = acc * n + @as(T, @floatFromInt(c[i]));
    }
    return acc;
}

fn absT(comptime T: type, x: T) T {
    return if (x < 0) -x else x;
}

fn isFinite(comptime T: type, x: T) bool {
    return x == x and absT(T, x) <= floatMax(T);
}

fn floatMax(comptime T: type) T {
    return switch (T) {
        f64 => 1.7976931348623157e308,
        f128 => @as(f128, 1.7976931348623157e308) * @as(f128, 1.7976931348623157e308),
        else => @compileError("tipo no soportado"),
    };
}

const Params = struct { n0: u32, levels: u32, win: u32 };

const Estimate = struct { value: f64 = 0, ok: bool = false };

/// Valor acelerado y estimación del error (diferencia entre las dos últimas diagonales
/// de Richardson). Devuelve false si algún convergente no es finito.
fn estimate(comptime T: type, a: [*]const i64, na: usize, b: [*]const i64, nb: usize, prm: Params, value: *T, err: *T) bool {
    var win_buf: [MAX_LEVELS][MAX_WIN + 1]T = undefined;
    const levels: usize = @min(prm.levels, MAX_LEVELS);
    const win: usize = @min(prm.win, MAX_WIN);
    const n_max: u64 = (@as(u64, prm.n0) << @intCast(levels - 1)) + win;

    const big: T = 0x1p256;
    const small: T = 0x1p-256;
    var p_prev: T = 1;
    var q_prev: T = 0;
    var p: T = poly(T, a, na, 0);
    var q: T = 1;
    var level: usize = 0;
    var start: u64 = prm.n0;

    var n: u64 = 1;
    while (n <= n_max) : (n += 1) {
        const nf: T = @floatFromInt(n);
        const an = poly(T, a, na, nf);
        const bn = poly(T, b, nb, nf);
        const pn = an * p + bn * p_prev;
        const qn = an * q + bn * q_prev;
        p_prev = p;
        q_prev = q;
        p = pn;
        q = qn;
        const m = @max(absT(T, p), absT(T, q));
        if (!isFinite(T, m)) return false;
        if (m > big) {
            p *= small;
            q *= small;
            p_prev *= small;
            q_prev *= small;
        } else if (m != 0 and m < small) {
            p *= big;
            q *= big;
            p_prev *= big;
            q_prev *= big;
        }
        if (level < levels and n >= start) {
            const x = p / q;
            if (!isFinite(T, x)) return false;
            win_buf[level][@intCast(n - start)] = x;
            if (n == start + win) {
                level += 1;
                start = @as(u64, prm.n0) << @intCast(level);
            }
        }
    }

    // 1. promediado repetido en cada nivel
    var e: [MAX_LEVELS]T = undefined;
    for (0..levels) |j| {
        var w = win_buf[j];
        var len: usize = win + 1;
        while (len > 1) : (len -= 1) {
            for (0..len - 1) |i| w[i] = (w[i] + w[i + 1]) * 0.5;
        }
        e[j] = w[0];
    }
    // 2. Richardson con razón 2 (tabla triangular en el sitio)
    var prev_diag: T = e[0];
    var diag: T = e[0];
    var pow2: T = 1;
    for (1..levels) |m| {
        pow2 *= 2;
        var j = levels - 1;
        while (j >= m) : (j -= 1) {
            e[j] = (pow2 * e[j] - e[j - 1]) / (pow2 - 1);
            if (j == m) break;
        }
        prev_diag = diag;
        diag = e[m];
    }
    // diag = valor extrapolado con todos los niveles; prev_diag = con uno menos
    value.* = diag;
    err.* = absT(T, diag - prev_diag);
    return isFinite(T, diag);
}

// ---- constantes en f128 ---------------------------------------------------------------

const N_CONST = 8;
const const_names = [N_CONST][*:0]const u8{ "e", "pi", "zeta2", "zeta3", "ln2", "catalan", "ln3", "zeta5" };

fn atanInv(x: f128) f128 {
    // atan(1/x) = Σ (−1)^k / ((2k+1) x^(2k+1))
    var sum: f128 = 0;
    var pw: f128 = 1 / x;
    const x2 = x * x;
    var k: u32 = 0;
    while (k < 200) : (k += 1) {
        const term = pw / @as(f128, @floatFromInt(2 * k + 1));
        sum = if (k % 2 == 0) sum + term else sum - term;
        pw /= x2;
        if (term < 1e-40) break;
    }
    return sum;
}

fn constant(id: c_int) f128 {
    switch (id) {
        0 => { // e = Σ 1/k!
            var sum: f128 = 0;
            var t: f128 = 1;
            var k: u32 = 1;
            while (k < 60) : (k += 1) {
                sum += t;
                t /= @floatFromInt(k);
            }
            return sum;
        },
        1, 2 => { // Machin: π = 16 atan(1/5) − 4 atan(1/239); ζ(2) = π²/6
            const pi = 16 * atanInv(5) - 4 * atanInv(239);
            return if (id == 1) pi else pi * pi / 6;
        },
        3 => { // ζ(3) = 5/2 Σ_{k≥1} (−1)^{k+1} / (k³ C(2k, k))
            var sum: f128 = 0;
            var c: f128 = 1; // C(2k, k)
            var k: u32 = 1;
            while (k < 90) : (k += 1) {
                const kf: f128 = @floatFromInt(k);
                c = c * (2 * kf) * (2 * kf - 1) / (kf * kf);
                const term = 1 / (kf * kf * kf * c);
                sum = if (k % 2 == 1) sum + term else sum - term;
            }
            return 2.5 * sum;
        },
        4 => { // ln 2 = Σ 1/(k 2^k)
            var sum: f128 = 0;
            var pw: f128 = 0.5;
            var k: u32 = 1;
            while (k < 140) : (k += 1) {
                sum += pw / @as(f128, @floatFromInt(k));
                pw *= 0.5;
            }
            return sum;
        },
        5 => { // Catalan (Ramanujan): G = π/8·ln(2 + √3) + 3/8·Σ_{k≥0} 1/((2k+1)²·C(2k, k))
            // √3 por Newton desde f64; ln(2 + √3) = 2·atanh(1/√3) = (2/√3)·Σ 3^(−k)/(2k+1)
            var r3: f128 = @sqrt(@as(f64, 3));
            for (0..3) |_| r3 = (r3 + 3 / r3) / 2;
            var at: f128 = 0;
            var pw: f128 = 1;
            var k: u32 = 0;
            while (k < 80) : (k += 1) {
                at += pw / @as(f128, @floatFromInt(2 * k + 1));
                pw /= 3;
            }
            const ln = 2 * at / r3;
            const pi = 16 * atanInv(5) - 4 * atanInv(239);
            var sum: f128 = 0;
            var inv_c: f128 = 1; // 1/C(2k, k)
            k = 0;
            while (k < 70) : (k += 1) {
                const o: f128 = @floatFromInt(2 * k + 1);
                sum += inv_c / (o * o);
                // C(2k+2, k+1) = C(2k, k)·(2k+1)(2k+2)/(k+1)² = C(2k, k)·2(2k+1)/(k+1)
                inv_c *= @as(f128, @floatFromInt(k + 1)) / (2 * o);
            }
            return pi / 8 * ln + 3 * sum / 8;
        },
        6 => { // ln 3 = 2·atanh(1/2) = Σ_{k≥0} (1/2)^(2k) / (2k+1)
            var sum: f128 = 0;
            var pw: f128 = 1;
            var k: u32 = 0;
            while (k < 70) : (k += 1) {
                sum += pw / @as(f128, @floatFromInt(2 * k + 1));
                pw /= 4;
            }
            return sum;
        },
        7 => { // ζ(5) = Σ_{k<N} 1/k⁵ + cola de Euler-Maclaurin (N = 1000, error ~5·10⁻⁴²)
            const big_n: u32 = 1000;
            var sum: f128 = 0;
            var k: u32 = big_n - 1;
            while (k >= 1) : (k -= 1) {
                const x: f128 = @floatFromInt(k);
                const x2 = x * x;
                sum += 1 / (x2 * x2 * x);
            }
            const n: f128 = @floatFromInt(big_n);
            const r1 = 1 / n;
            const r2 = r1 * r1;
            const r4 = r2 * r2;
            // N⁻⁴/4 + N⁻⁵/2 + 5/12·N⁻⁶ − 7/24·N⁻⁸ + 1/2·N⁻¹⁰ − 11/8·N⁻¹²
            const tail = r4 / 4 + r4 * r1 / 2 + 5 * r4 * r2 / 12 - 7 * r4 * r4 / 24 + r4 * r4 * r2 / 2 - 11 * r4 * r4 * r4 / 8;
            return sum + tail;
        },
        else => return 0,
    }
}

// ---- interfaz C -----------------------------------------------------------------------

export fn zk_const_count() c_int {
    return N_CONST;
}

export fn zk_const_name(id: c_int) ?[*:0]const u8 {
    if (id < 0 or id >= N_CONST) return null;
    return const_names[@intCast(id)];
}

export fn zk_const_f64(id: c_int) f64 {
    return @floatCast(constant(id));
}

/// Búsqueda: valor acelerado en f64. Devuelve 0 si converge (|error| ≤ 1e-10 relativo; la
/// estimación es pesimista: el error real suele ser mucho menor),
/// 1 si algún convergente no es finito y 2 si no converge lo bastante.
export fn zk_cf_f64(a: [*]const i64, na: usize, b: [*]const i64, nb: usize, out: *f64, rel_err: *f64) c_int {
    var v: f64 = 0;
    var e: f64 = 0;
    if (!estimate(f64, a, na, b, nb, .{ .n0 = 128, .levels = 6, .win = 16 }, &v, &e)) return 1;
    out.* = v;
    rel_err.* = e / @max(1.0, @abs(v));
    return if (rel_err.* <= 1e-10) 0 else 2;
}

// cuatro fracciones a la vez: `cf4.zig` (también se compila aparte con AVX2, ver build.rs)
const cf4 = @import("cf4.zig");

export fn zk_cf_f64_x4(a: [*]const i64, na: [*]const usize, b: [*]const i64, nb: [*]const usize, out: [*]f64, rel_err: [*]f64, st: [*]c_int) void {
    cf4.cf4(a, na, b, nb, out, rel_err, st);
}

/// Cifras decimales de coincidencia entre |x − y| y |y| (máximo 36).
fn digits(x: f128, y: f128) f64 {
    const d = absT(f128, x - y);
    const s = @max(absT(f128, y), 1e-30);
    if (d == 0) return 36;
    const rel: f64 = @floatCast(d / s);
    return @min(36.0, -@log10(rel));
}

/// Escribe x en notación científica con 34 cifras significativas.
fn format(x: f128, buf: [*]u8, cap: usize) void {
    var out: [64]u8 = undefined;
    var k: usize = 0;
    var v = x;
    if (v < 0) {
        out[k] = '-';
        k += 1;
        v = -v;
    }
    var exp: i32 = 0;
    if (v != 0) {
        while (v >= 10) : (exp += 1) v /= 10;
        while (v < 1) : (exp -= 1) v *= 10;
    }
    for (0..34) |i| {
        const d: u8 = @intCast(@min(@as(u32, 9), @as(u32, @intFromFloat(v))));
        out[k] = '0' + d;
        k += 1;
        if (i == 0) {
            out[k] = '.';
            k += 1;
        }
        v = (v - @as(f128, @floatFromInt(d))) * 10;
    }
    out[k] = 'e';
    k += 1;
    var e = exp;
    if (e < 0) {
        out[k] = '-';
        k += 1;
        e = -e;
    }
    var tmp: [8]u8 = undefined;
    var t: usize = 0;
    var ue: u32 = @intCast(e);
    while (true) {
        tmp[t] = '0' + @as(u8, @intCast(ue % 10));
        t += 1;
        ue /= 10;
        if (ue == 0) break;
    }
    while (t > 0) {
        t -= 1;
        out[k] = tmp[t];
        k += 1;
    }
    const n = @min(k, cap - 1);
    for (0..n) |i| buf[i] = out[i];
    buf[n] = 0;
}

/// Confirmación en f128: compara la fracción con (p + q·c) / (r + s·c).
/// `digits_out`: cifras de coincidencia; `conv_out`: cifras de convergencia de la propia
/// fracción (error estimado). Escribe el valor en `buf`. Devuelve 0, o 1 si no se pudo evaluar.
export fn zk_cf_f128_check(a: [*]const i64, na: usize, b: [*]const i64, nb: usize, const_id: c_int, p: i64, q: i64, r: i64, s: i64, digits_out: *f64, conv_out: *f64, buf: [*]u8, cap: usize) c_int {
    var v: f128 = 0;
    var e: f128 = 0;
    if (cap > 0) buf[0] = 0;
    if (!estimate(f128, a, na, b, nb, .{ .n0 = 1024, .levels = 8, .win = 32 }, &v, &e)) return 1;
    const c = constant(const_id);
    const target = (@as(f128, @floatFromInt(p)) + @as(f128, @floatFromInt(q)) * c) /
        (@as(f128, @floatFromInt(r)) + @as(f128, @floatFromInt(s)) * c);
    digits_out.* = digits(v, target);
    conv_out.* = if (e == 0) 36 else digits(v + e, v);
    if (cap > 0) format(v, buf, cap);
    return 0;
}

// ---- redes de ordenación (fase 0.8) -------------------------------------------------------
//
// Un estado es el CONJUNTO de vectores 0/1 que pueden salir de la red parcial, guardado como
// un bitset de 2^n bits (el bit v indica que el vector v es posible). Un comparador (i, j),
// i < j, intercambia los vectores con v_i = 1 y v_j = 0, que pasan a v − 2^i + 2^j: en el
// bitset es un desplazamiento de d = 2^j − 2^i posiciones de los bits seleccionados por una
// máscara M. Por tanto  S' = (S & ~M) | ((S & M) << d), sin recorrer los vectores uno a uno.

/// Aplica cada uno de los `ncmp` comparadores al estado `state` (`words` palabras de 64 bits).
/// `masks`: `ncmp × words` palabras; `shifts`: d de cada comparador. Escribe los `ncmp`
/// estados hijos en `out` (`ncmp × words`) y su cardinal en `pop`.
export fn zk_net_children(words: usize, state: [*]const u64, masks: [*]const u64, shifts: [*]const u32, ncmp: usize, out: [*]u64, pop: [*]u32) void {
    for (0..ncmp) |c| {
        const m = masks + c * words;
        const o = out + c * words;
        const d: usize = shifts[c];
        const ws = d / 64;
        const bs: u6 = @intCast(d % 64);
        var total: u32 = 0;
        for (0..words) |w| {
            var moved: u64 = 0;
            if (w >= ws) {
                const src = w - ws;
                moved = (state[src] & m[src]) << bs;
                if (bs != 0 and src >= 1) {
                    const back: u6 = @intCast(64 - @as(u32, bs));
                    moved |= (state[src - 1] & m[src - 1]) >> back;
                }
            }
            o[w] = (state[w] & ~m[w]) | moved;
            total += @popCount(o[w]);
        }
        pop[c] = total;
    }
}

// Búsqueda de algoritmos de multiplicación de matrices (grafo de flips): `zk_flip_walk`.
comptime {
    _ = @import("flips.zig");
}

// Evaluador vectorial de la búsqueda evolutiva: `zk_gp_values`.
comptime {
    _ = @import("gpeval.zig");
}

// Enteros grandes (producto con Karatsuba, división de Knuth): `zk_nat_mul`, `zk_nat_divrem`.
comptime {
    _ = @import("bignum.zig");
}
