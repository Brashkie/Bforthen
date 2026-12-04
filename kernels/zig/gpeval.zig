// SPDX-License-Identifier: GPL-3.0-or-later
//! gpeval.zig: evaluador de la búsqueda evolutiva (`core/src/gp.rs`). Calcula los valores de
//! una fórmula en n = 0…23 con racionales i128 exactos.
//!
//! **Evaluación por vectores:** cada nodo del árbol se evalúa una sola vez para todos los
//! puntos a la vez (24 «carriles»; dentro de una suma, los 300 pares (n, k)), con bucles
//! simples sobre arrays en lugar de una llamada recursiva por nodo y punto. Es el estilo de
//! Fortran (operaciones sobre arrays enteros); se escribe en Zig porque se enlaza en el mismo
//! proceso y aporta lo que hace falta aquí:
//!
//! - aritmética i128 con detección de desbordamiento (`@mulWithOverflow`…);
//! - tablas de factoriales, Fibonacci, binomiales y carriles de las sumas calculadas en
//!   **tiempo de compilación** (`comptime`), sin inicialización en ejecución.
//!
//! Semántica idéntica a la versión anterior en Rust y a `core/src/eval.rs`: `d == 0` codifica
//! desbordamiento (el valor existe pero no cabe en i128) y `d == −1` indefinido (dominio).
//! Rust comprueba la equivalencia con su evaluador exacto independiente.

const std = @import("std");

pub const Val = extern struct { n: i128, d: i128 };

const OV = Val{ .n = 0, .d = 0 };
const UNDEF = Val{ .n = 0, .d = -1 };
const MIN = std.math.minInt(i128);

inline fn int(n: i128) Val {
    return .{ .n = n, .d = 1 };
}
inline fn isOv(x: Val) bool {
    return x.d == 0;
}
inline fn isUndef(x: Val) bool {
    return x.d == -1;
}
inline fn isZero(x: Val) bool {
    return x.d > 0 and x.n == 0;
}

// ---- tablas en tiempo de compilación ---------------------------------------------------------

const NP = 24;
const BINOM_MAX = 120;
const FIB_MAX = 180;
const FACT_N = 34; // 33! cabe en i128, 34! no
const MAX_BINOM_K: i128 = 10_000; // como core/src/eval.rs

const FACT: [FACT_N]i128 = blk: {
    var t: [FACT_N]i128 = undefined;
    t[0] = 1;
    for (1..FACT_N) |i| t[i] = t[i - 1] * @as(i128, i);
    break :blk t;
};

const FIB: [FIB_MAX + 1]i128 = blk: {
    @setEvalBranchQuota(10_000);
    var t: [FIB_MAX + 1]i128 = undefined;
    t[0] = 0;
    t[1] = 1;
    for (2..FIB_MAX + 1) |i| t[i] = t[i - 1] + t[i - 2];
    break :blk t;
};

const BINOM: [BINOM_MAX + 1][BINOM_MAX + 1]i128 = blk: {
    @setEvalBranchQuota(200_000);
    var t: [BINOM_MAX + 1][BINOM_MAX + 1]i128 = undefined;
    for (0..BINOM_MAX + 1) |n| {
        for (0..BINOM_MAX + 1) |k| t[n][k] = 0;
        t[n][0] = 1;
        for (1..n + 1) |k| t[n][k] = t[n - 1][k - 1] + (if (k < n) t[n - 1][k] else 0);
    }
    break :blk t;
};

/// Carriles de una suma Σ_{k=lo}^{n}: todos los pares (n, k) en orden, y dónde empieza cada n.
fn SumLanes(comptime lo: usize) type {
    const count = blk: {
        var c: usize = 0;
        for (0..NP) |n| c += if (n + 1 > lo) n + 1 - lo else 0;
        break :blk c;
    };
    return struct {
        const len = count;
        const ns: [count]i128 = blk: {
            var a: [count]i128 = undefined;
            var j: usize = 0;
            for (0..NP) |n| for (lo..n + 1) |_| {
                a[j] = n;
                j += 1;
            };
            break :blk a;
        };
        const ks: [count]i128 = blk: {
            var a: [count]i128 = undefined;
            var j: usize = 0;
            for (0..NP) |n| for (lo..n + 1) |k| {
                a[j] = k;
                j += 1;
            };
            break :blk a;
        };
        const start: [NP + 1]usize = blk: {
            var a: [NP + 1]usize = undefined;
            var j: usize = 0;
            for (0..NP) |n| {
                a[n] = j;
                j += if (n + 1 > lo) n + 1 - lo else 0;
            }
            a[NP] = j;
            break :blk a;
        };
    };
}
const S0 = SumLanes(0);
const S1 = SumLanes(1);
pub const MAX_LANES = S0.len; // 300
pub const MAX_DEPTH = 40; // tamaño máximo de un individuo

// ---- racionales i128 ------------------------------------------------------------------------


/// a mod d con a de 128 bits y d de 64 (d ≠ 0).
inline fn umod(a: u128, d: u64) u64 {
    return @intCast(a % d);
}

/// MCD binario de 64 bits (Stein).
fn gcd64(a0: u64, b0: u64) u64 {
    var a = a0;
    var b = b0;
    if (a == 0) return b;
    if (b == 0) return a;
    const k = @ctz(a | b);
    a >>= @intCast(@ctz(a));
    while (true) {
        b >>= @intCast(@ctz(b));
        if (a > b) std.mem.swap(u64, &a, &b);
        b -= a;
        if (b == 0) return a << @intCast(k);
    }
}
fn gcd(a0: u128, b0: u128) u128 {
    var a = a0;
    var b = b0;
    if (a == 0) return b;
    if (b == 0) return a;
    // un paso de Euclides cuando uno cabe en 64 bits (lo habitual: denominador pequeño y
    // numerador grande): deja los dos en 64 bits sin las ~128 vueltas del algoritmo binario
    if ((b >> 64) == 0 and (a >> 64) != 0) return gcd64(@intCast(b), umod(a, @intCast(b)));
    if ((a >> 64) == 0 and (b >> 64) != 0) return gcd64(@intCast(a), umod(b, @intCast(a)));
    if ((a >> 64) == 0) return gcd64(@intCast(a), @intCast(b));
    const k = @ctz(a | b);
    a >>= @intCast(@ctz(a));
    while (true) {
        b >>= @intCast(@ctz(b));
        if (a > b) std.mem.swap(u128, &a, &b);
        b -= a;
        if (b == 0) return a << @intCast(k);
        // con los dos en 64 bits, el resto del bucle en registros de 64 bits
        if ((a >> 64) == 0 and (b >> 64) == 0) {
            var x: u64 = @intCast(a);
            var y: u64 = @intCast(b);
            while (true) {
                y >>= @intCast(@ctz(y));
                if (x > y) std.mem.swap(u64, &x, &y);
                y -= x;
                if (y == 0) return @as(u128, x) << @intCast(k);
            }
        }
    }
}

inline fn cmul(a: i128, b: i128) ?i128 {
    const r = @mulWithOverflow(a, b);
    return if (r[1] != 0) null else r[0];
}
inline fn cadd(a: i128, b: i128) ?i128 {
    const r = @addWithOverflow(a, b);
    return if (r[1] != 0) null else r[0];
}
inline fn cneg(a: i128) ?i128 {
    return if (a == MIN) null else -a;
}

/// n/d (d ≠ 0) normalizado; null en cualquiera → desbordamiento.
fn make(n0: ?i128, d0: ?i128) Val {
    var n = n0 orelse return OV;
    var d = d0 orelse return OV;
    if (d < 0) {
        n = cneg(n) orelse return OV;
        d = cneg(d) orelse return OV;
    }
    if (d == 1) return .{ .n = n, .d = d };
    const g: i128 = @intCast(gcd(@abs(n), @intCast(d)));
    if (g == 1) return .{ .n = n, .d = d };
    return .{ .n = @divTrunc(n, g), .d = @divTrunc(d, g) };
}

fn add(x: Val, o: Val) Val {
    if (isOv(x) or isOv(o)) return OV;
    if (x.d == 1 and o.d == 1) return if (cadd(x.n, o.n)) |s| int(s) else OV;
    const a = cmul(x.n, o.d) orelse return OV;
    const b = cmul(o.n, x.d) orelse return OV;
    return make(cadd(a, b), cmul(x.d, o.d));
}

fn neg(x: Val) Val {
    if (isOv(x)) return OV;
    return if (cneg(x.n)) |n| .{ .n = n, .d = x.d } else OV;
}

fn mul(x: Val, o: Val) Val {
    // 0 · x = 0 aunque x no quepa en i128
    if (isZero(x) or isZero(o)) return int(0);
    if (isOv(x) or isOv(o)) return OV;
    if (x.d == 1 and o.d == 1) return if (cmul(x.n, o.n)) |p| int(p) else OV;
    return make(cmul(x.n, o.n), cmul(x.d, o.d));
}

fn div(x: Val, o: Val) Val {
    if (isZero(o)) return UNDEF;
    if (isZero(x)) return int(0); // 0 / x = 0, también si x desborda
    if (isOv(x) or isOv(o)) return OV;
    if (x.d == 1 and o.d == 1 and !(x.n == MIN and o.n == -1) and @rem(x.n, o.n) == 0)
        return int(@divTrunc(x.n, o.n));
    return make(cmul(x.n, o.d), cmul(x.d, o.n));
}

fn pow(x: Val, e: i128) Val {
    if (isOv(x)) return if (e == 0) int(1) else OV;
    const base = if (e < 0) blk: {
        if (x.n == 0) return UNDEF;
        break :blk make(x.d, x.n);
    } else x;
    if (base.n == 0 or (@abs(base.n) == 1 and base.d == 1)) {
        // 0^e, 1^e, (−1)^e sin bucle
        const v: i128 = if (e == 0) 1 else if (base.n == 0) 0 else if (base.n == 1 or @rem(e, 2) == 0) 1 else -1;
        return int(v);
    }
    if (@abs(e) > 512) return OV;
    var acc = int(1);
    var b = base;
    var k = @abs(e);
    while (k > 0) {
        if (k & 1 == 1) acc = mul(acc, b);
        k >>= 1;
        if (k > 0) b = mul(b, b);
        if (isOv(acc)) return OV;
    }
    return acc;
}

/// Argumento entero: el valor, o `OV`/`UNDEF` para propagar.
inline fn intArg(x: Val) union(enum) { ok: i128, bad: Val } {
    if (isOv(x)) return .{ .bad = OV };
    if (x.d != 1) return .{ .bad = UNDEF };
    return .{ .ok = x.n };
}

fn fact(x: i128) Val {
    if (x < 0) return UNDEF;
    if (x >= FACT_N) return OV;
    return int(FACT[@intCast(x)]);
}

fn fib(x: i128) Val {
    const m = @abs(x);
    if (m > FIB_MAX) return OV;
    const f = FIB[@intCast(m)];
    return int(if (x < 0 and m % 2 == 0) -f else f);
}

/// C(n, k) generalizado; fuera de la tabla, como `eval::binom` (producto exacto o desborda).
fn binom(n: i128, k: i128) Val {
    if (k < 0 or (n >= 0 and k > n)) return int(0);
    if (n >= 0 and n <= BINOM_MAX) return int(BINOM[@intCast(n)][@intCast(k)]);
    if (n < 0) {
        // C(−m, k) = (−1)^k C(m + k − 1, k)
        if (@subWithOverflow(k, n)[1] == 0) {
            const top = k - n - 1;
            if (top >= 0 and top <= BINOM_MAX) {
                const v = BINOM[@intCast(top)][@intCast(k)];
                return int(if (@rem(k, 2) == 0) v else -v);
            }
        }
    }
    // C(−m, k) = (−1)^k C(m + k − 1, m − 1): con m pequeño y k grande, el producto corto
    var top = n;
    var negate = false;
    if (n < 0) {
        const t = @subWithOverflow(k, n);
        if (t[1] != 0) return OV;
        top = t[0] - 1;
        negate = @rem(k, 2) != 0;
    }
    const kk = @min(k, top - k);
    if (kk > MAX_BINOM_K) return OV;
    var acc: i128 = 1;
    var i: i128 = 0;
    while (i < kk) : (i += 1) {
        const f = @subWithOverflow(top, i);
        if (f[1] != 0) return OV;
        acc = cmul(acc, f[0]) orelse return OV;
        acc = @divTrunc(acc, i + 1); // exacta: acc = C(top, i + 1)
    }
    return int(if (negate) -acc else acc);
}

// ---- evaluación por vectores ----------------------------------------------------------------

const Op = enum(u8) { n, k, one, two, three, neg, fact, fib, sum0, sum1, add, sub, mul, div, pow, binom };

const Ctx = struct {
    t: []const u8,
    arena: [*]Val,
};

const EvalError = error{Malformed};

/// Evalúa el subárbol que empieza en `i` en los carriles (ns, ks) y deja el resultado en `out`.
/// Devuelve el índice siguiente al subárbol.
fn eval(c: *const Ctx, i: usize, ns: []const i128, ks: []const i128, out: []Val, depth: usize) EvalError!usize {
    if (i >= c.t.len or depth >= MAX_DEPTH or c.t[i] > @intFromEnum(Op.binom)) return error.Malformed;
    const op: Op = @enumFromInt(c.t[i]);
    switch (op) {
        .n => for (out, ns) |*o, n| {
            o.* = int(n);
        },
        .k => for (out, ks) |*o, k| {
            o.* = int(k);
        },
        .one => @memset(out, int(1)),
        .two => @memset(out, int(2)),
        .three => @memset(out, int(3)),
        .sum0 => return evalSum(S0, c, i, ns, out, depth),
        .sum1 => return evalSum(S1, c, i, ns, out, depth),
        .neg, .fact, .fib => {
            const end = try eval(c, i + 1, ns, ks, out, depth);
            for (out) |*o| {
                if (isUndef(o.*)) continue;
                o.* = switch (op) {
                    .neg => neg(o.*),
                    else => switch (intArg(o.*)) {
                        .bad => |b| b,
                        .ok => |a| if (op == .fact) fact(a) else fib(a),
                    },
                };
            }
            return end;
        },
        else => {
            const j = try eval(c, i + 1, ns, ks, out, depth);
            const rhs = c.arena[depth * MAX_LANES ..][0..out.len];
            const end = try eval(c, j, ns, ks, rhs, depth + 1);
            for (out, rhs) |*o, y| {
                const x = o.*;
                if (isUndef(x) or isUndef(y)) {
                    o.* = UNDEF;
                    continue;
                }
                o.* = switch (op) {
                    .add => add(x, y),
                    .sub => add(x, neg(y)),
                    .mul => mul(x, y),
                    .div => div(x, y),
                    .pow => switch (intArg(y)) {
                        .bad => |b| b,
                        .ok => |e| pow(x, e),
                    },
                    else => blk: {
                        const a = intArg(x);
                        const b = intArg(y);
                        if (a == .ok and b == .ok) break :blk binom(a.ok, b.ok);
                        if ((a == .bad and isUndef(a.bad)) or (b == .bad and isUndef(b.bad))) break :blk UNDEF;
                        break :blk OV;
                    },
                };
            }
            return end;
        },
    }
    return i + 1;
}


/// Σ_{k=lo}^{n} del cuerpo en `i + 1`. Las sumas no se anidan: sus carriles son siempre los
/// pares (n, k) con n = 0…23, y se reducen en orden creciente de k (como el bucle original).
fn evalSum(comptime S: type, c: *const Ctx, i: usize, ns: []const i128, out: []Val, depth: usize) EvalError!usize {
    const body = c.arena[depth * MAX_LANES ..][0..S.len];
    const end = try eval(c, i + 1, &S.ns, &S.ks, body, depth + 1);
    for (out, ns) |*o, n| {
        if (n < 0 or n >= NP) return error.Malformed;
        const un: usize = @intCast(n);
        var acc = int(0);
        for (body[S.start[un]..S.start[un + 1]]) |v| {
            if (isUndef(v)) {
                acc = UNDEF;
                break;
            }
            acc = add(acc, v);
        }
        o.* = acc;
    }
    return end;
}
const TOP_N: [NP]i128 = blk: {
    var a: [NP]i128 = undefined;
    for (0..NP) |n| a[n] = n;
    break :blk a;
};
const TOP_K = [_]i128{0} ** NP;

/// Valores de la fórmula `tree` (códigos de `gp::G`, notación prefija) en n = 0…23. `arena`
/// es memoria de trabajo de `zk_gp_arena_len()` valores. Devuelve 0, o −1 si el árbol está mal
/// formado.
export fn zk_gp_values(tree: [*]const u8, len: usize, arena: [*]Val, out: [*]Val) c_int {
    const c = Ctx{ .t = tree[0..len], .arena = arena };
    const end = eval(&c, 0, &TOP_N, &TOP_K, out[0..NP], 0) catch return -1;
    return if (end == len) 0 else -1;
}

export fn zk_gp_arena_len() usize {
    return MAX_DEPTH * MAX_LANES;
}
