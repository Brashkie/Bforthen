// SPDX-License-Identifier: GPL-3.0-or-later
/*
 * ck_internal.h: piezas internas de la biblioteca (no forman parte de la interfaz).
 */
#ifndef CK_INTERNAL_H
#define CK_INTERNAL_H

#include <stddef.h>
#include <stdint.h>

#include "ck.h"

/* ---- enteros grandes con signo, base 10^9, tamaño fijo ------------------------------- */

#define CK_BASE 1000000000u
#define CK_LIMBS 112 /* hasta 1008 cifras decimales */

#define CK_OK 0
#define CK_ERR (-1)

typedef struct {
    int32_t neg; /* 1 si es negativo (el cero nunca es negativo) */
    int32_t len; /* cifras de base 10^9 en uso; 0 representa el cero */
    uint32_t d[CK_LIMBS];
} ck_big;

void ck_big_set(ck_big *r, int64_t v);
int ck_big_is_zero(const ck_big *a);
int ck_big_add(ck_big *r, const ck_big *a, const ck_big *b);
int ck_big_sub(ck_big *r, const ck_big *a, const ck_big *b);
/* r = a · m, con |m| < 2^31. */
int ck_big_mul_small(ck_big *r, const ck_big *a, int64_t m);
/* r = a / m, con 0 < |m| < 2^31; CK_ERR si la división no es exacta. */
int ck_big_div_small(ck_big *r, const ck_big *a, int64_t m);
int ck_big_mul(ck_big *r, const ck_big *a, const ck_big *b);
/* Escribe a en decimal (sin '\0'). Devuelve la longitud, o CK_ERR si no cabe. */
int ck_big_to_dec(const ck_big *a, char *buf, size_t cap);

/* ---- salida de términos -------------------------------------------------------------- */

typedef struct {
    char *buf;
    size_t cap;
    size_t pos;
    int want;  /* términos pedidos */
    int count; /* términos escritos */
    int err;   /* 1 si un valor no cupo: se deja de generar */
} ck_out;

/* ¿Hace falta otro término? */
static inline int ck_more(const ck_out *o) { return !o->err && o->count < o->want; }

void ck_emit(ck_out *o, const ck_big *x);
void ck_emit_i64(ck_out *o, int64_t v);

/* Si la operación falla, marca el error y sale del generador. */
#define CK_TRY(o, expr)          \
    do {                         \
        if ((expr) != CK_OK) {   \
            (o)->err = 1;        \
            return;              \
        }                        \
    } while (0)

/* ---- catálogo ------------------------------------------------------------------------ */

typedef void (*ck_gen)(ck_out *o);

typedef struct {
    const char *name;
    const char *family;
    const char *desc;
    int order;       /* recurrencia lineal declarada (0 = ninguna) */
    int order_start; /* desde qué n vale */
    ck_gen gen;
} ck_seq;

/* Generadores, por familia (cada archivo los define). */
void ck_gen_fibonacci(ck_out *o);
void ck_gen_lucas(ck_out *o);
void ck_gen_pell(ck_out *o);
void ck_gen_jacobsthal(ck_out *o);
void ck_gen_tribonacci(ck_out *o);
void ck_gen_perrin(ck_out *o);
void ck_gen_hanoi(ck_out *o);
void ck_gen_hipercubo(ck_out *o);
void ck_gen_cadenas_sin_11(ck_out *o);
void ck_gen_triangulares(ck_out *o);
void ck_gen_suma_cuadrados(ck_out *o);
void ck_gen_suma_cubos(ck_out *o);
void ck_gen_impares(ck_out *o);
void ck_gen_pentagonales(ck_out *o);
void ck_gen_perezoso(ck_out *o);
void ck_gen_pastel(ck_out *o);
void ck_gen_suma_fib_cuadrados(ck_out *o);

void ck_gen_potencias_3(ck_out *o);
void ck_gen_aplicaciones(ck_out *o);
void ck_gen_factorial(ck_out *o);
void ck_gen_suma_factoriales(ck_out *o);
void ck_gen_catalan_dp(ck_out *o);
void ck_gen_binomial_central(ck_out *o);
void ck_gen_fila_pascal(ck_out *o);
void ck_gen_pares(ck_out *o);
void ck_gen_tetraedricos(ck_out *o);
void ck_gen_domino(ck_out *o);
void ck_gen_desarreglos(ck_out *o);
void ck_gen_involuciones(ck_out *o);
void ck_gen_bell(ck_out *o);
void ck_gen_motzkin(ck_out *o);
void ck_gen_particiones(ck_out *o);

void ck_gen_euclides_fib(ck_out *o);
void ck_gen_phi(ck_out *o);
void ck_gen_primos(ck_out *o);
void ck_gen_sigma(ck_out *o);
void ck_gen_divisores(ck_out *o);
void ck_gen_collatz(ck_out *o);
void ck_gen_popcount(ck_out *o);

#endif
