// SPDX-License-Identifier: GPL-3.0-or-later
/*
 * ck.h: biblioteca de algoritmos clásicos de Bforthen (fase 0.5).
 *
 * Cada sucesión se genera con un ALGORITMO (bucles, programación dinámica, cribas,
 * Euclides…), no con una fórmula cerrada: el motor Rust busca después la fórmula.
 *
 * Interfaz C pura, sin dependencias: solo la biblioteca estándar de C.
 * Todos los símbolos públicos llevan el prefijo ck_.
 */
#ifndef CK_H
#define CK_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Número de sucesiones del catálogo. Los identificadores van de 0 a ck_count() - 1. */
int ck_count(void);

/* Nombre corto (identificador estable), familia y descripción del algoritmo.
 * Devuelven NULL si el identificador no existe. */
const char *ck_name(int id);
const char *ck_family(int id);
const char *ck_desc(int id);

/* Recurrencia lineal de coeficientes constantes que el CÓDIGO implementa literalmente:
 * a(n + r) = c_0 a(n) + ... + c_{r-1} a(n + r - 1) para todo n >= ck_order_start(id).
 * Devuelve r, o 0 si el algoritmo no es (a simple vista) una recurrencia así. */
int ck_order(int id);
int ck_order_start(int id);

/* Recurrencia con coeficientes polinómicos que el código implementa literalmente:
 * p_0(n) a(n) + ... + p_r(n) a(n+r) = 0 para todo n >= 0, como texto "c0,c1,..;..;.." (los
 * coeficientes de cada p_j, de grado 0 en adelante). NULL si no se declara ninguna. */
const char *ck_precursive(int id);

/* Escribe en buf los términos a(0), a(1), ..., a(count - 1) en decimal, uno por línea
 * ('\n' tras cada uno), y termina el texto con '\0'.
 * Devuelve cuántos términos escribió: puede ser menos que count si un valor no cabe en
 * la aritmética interna o en buf. Devuelve -1 si id no existe. */
int ck_terms(int id, int count, char *buf, size_t cap);

#ifdef __cplusplus
}
#endif

#endif
