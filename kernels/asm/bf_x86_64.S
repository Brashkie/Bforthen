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

// ---------------------------------------------------------------------------------
// u64 bf_addmul_1(u64 *r, const u64 *a, u64 n, u64 v)
//
// r[0..n] += a[0..n]·v y devuelve el acarreo (la cifra n). Es el bucle interior del producto
// escolar de enteros grandes (kernels/zig/bignum.zig, base de Karatsuba).
//
// BMI2 + ADX: `mulx` multiplica sin tocar las banderas, y `adcx` / `adox` suman con dos cadenas de
// acarreo independientes (CF y OF): una para la parte alta del producto anterior, otra para r[i].
// Así las dos sumas de cada cifra no esperan la una a la otra. El contador va con `lea` y `jrcxz`,
// que no tocan las banderas. Solo se llama si la CPU tiene BMI2 y ADX (lo comprueba Rust).
//
//   rdi = r, rsi = a, rdx = n, rcx = v
// ---------------------------------------------------------------------------------
    .globl  bf_addmul_1
    .p2align 4
bf_addmul_1:
    mov     r8, rdx             // n
    mov     rdx, rcx            // v, el multiplicando implícito de mulx
    xor     r9d, r9d            // parte alta pendiente = 0; además pone CF = OF = 0
    mov     rcx, r8
    shr     rcx, 2              // bloques de 4 (shr toca las banderas: antes del primer adcx)
    and     r8, 3               // resto
    xor     eax, eax            // CF = OF = 0 otra vez, rax = 0
    jrcxz   .Lam_resto
.Lam_cuatro:
    mulx    r11, r10, [rsi]
    adcx    r10, r9
    adox    r10, [rdi]
    mov     [rdi], r10
    mulx    r9, r10, [rsi + 8]
    adcx    r10, r11
    adox    r10, [rdi + 8]
    mov     [rdi + 8], r10
    mulx    r11, r10, [rsi + 16]
    adcx    r10, r9
    adox    r10, [rdi + 16]
    mov     [rdi + 16], r10
    mulx    r9, r10, [rsi + 24]
    adcx    r10, r11
    adox    r10, [rdi + 24]
    mov     [rdi + 24], r10
    lea     rsi, [rsi + 32]
    lea     rdi, [rdi + 32]
    lea     rcx, [rcx - 1]
    jrcxz   .Lam_resto
    jmp     .Lam_cuatro
.Lam_resto:
    mov     rcx, r8
    jrcxz   .Lam_fin
.Lam_uno:
    mulx    r11, r10, [rsi]
    adcx    r10, r9
    adox    r10, [rdi]
    mov     [rdi], r10
    mov     r9, r11
    lea     rsi, [rsi + 8]
    lea     rdi, [rdi + 8]
    lea     rcx, [rcx - 1]
    jrcxz   .Lam_fin
    jmp     .Lam_uno
.Lam_fin:
    mov     eax, 0              // mov no toca las banderas
    adcx    r9, rax             // + CF pendiente
    adox    r9, rax             // + OF pendiente
    mov     rax, r9
    ret
