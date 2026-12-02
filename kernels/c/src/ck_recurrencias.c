// SPDX-License-Identifier: GPL-3.0-or-later
/*
 * ck_recurrencias.c: sucesiones cuyo algoritmo es una recurrencia lineal de coeficientes
 * constantes. El catálogo declara su orden (ver ck_catalogo.c): el motor lo usa para
 * DEMOSTRAR la fórmula que encuentre, no solo para comprobarla.
 *
 * Orden de a(n) = a(n−1) + p(n), con p un polinomio de grado d: d + 2
 * (la diferencia es un polinomio de grado d, de orden d + 1, y sumar añade 1).
 */
#include "ck_internal.h"

/* a(n + r) = coef[0] a(n) + ... + coef[r−1] a(n + r − 1), con r ≤ 4. */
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

/* Fibonacci iterativo: (a, b) ← (b, a + b). Orden 2. */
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

/* Lucas: L(0) = 2, L(1) = 1, L(n+2) = L(n+1) + L(n). Orden 2. */
void ck_gen_lucas(ck_out *o) {
    static const int64_t init[] = {2, 1}, coef[] = {1, 1};
    linear(o, 2, init, coef);
}

/* Pell: P(n+2) = 2 P(n+1) + P(n). Orden 2. */
void ck_gen_pell(ck_out *o) {
    static const int64_t init[] = {0, 1}, coef[] = {1, 2};
    linear(o, 2, init, coef);
}

/* Jacobsthal: J(n+2) = J(n+1) + 2 J(n). Orden 2. */
void ck_gen_jacobsthal(ck_out *o) {
    static const int64_t init[] = {0, 1}, coef[] = {2, 1};
    linear(o, 2, init, coef);
}

/* Tribonacci: T(n+3) = T(n+2) + T(n+1) + T(n). Orden 3. */
void ck_gen_tribonacci(ck_out *o) {
    static const int64_t init[] = {0, 0, 1}, coef[] = {1, 1, 1};
    linear(o, 3, init, coef);
}

/* Perrin: P(n+3) = P(n+1) + P(n). Orden 3. */
void ck_gen_perrin(ck_out *o) {
    static const int64_t init[] = {3, 0, 2}, coef[] = {1, 1, 0};
    linear(o, 3, init, coef);
}

/* Torres de Hanoi: mover n discos = mover n−1, mover el mayor, mover n−1:
 * h(n) = 2 h(n−1) + 1. Orden 2 (h(n+2) = 3 h(n+1) − 2 h(n)). */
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

/* Aristas del hipercubo Q_n: Q_n son dos copias de Q_{n−1} unidas vértice a vértice:
 * e(n) = 2 e(n−1) + 2^(n−1). Orden 2 (raíz doble 2). */
void ck_gen_hipercubo(ck_out *o) {
    ck_big e, v; /* aristas y vértices de Q_n */
    ck_big_set(&e, 0);
    ck_big_set(&v, 1);
    while (ck_more(o)) {
        ck_emit(o, &e);
        CK_TRY(o, ck_big_mul_small(&e, &e, 2));
        CK_TRY(o, ck_big_add(&e, &e, &v));
        CK_TRY(o, ck_big_mul_small(&v, &v, 2));
    }
}

/* Cadenas binarias de longitud n sin dos 1 seguidos, por programación dinámica con dos
 * estados (termina en 0 / termina en 1). Sistema lineal de 2 estados: orden 2. */
void ck_gen_cadenas_sin_11(ck_out *o) {
    ck_big e0, e1, t, total;
    ck_big_set(&e0, 1); /* la cadena vacía cuenta como «termina en 0» */
    ck_big_set(&e1, 0);
    while (ck_more(o)) {
        CK_TRY(o, ck_big_add(&total, &e0, &e1));
        ck_emit(o, &total);
        t = e0;
        e0 = total; /* tras un 0 puede ir cualquier cadena */
        e1 = t;     /* un 1 solo puede ir tras un 0 */
    }
}

/* a(n) = a(n−1) + p(n), con p dado por sus coeficientes (grado ≤ 3). */
static void poly_sum(ck_out *o, int64_t a0, int64_t c0, int64_t c1, int64_t c2, int64_t c3) {
    ck_big a, t;
    ck_big_set(&a, a0);
    for (int64_t n = 1; ck_more(o); n++) {
        ck_emit(o, &a);
        ck_big_set(&t, ((c3 * n + c2) * n + c1) * n + c0);
        CK_TRY(o, ck_big_add(&a, &a, &t));
    }
}

/* Σ_{k=0}^{n} k con un bucle. Orden 3. */
void ck_gen_triangulares(ck_out *o) { poly_sum(o, 0, 0, 1, 0, 0); }

/* Σ k². Orden 4. */
void ck_gen_suma_cuadrados(ck_out *o) { poly_sum(o, 0, 0, 0, 1, 0); }

/* Σ k³. Orden 5. */
void ck_gen_suma_cubos(ck_out *o) { poly_sum(o, 0, 0, 0, 0, 1); }

/* Suma de los n primeros impares: a(n) = a(n−1) + (2n − 1). Orden 3. */
void ck_gen_impares(ck_out *o) { poly_sum(o, 0, -1, 2, 0, 0); }

/* Números pentagonales: p(n) = p(n−1) + 3n − 2. Orden 3. */
void ck_gen_pentagonales(ck_out *o) { poly_sum(o, 0, -2, 3, 0, 0); }

/* Problema del cocinero perezoso: el corte n-ésimo cruza los n − 1 anteriores y añade
 * n regiones: r(n) = r(n−1) + n, r(0) = 1. Orden 3. */
void ck_gen_perezoso(ck_out *o) { poly_sum(o, 1, 0, 1, 0, 0); }

/* Números del pastel (regiones de un cubo con n cortes planos): el plano n-ésimo queda
 * dividido por los anteriores en r(n−1) regiones del cocinero perezoso:
 * c(n) = c(n−1) + r(n−1). Orden 4. */
void ck_gen_pastel(ck_out *o) {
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

/* Σ_{k=0}^{n} F(k)², con Fibonacci iterativo. Orden 4 (F² es de orden 3, sumar añade 1). */
void ck_gen_suma_fib_cuadrados(ck_out *o) {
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
