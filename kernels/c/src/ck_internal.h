// SPDX-License-Identifier: GPL-3.0-or-later
/*
 * ck_internal.h: internal pieces of the library (not part of the interface).
 */
#ifndef CK_INTERNAL_H
#define CK_INTERNAL_H

#include <stddef.h>
#include <stdint.h>

#include "ck.h"

/* ---- signed big integers, base 10^9, fixed size --------------------------------------- */

#define CK_BASE 1000000000u
#define CK_LIMBS 112 /* up to 1008 decimal digits */

#define CK_OK 0
#define CK_ERR (-1)

typedef struct {
    int32_t neg; /* 1 if negative (zero is never negative) */
    int32_t len; /* base-10^9 digits in use; 0 stands for zero */
    uint32_t d[CK_LIMBS];
} ck_big;

void ck_big_set(ck_big *r, int64_t v);
int ck_big_is_zero(const ck_big *a);
int ck_big_add(ck_big *r, const ck_big *a, const ck_big *b);
int ck_big_sub(ck_big *r, const ck_big *a, const ck_big *b);
/* r = a · m, with |m| < 2^31. */
int ck_big_mul_small(ck_big *r, const ck_big *a, int64_t m);
/* r = a / m, with 0 < |m| < 2^31; CK_ERR if the division is not exact. */
int ck_big_div_small(ck_big *r, const ck_big *a, int64_t m);
int ck_big_mul(ck_big *r, const ck_big *a, const ck_big *b);
/* Writes a in decimal (without '\0'). Returns the length, or CK_ERR if it does not fit. */
int ck_big_to_dec(const ck_big *a, char *buf, size_t cap);

/* ---- output of terms ------------------------------------------------------------------ */

typedef struct {
    char *buf;
    size_t cap;
    size_t pos;
    int want;  /* terms requested */
    int count; /* terms written */
    int err;   /* 1 if a value did not fit: generation stops */
} ck_out;

/* Is another term needed? */
static inline int ck_more(const ck_out *o) { return !o->err && o->count < o->want; }

void ck_emit(ck_out *o, const ck_big *x);
void ck_emit_i64(ck_out *o, int64_t v);

/* If the operation fails, flag the error and leave the generator. */
#define CK_TRY(o, expr)          \
    do {                         \
        if ((expr) != CK_OK) {   \
            (o)->err = 1;        \
            return;              \
        }                        \
    } while (0)

/* ---- catalog ---------------------------------------------------------------------------- */

typedef void (*ck_gen)(ck_out *o);

typedef struct {
    const char *name;
    const char *family;
    const char *desc;
    int order;       /* declared linear recurrence (0 = none) */
    int order_start; /* from which n it holds */
    ck_gen gen;
} ck_seq;

/* Generators, by family (each file defines its own). */
void ck_gen_fibonacci(ck_out *o);
void ck_gen_lucas(ck_out *o);
void ck_gen_pell(ck_out *o);
void ck_gen_jacobsthal(ck_out *o);
void ck_gen_tribonacci(ck_out *o);
void ck_gen_perrin(ck_out *o);
void ck_gen_hanoi(ck_out *o);
void ck_gen_hypercube(ck_out *o);
void ck_gen_strings_no_11(ck_out *o);
void ck_gen_triangular(ck_out *o);
void ck_gen_sum_squares(ck_out *o);
void ck_gen_sum_cubes(ck_out *o);
void ck_gen_odd_sum(ck_out *o);
void ck_gen_pentagonal(ck_out *o);
void ck_gen_lazy_caterer(ck_out *o);
void ck_gen_cake(ck_out *o);
void ck_gen_sum_fib_squares(ck_out *o);

void ck_gen_powers_of_3(ck_out *o);
void ck_gen_self_maps(ck_out *o);
void ck_gen_factorial(ck_out *o);
void ck_gen_sum_factorials(ck_out *o);
void ck_gen_catalan_dp(ck_out *o);
void ck_gen_central_binomial(ck_out *o);
void ck_gen_pascal_row(ck_out *o);
void ck_gen_pairs(ck_out *o);
void ck_gen_tetrahedral(ck_out *o);
void ck_gen_domino(ck_out *o);
void ck_gen_derangements(ck_out *o);
void ck_gen_involutions(ck_out *o);
void ck_gen_bell(ck_out *o);
void ck_gen_motzkin(ck_out *o);
void ck_gen_partitions(ck_out *o);

void ck_gen_euclid_fib(ck_out *o);
void ck_gen_phi(ck_out *o);
void ck_gen_primes(ck_out *o);
void ck_gen_sigma(ck_out *o);
void ck_gen_divisors(ck_out *o);
void ck_gen_collatz(ck_out *o);
void ck_gen_popcount(ck_out *o);

#endif
