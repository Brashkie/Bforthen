// SPDX-License-Identifier: GPL-3.0-or-later
//
// bf_x86_64.S: kernels de ensamblador x86-64 de Bforthen (sintaxis Intel).
//
// Lo ensambla rustc con `global_asm!` (core/src/arch/x86_64.rs): sin herramientas externas.
// Convención de llamada System V en todas las plataformas (en Rust, `extern "sysv64"`):
// argumentos en rdi, rsi; resultado en rax. Solo se usan registros volátiles.
//
// Todos los kernels se comprueban contra una referencia portable en Rust
// (core/tests/fase11.rs y `bforthen selftest-asm`).

    .text

// ---------------------------------------------------------------------------------
// u64 bf_gcd_u64(u64 a, u64 b)
//
// Máximo común divisor por el algoritmo binario de Stein: solo restas, desplazamientos
// y `bsf`, sin divisiones (una división de 64 bits cuesta 35-90 ciclos).
//
//   gcd(a, 0) = a,  gcd(0, b) = b
//   k = tz(a | b)                      factor 2^k común
//   a >>= tz(a);  b >>= tz(b)          ambos impares
//   repetir:  d = b − a                (ZF: si a = b, el mcd es a)
//             s = tz(d)                tz(d) = tz(|d|): se calcula sin esperar al |·|
//             a = min(a, b)            cmova
//             b = |d| >> s             cmovbe + shr: vuelve a ser impar
//   resultado a << k
//
// Calcular tz(d) antes del valor absoluto acorta la cadena de dependencias de cada vuelta
// (sub → bsf → shr), mientras min y |d| se calculan en paralelo con `bsf`.
// Invariante: gcd(a, b) = gcd(min(a, b), |a − b|), y con a, b impares |a − b| es par.
// ---------------------------------------------------------------------------------
    .globl  bf_gcd_u64
    .p2align 4
bf_gcd_u64:
    test    rdi, rdi
    jz      .Lgcd_ret_b
    test    rsi, rsi
    jz      .Lgcd_ret_a
    mov     r8, rdi
    or      r8, rsi
    bsf     r8, r8              // r8 = k = tz(a | b)
    bsf     rcx, rdi
    shr     rdi, cl             // a impar
    bsf     rcx, rsi
    shr     rsi, cl             // b impar
    .p2align 4
.Lgcd_loop:
    mov     rax, rsi
    sub     rax, rdi            // rax = d = b − a
    jz      .Lgcd_done          // a = b
    bsf     rcx, rax            // s = tz(d)
    mov     rdx, rdi
    sub     rdx, rsi            // rdx = a − b = −d
    cmp     rdi, rsi
    cmova   rdi, rsi            // a = min(a, b)
    cmovbe  rdx, rax            // rdx = |d|      (cmov no altera los flags)
    shr     rdx, cl
    mov     rsi, rdx            // b = |d| >> s   (impar)
    jmp     .Lgcd_loop
.Lgcd_done:
    mov     rax, rdi
    mov     ecx, r8d
    shl     rax, cl             // · 2^k
    ret
.Lgcd_ret_b:
    mov     rax, rsi
    ret
.Lgcd_ret_a:
    mov     rax, rdi
    ret
