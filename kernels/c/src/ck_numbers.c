// SPDX-License-Identifier: GPL-3.0-or-later
/*
 * ck_numbers.c: number theory and classic algorithms on 64-bit integers
 * (Euclid, sieve of Eratosthenes, Collatz, counts of divisors and of bits).
 * By convention, a(0) = 0 when the function is not defined at 0.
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

/* Steps of Euclid's algorithm on two consecutive Fibonacci numbers (F(n+2), F(n+1)),
 * the worst case by Lamé's theorem. It stops when F no longer fits in 64 bits. */
void ck_gen_euclid_fib(ck_out *o) {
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

/* Euler's φ function: how many k ∈ [1, n] are coprime to n (counting with gcd). */
void ck_gen_phi(ck_out *o) {
    for (uint64_t n = 0; ck_more(o); n++) {
        int64_t c = 0;
        for (uint64_t k = 1; k <= n; k++) c += gcd(k, n) == 1;
        ck_emit_i64(o, c);
    }
}

/* π(n): primes ≤ n, with the sieve of Eratosthenes. */
void ck_gen_primes(ck_out *o) {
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

/* σ(n): sum of the divisors of n, going over d ≤ √n. */
void ck_gen_sigma(ck_out *o) {
    for (int64_t n = 0; ck_more(o); n++) {
        int64_t s = 0;
        for (int64_t d = 1; d * d <= n; d++) {
            if (n % d == 0) s += d + (d * d == n ? 0 : n / d);
        }
        ck_emit_i64(o, s);
    }
}

/* τ(n): number of divisors of n. */
void ck_gen_divisors(ck_out *o) {
    for (int64_t n = 0; ck_more(o); n++) {
        int64_t c = 0;
        for (int64_t d = 1; d * d <= n; d++) {
            if (n % d == 0) c += d * d == n ? 1 : 2;
        }
        ck_emit_i64(o, c);
    }
}

/* Collatz steps (n even → n/2, odd → 3n + 1) until reaching 1. */
void ck_gen_collatz(ck_out *o) {
    for (uint64_t n = 0; ck_more(o); n++) {
        int64_t steps = 0;
        for (uint64_t x = n; x > 1; steps++) x = (x & 1) ? 3 * x + 1 : x / 2;
        ck_emit_i64(o, steps);
    }
}

/* Bits set in the binary expansion of n (Kernighan's algorithm: x &= x − 1). */
void ck_gen_popcount(ck_out *o) {
    for (uint64_t n = 0; ck_more(o); n++) {
        int64_t c = 0;
        for (uint64_t x = n; x; x &= x - 1) c++;
        ck_emit_i64(o, c);
    }
}
