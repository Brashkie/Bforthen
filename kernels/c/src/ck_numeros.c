// SPDX-License-Identifier: GPL-3.0-or-later
/*
 * ck_numeros.c: teoría de números y algoritmos clásicos sobre enteros de 64 bits
 * (Euclides, criba de Eratóstenes, Collatz, recuentos de divisores y de bits).
 * Por convenio, a(0) = 0 cuando la función no está definida en 0.
 */
#include <stdlib.h>

#include "ck_internal.h"

static uint64_t gcd(uint64_t a, uint64_t b) {
    while (b) {
        uint64_t t = a % b;
        a = b;
        b = t;
    }
    return a;
}

/* Pasos del algoritmo de Euclides sobre dos Fibonacci consecutivos (F(n+2), F(n+1)),
 * el peor caso según el teorema de Lamé. Se detiene cuando F deja de caber en 64 bits. */
void ck_gen_euclides_fib(ck_out *o) {
    uint64_t f1 = 1, f2 = 1; /* F(1), F(2) */
    while (ck_more(o)) {
        uint64_t a = f2, b = f1, steps = 0;
        while (b) {
            uint64_t t = a % b;
            a = b;
            b = t;
            steps++;
        }
        ck_emit_i64(o, (int64_t)steps);
        if (f2 > UINT64_MAX - f1) {
            o->err = 1;
            return;
        }
        uint64_t t = f1 + f2;
        f1 = f2;
        f2 = t;
    }
}

/* Función φ de Euler: cuántos k ∈ [1, n] son coprimos con n (por recuento con mcd). */
void ck_gen_phi(ck_out *o) {
    for (uint64_t n = 0; ck_more(o); n++) {
        int64_t c = 0;
        for (uint64_t k = 1; k <= n; k++) c += gcd(k, n) == 1;
        ck_emit_i64(o, c);
    }
}

/* π(n): primos ≤ n, con la criba de Eratóstenes. */
void ck_gen_primos(ck_out *o) {
    int m = o->want;
    char *comp = calloc((size_t)(m > 2 ? m : 2), 1);
    if (!comp) {
        o->err = 1;
        return;
    }
    for (int i = 2; (int64_t)i * i < m; i++) {
        if (!comp[i]) {
            for (int j = i * i; j < m; j += i) comp[j] = 1;
        }
    }
    int64_t pi = 0;
    for (int n = 0; n < m && ck_more(o); n++) {
        if (n >= 2 && !comp[n]) pi++;
        ck_emit_i64(o, pi);
    }
    free(comp);
}

/* σ(n): suma de los divisores de n, recorriendo d ≤ √n. */
void ck_gen_sigma(ck_out *o) {
    for (int64_t n = 0; ck_more(o); n++) {
        int64_t s = 0;
        for (int64_t d = 1; d * d <= n; d++) {
            if (n % d == 0) s += d + (d * d == n ? 0 : n / d);
        }
        ck_emit_i64(o, s);
    }
}

/* τ(n): número de divisores de n. */
void ck_gen_divisores(ck_out *o) {
    for (int64_t n = 0; ck_more(o); n++) {
        int64_t c = 0;
        for (int64_t d = 1; d * d <= n; d++) {
            if (n % d == 0) c += d * d == n ? 1 : 2;
        }
        ck_emit_i64(o, c);
    }
}

/* Pasos de Collatz (n par → n/2, impar → 3n + 1) hasta llegar a 1. */
void ck_gen_collatz(ck_out *o) {
    for (uint64_t n = 0; ck_more(o); n++) {
        int64_t steps = 0;
        for (uint64_t x = n; x > 1; steps++) x = (x & 1) ? 3 * x + 1 : x / 2;
        ck_emit_i64(o, steps);
    }
}

/* Bits a 1 en la escritura binaria de n (algoritmo de Kernighan: x &= x − 1). */
void ck_gen_popcount(ck_out *o) {
    for (uint64_t n = 0; ck_more(o); n++) {
        int64_t c = 0;
        for (uint64_t x = n; x; x &= x - 1) c++;
        ck_emit_i64(o, c);
    }
}
