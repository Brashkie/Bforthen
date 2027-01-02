// SPDX-License-Identifier: GPL-3.0-or-later
/*
 * ck_recurrences.c: sequences whose algorithm is a linear recurrence with constant
 * coefficients. The catalog declares its order (see ck_catalog.c): the engine uses it to
 * PROVE the formula it finds, not only to check it.
 *
 * Order of a(n) = a(n−1) + p(n), with p a polynomial of degree d: d + 2
 * (the difference is a polynomial of degree d, of order d + 1, and summing adds 1).
 */
#include "ck_internal.h"

/* a(n + r) = coef[0] a(n) + ... + coef[r−1] a(n + r − 1), with r ≤ 4. */
static void linear(ck_out *o, int r, const int64_t *init, const int64_t *coef) {
    ck_big w[4], next, t;
    for (int i = 0; i < r; i++) ck_big_set(&w[i], init[i]);
    for (int i = 0; i < r; i++) ck_emit(o, &w[i]);
    while (ck_more(o)) {
        ck_big_set(&next, 0);
        for (int i = 0; i < r; i++) {
            CK_TRY(o, ck_big_mul_small(&t, &w[i], coef[i]));
            CK_TRY(o, ck_big_add(&next, &next, &t));
        }
        ck_emit(o, &next);
        for (int i = 0; i + 1 < r; i++) w[i] = w[i + 1];
        w[r - 1] = next;
    }
}

/* Iterative Fibonacci: (a, b) ← (b, a + b). Order 2. */
void ck_gen_fibonacci(ck_out *o) {
    ck_big a, b, t;
    ck_big_set(&a, 0);
    ck_big_set(&b, 1);
    while (ck_more(o)) {
        ck_emit(o, &a);
        CK_TRY(o, ck_big_add(&t, &a, &b));
        a = b;
        b = t;
    }
}

/* Lucas: L(0) = 2, L(1) = 1, L(n+2) = L(n+1) + L(n). Order 2. */
void ck_gen_lucas(ck_out *o) {
    static const int64_t init[] = {2, 1}, coef[] = {1, 1};
    linear(o, 2, init, coef);
}

/* Pell: P(n+2) = 2 P(n+1) + P(n). Order 2. */
void ck_gen_pell(ck_out *o) {
    static const int64_t init[] = {0, 1}, coef[] = {1, 2};
    linear(o, 2, init, coef);
}

/* Jacobsthal: J(n+2) = J(n+1) + 2 J(n). Order 2. */
void ck_gen_jacobsthal(ck_out *o) {
    static const int64_t init[] = {0, 1}, coef[] = {2, 1};
    linear(o, 2, init, coef);
}

/* Tribonacci: T(n+3) = T(n+2) + T(n+1) + T(n). Order 3. */
void ck_gen_tribonacci(ck_out *o) {
    static const int64_t init[] = {0, 0, 1}, coef[] = {1, 1, 1};
    linear(o, 3, init, coef);
}

/* Perrin: P(n+3) = P(n+1) + P(n). Order 3. */
void ck_gen_perrin(ck_out *o) {
    static const int64_t init[] = {3, 0, 2}, coef[] = {1, 1, 0};
    linear(o, 3, init, coef);
}

/* Towers of Hanoi: moving n disks = move n−1, move the largest, move n−1:
 * h(n) = 2 h(n−1) + 1. Order 2 (h(n+2) = 3 h(n+1) − 2 h(n)). */
void ck_gen_hanoi(ck_out *o) {
    ck_big h, one;
    ck_big_set(&h, 0);
    ck_big_set(&one, 1);
    while (ck_more(o)) {
        ck_emit(o, &h);
        CK_TRY(o, ck_big_mul_small(&h, &h, 2));
        CK_TRY(o, ck_big_add(&h, &h, &one));
    }
}

/* Edges of the hypercube Q_n: Q_n is two copies of Q_{n−1} joined vertex to vertex:
 * e(n) = 2 e(n−1) + 2^(n−1). Order 2 (double root 2). */
void ck_gen_hypercube(ck_out *o) {
    ck_big e, v; /* edges and vertices of Q_n */
    ck_big_set(&e, 0);
    ck_big_set(&v, 1);
    while (ck_more(o)) {
        ck_emit(o, &e);
        CK_TRY(o, ck_big_mul_small(&e, &e, 2));
        CK_TRY(o, ck_big_add(&e, &e, &v));
        CK_TRY(o, ck_big_mul_small(&v, &v, 2));
    }
}

/* Binary strings of length n without two consecutive 1s, by dynamic programming with two
 * states (ends in 0 / ends in 1). Linear system with 2 states: order 2. */
void ck_gen_strings_no_11(ck_out *o) {
    ck_big e0, e1, t, total;
    ck_big_set(&e0, 1); /* the empty string counts as "ends in 0" */
    ck_big_set(&e1, 0);
    while (ck_more(o)) {
        CK_TRY(o, ck_big_add(&total, &e0, &e1));
        ck_emit(o, &total);
        t = e0;
        e0 = total; /* any string can be followed by a 0 */
        e1 = t;     /* a 1 can only follow a 0 */
    }
}

/* a(n) = a(n−1) + p(n), with p given by its coefficients (degree ≤ 3). */
static void poly_sum(ck_out *o, int64_t a0, int64_t c0, int64_t c1, int64_t c2, int64_t c3) {
    ck_big a, t;
    ck_big_set(&a, a0);
    for (int64_t n = 1; ck_more(o); n++) {
        ck_emit(o, &a);
        ck_big_set(&t, ((c3 * n + c2) * n + c1) * n + c0);
        CK_TRY(o, ck_big_add(&a, &a, &t));
    }
}

/* Σ_{k=0}^{n} k with a loop. Order 3. */
void ck_gen_triangular(ck_out *o) { poly_sum(o, 0, 0, 1, 0, 0); }

/* Σ k². Order 4. */
void ck_gen_sum_squares(ck_out *o) { poly_sum(o, 0, 0, 0, 1, 0); }

/* Σ k³. Order 5. */
void ck_gen_sum_cubes(ck_out *o) { poly_sum(o, 0, 0, 0, 0, 1); }

/* Sum of the first n odd numbers: a(n) = a(n−1) + (2n − 1). Order 3. */
void ck_gen_odd_sum(ck_out *o) { poly_sum(o, 0, -1, 2, 0, 0); }

/* Pentagonal numbers: p(n) = p(n−1) + 3n − 2. Order 3. */
void ck_gen_pentagonal(ck_out *o) { poly_sum(o, 0, -2, 3, 0, 0); }

/* Lazy caterer's problem: the n-th cut crosses the n − 1 previous ones and adds
 * n regions: r(n) = r(n−1) + n, r(0) = 1. Order 3. */
void ck_gen_lazy_caterer(ck_out *o) { poly_sum(o, 1, 0, 1, 0, 0); }

/* Cake numbers (regions of a cube with n plane cuts): the n-th plane is divided by the
 * previous ones into r(n−1) lazy-caterer regions:
 * c(n) = c(n−1) + r(n−1). Order 4. */
void ck_gen_cake(ck_out *o) {
    ck_big c, r, n;
    ck_big_set(&c, 1);
    ck_big_set(&r, 1);
    for (int64_t k = 1; ck_more(o); k++) {
        ck_emit(o, &c);
        CK_TRY(o, ck_big_add(&c, &c, &r));
        ck_big_set(&n, k);
        CK_TRY(o, ck_big_add(&r, &r, &n));
    }
}

/* Σ_{k=0}^{n} F(k)², with iterative Fibonacci. Order 4 (F² has order 3, summing adds 1). */
void ck_gen_sum_fib_squares(ck_out *o) {
    ck_big a, b, t, s, sq;
    ck_big_set(&a, 0);
    ck_big_set(&b, 1);
    ck_big_set(&s, 0);
    while (ck_more(o)) {
        CK_TRY(o, ck_big_mul(&sq, &a, &a));
        CK_TRY(o, ck_big_add(&s, &s, &sq));
        ck_emit(o, &s);
        CK_TRY(o, ck_big_add(&t, &a, &b));
        a = b;
        b = t;
    }
}
