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
//! Sin sistema operativo: el tiempo límite y la parada los gestiona Rust con un indicador
//! atómico compartido que el kernel consulta cada 4096 iteraciones.

const MAXR = 128; // términos: 5×5×5 = 125
/// Intentos fallidos seguidos tras los que el esquema se da por atascado.
const DEAD_END = 1 << 14;
const Dirty = u128; // un bit por término

// ---- cuerpo de los coeficientes ---------------------------------------------------------------
//
// La búsqueda es la misma en los enteros (coeficientes −1, 0, 1) y módulo 2 (coeficientes 0, 1):
// solo cambian el factor y sus tres operaciones. Cada cuerpo es un tipo, y el esquema y el paseo
// se generan para cada uno en tiempo de compilación (`comptime`), sin copiar código.

const Fac = struct { p: u32, n: u32 };

inline fn neg(x: Fac) Fac {
    return .{ .p = x.n, .n = x.p };
}

/// σ con x = σ·y (±1), o 0 si no son iguales salvo signo.
inline fn sign(x: Fac, y: Fac) i8 {
    if (x.p == y.p and x.n == y.n) return 1;
    if (x.p == y.n and x.n == y.p) return -1;
    return 0;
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
    inline fn sgn(x: F, y: F) i8 {
        return sign(x, y);
    }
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
};

/// Módulo 2: una máscara; sumar es XOR y nunca se sale del cuerpo, y −x = x.
const GF2 = struct {
    const F = u32;
    const zero: F = 0;
    inline fn sgn(x: F, y: F) i8 {
        return if (x == y) 1 else 0;
    }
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
    fn below(self: *Rng, n: u64) u64 {
        return self.next() % n;
    }
};

fn SchemeOf(comptime K: type) type {
    return struct {
        const Self = @This();
        const Term = [3]K.F;

        t: [MAXR]Term = undefined,
        r: usize = 0,
        dirty: Dirty = 0,

        fn standard(n: usize, m: usize, p: usize) Self {
            var s = Self{};
            for (0..n) |i| for (0..m) |k| for (0..p) |j| {
                s.t[s.r] = .{ K.unit(i * m + k), K.unit(k * p + j), K.unit(i * p + j) };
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
                s.t[s.r] = t;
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
            s.t[i] = s.t[last];
            const was = (s.dirty & bit(last)) != 0;
            s.dirty &= ~(bit(i) | bit(last));
            if (was and i != last) s.dirty |= bit(i);
            s.r = last;
        }

        fn hasZero(s: *const Self, i: usize) bool {
            return K.isZero(s.t[i][0]) or K.isZero(s.t[i][1]) or K.isZero(s.t[i][2]);
        }

        /// Fusiona términos que comparten dos factores (salvo signo) hasta que no quede
        /// ninguno, revisando solo los términos sucios.
        fn reduce(s: *Self) void {
            scan: while (s.dirty != 0) {
                var a: usize = @ctz(s.dirty);
                s.dirty &= ~bit(a);
                var b: usize = 0;
                while (b < s.r) : (b += 1) {
                    if (b == a) continue;
                    for (0..3) |f| {
                        const g = (f + 1) % 3;
                        const h = (f + 2) % 3;
                        const sg = K.sgn(s.t[a][g], s.t[b][g]);
                        if (sg == 0) continue;
                        const sh = K.sgn(s.t[a][h], s.t[b][h]);
                        if (sh == 0) continue;
                        // t_a + t_b = g⊗h⊗(f_a + σ_g σ_h f_b)
                        const merged = K.add(s.t[a][f], s.t[b][f], sg * sh) orelse continue;
                        s.t[a][f] = merged;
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
            var partners: [MAXR]u8 = undefined;
            var signs: [MAXR]i8 = undefined;
            var cnt: usize = 0;
            for (0..r) |b| {
                if (b == a) continue;
                const sg = K.sgn(s.t[a][f], s.t[b][f]);
                if (sg != 0) {
                    partners[cnt] = @intCast(b);
                    signs[cnt] = sg;
                    cnt += 1;
                }
            }
            if (cnt == 0) return false;
            const k: usize = @intCast(rng.below(cnt));
            const b: usize = partners[k];
            const sigma = signs[k];
            const lambda: i8 = if (rng.below(2) == 0) 1 else -1;
            // dos orientaciones: modificar (g de a, h de b) o (h de a, g de b)
            const g: usize, const h: usize = if (rng.below(2) == 0)
                .{ (f + 1) % 3, (f + 2) % 3 }
            else
                .{ (f + 2) % 3, (f + 1) % 3 };
            // u_b = σ·u_a:  t_a + t_b = u_a⊗(g_a + λσ g_b)⊗h_a + u_b⊗g_b⊗(h_b − λ h_a)
            const ga = K.add(s.t[a][g], s.t[b][g], lambda * sigma) orelse return false;
            const hb = K.add(s.t[b][h], s.t[a][h], -lambda) orelse return false;
            s.t[a][g] = ga;
            s.t[b][h] = hb;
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

    const dims = [3]u32{ nm, mp, np };
    var o: usize = 0;
    for (best.t[0..best.r]) |t| {
        for (t, dims) |x, d| {
            for (0..d) |j| {
                out[o] = K.get(x, j);
                o += 1;
            }
        }
    }
    out_flips.* = flips;
    out_restarts.* = restarts;
    return @intCast(best.r);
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

/// Las operaciones de factores del kernel (las mismas funciones `sign` y `combine` que usa la
/// búsqueda), para compararlas con la referencia demostrada en SPARK
/// (`verify/spark/src/bforthen-factors.ads`). Escribe σ con X = σ·Y (o 0) y, si X + λ·Y queda
/// en {−1, 0, 1}, sus máscaras; devuelve 1 en ese caso, 0 si se sale, −1 si la entrada no es
/// válida.
export fn zk_factor_ops(xp: u32, xn: u32, yp: u32, yn: u32, lambda: i32, sign_out: *i32, rp: *u32, rn: *u32) c_int {
    if ((xp & xn) != 0 or (yp & yn) != 0 or (lambda != 1 and lambda != -1)) return -1;
    const x = Fac{ .p = xp, .n = xn };
    const y = Fac{ .p = yp, .n = yn };
    sign_out.* = sign(x, y);
    const r = combine(x, y, @intCast(lambda)) orelse return 0;
    rp.* = r.p;
    rn.* = r.n;
    return 1;
}
