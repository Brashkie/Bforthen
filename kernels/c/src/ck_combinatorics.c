// SPDX-License-Identifier: GPL-3.0-or-later
/*
 * ck_combinatorics.c: combinatorial counts computed with direct algorithms
 * (products, dynamic programming, triangles, counting with nested loops).
 * None declares a linear recurrence: whatever the engine finds for them stays,
 * at most, a CONJECTURE.
 */
#include <stdlib.h>

#include "ck_internal.h"

/* r = b^e by fast exponentiation (repeated squaring). */
static int pow_fast(ck_big *r, int64_t b, int64_t e) {
    ck_big base, acc;
    ck_big_set(&base, b);
    ck_big_set(&acc, 1);
    while (e > 0) {
        if (e & 1) {
            if (ck_big_mul(&acc, &acc, &base) != CK_OK) return CK_ERR;
        }
        e >>= 1;
        if (e > 0 && ck_big_mul(&base, &base, &base) != CK_OK) return CK_ERR;
    }
    *r = acc;
    return CK_OK;
}

/* 3^n by fast exponentiation, each term separately. Order 1 (it is c^n). */
void ck_gen_powers_of_3(ck_out *o) {
    ck_big x;
    for (int64_t n = 0; ck_more(o); n++) {
        CK_TRY(o, pow_fast(&x, 3, n));
        ck_emit(o, &x);
    }
}

/* Maps from a set of n elements to itself: n^n (0^0 = 1). */
void ck_gen_self_maps(ck_out *o) {
    ck_big x;
    for (int64_t n = 0; ck_more(o); n++) {
        CK_TRY(o, pow_fast(&x, n, n));
        ck_emit(o, &x);
    }
}

/* n! with a running product. */
void ck_gen_factorial(ck_out *o) {
    ck_big f;
    ck_big_set(&f, 1);
    for (int64_t n = 1; ck_more(o); n++) {
        ck_emit(o, &f);
        CK_TRY(o, ck_big_mul_small(&f, &f, n));
    }
}

/* Σ_{k=0}^{n} k! */
void ck_gen_sum_factorials(ck_out *o) {
    ck_big f, s;
    ck_big_set(&f, 1);
    ck_big_set(&s, 1);
    for (int64_t n = 1; ck_more(o); n++) {
        ck_emit(o, &s);
        CK_TRY(o, ck_big_mul_small(&f, &f, n));
        CK_TRY(o, ck_big_add(&s, &s, &f));
    }
}

/* Binary trees with n nodes: root + left subtree with i nodes + right one with n−1−i.
 * c(n) = Σ_{i<n} c(i) c(n−1−i), by dynamic programming (convolution). */
void ck_gen_catalan_dp(ck_out *o) {
    int m = o->want;
    ck_big *c = malloc(sizeof(ck_big) * (size_t)(m > 0 ? m : 1));
    if (!c) {
        o->err = 1;
        return;
    }
    ck_big t, p;
    for (int n = 0; n < m && ck_more(o); n++) {
        if (n == 0) {
            ck_big_set(&c[0], 1);
        } else {
            ck_big_set(&t, 0);
            for (int i = 0; i < n; i++) {
                if (ck_big_mul(&p, &c[i], &c[n - 1 - i]) != CK_OK ||
                    ck_big_add(&t, &t, &p) != CK_OK) {
                    o->err = 1;
                    break;
                }
            }
            if (o->err) break;
            c[n] = t;
        }
        ck_emit(o, &c[n]);
    }
    free(c);
}

/* Pascal's triangle built with sums. visit(row, entries) is called on each row. */
typedef void (*row_fn)(ck_out *o, int row, const ck_big *e);

static void pascal(ck_out *o, int rows, row_fn visit) {
    ck_big *e = malloc(sizeof(ck_big) * (size_t)(rows + 1));
    if (!e) {
        o->err = 1;
        return;
    }
    ck_big_set(&e[0], 1);
    for (int r = 0; r < rows && ck_more(o); r++) {
        if (r > 0) {
            ck_big_set(&e[r], 1);
            /* right to left, in place */
            for (int k = r - 1; k >= 1; k--) {
                if (ck_big_add(&e[k], &e[k], &e[k - 1]) != CK_OK) {
                    o->err = 1;
                    break;
                }
            }
            if (o->err) break;
        }
        visit(o, r, e);
    }
    free(e);
}

static void visit_central(ck_out *o, int row, const ck_big *e) {
    if (row % 2 == 0) ck_emit(o, &e[row / 2]);
}

static void visit_sum(ck_out *o, int row, const ck_big *e) {
    ck_big s;
    ck_big_set(&s, 0);
    for (int k = 0; k <= row; k++) CK_TRY(o, ck_big_add(&s, &s, &e[k]));
    ck_emit(o, &s);
}

/* Central coefficient of row 2n of Pascal's triangle. */
void ck_gen_central_binomial(ck_out *o) { pascal(o, 2 * o->want + 1, visit_central); }

/* Sum of row n of Pascal's triangle (subsets of n elements). */
void ck_gen_pascal_row(ck_out *o) { pascal(o, o->want, visit_sum); }

/* Handshakes among n people: pairs i < j counted with two loops. */
void ck_gen_pairs(ck_out *o) {
    for (int64_t n = 0; ck_more(o); n++) {
        int64_t c = 0;
        for (int64_t i = 0; i < n; i++)
            for (int64_t j = i + 1; j < n; j++) c++;
        ck_emit_i64(o, c);
    }
}

/* Multisets of size 3 from {0..n−1}: triples i ≤ j ≤ k < n counted with three loops. */
void ck_gen_tetrahedral(ck_out *o) {
    for (int64_t n = 0; ck_more(o); n++) {
        int64_t c = 0;
        for (int64_t i = 0; i < n; i++)
            for (int64_t j = i; j < n; j++)
                for (int64_t k = j; k < n; k++) c++;
        ck_emit_i64(o, c);
    }
}

/* Tilings of a 2×n rectangle with dominoes: choose how many horizontal pairs k there are
 * and their position among the n − k pieces: Σ_k C(n − k, k), with exact binomials.
 * Each binomial comes from the previous one:
 *   C(n−k−1, k+1) = C(n−k, k) · (n−2k)(n−2k−1) / ((k+1)(n−k))   (exact division). */
void ck_gen_domino(ck_out *o) {
    ck_big s, c;
    for (int64_t n = 0; ck_more(o); n++) {
        ck_big_set(&s, 0);
        ck_big_set(&c, 1); /* C(n, 0) */
        for (int64_t k = 0; 2 * k <= n; k++) {
            CK_TRY(o, ck_big_add(&s, &s, &c));
            if (2 * (k + 1) <= n) {
                CK_TRY(o, ck_big_mul_small(&c, &c, (n - 2 * k) * (n - 2 * k - 1)));
                CK_TRY(o, ck_big_div_small(&c, &c, (k + 1) * (n - k)));
            }
        }
        ck_emit(o, &s);
    }
}

/* Derangements (permutations without fixed points): D(n) = (n−1)(D(n−1) + D(n−2)). */
void ck_gen_derangements(ck_out *o) {
    ck_big a, b, t; /* D(n−2), D(n−1) */
    ck_big_set(&a, 1);
    ck_big_set(&b, 0);
    ck_emit(o, &a);
    ck_emit(o, &b);
    for (int64_t n = 2; ck_more(o); n++) {
        CK_TRY(o, ck_big_add(&t, &a, &b));
        CK_TRY(o, ck_big_mul_small(&t, &t, n - 1));
        ck_emit(o, &t);
        a = b;
        b = t;
    }
}

/* Involutions (permutations with σ² = id): element n stays fixed or is paired with
 * one of the other n − 1: I(n) = I(n−1) + (n−1) I(n−2). */
void ck_gen_involutions(ck_out *o) {
    ck_big a, b, t, u;
    ck_big_set(&a, 1);
    ck_big_set(&b, 1);
    ck_emit(o, &a);
    ck_emit(o, &b);
    for (int64_t n = 2; ck_more(o); n++) {
        CK_TRY(o, ck_big_mul_small(&u, &a, n - 1));
        CK_TRY(o, ck_big_add(&t, &b, &u));
        ck_emit(o, &t);
        a = b;
        b = t;
    }
}

/* Bell numbers (partitions of a set) with Aitken's triangle. */
void ck_gen_bell(ck_out *o) {
    int m = o->want;
    ck_big *row = malloc(sizeof(ck_big) * (size_t)(m + 1));
    ck_big *nxt = malloc(sizeof(ck_big) * (size_t)(m + 1));
    if (!row || !nxt) {
        free(row);
        free(nxt);
        o->err = 1;
        return;
    }
    ck_big_set(&row[0], 1);
    int len = 1;
    while (ck_more(o)) {
        ck_emit(o, &row[0]);
        /* the next row starts with the last entry of this one */
        nxt[0] = row[len - 1];
        for (int i = 0; i < len; i++) {
            if (ck_big_add(&nxt[i + 1], &nxt[i], &row[i]) != CK_OK) {
                o->err = 1;
                break;
            }
        }
        if (o->err) break;
        len++;
        ck_big *sw = row;
        row = nxt;
        nxt = sw;
    }
    free(row);
    free(nxt);
}

/* Motzkin numbers: (n + 2) M(n) = (2n + 1) M(n−1) + (3n − 3) M(n−2). */
void ck_gen_motzkin(ck_out *o) {
    ck_big a, b, t, u;
    ck_big_set(&a, 1);
    ck_big_set(&b, 1);
    ck_emit(o, &a);
    ck_emit(o, &b);
    for (int64_t n = 2; ck_more(o); n++) {
        CK_TRY(o, ck_big_mul_small(&t, &b, 2 * n + 1));
        CK_TRY(o, ck_big_mul_small(&u, &a, 3 * n - 3));
        CK_TRY(o, ck_big_add(&t, &t, &u));
        CK_TRY(o, ck_big_div_small(&t, &t, n + 2));
        ck_emit(o, &t);
        a = b;
        b = t;
    }
}

/* Partitions of n (ways of writing n as a sum, order not mattering), by dynamic
 * programming over the largest allowed part. */
void ck_gen_partitions(ck_out *o) {
    int m = o->want;
    ck_big *p = malloc(sizeof(ck_big) * (size_t)(m > 0 ? m : 1));
    if (!p) {
        o->err = 1;
        return;
    }
    for (int s = 0; s < m; s++) ck_big_set(&p[s], s == 0);
    for (int part = 1; part < m && !o->err; part++) {
        for (int s = part; s < m; s++) {
            if (ck_big_add(&p[s], &p[s], &p[s - part]) != CK_OK) {
                o->err = 1;
                break;
            }
        }
    }
    for (int s = 0; s < m && ck_more(o); s++) ck_emit(o, &p[s]);
    free(p);
}
