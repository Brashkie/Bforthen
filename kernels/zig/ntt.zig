// SPDX-License-Identifier: GPL-3.0-or-later
//! Producto de enteros muy grandes por transformada numérica (NTT) módulo
//! p = 2^64 − 2^32 + 1 («Goldilocks»).
//!
//! - Un solo primo: los operandos se trocean en dígitos de b ≤ 24 bits con
//!   min(dígitos)·(2^b − 1)² < p, así que cada coeficiente de la convolución es exacto (sin CRT).
//! - 2^64 ≡ 2^32 − 1 (mod p) permite reducir un producto de 128 bits con sumas y desplazamientos,
//!   y la raíz cuarta de la unidad es ±2^48: las mariposas de base 4 solo hacen 3 productos.
//! - Longitudes 2^k y 3·2^k (un paso de base 3 delante), para no doblar el coste de golpe.
//! - Sin tablas: los factores de cada bloque se obtienen del anterior con un producto.
//! La memoria de trabajo (2·N palabras) la pone quien llama.

const std = @import("std");

const P: u64 = 0xFFFF_FFFF_0000_0001;
const EPS: u64 = 0xFFFF_FFFF; // 2^64 mod p
const GEN: u64 = 7; // raíz primitiva módulo p
const RANK: usize = 32; // 2^32 divide a p − 1

/// a + b mod p, con a, b y el resultado en [0, p).
inline fn add(a: u64, b: u64) u64 {
    const d = @subWithOverflow(a, P - b);
    return d[0] -% (EPS & (0 -% @as(u64, d[1])));
}

/// a − b mod p.
inline fn sub(a: u64, b: u64) u64 {
    const d = @subWithOverflow(a, b);
    return d[0] -% (EPS & (0 -% @as(u64, d[1])));
}

/// x mod p para x < 2^128: 2^64 ≡ 2^32 − 1 y 2^96 ≡ −1.
inline fn reduce(x: u128) u64 {
    const lo: u64 = @truncate(x);
    const hi: u64 = @truncate(x >> 64);
    const hh = hi >> 32;
    const hl = hi & EPS;
    const d = @subWithOverflow(lo, hh);
    const t0 = d[0] -% (EPS & (0 -% @as(u64, d[1])));
    const s = @addWithOverflow(t0, (hl << 32) - hl);
    const t1 = s[0] +% (EPS & (0 -% @as(u64, s[1])));
    const c = @subWithOverflow(t1, P);
    return if (c[1] == 0) c[0] else t1;
}

inline fn mul(a: u64, b: u64) u64 {
    return reduce(@as(u128, a) * b);
}

fn pow(b: u64, e: u64) u64 {
    var r: u64 = 1;
    var x = b;
    var k = e;
    while (k > 0) : (k >>= 1) {
        if (k & 1 == 1) r = mul(r, x);
        x = mul(x, x);
    }
    return r;
}

const Consts = struct {
    root: [RANK + 1]u64, // root[i]: raíz primitiva de orden 2^i
    iroot: [RANK + 1]u64,
    rate2: [RANK]u64,
    irate2: [RANK]u64,
    rate3: [RANK]u64,
    irate3: [RANK]u64,
};

const C: Consts = blk: {
    @setEvalBranchQuota(200_000);
    var c: Consts = undefined;
    c.root[RANK] = pow(GEN, (P - 1) >> RANK);
    c.iroot[RANK] = pow(c.root[RANK], P - 2);
    var i: usize = RANK;
    while (i > 0) : (i -= 1) {
        c.root[i - 1] = mul(c.root[i], c.root[i]);
        c.iroot[i - 1] = mul(c.iroot[i], c.iroot[i]);
    }
    c.rate2 = @splat(0);
    c.irate2 = @splat(0);
    c.rate3 = @splat(0);
    c.irate3 = @splat(0);
    var a: u64 = 1;
    var b: u64 = 1;
    i = 0;
    while (i + 2 <= RANK) : (i += 1) {
        c.rate2[i] = mul(c.root[i + 2], a);
        c.irate2[i] = mul(c.iroot[i + 2], b);
        a = mul(a, c.iroot[i + 2]);
        b = mul(b, c.root[i + 2]);
    }
    a = 1;
    b = 1;
    i = 0;
    while (i + 3 <= RANK) : (i += 1) {
        c.rate3[i] = mul(c.root[i + 3], a);
        c.irate3[i] = mul(c.iroot[i + 3], b);
        a = mul(a, c.iroot[i + 3]);
        b = mul(b, c.root[i + 3]);
    }
    break :blk c;
};

/// La raíz cuarta directa es 2^48 o −2^48 (su cuadrado, 2^96, es −1).
const IMAG_POS = C.root[2] == 1 << 48;
comptime {
    if (!IMAG_POS and C.root[2] != P - (1 << 48)) @compileError("raíz cuarta inesperada");
}

/// (a − b)·i, con i la raíz cuarta directa (o la inversa si `inv`): solo un desplazamiento.
inline fn subI(a: u64, b: u64, comptime inv: bool) u64 {
    const d = if (IMAG_POS != inv) sub(a, b) else sub(b, a);
    return reduce(@as(u128, d) << 48);
}

inline fn fwd4(a: []u64, o: usize, q: usize, r1: u64, r2: u64, r3: u64, comptime unit: bool) void {
    const x0 = a[o..][0..q];
    const x1 = a[o + q ..][0..q];
    const x2 = a[o + 2 * q ..][0..q];
    const x3 = a[o + 3 * q ..][0..q];
    for (x0, x1, x2, x3) |*p0, *p1, *p2, *p3| {
        const a0 = p0.*;
        const a1 = if (unit) p1.* else mul(p1.*, r1);
        const a2 = if (unit) p2.* else mul(p2.*, r2);
        const a3 = if (unit) p3.* else mul(p3.*, r3);
        const s02 = add(a0, a2);
        const d02 = sub(a0, a2);
        const s13 = add(a1, a3);
        const d13 = subI(a1, a3, false);
        p0.* = add(s02, s13);
        p1.* = sub(s02, s13);
        p2.* = add(d02, d13);
        p3.* = sub(d02, d13);
    }
}

/// Transformada directa de longitud 2^h (salida en orden de bits invertido).
fn forward(a: []u64) void {
    const h: usize = @ctz(a.len);
    var len: usize = 0;
    while (len < h) {
        const blocks = @as(usize, 1) << @intCast(len);
        if (h - len == 1) {
            var rot: u64 = 1;
            for (0..blocks) |s| {
                const l = a[2 * s];
                const r = mul(a[2 * s + 1], rot);
                a[2 * s] = add(l, r);
                a[2 * s + 1] = sub(l, r);
                rot = mul(rot, C.rate2[@ctz(~s)]);
            }
            len += 1;
        } else {
            const q = @as(usize, 1) << @intCast(h - len - 2);
            fwd4(a, 0, q, 1, 1, 1, true);
            var rot = C.rate3[0];
            for (1..blocks) |s| {
                const r2 = mul(rot, rot);
                fwd4(a, s * 4 * q, q, rot, r2, mul(r2, rot), false);
                rot = mul(rot, C.rate3[@ctz(~s)]);
            }
            len += 2;
        }
    }
}

inline fn inv4(a: []u64, o: usize, q: usize, r1: u64, r2: u64, r3: u64, comptime unit: bool) void {
    const x0 = a[o..][0..q];
    const x1 = a[o + q ..][0..q];
    const x2 = a[o + 2 * q ..][0..q];
    const x3 = a[o + 3 * q ..][0..q];
    for (x0, x1, x2, x3) |*p0, *p1, *p2, *p3| {
        const s01 = add(p0.*, p1.*);
        const d01 = sub(p0.*, p1.*);
        const s23 = add(p2.*, p3.*);
        const d23 = subI(p2.*, p3.*, true);
        p0.* = add(s01, s23);
        const y1 = add(d01, d23);
        const y2 = sub(s01, s23);
        const y3 = sub(d01, d23);
        p1.* = if (unit) y1 else mul(y1, r1);
        p2.* = if (unit) y2 else mul(y2, r2);
        p3.* = if (unit) y3 else mul(y3, r3);
    }
}

/// Inversa de `forward`, sin dividir entre la longitud.
fn inverse(a: []u64) void {
    const h: usize = @ctz(a.len);
    var len = h;
    while (len > 0) {
        if (len == 1) {
            const q = @as(usize, 1) << @intCast(h - 1);
            for (a[0..q], a[q..][0..q]) |*l, *r| {
                const x = l.*;
                const y = r.*;
                l.* = add(x, y);
                r.* = sub(x, y);
            }
            len = 0;
        } else {
            const q = @as(usize, 1) << @intCast(h - len);
            const blocks = @as(usize, 1) << @intCast(len - 2);
            inv4(a, 0, q, 1, 1, 1, true);
            var rot = C.irate3[0];
            for (1..blocks) |s| {
                const r2 = mul(rot, rot);
                inv4(a, s * 4 * q, q, rot, r2, mul(r2, rot), false);
                rot = mul(rot, C.irate3[@ctz(~s)]);
            }
            len -= 2;
        }
    }
}

const Z3: u64 = pow3();
fn pow3() u64 {
    @setEvalBranchQuota(10_000);
    return pow(GEN, (P - 1) / 3);
}
const Z3I: u64 = P - 1 - Z3; // ζ² = −1 − ζ

/// Paso de base 3 para longitud 3·M: deja tres transformadas cíclicas independientes de M.
fn split3(a: []u64) void {
    const m = a.len / 3;
    const w = pow(GEN, (P - 1) / a.len);
    var w1: u64 = 1;
    for (a[0..m], a[m..][0..m], a[2 * m ..][0..m]) |*p0, *p1, *p2| {
        const a0 = p0.*;
        const s = add(p1.*, p2.*);
        // a1·ζ + a2·ζ² = ζ·(a1 − a2) − a2;  a1·ζ² + a2·ζ = −ζ·(a1 − a2) − a1
        const d = mul(sub(p1.*, p2.*), Z3);
        const y1 = add(sub(a0, p2.*), d);
        const y2 = sub(sub(a0, p1.*), d);
        p0.* = add(a0, s);
        p1.* = mul(y1, w1);
        p2.* = mul(y2, mul(w1, w1));
        w1 = mul(w1, w);
    }
}

/// Inversa de `split3`, sin dividir entre 3.
fn join3(a: []u64) void {
    const m = a.len / 3;
    const w = pow(pow(GEN, (P - 1) / a.len), P - 2);
    var w1: u64 = 1;
    for (a[0..m], a[m..][0..m], a[2 * m ..][0..m]) |*p0, *p1, *p2| {
        const y0 = p0.*;
        const y1 = mul(p1.*, w1);
        const y2 = mul(p2.*, mul(w1, w1));
        const d = mul(sub(y1, y2), Z3I);
        p0.* = add(y0, add(y1, y2));
        p1.* = add(sub(y0, y2), d);
        p2.* = sub(sub(y0, y1), d);
        w1 = mul(w1, w);
    }
}

/// Tamaño de dígito y longitud de la transformada para operandos de na y nb limbs u64.
pub const Plan = struct { bits: u6, n: usize };

pub fn plan(na: usize, nb: usize) Plan {
    var bits: u6 = 24;
    while (true) : (bits -= 1) {
        const da = (64 * na + bits - 1) / bits;
        const db = (64 * nb + bits - 1) / bits;
        const dm = (@as(u128, 1) << bits) - 1;
        if (@min(da, db) * dm * dm >= P) continue;
        // convolución lineal: da + db − 1 coeficientes
        const need = da + db - 1;
        const n2 = std.math.ceilPowerOfTwoAssert(usize, @max(need, 8));
        const n3 = n2 / 4 * 3;
        return .{ .bits = bits, .n = if (n3 >= need) n3 else n2 };
    }
}

/// Trocea x en dígitos de `bits` bits y rellena con ceros.
fn unpack(x: []const u64, bits: u6, out: []u64) void {
    const mask = (@as(u64, 1) << bits) - 1;
    const digits = (64 * x.len + bits - 1) / bits;
    for (out[0..digits], 0..) |*d, i| {
        const pos = i * bits;
        const k = pos / 64;
        const s: u6 = @intCast(pos % 64);
        var v = x[k] >> s;
        if (@as(usize, s) + bits > 64 and k + 1 < x.len) v |= x[k + 1] << @intCast(64 - @as(usize, s));
        d.* = v & mask;
    }
    @memset(out[digits..], 0);
}

fn run(a: []u64, comptime inv: bool) void {
    const three = a.len % 3 == 0;
    const m = if (three) a.len / 3 else a.len;
    if (three and !inv) split3(a);
    var o: usize = 0;
    while (o < a.len) : (o += m) {
        if (inv) inverse(a[o..][0..m]) else forward(a[o..][0..m]);
    }
    if (three and inv) join3(a);
}

/// r = a·b (r.len = a.len + b.len), con w de al menos 2·plan(a.len, b.len).n palabras. Si a y b
/// son la misma memoria se ahorra una de las tres transformadas.
pub fn mulNtt(a: []const u64, b: []const u64, same: bool, r: []u64, w: []u64) void {
    const pl = plan(a.len, b.len);
    const fa = w[0..pl.n];
    unpack(a, pl.bits, fa);
    run(fa, false);
    const ninv = pow(pl.n, P - 2);
    if (same) {
        for (fa) |*x| x.* = mul(mul(x.*, x.*), ninv);
    } else {
        const fb = w[pl.n .. 2 * pl.n];
        unpack(b, pl.bits, fb);
        run(fb, false);
        for (fa, fb) |*x, y| x.* = mul(mul(x.*, y), ninv);
    }
    run(fa, true);
    // acarreos: cada coeficiente (< 2^64) entra en el bit i·b del resultado
    const mask = (@as(u64, 1) << pl.bits) - 1;
    @memset(r, 0);
    var acc: u128 = 0;
    var i: usize = 0;
    while (i * pl.bits < 64 * r.len) : (i += 1) {
        if (i < fa.len) acc += fa[i];
        const d = @as(u64, @truncate(acc)) & mask;
        acc >>= pl.bits;
        const pos = i * pl.bits;
        const k = pos / 64;
        const s: u6 = @intCast(pos % 64);
        r[k] |= d << s;
        if (@as(usize, s) + pl.bits > 64 and k + 1 < r.len) r[k + 1] |= d >> @intCast(64 - @as(usize, s));
    }
}
