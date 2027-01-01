// SPDX-License-Identifier: GPL-3.0-or-later
/*
 * ck_combinatorics.c: conteos combinatorios calculados con algoritmos directos
 * (productos, programación dinámica, triángulos, conteo por bucles anidados).
 * Ninguno declara recurrencia lineal: lo que el motor encuentre para ellos queda,
 * como mucho, en CONJETURA.
 */
#include <stdlib.h>

#include "ck_internal.h"

/* r = b^e por exponenciación rápida (cuadrados sucesivos). */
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

/* 3^n por exponenciación rápida, cada término por separado. Orden 1 (es c^n). */
void ck_gen_potencias_3(ck_out *o) {
    ck_big x;
    for (int64_t n = 0; ck_more(o); n++) {
        CK_TRY(o, pow_fast(&x, 3, n));
        ck_emit(o, &x);
    }
}

/* Aplicaciones de un conjunto de n elementos en sí mismo: n^n (0^0 = 1). */
void ck_gen_aplicaciones(ck_out *o) {
    ck_big x;
    for (int64_t n = 0; ck_more(o); n++) {
        CK_TRY(o, pow_fast(&x, n, n));
        ck_emit(o, &x);
    }
}

/* n! con un producto acumulado. */
void ck_gen_factorial(ck_out *o) {
    ck_big f;
    ck_big_set(&f, 1);
    for (int64_t n = 1; ck_more(o); n++) {
        ck_emit(o, &f);
        CK_TRY(o, ck_big_mul_small(&f, &f, n));
    }
}

/* Σ_{k=0}^{n} k! */
void ck_gen_suma_factoriales(ck_out *o) {
    ck_big f, s;
    ck_big_set(&f, 1);
    ck_big_set(&s, 1);
    for (int64_t n = 1; ck_more(o); n++) {
        ck_emit(o, &s);
        CK_TRY(o, ck_big_mul_small(&f, &f, n));
        CK_TRY(o, ck_big_add(&s, &s, &f));
    }
}

/* Árboles binarios con n nodos: raíz + subárbol izquierdo de i nodos + derecho de n−1−i.
 * c(n) = Σ_{i<n} c(i) c(n−1−i), por programación dinámica (convolución). */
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

/* Triángulo de Pascal construido con sumas. visit(fila, entradas) se llama en cada fila. */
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
            /* de derecha a izquierda, en el sitio */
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

static void visit_suma(ck_out *o, int row, const ck_big *e) {
    ck_big s;
    ck_big_set(&s, 0);
    for (int k = 0; k <= row; k++) CK_TRY(o, ck_big_add(&s, &s, &e[k]));
    ck_emit(o, &s);
}

/* Coeficiente central de la fila 2n del triángulo de Pascal. */
void ck_gen_binomial_central(ck_out *o) { pascal(o, 2 * o->want + 1, visit_central); }

/* Suma de la fila n del triángulo de Pascal (subconjuntos de n elementos). */
void ck_gen_fila_pascal(ck_out *o) { pascal(o, o->want, visit_suma); }

/* Apretones de manos entre n personas: pares i < j contados con dos bucles. */
void ck_gen_pares(ck_out *o) {
    for (int64_t n = 0; ck_more(o); n++) {
        int64_t c = 0;
        for (int64_t i = 0; i < n; i++)
            for (int64_t j = i + 1; j < n; j++) c++;
        ck_emit_i64(o, c);
    }
}

/* Multiconjuntos de tamaño 3 de {0..n−1}: ternas i ≤ j ≤ k < n contadas con tres bucles. */
void ck_gen_tetraedricos(ck_out *o) {
    for (int64_t n = 0; ck_more(o); n++) {
        int64_t c = 0;
        for (int64_t i = 0; i < n; i++)
            for (int64_t j = i; j < n; j++)
                for (int64_t k = j; k < n; k++) c++;
        ck_emit_i64(o, c);
    }
}

/* Teselaciones de un rectángulo 2×n con dominós: se elige cuántos pares horizontales k
 * hay y su posición entre las n − k piezas: Σ_k C(n − k, k), con binomiales exactos.
 * Cada binomial sale del anterior:
 *   C(n−k−1, k+1) = C(n−k, k) · (n−2k)(n−2k−1) / ((k+1)(n−k))   (división exacta). */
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

/* Desarreglos (permutaciones sin puntos fijos): D(n) = (n−1)(D(n−1) + D(n−2)). */
void ck_gen_desarreglos(ck_out *o) {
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

/* Involuciones (permutaciones con σ² = id): el elemento n queda fijo o se empareja con
 * uno de los otros n − 1: I(n) = I(n−1) + (n−1) I(n−2). */
void ck_gen_involuciones(ck_out *o) {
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

/* Números de Bell (particiones de un conjunto) con el triángulo de Aitken. */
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
        /* la fila siguiente empieza por el último de esta */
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

/* Números de Motzkin: (n + 2) M(n) = (2n + 1) M(n−1) + (3n − 3) M(n−2). */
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

/* Particiones de n (formas de escribir n como suma sin importar el orden), por
 * programación dinámica sobre la parte mayor permitida. */
void ck_gen_particiones(ck_out *o) {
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
