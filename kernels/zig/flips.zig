// SPDX-License-Identifier: GPL-3.0-or-later
//! flips.zig: núcleo de la búsqueda de algoritmos de multiplicación de matrices (grafo de
//! flips de Kauers y Moosbauer). Rust lo orquesta en paralelo y **comprueba** cada resultado
//! con las ecuaciones de Brent; este kernel solo busca.
//!
//! Representación: cada factor (coeficientes en {−1, 0, 1}, hasta 32 entradas) son dos
//! máscaras de bits, `p` (entradas +1) y `n` (entradas −1). Así, comparar, negar y sumar
//! factores son unas pocas operaciones de bits, sin memoria dinámica:
//!
//!     x = y         p == p' y n == n'
//!     x = −y        p == n' y n == p'
//!     x + y         se sale de {−1,0,1} si (p & p') | (n & n') ≠ 0; si no, se anulan
//!                   las parejas +1/−1 y se unen el resto.
//!
//! Reducción incremental: un esquema reducido no tiene dos términos fusionables; tras un flip
//! solo pueden fusionarse los términos modificados, así que solo se revisan esos (máscara
//! de «sucios») en lugar de todas las parejas.
//!
//! Columnas y SIMD: el esquema se guarda por columnas (todas las máscaras `p` del factor f
//! seguidas, luego todas las `n`), así que buscar los términos cuyo factor f es ±x es comparar
//! x con 16 términos a la vez y obtener una máscara de bits de «parejas». Buscar pareja para
//! un flip y fusionar términos son operaciones con esas máscaras, en lugar de recorrer los
//! términos uno a uno. El azar y el orden de las parejas son los mismos que en la versión por
//! términos: los resultados no cambian, solo la velocidad.
//!
//! Sin sistema operativo: el tiempo límite y la parada los gestiona Rust con un indicador
//! atómico compartido que el kernel consulta cada 4096 iteraciones.

const MAXR = 128; // términos: 5×5×5 = 125
/// Intentos fallidos seguidos tras los que el esquema se da por atascado.
const DEAD_END = 1 << 14;
const Dirty = u128; // un bit por término

/// Ancho de las comparaciones SIMD (términos por bloque).
const VL = 16;
const Vec = @Vector(VL, u32);
const Lane = [MAXR]u32; // una columna: la misma máscara de un factor en todos los términos

/// Bits de los términos 0..r−1.
inline fn live(r: usize) Dirty {
    return if (r >= MAXR) ~@as(Dirty, 0) else (@as(Dirty, 1) << @intCast(r)) - 1;
}

/// Bit c·VL + j puesto si `lane[c·VL + j] == x` (bloque c).
inline fn eqBlock(lane: *const Lane, c: usize, x: u32) u16 {
    const v: Vec = lane[c * VL ..][0..VL].*;
    return @bitCast(v == @as(Vec, @splat(x)));
}

/// Términos cuyo factor es +x (`pos`) o −x (`neg`, sin los de `pos`).
const Match = struct {
    pos: Dirty,
    neg: Dirty,
    inline fn any(m: Match) Dirty {
        return m.pos | m.neg;
    }
    /// σ del término b (que debe estar en `any`).
    inline fn sigma(m: Match, b: usize) i8 {
        return if ((m.pos >> @intCast(b)) & 1 != 0) 1 else -1;
    }
};

// ---- cuerpo de los coeficientes ---------------------------------------------------------------
//
// La búsqueda es la misma en los enteros (coeficientes −1, 0, 1) y módulo 2 (coeficientes 0, 1):
// solo cambian el factor y sus tres operaciones. Cada cuerpo es un tipo, y el esquema y el paseo
// se generan para cada uno en tiempo de compilación (`comptime`), sin copiar código.

const Fac = struct { p: u32, n: u32 };

inline fn neg(x: Fac) Fac {
    return .{ .p = x.n, .n = x.p };
}

/// x + λ·y (λ = ±1), si todos los coeficientes quedan en {−1, 0, 1}.
inline fn combine(x: Fac, y0: Fac, lambda: i8) ?Fac {
    const y = if (lambda > 0) y0 else neg(y0);
    if (((x.p & y.p) | (x.n & y.n)) != 0) return null;
    const cancel = (x.p & y.n) | (x.n & y.p);
    return .{ .p = (x.p | y.p) & ~cancel, .n = (x.n | y.n) & ~cancel };
}

/// Enteros con coeficientes en {−1, 0, 1}: dos máscaras.
const Z = struct {
    const F = Fac;
    const zero = Fac{ .p = 0, .n = 0 };
    inline fn add(x: F, y: F, lambda: i8) ?F {
        return combine(x, y, lambda);
    }
    inline fn isZero(x: F) bool {
        return (x.p | x.n) == 0;
    }
    inline fn unit(j: usize) F {
        return .{ .p = @as(u32, 1) << @intCast(j), .n = 0 };
    }
    /// Pone el coeficiente j a c; false si c no está en {−1, 0, 1}.
    inline fn set(x: *F, j: usize, c: i8) bool {
        const b = @as(u32, 1) << @intCast(j);
        switch (c) {
            1 => x.p |= b,
            -1 => x.n |= b,
            0 => {},
            else => return false,
        }
        return true;
    }
    inline fn get(x: F, j: usize) i8 {
        const sh: u5 = @intCast(j);
        return @as(i8, @intCast((x.p >> sh) & 1)) - @as(i8, @intCast((x.n >> sh) & 1));
    }

    /// Columnas por factor: `p` y `n`.
    const L = 2;
    inline fn load(w: *const [L]Lane, i: usize) F {
        return .{ .p = w[0][i], .n = w[1][i] };
    }
    inline fn store(w: *[L]Lane, i: usize, x: F) void {
        w[0][i] = x.p;
        w[1][i] = x.n;
    }
    /// Los términos b < r con `sign(x, t_b) = ±1`, por bloques de VL (el mismo criterio que
    /// `sign`: +1 si p = p' y n = n'; −1 si p = n' y n = p' y no es +1).
    inline fn matches(w: *const [L]Lane, x: F, r: usize) Match {
        var pos: Dirty = 0;
        var negm: Dirty = 0;
        var c: usize = 0;
        while (c * VL < r) : (c += 1) {
            const sh: u7 = @intCast(c * VL);
            const pp = eqBlock(&w[0], c, x.p);
            const nn = eqBlock(&w[1], c, x.n);
            const pn = eqBlock(&w[0], c, x.n);
            const np = eqBlock(&w[1], c, x.p);
            pos |= @as(Dirty, pp & nn) << sh;
            negm |= @as(Dirty, pn & np) << sh;
        }
        const l = live(r);
        return .{ .pos = pos & l, .neg = negm & l & ~pos };
    }
};

/// Módulo 2: una máscara; sumar es XOR y nunca se sale del cuerpo, y −x = x.
const GF2 = struct {
    const F = u32;
    const zero: F = 0;
    inline fn add(x: F, y: F, lambda: i8) ?F {
        _ = lambda;
        return x ^ y;
    }
    inline fn isZero(x: F) bool {
        return x == 0;
    }
    inline fn unit(j: usize) F {
        return @as(u32, 1) << @intCast(j);
    }
    /// Pone el coeficiente j a c mod 2 (−1 ≡ 1).
    inline fn set(x: *F, j: usize, c: i8) bool {
        if (c < -1 or c > 1) return false;
        if (c != 0) x.* |= @as(u32, 1) << @intCast(j);
        return true;
    }
    inline fn get(x: F, j: usize) i8 {
        const sh: u5 = @intCast(j);
        return @intCast((x >> sh) & 1);
    }

    /// Una columna por factor.
    const L = 1;
    inline fn load(w: *const [L]Lane, i: usize) F {
        return w[0][i];
    }
    inline fn store(w: *[L]Lane, i: usize, x: F) void {
        w[0][i] = x;
    }
    /// Los términos b < r con t_b = x (módulo 2 no hay signo).
    inline fn matches(w: *const [L]Lane, x: F, r: usize) Match {
        var pos: Dirty = 0;
        var c: usize = 0;
        while (c * VL < r) : (c += 1) {
            pos |= @as(Dirty, eqBlock(&w[0], c, x)) << @intCast(c * VL);
        }
        return .{ .pos = pos & live(r), .neg = 0 };
    }
};

/// Módulo 3: las mismas dos máscaras que en los enteros (coeficientes −1, 0, 1 ≡ 2, 0, 1), pero
/// sumar nunca se sale del cuerpo: 1 + 1 ≡ −1 y −1 − 1 ≡ 1. Así caben algoritmos con coeficientes
/// como 1/2 ≡ −1 (mod 3), imposibles módulo 2. Rust los levanta después a los racionales (3-ádicos).
const GF3 = struct {
    const F = Fac;
    const zero = Fac{ .p = 0, .n = 0 };
    inline fn add(x: F, y0: F, lambda: i8) ?F {
        const y = if (lambda > 0) y0 else neg(y0);
        const xz = ~(x.p | x.n);
        const yz = ~(y.p | y.n);
        return .{
            // 1 + 0, 0 + 1, −1 + −1
            .p = (x.p & yz) | (y.p & xz) | (x.n & y.n),
            // −1 + 0, 0 + −1, 1 + 1
            .n = (x.n & yz) | (y.n & xz) | (x.p & y.p),
        };
    }
    const isZero = Z.isZero;
    const unit = Z.unit;
    const set = Z.set;
    const get = Z.get;
    const L = Z.L;
    const load = Z.load;
    const store = Z.store;
    const matches = Z.matches;
};

inline fn bit(i: usize) Dirty {
    return @as(Dirty, 1) << @intCast(i);
}

/// xorshift64*, la misma secuencia que `core/src/rng.rs`.
const Rng = struct {
    s: u64,
    fn init(seed: u64) Rng {
        return .{ .s = (seed ^ 0x9E37_79B9_7F4A_7C15) | 1 };
    }
    fn next(self: *Rng) u64 {
        var x = self.s;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.s = x;
        return x *% 0x2545_F491_4F6C_DD1D;
    }
    /// Entero en [0, n): la parte alta de x·n (Lemire), una multiplicación en lugar de una
    /// división de 64 bits (`%`), que en x86 cuesta 40–90 ciclos y se pagaba 5 veces por flip.
    fn below(self: *Rng, n: u64) u64 {
        return @intCast((@as(u128, self.next()) * n) >> 64);
    }
};

fn SchemeOf(comptime K: type) type {
    return struct {
        const Self = @This();
        const Term = [3]K.F;

        /// w[f]: las columnas del factor f (u, v, w) de todos los términos. A cero de entrada,
        /// para que los bloques SIMD nunca lean memoria sin definir (lo que hay más allá de r
        /// se descarta con `live`).
        w: [3][K.L]Lane = [_][K.L]Lane{[_]Lane{[_]u32{0} ** MAXR} ** K.L} ** 3,
        r: usize = 0,
        dirty: Dirty = 0,

        inline fn get(s: *const Self, i: usize, f: usize) K.F {
            return K.load(&s.w[f], i);
        }
        inline fn put(s: *Self, i: usize, f: usize, x: K.F) void {
            K.store(&s.w[f], i, x);
        }
        inline fn setTerm(s: *Self, i: usize, t: Term) void {
            for (t, 0..) |x, f| s.put(i, f, x);
        }
        /// Términos cuyo factor f es ±(factor f del término a).
        inline fn partners(s: *const Self, a: usize, f: usize) Match {
            return K.matches(&s.w[f], s.get(a, f), s.r);
        }

        fn standard(n: usize, m: usize, p: usize) Self {
            var s = Self{};
            for (0..n) |i| for (0..m) |k| for (0..p) |j| {
                s.setTerm(s.r, .{ K.unit(i * m + k), K.unit(k * p + j), K.unit(i * p + j) });
                s.r += 1;
            };
            return s;
        }

        /// Esquema desde coeficientes (término a término: u, v, w), ya reducido. `null` si algún
        /// coeficiente no está en {−1, 0, 1} o hay demasiados términos.
        fn fromCoefs(c: [*]const i8, rank: u32, dims: [3]u32) ?Self {
            if (rank > MAXR) return null;
            var s = Self{};
            var o: usize = 0;
            for (0..rank) |_| {
                var t: Term = undefined;
                for (&t, dims) |*x, d| {
                    x.* = K.zero;
                    for (0..d) |j| {
                        if (!K.set(x, j, c[o])) return null;
                        o += 1;
                    }
                }
                s.setTerm(s.r, t);
                s.dirty |= bit(s.r);
                s.r += 1;
                if (s.hasZero(s.r - 1)) s.remove(s.r - 1);
            }
            s.reduce();
            return s;
        }

        /// Quita el término i (el último ocupa su lugar, con su marca de sucio).
        fn remove(s: *Self, i: usize) void {
            const last = s.r - 1;
            for (&s.w) |*cols| for (cols) |*lane| {
                lane[i] = lane[last];
            };
            const was = (s.dirty & bit(last)) != 0;
            s.dirty &= ~(bit(i) | bit(last));
            if (was and i != last) s.dirty |= bit(i);
            s.r = last;
        }

        fn hasZero(s: *const Self, i: usize) bool {
            return K.isZero(s.get(i, 0)) or K.isZero(s.get(i, 1)) or K.isZero(s.get(i, 2));
        }

        /// Fusiona términos que comparten dos factores (salvo signo) hasta que no quede
        /// ninguno, revisando solo los términos sucios. Las parejas posibles del término a
        /// salen de tres máscaras (una por factor): las que coinciden en dos factores. Se
        /// prueban en orden creciente de b y de f, como el recorrido término a término.
        fn reduce(s: *Self) void {
            scan: while (s.dirty != 0) {
                var a: usize = @ctz(s.dirty);
                s.dirty &= ~bit(a);
                const ms = [3]Match{ s.partners(a, 0), s.partners(a, 1), s.partners(a, 2) };
                const e0 = ms[0].any();
                const e1 = ms[1].any();
                const e2 = ms[2].any();
                var cand = ((e0 & e1) | (e0 & e2) | (e1 & e2)) & ~bit(a);
                while (cand != 0) {
                    const b: usize = @ctz(cand);
                    cand &= cand - 1;
                    for (0..3) |f| {
                        const g = (f + 1) % 3;
                        const h = (f + 2) % 3;
                        const both = ms[g].any() & ms[h].any();
                        if ((both >> @intCast(b)) & 1 == 0) continue;
                        const sg = ms[g].sigma(b);
                        const sh = ms[h].sigma(b);
                        // t_a + t_b = g⊗h⊗(f_a + σ_g σ_h f_b)
                        const merged = K.add(s.get(a, f), s.get(b, f), sg * sh) orelse continue;
                        s.put(a, f, merged);
                        const moved = a == s.r - 1; // el último pasa al hueco de b
                        s.remove(b);
                        if (moved) a = b;
                        if (K.isZero(merged)) {
                            s.remove(a);
                        } else {
                            s.dirty |= bit(a);
                        }
                        continue :scan;
                    }
                }
            }
        }

        /// Un flip aleatorio (misma elección de azar que la versión original en Rust).
        fn flip(s: *Self, rng: *Rng) bool {
            const r = s.r;
            if (r < 2) return false;
            const a: usize = @intCast(rng.below(r));
            const f: usize = @intCast(rng.below(3));
            const ms = s.partners(a, f);
            var any = ms.any() & ~bit(a);
            const cnt: usize = @popCount(any);
            if (cnt == 0) return false;
            // la k-ésima pareja en orden creciente
            var k: usize = @intCast(rng.below(cnt));
            while (k > 0) : (k -= 1) any &= any - 1;
            const b: usize = @ctz(any);
            const sigma = ms.sigma(b);
            const lambda: i8 = if (rng.below(2) == 0) 1 else -1;
            // dos orientaciones: modificar (g de a, h de b) o (h de a, g de b)
            const g: usize, const h: usize = if (rng.below(2) == 0)
                .{ (f + 1) % 3, (f + 2) % 3 }
            else
                .{ (f + 2) % 3, (f + 1) % 3 };
            // u_b = σ·u_a:  t_a + t_b = u_a⊗(g_a + λσ g_b)⊗h_a + u_b⊗g_b⊗(h_b − λ h_a)
            const ga = K.add(s.get(a, g), s.get(b, g), lambda * sigma) orelse return false;
            const hb = K.add(s.get(b, h), s.get(a, h), -lambda) orelse return false;
            s.put(a, g, ga);
            s.put(b, h, hb);
            s.dirty |= bit(a) | bit(b);
            // un factor nulo anula el término (primero el índice mayor, para no mover el otro)
            const hi = @max(a, b);
            const lo = @min(a, b);
            if (s.hasZero(hi)) s.remove(hi);
            if (s.hasZero(lo)) s.remove(lo);
            return true;
        }
    };
}

/// El paseo, igual para los dos cuerpos (ver `zk_flip_walk`).
fn walk(
    comptime K: type,
    n: u32,
    m: u32,
    p: u32,
    target: u32,
    seed: u64,
    max_flips: u64,
    plateau: u64,
    start_coefs: [*]const i8,
    start_rank: u32,
    stop: *u32,
    out: [*]i8,
    out_flips: *u64,
    out_restarts: *u64,
) c_int {
    const S = SchemeOf(K);
    const nm = n * m;
    const mp = m * p;
    const np = n * p;
    if (n == 0 or m == 0 or p == 0 or nm > 32 or mp > 32 or np > 32 or n * m * p > MAXR) return -1;

    var rng = Rng.init(seed);
    const start = if (start_rank == 0)
        S.standard(n, m, p)
    else
        S.fromCoefs(start_coefs, start_rank, .{ nm, mp, np }) orelse return -1;
    var cur = start;
    var best = start;
    var flips: u64 = 0;
    var restarts: u64 = 0;
    var since: u64 = 0;
    var fails: u64 = 0;
    var iters: u64 = 0;
    const max_iters = max_flips *| 50;
    while (flips < max_flips and best.r > target and iters < max_iters) {
        if (iters % 4096 == 0 and @atomicLoad(u32, stop, .monotonic) != 0) break;
        iters += 1;
        if (cur.flip(&rng)) {
            flips += 1;
            since += 1;
            fails = 0;
        } else {
            fails += 1;
        }
        cur.reduce();
        if (cur.r < best.r) {
            best = cur;
            since = 0;
        }
        // meseta sin mejora, o esquema sin flips posibles (ningún par de términos comparte un
        // factor: todos los intentos fallan y `since` ya no avanzaría): volver a empezar
        if (since > plateau or fails > DEAD_END) {
            cur = start;
            restarts += 1;
            since = 0;
            fails = 0;
        }
    }
    if (best.r <= target) @atomicStore(u32, stop, 1, .monotonic);

    writeOut(K, &best, .{ nm, mp, np }, out);
    out_flips.* = flips;
    out_restarts.* = restarts;
    return @intCast(best.r);
}

/// Escribe el esquema `s` en `out`, término a término (u, v, w), como lo lee Rust.
fn writeOut(comptime K: type, s: anytype, dims: [3]u32, out: [*]i8) void {
    var o: usize = 0;
    for (0..s.r) |i| {
        for (dims, 0..) |d, f| {
            const x = s.get(i, f);
            for (0..d) |j| {
                out[o] = K.get(x, j);
                o += 1;
            }
        }
    }
}

/// Paseo **aleatorio** desde `start` (sin objetivo ni reinicios): `want` flips sobre los enteros
/// (cada flip conserva exacta la multiplicación) con reducciones, y escribe en `out` el esquema
/// **donde termina**, no el mejor visto. Da algoritmos distintos con los mismos productos (o
/// menos) que el de partida: puntos de partida nuevos para otras búsquedas. Devuelve el rango, o
/// −1 si las dimensiones no caben o `start` no es válido.
export fn zk_flip_wander(n: u32, m: u32, p: u32, seed: u64, want: u64, start_coefs: [*]const i8, start_rank: u32, out: [*]i8, out_flips: *u64) c_int {
    return wander(Z, n, m, p, seed, want, start_coefs, start_rank, out, out_flips);
}

/// Igual que `zk_flip_wander`, **módulo 3**.
export fn zk_flip_wander_gf3(n: u32, m: u32, p: u32, seed: u64, want: u64, start_coefs: [*]const i8, start_rank: u32, out: [*]i8, out_flips: *u64) c_int {
    return wander(GF3, n, m, p, seed, want, start_coefs, start_rank, out, out_flips);
}

fn wander(comptime K: type, n: u32, m: u32, p: u32, seed: u64, want: u64, start_coefs: [*]const i8, start_rank: u32, out: [*]i8, out_flips: *u64) c_int {
    const S = SchemeOf(K);
    const nm = n * m;
    const mp = m * p;
    const np = n * p;
    if (n == 0 or m == 0 or p == 0 or nm > 32 or mp > 32 or np > 32 or start_rank == 0 or start_rank > MAXR) return -1;
    var cur = S.fromCoefs(start_coefs, start_rank, .{ nm, mp, np }) orelse return -1;
    var rng = Rng.init(seed);
    var flips: u64 = 0;
    var iters: u64 = 0;
    const max_iters = want *| 50;
    while (flips < want and iters < max_iters) : (iters += 1) {
        if (cur.flip(&rng)) flips += 1;
        cur.reduce();
    }
    writeOut(K, &cur, .{ nm, mp, np }, out);
    out_flips.* = flips;
    return @intCast(cur.r);
}

/// Paseo por el grafo de flips desde el algoritmo trivial n×m por m×p, hasta llegar a
/// `target` productos, agotar `max_flips` o ver `stop` ≠ 0. Si en `plateau` flips no baja el
/// rango, vuelve a empezar. Al llegar al objetivo pone `stop` = 1 (para los demás hilos).
///
/// Con `start_rank` > 0, parte de (y reinicia en) el esquema `start` (mismo formato que `out`)
/// en lugar del algoritmo trivial: p. ej. un producto de Kronecker de algoritmos conocidos.
///
/// Escribe el mejor esquema en `out` (rango × (nm + mp + np) coeficientes, término a término:
/// u, v, w) y devuelve su rango, o −1 si las dimensiones no caben.
export fn zk_flip_walk(n: u32, m: u32, p: u32, target: u32, seed: u64, max_flips: u64, plateau: u64, start_coefs: [*]const i8, start_rank: u32, stop: *u32, out: [*]i8, out_flips: *u64, out_restarts: *u64) c_int {
    return walk(Z, n, m, p, target, seed, max_flips, plateau, start_coefs, start_rank, stop, out, out_flips, out_restarts);
}

/// Igual que `zk_flip_walk` pero **módulo 2**: coeficientes 0/1 (un −1 de `start` cuenta como 1)
/// y el resultado multiplica bien módulo 2. Rust lo levanta después a los enteros.
export fn zk_flip_walk_gf2(n: u32, m: u32, p: u32, target: u32, seed: u64, max_flips: u64, plateau: u64, start_coefs: [*]const i8, start_rank: u32, stop: *u32, out: [*]i8, out_flips: *u64, out_restarts: *u64) c_int {
    return walk(GF2, n, m, p, target, seed, max_flips, plateau, start_coefs, start_rank, stop, out, out_flips, out_restarts);
}

/// Igual que `zk_flip_walk` pero **módulo 3**: coeficientes −1, 0, 1 leídos mod 3; el resultado
/// multiplica bien módulo 3.
export fn zk_flip_walk_gf3(n: u32, m: u32, p: u32, target: u32, seed: u64, max_flips: u64, plateau: u64, start_coefs: [*]const i8, start_rank: u32, stop: *u32, out: [*]i8, out_flips: *u64, out_restarts: *u64) c_int {
    return walk(GF3, n, m, p, target, seed, max_flips, plateau, start_coefs, start_rank, stop, out, out_flips, out_restarts);
}

// ---- grafo de flips con simetría cíclica (Moosbauer y Poole, 2025) ----------------------------
//
// Para matrices n×n, con la tercera matriz traspuesta (C = Wᵀ), el tensor de la multiplicación es
// invariante bajo σ: A⊗B⊗C ↦ B⊗C⊗A. Un esquema invariante se compone de órbitas de tres términos
// {t, σt, σ²t}, guardadas por un representante, y de términos fijos X⊗X⊗X. Un flip entre dos
// órbitas distintas hace a la vez el flip de (t_a, t_b), (σt_a, σt_b) y (σ²t_a, σ²t_b): el
// esquema sigue siendo invariante y correcto, y cada flip cuenta por tres. Solo módulo 2.
//
// Las tres rotaciones de una órbita tienen en la posición f, entre todas, los tres factores del
// representante: la órbita b es pareja de x en la posición f si **alguno** de sus factores es x
// (y se gira para ponerlo en f). Los términos fijos no participan en los flips (como en el
// artículo); un representante que queda de la forma X⊗X⊗X pasa a término fijo (3·t ≡ t mod 2).

const MAXFIX = 64;

/// Esquema simétrico módulo 2: representantes de órbitas por columnas (A, B, C) y términos fijos.
const Sym = struct {
    w: [3]Lane = [_]Lane{[_]u32{0} ** MAXR} ** 3,
    r: usize = 0, // órbitas
    fixed: [MAXFIX]u32 = [_]u32{0} ** MAXFIX,
    nf: usize = 0,
    dirty: Dirty = 0,

    /// Productos del esquema expandido.
    fn rank(s: *const Sym) usize {
        return 3 * s.r + s.nf;
    }
    inline fn get(s: *const Sym, i: usize, f: usize) u32 {
        return s.w[f][i];
    }
    inline fn put(s: *Sym, i: usize, f: usize, x: u32) void {
        s.w[f][i] = x;
    }
    fn add(s: *Sym, t: [3]u32) void {
        for (t, 0..) |x, f| s.put(s.r, f, x);
        s.dirty |= bit(s.r);
        s.r += 1;
    }
    /// El representante i pasa a σ^ρ de sí mismo: posición f ← posición (f + ρ) mod 3.
    fn rotate(s: *Sym, i: usize, rho: usize) void {
        if (rho == 0) return;
        const t = [3]u32{ s.get(i, 0), s.get(i, 1), s.get(i, 2) };
        for (0..3) |f| s.put(i, f, t[(f + rho) % 3]);
    }
    fn remove(s: *Sym, i: usize) void {
        const last = s.r - 1;
        for (&s.w) |*lane| lane[i] = lane[last];
        const was = (s.dirty & bit(last)) != 0;
        s.dirty &= ~(bit(i) | bit(last));
        if (was and i != last) s.dirty |= bit(i);
        s.r = last;
    }
    /// Suma (mod 2) un término fijo X⊗X⊗X: si ya estaba, se anulan los dos.
    fn toggleFixed(s: *Sym, x: u32) bool {
        for (s.fixed[0..s.nf], 0..) |y, i| if (y == x) {
            s.nf -= 1;
            s.fixed[i] = s.fixed[s.nf];
            return true;
        };
        if (s.nf == MAXFIX) return false;
        s.fixed[s.nf] = x;
        s.nf += 1;
        return true;
    }
    /// Tras modificar el representante i: fuera si tiene un factor nulo; a término fijo si es
    /// X⊗X⊗X; si no, queda marcado para la reducción.
    fn settle(s: *Sym, i: usize) void {
        const a = s.get(i, 0);
        const b = s.get(i, 1);
        const c = s.get(i, 2);
        if (a == 0 or b == 0 or c == 0) {
            s.remove(i);
        } else if (a == b and b == c and s.toggleFixed(a)) {
            s.remove(i);
        } else {
            s.dirty |= bit(i);
        }
    }
    /// Órbitas (≠ a) con algún factor igual a x: máscara por cada columna.
    inline fn holders(s: *const Sym, x: u32) [3]Dirty {
        var m = [3]Dirty{ 0, 0, 0 };
        var c: usize = 0;
        while (c * VL < s.r) : (c += 1) {
            const sh: u7 = @intCast(c * VL);
            for (0..3) |f| m[f] |= @as(Dirty, eqBlock(&s.w[f], c, x)) << sh;
        }
        const l = live(s.r);
        for (&m) |*v| v.* &= l;
        return m;
    }

    /// Fusiona órbitas con una rotación que comparte dos factores (t_a + σ^ρ t_b = g⊗h⊗(x_a + x_b)
    /// y lo mismo en las otras dos rotaciones), revisando solo los representantes sucios.
    fn reduce(s: *Sym) void {
        scan: while (s.dirty != 0) {
            var a: usize = @ctz(s.dirty);
            s.dirty &= ~bit(a);
            // eq[f][c]: órbitas cuya columna c es igual al factor f de a
            const eq = [3][3]Dirty{ s.holders(s.get(a, 0)), s.holders(s.get(a, 1)), s.holders(s.get(a, 2)) };
            for (0..3) |rho| {
                const m0 = eq[0][rho % 3];
                const m1 = eq[1][(1 + rho) % 3];
                const m2 = eq[2][(2 + rho) % 3];
                const cand = ((m0 & m1) | (m0 & m2) | (m1 & m2)) & ~bit(a);
                if (cand == 0) continue;
                const b: usize = @ctz(cand);
                const ms = [3]Dirty{ m0, m1, m2 };
                // la posición que no coincide (si coinciden las tres, cualquiera: se anulan)
                var f: usize = 0;
                while (f < 3) : (f += 1) {
                    if ((ms[(f + 1) % 3] >> @intCast(b)) & ((ms[(f + 2) % 3] >> @intCast(b))) & 1 != 0) break;
                }
                s.rotate(b, rho);
                s.put(a, f, s.get(a, f) ^ s.get(b, f));
                const moved = a == s.r - 1;
                s.remove(b);
                if (moved) a = b;
                s.settle(a);
                continue :scan;
            }
        }
    }

    /// Un flip aleatorio entre dos órbitas.
    fn flip(s: *Sym, rng: *Rng) bool {
        if (s.r < 2) return false;
        const a: usize = @intCast(rng.below(s.r));
        const f: usize = @intCast(rng.below(3));
        const x = s.get(a, f);
        const m = s.holders(x);
        var any = (m[0] | m[1] | m[2]) & ~bit(a);
        const cnt: usize = @popCount(any);
        if (cnt == 0) return false;
        var k: usize = @intCast(rng.below(cnt));
        while (k > 0) : (k -= 1) any &= any - 1;
        const b: usize = @ctz(any);
        // girar b para que su factor x quede en la posición f
        var c: usize = 0;
        while ((m[c] >> @intCast(b)) & 1 == 0) c += 1;
        s.rotate(b, (c + 3 - f) % 3);
        const g: usize, const h: usize = if (rng.below(2) == 0)
            .{ (f + 1) % 3, (f + 2) % 3 }
        else
            .{ (f + 2) % 3, (f + 1) % 3 };
        // x⊗g_a⊗h_a + x⊗g_b⊗h_b = x⊗(g_a + g_b)⊗h_a + x⊗g_b⊗(h_b + h_a)
        s.put(a, g, s.get(a, g) ^ s.get(b, g));
        s.put(b, h, s.get(b, h) ^ s.get(a, h));
        s.settle(@max(a, b));
        s.settle(@min(a, b));
        return true;
    }

    /// Transición «plus» (sube el rango en 3 para salir de una meseta):
    /// A⊗B⊗C + A′⊗B′⊗C′ = (A − A′)⊗B⊗C + A′⊗B⊗(C + C′) + A′⊗(B′ − B)⊗C′.
    fn plus(s: *Sym, rng: *Rng) bool {
        if (s.r < 2 or s.r >= MAXR) return false;
        const a: usize = @intCast(rng.below(s.r));
        var b: usize = @intCast(rng.below(s.r - 1));
        if (b >= a) b += 1;
        s.rotate(b, @intCast(rng.below(3)));
        const f: usize = @intCast(rng.below(3));
        const g: usize, const h: usize = if (rng.below(2) == 0)
            .{ (f + 1) % 3, (f + 2) % 3 }
        else
            .{ (f + 2) % 3, (f + 1) % 3 };
        var t: [3]u32 = undefined;
        t[f] = s.get(b, f);
        t[g] = s.get(a, g);
        t[h] = s.get(a, h) ^ s.get(b, h);
        s.put(a, f, s.get(a, f) ^ s.get(b, f));
        s.put(b, g, s.get(b, g) ^ s.get(a, g));
        s.add(t);
        s.settle(s.r - 1);
        s.settle(@max(a, b));
        s.settle(@min(a, b));
        return true;
    }

    /// Punto de partida (definición 6 del artículo): con la partición `part` de la diagonal
    /// (part[i] = grupo de i), un término fijo (Σ_{i∈P} e_ii)^⊗3 por grupo, y el resto del
    /// tensor (mod 2) en términos de la base: e_ij⊗e_jk⊗e_ki con i, j, k no todos iguales, y las
    /// correcciones e_ii⊗e_jj⊗e_kk con i, j, k en el mismo grupo y no todos iguales.
    fn start(n: usize, part: [*]const u8) Sym {
        var s = Sym{};
        const e = struct {
            fn at(nn: usize, i: usize, j: usize) u32 {
                return @as(u32, 1) << @intCast(i * nn + j);
            }
        }.at;
        for (0..n) |i| for (0..n) |j| for (0..n) |k| {
            if (i == j and j == k) continue;
            // un representante por órbita: la rotación (i, j, k) lexicográficamente menor
            const lo = (i < j or (i == j and j < k)) and (i < k or (i == k and j <= i));
            if (!lo) continue;
            s.add(.{ e(n, i, j), e(n, j, k), e(n, k, i) });
            if (part[i] == part[j] and part[j] == part[k])
                s.add(.{ e(n, i, i), e(n, j, j), e(n, k, k) });
        };
        var groups: u32 = 0;
        for (0..n) |i| groups |= @as(u32, 1) << @intCast(part[i]);
        while (groups != 0) : (groups &= groups - 1) {
            const g: u32 = @ctz(groups);
            var x: u32 = 0;
            for (0..n) |i| if (part[i] == g) {
                x |= e(n, i, i);
            };
            _ = s.toggleFixed(x);
        }
        s.dirty = live(s.r);
        s.reduce();
        return s;
    }
};

/// Traspuesta de una matriz n×n guardada por filas en una máscara.
fn transpose(x: u32, n: usize) u32 {
    var y: u32 = 0;
    for (0..n) |i| for (0..n) |j| {
        if ((x >> @intCast(i * n + j)) & 1 != 0) y |= @as(u32, 1) << @intCast(j * n + i);
    };
    return y;
}

/// La traspuesta que usa la búsqueda simétrica, para compararla con la referencia demostrada en
/// SPARK (`Bforthen.Factors.Transpose`). −1 si n no está en 1..5.
export fn zk_transpose(x: u32, n: u32, out: *u32) c_int {
    if (n == 0 or n > 5) return -1;
    out.* = transpose(x, n);
    return 0;
}

/// Paseo por el grafo de flips **simétrico** (Z₃) para n×n por n×n, módulo 2, desde la partición
/// `part` de la diagonal (n valores; grupos < 32). Cada `plus_every` flips sin bajar el rango hace
/// una transición «plus»; tras `plateau` flips sin mejora vuelve a empezar. Escribe el mejor
/// esquema **expandido** (los tres términos de cada órbita y los fijos, con la tercera matriz sin
/// trasponer: el mismo formato que `zk_flip_walk_gf2`) y devuelve su rango, o −1.
export fn zk_flip_walk_sym(n: u32, part: [*]const u8, target: u32, seed: u64, max_flips: u64, plateau: u64, plus_every: u64, stop: *u32, out: [*]i8, out_flips: *u64, out_restarts: *u64) c_int {
    if (n == 0 or n * n > 32) return -1;
    for (0..n) |i| if (part[i] >= 32) return -1;
    const nn: usize = n * n;
    const begin = Sym.start(n, part);
    if (begin.r > MAXR) return -1;
    var rng = Rng.init(seed);
    var cur = begin;
    var best = begin;
    var flips: u64 = 0;
    var restarts: u64 = 0;
    var since: u64 = 0; // flips desde la última mejora
    var since_plus: u64 = 0;
    var fails: u64 = 0;
    var iters: u64 = 0;
    const max_iters = max_flips *| 50;
    var best_here = cur.rank(); // mejor rango de este tramo (desde el último reinicio)
    while (flips < max_flips and best.rank() > target and iters < max_iters) {
        if (iters % 4096 == 0 and @atomicLoad(u32, stop, .monotonic) != 0) break;
        iters += 1;
        if (cur.flip(&rng)) {
            flips += 1;
            since += 1;
            since_plus += 1;
            fails = 0;
        } else {
            fails += 1;
        }
        cur.reduce();
        if (cur.rank() < best_here) {
            best_here = cur.rank();
            since = 0;
            since_plus = 0;
            if (cur.rank() < best.rank()) best = cur;
        }
        if (since > plateau or fails > DEAD_END) {
            cur = begin;
            best_here = cur.rank();
            restarts += 1;
            since = 0;
            since_plus = 0;
            fails = 0;
        } else if (since_plus > plus_every) {
            _ = cur.plus(&rng);
            cur.reduce();
            since_plus = 0;
        }
    }
    if (best.rank() <= target) @atomicStore(u32, stop, 1, .monotonic);

    var o: usize = 0;
    const emit = struct {
        fn f(dst: [*]i8, pos: *usize, x: u32, len: usize) void {
            for (0..len) |j| {
                dst[pos.*] = @intCast((x >> @intCast(j)) & 1);
                pos.* += 1;
            }
        }
    }.f;
    for (0..best.r) |i| for (0..3) |rho| {
        const t = [3]u32{ best.get(i, rho % 3), best.get(i, (1 + rho) % 3), best.get(i, (2 + rho) % 3) };
        emit(out, &o, t[0], nn);
        emit(out, &o, t[1], nn);
        emit(out, &o, transpose(t[2], n), nn);
    };
    for (best.fixed[0..best.nf]) |x| {
        emit(out, &o, x, nn);
        emit(out, &o, x, nn);
        emit(out, &o, transpose(x, n), nn);
    }
    out_flips.* = flips;
    out_restarts.* = restarts;
    return @intCast(best.rank());
}

/// σ de la pareja (x, y) calculado por la búsqueda SIMD de `K.matches`: y se coloca en el
/// carril `slot` de una columna de `r` términos (slot < r ≤ MAXR) rellena con factores que no
/// son ±x, y se lee el bit de `slot`. Si aparece algún otro bit, devuelve 2 (error del kernel).
fn laneSign(comptime K: type, x: K.F, y: K.F, slot: u32, r: u32) i32 {
    var w: [K.L]Lane = [_]Lane{[_]u32{0} ** MAXR} ** K.L;
    // relleno: el factor «x con un coeficiente más»; nunca es ±x (alguno de sus coeficientes
    // no nulos no está en x), así que no puede dar pareja
    var junk = x;
    for (0..32) |j| {
        if (K.get(x, j) == 0) {
            _ = K.set(&junk, j, 1);
            break;
        }
    }
    for (0..MAXR) |i| K.store(&w, i, if (i == slot) y else junk);
    const m = K.matches(&w, x, r);
    const others = m.any() & ~bit(slot);
    // con x completo (32 coeficientes no nulos) el relleno puede coincidir: no se comprueba
    if (others != 0 and !isFull(K, x)) return 2;
    if ((m.pos >> @intCast(slot)) & 1 != 0) return 1;
    if ((m.neg >> @intCast(slot)) & 1 != 0) return -1;
    return 0;
}

fn isFull(comptime K: type, x: K.F) bool {
    for (0..32) |j| if (K.get(x, j) == 0) return false;
    return true;
}

/// Las operaciones de factores del kernel (las mismas que usa la búsqueda: la pareja por
/// carriles SIMD y `combine`), para compararlas con la referencia demostrada en SPARK
/// (`verify/spark/src/bforthen-factors.ads`). Escribe σ con X = σ·Y (o 0) y, si X + λ·Y queda
/// en {−1, 0, 1}, sus máscaras; devuelve 1 en ese caso, 0 si se sale, −1 si la entrada no es
/// válida. `slot` y `r` eligen el carril y el número de términos de la columna de prueba.
export fn zk_factor_ops(xp: u32, xn: u32, yp: u32, yn: u32, lambda: i32, slot: u32, r: u32, sign_out: *i32, rp: *u32, rn: *u32) c_int {
    if ((xp & xn) != 0 or (yp & yn) != 0 or (lambda != 1 and lambda != -1)) return -1;
    if (slot >= r or r > MAXR) return -1;
    const x = Fac{ .p = xp, .n = xn };
    const y = Fac{ .p = yp, .n = yn };
    sign_out.* = laneSign(Z, x, y, slot, r);
    const res = combine(x, y, @intCast(lambda)) orelse return 0;
    rp.* = res.p;
    rn.* = res.n;
    return 1;
}

/// Lo mismo módulo 2: escribe 1 si X = Y según el carril SIMD (0 si no, 2 si el kernel marca
/// otro carril) y devuelve X + Y (XOR), o −1 si `slot`/`r` no son válidos.
export fn zk_factor_ops_gf2(x: u32, y: u32, slot: u32, r: u32, same_out: *i32, sum_out: *u32) c_int {
    if (slot >= r or r > MAXR) return -1;
    same_out.* = laneSign(GF2, x, y, slot, r);
    sum_out.* = GF2.add(x, y, 1).?;
    return 1;
}
