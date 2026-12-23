// SPDX-License-Identifier: GPL-3.0-or-later
//! Enteros grandes: producto y división de naturales (`Nat` de core/src/bigint.rs).
//!
//! Los números llegan como limbs u32 (little endian), el formato de `Nat`.
//! - Producto: se empaquetan en limbs u64 y se multiplican con u128 (método escolar) o con
//!   Karatsuba por encima de `KARA` limbs; los operandos desequilibrados van por bloques. Desde
//!   `NTT_MIN` limbs, transformada numérica (`ntt.zig`).
//! - División: algoritmo D de Knuth con dígitos u32 y aritmética de 64 bits.
//! Toda la memoria de trabajo la reserva Rust; aquí no se asigna nada.

const ntt = @import("ntt.zig");

const KARA: usize = 24;

const builtin = @import("builtin");

/// Bucle interior del producto escolar en ASM (`bf_addmul_1`, kernels/asm/bf_x86_64.S): r += a·v
/// con BMI2 y ADX. Solo en x86-64 y si Rust ha visto esas extensiones (`zk_bignum_asm`).
const hay_asm = builtin.cpu.arch == .x86_64;
extern fn bf_addmul_1(r: [*]u64, a: [*]const u64, n: usize, v: u64) callconv(.{ .x86_64_sysv = .{} }) u64;
var usar_asm: bool = false;

/// 1: usar el bucle ASM (la CPU tiene BMI2 y ADX); 0: el de Zig.
export fn zk_bignum_asm(on: u32) void {
    usar_asm = hay_asm and on != 0;
}

/// r[0..na+nb] = a·b (r se sobrescribe entero).
fn school(a: []const u64, b: []const u64, r: []u64) void {
    @memset(r[0 .. a.len + b.len], 0);
    if (hay_asm and usar_asm) {
        for (a, 0..) |x, i| {
            r[i + b.len] = bf_addmul_1(r[i..].ptr, b.ptr, b.len, x);
        }
        return;
    }
    for (a, 0..) |x, i| {
        var carry: u64 = 0;
        for (b, 0..) |y, j| {
            const t: u128 = @as(u128, x) * y + r[i + j] + carry;
            r[i + j] = @truncate(t);
            carry = @truncate(t >> 64);
        }
        r[i + b.len] = carry;
    }
}

/// r += x (r más largo o igual); devuelve el acarreo final.
fn addInto(r: []u64, x: []const u64) u64 {
    var c: u64 = 0;
    var i: usize = 0;
    while (i < x.len) : (i += 1) {
        const s1 = @addWithOverflow(r[i], x[i]);
        const s2 = @addWithOverflow(s1[0], c);
        r[i] = s2[0];
        c = @as(u64, s1[1]) + s2[1];
    }
    while (c != 0 and i < r.len) : (i += 1) {
        const s = @addWithOverflow(r[i], c);
        r[i] = s[0];
        c = s[1];
    }
    return c;
}

/// r −= x (r ≥ x).
fn subInto(r: []u64, x: []const u64) void {
    var b: u64 = 0;
    var i: usize = 0;
    while (i < x.len) : (i += 1) {
        const d1 = @subWithOverflow(r[i], x[i]);
        const d2 = @subWithOverflow(d1[0], b);
        r[i] = d2[0];
        b = @as(u64, d1[1]) + d2[1];
    }
    while (b != 0 and i < r.len) : (i += 1) {
        const d = @subWithOverflow(r[i], b);
        r[i] = d[0];
        b = d[1];
    }
}

/// s[0..n+1] = x + y (x de n limbs, y de n o menos).
fn addTo(s: []u64, x: []const u64, y: []const u64) void {
    @memcpy(s[0..x.len], x);
    s[x.len] = 0;
    _ = addInto(s[0 .. x.len + 1], y);
}

/// r[0..2n] = a·b con a, b de n limbs.
fn kara(a: []const u64, b: []const u64, r: []u64, w: []u64) void {
    const n = a.len;
    if (n < KARA) {
        school(a, b, r[0 .. 2 * n]);
        return;
    }
    const h = n / 2;
    const hh = n - h;
    // z0 = a0·b0 en r[0..2h], z2 = a1·b1 en r[2h..2n]
    kara(a[0..h], b[0..h], r[0 .. 2 * h], w);
    kara(a[h..n], b[h..n], r[2 * h .. 2 * n], w);
    // z1 = (a0 + a1)(b0 + b1) − z0 − z2
    const sa = w[0 .. hh + 1];
    const sb = w[hh + 1 .. 2 * hh + 2];
    const z1 = w[2 * hh + 2 .. 4 * hh + 4];
    const rest = w[4 * hh + 4 ..];
    addTo(sa, a[h..n], a[0..h]);
    addTo(sb, b[h..n], b[0..h]);
    kara(sa, sb, z1, rest);
    subInto(z1, r[0 .. 2 * h]);
    subInto(z1, r[2 * h .. 2 * n]);
    var len = z1.len;
    while (len > 0 and z1[len - 1] == 0) len -= 1;
    _ = addInto(r[h .. 2 * n], z1[0..len]);
}

/// r[0..na+nb] = a·b, cualquier tamaño.
fn mulAny(a: []const u64, b: []const u64, r: []u64, w: []u64) void {
    if (a.len > b.len) return mulAny(b, a, r, w);
    const na = a.len;
    if (na < KARA) {
        school(a, b, r[0 .. na + b.len]);
        return;
    }
    if (na == b.len) {
        kara(a, b, r[0 .. 2 * na], w);
        return;
    }
    // bloques de b del tamaño de a
    @memset(r[0 .. na + b.len], 0);
    const tmp = w[0 .. 2 * na];
    const rest = w[2 * na ..];
    var o: usize = 0;
    while (o < b.len) : (o += na) {
        const bl = @min(na, b.len - o);
        mulAny(a, b[o .. o + bl], tmp[0 .. na + bl], rest);
        _ = addInto(r[o .. na + b.len], tmp[0 .. na + bl]);
    }
}

fn pack(src: [*]const u32, n: usize, dst: []u64) void {
    for (dst, 0..) |*d, i| {
        const lo: u64 = src[2 * i];
        const hi: u64 = if (2 * i + 1 < n) src[2 * i + 1] else 0;
        d.* = lo | (hi << 32);
    }
}

/// Algoritmo del producto: automático según el tamaño, o forzado (pruebas y medidas).
const AUTO: u32 = 0;
const NTT: u32 = 2; // 1: escolar/Karatsuba

/// Limbs u64 del operando corto desde los que la NTT gana a Karatsuba (medido). El
/// cuadrado ahorra una transformada de tres y cruza antes.
const NTT_MIN: usize = 2500;
const NTT_MIN_SQ: usize = 1250;

fn usesNtt(a: usize, b: usize, same: bool, alg: u32) bool {
    const min = if (same) NTT_MIN_SQ else NTT_MIN;
    return alg == NTT or (alg == AUTO and @min(a, b) >= min);
}

/// Palabras u64 de trabajo que necesita `zk_nat_mul` para na y nb limbs u32.
export fn zk_nat_mul_scratch(na: usize, nb: usize, alg: u32) usize {
    const a = (na + 1) / 2;
    const b = (nb + 1) / 2;
    const m = @min(a, b);
    // sin Karatsuba solo hacen falta los operandos y el producto empaquetados; con ella, bloques
    // anidados (restos tipo Euclides): 2·m de bloque + Karatsuba, con margen
    const kw: usize = if (m < KARA) 0 else 40 * m + 2048;
    // aquí no se sabe si será un cuadrado: basta con que pueda ir por NTT
    const nw: usize = if (usesNtt(a, b, true, alg)) 2 * ntt.plan(a, b).n else 0;
    return 2 * (a + b) + @max(kw, nw);
}

/// r[0..na+nb] = a·b (limbs u32, na y nb ≥ 1). `w` tiene al menos
/// `zk_nat_mul_scratch(na, nb, alg)` palabras. a y b pueden ser la misma memoria (cuadrado).
export fn zk_nat_mul(a: [*]const u32, na: usize, b: [*]const u32, nb: usize, r: [*]u32, w: [*]u64, nw: usize, alg: u32) void {
    const a64n = (na + 1) / 2;
    const b64n = (nb + 1) / 2;
    const ws = w[0..nw];
    const a64 = ws[0..a64n];
    const b64 = ws[a64n .. a64n + b64n];
    const r64 = ws[a64n + b64n .. 2 * (a64n + b64n)];
    const rest = ws[2 * (a64n + b64n) ..];
    pack(a, na, a64);
    pack(b, nb, b64);
    const same = a == b and na == nb;
    if (usesNtt(a64n, b64n, same, alg)) {
        ntt.mulNtt(a64, b64, same, r64, rest);
    } else {
        mulAny(a64, b64, r64, rest);
    }
    // las mitades altas que sobran son cero: el producto cabe en na + nb limbs u32
    var i: usize = 0;
    while (i < na + nb) : (i += 1) {
        const x = r64[i / 2];
        r[i] = @truncate(if (i % 2 == 0) x else x >> 32);
    }
}

/// División de u (m limbs) entre v (n ≥ 2 limbs, el más alto ≠ 0), m ≥ n: q[0..m−n+1] y
/// r[0..n]. `w` tiene al menos m + n + 1 palabras u32. Algoritmo D de Knuth.
export fn zk_nat_divrem(u: [*]const u32, m: usize, v: [*]const u32, n: usize, q: [*]u32, r: [*]u32, w: [*]u32) void {
    const b: u64 = 1 << 32;
    const s: u6 = @intCast(@clz(v[n - 1]));
    const vn = w[0..n];
    const un = w[n .. n + m + 1];
    // normalizar: el bit alto de v a 1
    var i: usize = n - 1;
    while (i > 0) : (i -= 1) {
        vn[i] = @truncate((@as(u64, v[i]) << s) | (@as(u64, v[i - 1]) >> 1 >> (31 - @as(u6, s))));
    }
    vn[0] = @truncate(@as(u64, v[0]) << s);
    un[m] = @truncate(@as(u64, u[m - 1]) >> 1 >> (31 - @as(u6, s)));
    i = m - 1;
    while (i > 0) : (i -= 1) {
        un[i] = @truncate((@as(u64, u[i]) << s) | (@as(u64, u[i - 1]) >> 1 >> (31 - @as(u6, s))));
    }
    un[0] = @truncate(@as(u64, u[0]) << s);

    var j: usize = m - n + 1;
    while (j > 0) {
        j -= 1;
        const num = (@as(u64, un[j + n]) << 32) | un[j + n - 1];
        var qhat = num / vn[n - 1];
        var rhat = num - qhat * vn[n - 1];
        while (qhat >= b or qhat * vn[n - 2] > ((rhat << 32) | un[j + n - 2])) {
            qhat -= 1;
            rhat += vn[n - 1];
            if (rhat >= b) break;
        }
        // un[j..j+n+1] −= qhat·vn
        var k: i64 = 0;
        var t: i64 = 0;
        var ii: usize = 0;
        while (ii < n) : (ii += 1) {
            const p: u64 = qhat * vn[ii];
            t = @as(i64, un[ii + j]) - k - @as(i64, @intCast(p & 0xFFFF_FFFF));
            un[ii + j] = @truncate(@as(u64, @bitCast(t)));
            k = @as(i64, @intCast(p >> 32)) - (t >> 32);
        }
        t = @as(i64, un[j + n]) - k;
        un[j + n] = @truncate(@as(u64, @bitCast(t)));
        q[j] = @truncate(qhat);
        if (t < 0) {
            // qhat era uno de más: se suma v de vuelta
            q[j] -%= 1;
            var c: u64 = 0;
            ii = 0;
            while (ii < n) : (ii += 1) {
                const tt: u64 = @as(u64, un[ii + j]) + vn[ii] + c;
                un[ii + j] = @truncate(tt);
                c = tt >> 32;
            }
            un[j + n] = @truncate(@as(u64, un[j + n]) + c);
        }
    }
    // desnormalizar el resto
    i = 0;
    while (i < n - 1) : (i += 1) {
        r[i] = @truncate((@as(u64, un[i]) >> s) | ((@as(u64, un[i + 1]) << 32) >> s));
    }
    r[n - 1] = @truncate(@as(u64, un[n - 1]) >> s);
}
