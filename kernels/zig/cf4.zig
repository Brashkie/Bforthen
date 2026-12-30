// SPDX-License-Identifier: GPL-3.0-or-later
//
// cf4.zig: cuatro fracciones continuas a la vez, en f64.
//
// Lo usan dos bibliotecas: `zk.zig` (CPU base, SSE2) y `zk_v3.zig` (x86-64-v3, AVX2), que build.rs
// compila aparte; Rust elige en marcha según la CPU. El código es el mismo y, sin FMA (Zig no
// contrae productos y sumas por su cuenta), el resultado también, bit a bit.
//
// La recurrencia p_n = a_n·p_{n−1} + b_n·p_{n−2} es una cadena: cada vuelta espera a la anterior
// (producto + suma, ~8 ciclos), y la CPU queda casi parada. Con cuatro fracciones independientes
// en los cuatro carriles de un vector, las cuatro cadenas avanzan a la vez. Cada carril hace
// exactamente las mismas operaciones que `estimate` en f64 (mismo orden, sin FMA), así que el
// resultado es idéntico bit a bit:
//   - los polinomios cortos se rellenan con ceros por arriba (Horner: 0·n + 0 = 0, exacto);
//   - el reescalado multiplica por 1 en los carriles que no lo necesitan (x·1 = x, exacto);
//   - un carril que se sale (no finito) sigue calculando, pero se marca y da 1, como `estimate`.

// Mismos parámetros que la búsqueda en f64 de zk.zig (`zk_cf_f64`)
const MAX_LEVELS = 12;
const MAX_WIN = 48;
const Params = struct { n0: u32, levels: u32, win: u32 };

fn floatMax(comptime T: type) T {
    return switch (T) {
        f64 => 1.7976931348623157e308,
        else => @compileError("tipo no soportado"),
    };
}

const V4 = @Vector(4, f64);
const M4 = @Vector(4, u8);

fn finite4(x: V4) @Vector(4, bool) {
    // |NaN| ≤ máx es falso y |±inf| ≤ máx también: equivale a `isFinite`
    return @abs(x) <= @as(V4, @splat(floatMax(f64)));
}

fn poly4(c: []const V4, n: V4) V4 {
    var acc: V4 = @splat(0);
    var i = c.len;
    while (i > 0) {
        i -= 1;
        acc = acc * n + c[i];
    }
    return acc;
}

/// Cuatro fracciones: el carril j usa a[16·j ..][0..na[j]] y b[16·j ..][0..nb[j]] (1 ≤ n ≤ 16).
/// Escribe en out[j], rel_err[j] y st[j] lo mismo que `zk_cf_f64` para esa fracción.
pub fn cf4(a: [*]const i64, na: [*]const usize, b: [*]const i64, nb: [*]const usize, out: [*]f64, rel_err: [*]f64, st: [*]c_int) void {
    const prm: Params = .{ .n0 = 128, .levels = 6, .win = 16 };
    var ca: [16]V4 = undefined;
    var cb: [16]V4 = undefined;
    var ma: usize = 0;
    var mb: usize = 0;
    inline for (0..4) |j| {
        ma = @max(ma, @min(na[j], 16));
        mb = @max(mb, @min(nb[j], 16));
    }
    for (0..16) |i| {
        var va: V4 = @splat(0);
        var vb: V4 = @splat(0);
        inline for (0..4) |j| {
            if (i < na[j]) va[j] = @floatFromInt(a[16 * j + i]);
            if (i < nb[j]) vb[j] = @floatFromInt(b[16 * j + i]);
        }
        ca[i] = va;
        cb[i] = vb;
    }

    var win_buf: [MAX_LEVELS][MAX_WIN + 1]V4 = undefined;
    const levels: usize = @min(prm.levels, MAX_LEVELS);
    const win: usize = @min(prm.win, MAX_WIN);
    const n_max: u64 = (@as(u64, prm.n0) << @intCast(levels - 1)) + win;

    const big: V4 = @splat(0x1p256);
    const small: V4 = @splat(0x1p-256);
    const one: V4 = @splat(1);
    const zero: V4 = @splat(0);
    const dead: M4 = @splat(0);
    var alive: M4 = @splat(1);
    var p_prev: V4 = one;
    var q_prev: V4 = zero;
    var p: V4 = poly4(ca[0..ma], zero);
    var q: V4 = one;
    var level: usize = 0;
    var start: u64 = prm.n0;

    var n: u64 = 1;
    while (n <= n_max) : (n += 1) {
        const nf: V4 = @splat(@as(f64, @floatFromInt(n)));
        const an = poly4(ca[0..ma], nf);
        const bn = poly4(cb[0..mb], nf);
        const pn = an * p + bn * p_prev;
        const qn = an * q + bn * q_prev;
        p_prev = p;
        q_prev = q;
        p = pn;
        q = qn;
        const m = @max(@abs(p), @abs(q));
        alive = @select(u8, finite4(m), alive, dead);
        // m > big → ·2⁻²⁵⁶;  0 < m < small → ·2²⁵⁶;  si no, ·1. Casi nunca hace falta: se mira
        // primero si algún carril lo necesita
        if (@reduce(.Or, m > big) or @reduce(.Or, m < small)) {
            var s = @select(f64, m < small, big, one);
            s = @select(f64, m == zero, one, s);
            s = @select(f64, m > big, small, s);
            p *= s;
            q *= s;
            p_prev *= s;
            q_prev *= s;
        }
        if (level < levels and n >= start) {
            const x = p / q;
            alive = @select(u8, finite4(x), alive, dead);
            win_buf[level][@intCast(n - start)] = x;
            if (n == start + win) {
                level += 1;
                start = @as(u64, prm.n0) << @intCast(level);
            }
        }
    }

    var e: [MAX_LEVELS]V4 = undefined;
    for (0..levels) |j| {
        var w = win_buf[j];
        var len: usize = win + 1;
        while (len > 1) : (len -= 1) {
            for (0..len - 1) |i| w[i] = (w[i] + w[i + 1]) * @as(V4, @splat(0.5));
        }
        e[j] = w[0];
    }
    var prev_diag: V4 = e[0];
    var diag: V4 = e[0];
    var pow2: f64 = 1;
    for (1..levels) |m| {
        pow2 *= 2;
        const p2: V4 = @splat(pow2);
        const p2m1: V4 = @splat(pow2 - 1);
        var j = levels - 1;
        while (j >= m) : (j -= 1) {
            e[j] = (p2 * e[j] - e[j - 1]) / p2m1;
            if (j == m) break;
        }
        prev_diag = diag;
        diag = e[m];
    }
    alive = @select(u8, finite4(diag), alive, dead);
    const err = @abs(diag - prev_diag);
    inline for (0..4) |j| {
        if (alive[j] == 0) {
            st[j] = 1;
        } else {
            const v = diag[j];
            out[j] = v;
            rel_err[j] = err[j] / @max(1.0, @abs(v));
            st[j] = if (rel_err[j] <= 1e-10) 0 else 2;
        }
    }
}
