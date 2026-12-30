// SPDX-License-Identifier: GPL-3.0-or-later
//
// zk_v3.zig: los kernels que ganan con AVX2, compilados para x86-64-v3 en una biblioteca aparte
// (build.rs). Rust solo los llama si la CPU tiene todo lo que pide x86-64-v3; si no, usa la
// versión base de zk.zig. Mismo código fuente (cf4.zig), mismo resultado.

const cf4 = @import("cf4.zig");

export fn zk_cf_f64_x4_v3(a: [*]const i64, na: [*]const usize, b: [*]const i64, nb: [*]const usize, out: [*]f64, rel_err: [*]f64, st: [*]c_int) void {
    cf4.cf4(a, na, b, nb, out, rel_err, st);
}
