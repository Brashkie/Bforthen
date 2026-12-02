// SPDX-License-Identifier: GPL-3.0-or-later
/*
 * ck_catalogo.c: catálogo de sucesiones e interfaz pública (ck.h).
 *
 * La columna «orden» declara la recurrencia lineal que el código implementa de forma
 * literal (ver ck_recurrencias.c). Es la única afirmación humana que el motor acepta sin
 * comprobar, y basta con leer el generador para revisarla. 0 = no se declara nada.
 */
#include "ck_internal.h"

#define REC "recurrencia"
#define SUM "suma"
#define COMB "combinatoria"
#define NUM "numeros"

static const ck_seq CATALOGO[] = {
    /* recurrencias lineales */
    {"fibonacci", REC, "Fibonacci iterativo: (a, b) <- (b, a + b)", 2, 0, ck_gen_fibonacci},
    {"lucas", REC, "Lucas: L(n+2) = L(n+1) + L(n), L(0) = 2, L(1) = 1", 2, 0, ck_gen_lucas},
    {"pell", REC, "Pell: P(n+2) = 2 P(n+1) + P(n)", 2, 0, ck_gen_pell},
    {"jacobsthal", REC, "Jacobsthal: J(n+2) = J(n+1) + 2 J(n)", 2, 0, ck_gen_jacobsthal},
    {"tribonacci", REC, "Tribonacci: T(n+3) = T(n+2) + T(n+1) + T(n)", 3, 0, ck_gen_tribonacci},
    {"perrin", REC, "Perrin: P(n+3) = P(n+1) + P(n)", 3, 0, ck_gen_perrin},
    {"hanoi", REC, "Torres de Hanoi: h(n) = 2 h(n-1) + 1 movimientos", 2, 0, ck_gen_hanoi},
    {"hipercubo", REC, "Aristas del hipercubo: e(n) = 2 e(n-1) + 2^(n-1)", 2, 0, ck_gen_hipercubo},
    {"cadenas_sin_11", REC, "Cadenas binarias sin 11 (programacion dinamica, 2 estados)", 2, 0,
     ck_gen_cadenas_sin_11},
    /* sumas en bucle: a(n) = a(n-1) + p(n), orden = grado(p) + 2 */
    {"triangulares", SUM, "Bucle: s += k para k = 0..n", 3, 0, ck_gen_triangulares},
    {"suma_cuadrados", SUM, "Bucle: s += k^2", 4, 0, ck_gen_suma_cuadrados},
    {"suma_cubos", SUM, "Bucle: s += k^3", 5, 0, ck_gen_suma_cubos},
    {"impares", SUM, "Suma de los n primeros impares", 3, 0, ck_gen_impares},
    {"pentagonales", SUM, "Numeros pentagonales: p(n) = p(n-1) + 3n - 2", 3, 0, ck_gen_pentagonales},
    {"perezoso", SUM, "Cocinero perezoso: regiones de un plano con n cortes", 3, 0, ck_gen_perezoso},
    {"pastel", SUM, "Numeros del pastel: regiones de un cubo con n cortes", 4, 0, ck_gen_pastel},
    {"suma_fib_cuadrados", SUM, "Bucle: s += F(k)^2 con Fibonacci iterativo", 4, 0,
     ck_gen_suma_fib_cuadrados},
    /* combinatoria */
    {"potencias_3", COMB, "3^n por exponenciacion rapida", 1, 0, ck_gen_potencias_3},
    {"aplicaciones", COMB, "Aplicaciones de n elementos en si mismos: n^n", 0, 0, ck_gen_aplicaciones},
    {"factorial", COMB, "Permutaciones: producto acumulado", 0, 0, ck_gen_factorial},
    {"suma_factoriales", COMB, "Bucle: s += k!", 0, 0, ck_gen_suma_factoriales},
    {"catalan_dp", COMB, "Arboles binarios con n nodos (convolucion)", 0, 0, ck_gen_catalan_dp},
    {"binomial_central", COMB, "Centro de la fila 2n del triangulo de Pascal (sumas)", 0, 0,
     ck_gen_binomial_central},
    {"fila_pascal", COMB, "Suma de la fila n del triangulo de Pascal", 0, 0, ck_gen_fila_pascal},
    {"pares", COMB, "Apretones de manos: pares i < j con dos bucles", 0, 0, ck_gen_pares},
    {"tetraedricos", COMB, "Ternas i <= j <= k < n con tres bucles", 0, 0, ck_gen_tetraedricos},
    {"domino", COMB, "Teselaciones 2xn con dominos: suma de binomiales", 0, 0, ck_gen_domino},
    {"desarreglos", COMB, "Permutaciones sin puntos fijos", 0, 0, ck_gen_desarreglos},
    {"involuciones", COMB, "Permutaciones con s^2 = id", 0, 0, ck_gen_involuciones},
    {"bell", COMB, "Particiones de un conjunto (triangulo de Aitken)", 0, 0, ck_gen_bell},
    {"motzkin", COMB, "Caminos de Motzkin", 0, 0, ck_gen_motzkin},
    {"particiones", COMB, "Particiones de n (programacion dinamica)", 0, 0, ck_gen_particiones},
    /* teoría de números */
    {"euclides_fib", NUM, "Pasos de Euclides sobre (F(n+2), F(n+1))", 0, 0, ck_gen_euclides_fib},
    {"phi", NUM, "phi de Euler por recuento con mcd", 0, 0, ck_gen_phi},
    {"primos", NUM, "pi(n) con la criba de Eratostenes", 0, 0, ck_gen_primos},
    {"sigma", NUM, "Suma de divisores", 0, 0, ck_gen_sigma},
    {"divisores", NUM, "Numero de divisores", 0, 0, ck_gen_divisores},
    {"collatz", NUM, "Pasos de Collatz hasta 1", 0, 0, ck_gen_collatz},
    {"popcount", NUM, "Bits a 1 de n (Kernighan)", 0, 0, ck_gen_popcount},
};

#define N_SEQ ((int)(sizeof(CATALOGO) / sizeof(CATALOGO[0])))

static const ck_seq *get(int id) { return id >= 0 && id < N_SEQ ? &CATALOGO[id] : NULL; }

int ck_count(void) { return N_SEQ; }

const char *ck_name(int id) { return get(id) ? get(id)->name : NULL; }

const char *ck_family(int id) { return get(id) ? get(id)->family : NULL; }

const char *ck_desc(int id) { return get(id) ? get(id)->desc : NULL; }

int ck_order(int id) { return get(id) ? get(id)->order : 0; }

int ck_order_start(int id) { return get(id) ? get(id)->order_start : 0; }

int ck_terms(int id, int count, char *buf, size_t cap) {
    const ck_seq *s = get(id);
    if (!s) return -1;
    if (cap == 0) return 0;
    ck_out o = {buf, cap, 0, count > 0 ? count : 0, 0, 0};
    s->gen(&o);
    buf[o.pos < cap ? o.pos : cap - 1] = '\0';
    return o.count;
}

/* ---- recurrencias con coeficientes polinómicos (P-recursivas) --------------------------
 *
 * Igual que la columna «orden», cada línea declara la recurrencia que el generador
 * implementa de forma LITERAL (basta leer su bucle para comprobarlo):
 *
 *     p_0(n) a(n) + p_1(n) a(n+1) + ... + p_r(n) a(n+r) = 0   para todo n >= 0
 *
 * Formato: polinomios p_0; p_1; ...; p_r separados por ';', cada uno como lista de
 * coeficientes c0,c1,... (c0 + c1 n + c2 n^2 + ...). El motor la usa para demostrar
 * fórmulas con sumas (Zeilberger) y la contrasta antes con los términos del generador. */
typedef struct {
    const char *name;
    const char *rec;
} ck_prec;

static const ck_prec PREC[] = {
    /* ck_gen_motzkin: (n+2) M(n) = (2n+1) M(n-1) + (3n-3) M(n-2), con n -> n+2 */
    {"motzkin", "-3,-3;-5,-2;4,1"},
    /* ck_gen_desarreglos: D(n) = (n-1) (D(n-2) + D(n-1)), con n -> n+2 */
    {"desarreglos", "-1,-1;-1,-1;1"},
    /* ck_gen_involuciones: I(n) = I(n-1) + (n-1) I(n-2), con n -> n+2 */
    {"involuciones", "-1,-1;-1;1"},
    /* ck_gen_factorial: f <- f * n tras emitir f(n-1): f(n+1) = (n+1) f(n) */
    {"factorial", "-1,-1;1"},
    /* recurrencias lineales de coeficientes constantes (ck_recurrencias.c) */
    {"fibonacci", "-1;-1;1"},
    {"lucas", "-1;-1;1"},
    {"pell", "-1;-2;1"},
    {"jacobsthal", "-2;-1;1"},
};

#define N_PREC ((int)(sizeof PREC / sizeof PREC[0]))

const char *ck_precursive(int id) {
    const ck_seq *s = get(id);
    if (!s) return NULL;
    for (int i = 0; i < N_PREC; i++) {
        const char *a = PREC[i].name, *b = s->name;
        while (*a && *a == *b) {
            a++;
            b++;
        }
        if (*a == '\0' && *b == '\0') return PREC[i].rec;
    }
    return NULL;
}
