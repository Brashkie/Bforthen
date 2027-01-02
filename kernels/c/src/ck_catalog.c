// SPDX-License-Identifier: GPL-3.0-or-later
/*
 * ck_catalog.c: catalog of sequences and public interface (ck.h).
 *
 * The "order" column declares the linear recurrence that the code implements literally
 * (see ck_recurrences.c). It is the only human claim that the engine accepts without
 * checking, and reading the generator is enough to review it. 0 = nothing is declared.
 */
#include "ck_internal.h"

#define REC "recurrence"
#define SUM "sum"
#define COMB "combinatorics"
#define NUM "numbers"

static const ck_seq CATALOG[] = {
    /* linear recurrences */
    {"fibonacci", REC, "Iterative Fibonacci: (a, b) <- (b, a + b)", 2, 0, ck_gen_fibonacci},
    {"lucas", REC, "Lucas: L(n+2) = L(n+1) + L(n), L(0) = 2, L(1) = 1", 2, 0, ck_gen_lucas},
    {"pell", REC, "Pell: P(n+2) = 2 P(n+1) + P(n)", 2, 0, ck_gen_pell},
    {"jacobsthal", REC, "Jacobsthal: J(n+2) = J(n+1) + 2 J(n)", 2, 0, ck_gen_jacobsthal},
    {"tribonacci", REC, "Tribonacci: T(n+3) = T(n+2) + T(n+1) + T(n)", 3, 0, ck_gen_tribonacci},
    {"perrin", REC, "Perrin: P(n+3) = P(n+1) + P(n)", 3, 0, ck_gen_perrin},
    {"hanoi", REC, "Towers of Hanoi: h(n) = 2 h(n-1) + 1 moves", 2, 0, ck_gen_hanoi},
    {"hypercube", REC, "Edges of the hypercube: e(n) = 2 e(n-1) + 2^(n-1)", 2, 0, ck_gen_hypercube},
    {"strings_no_11", REC, "Binary strings without 11 (dynamic programming, 2 states)", 2, 0,
     ck_gen_strings_no_11},
    /* sums in a loop: a(n) = a(n-1) + p(n), order = degree(p) + 2 */
    {"triangular", SUM, "Loop: s += k for k = 0..n", 3, 0, ck_gen_triangular},
    {"sum_squares", SUM, "Loop: s += k^2", 4, 0, ck_gen_sum_squares},
    {"sum_cubes", SUM, "Loop: s += k^3", 5, 0, ck_gen_sum_cubes},
    {"odd_sum", SUM, "Sum of the first n odd numbers", 3, 0, ck_gen_odd_sum},
    {"pentagonal", SUM, "Pentagonal numbers: p(n) = p(n-1) + 3n - 2", 3, 0, ck_gen_pentagonal},
    {"lazy_caterer", SUM, "Lazy caterer: regions of a plane with n cuts", 3, 0, ck_gen_lazy_caterer},
    {"cake", SUM, "Cake numbers: regions of a cube with n cuts", 4, 0, ck_gen_cake},
    {"sum_fib_squares", SUM, "Loop: s += F(k)^2 with iterative Fibonacci", 4, 0,
     ck_gen_sum_fib_squares},
    /* combinatorics */
    {"powers_of_3", COMB, "3^n by fast exponentiation", 1, 0, ck_gen_powers_of_3},
    {"self_maps", COMB, "Maps from a set of n elements to itself: n^n", 0, 0, ck_gen_self_maps},
    {"factorial", COMB, "Permutations: running product", 0, 0, ck_gen_factorial},
    {"sum_factorials", COMB, "Loop: s += k!", 0, 0, ck_gen_sum_factorials},
    {"catalan_dp", COMB, "Binary trees with n nodes (convolution)", 0, 0, ck_gen_catalan_dp},
    {"central_binomial", COMB, "Middle of row 2n of Pascal's triangle (sums)", 0, 0,
     ck_gen_central_binomial},
    {"pascal_row", COMB, "Sum of row n of Pascal's triangle", 0, 0, ck_gen_pascal_row},
    {"pairs", COMB, "Handshakes: pairs i < j with two loops", 0, 0, ck_gen_pairs},
    {"tetrahedral", COMB, "Triples i <= j <= k < n with three loops", 0, 0, ck_gen_tetrahedral},
    {"domino", COMB, "Tilings of 2xn with dominoes: sum of binomials", 0, 0, ck_gen_domino},
    {"derangements", COMB, "Permutations without fixed points", 0, 0, ck_gen_derangements},
    {"involutions", COMB, "Permutations with s^2 = id", 0, 0, ck_gen_involutions},
    {"bell", COMB, "Partitions of a set (Aitken's triangle)", 0, 0, ck_gen_bell},
    {"motzkin", COMB, "Motzkin paths", 0, 0, ck_gen_motzkin},
    {"partitions", COMB, "Partitions of n (dynamic programming)", 0, 0, ck_gen_partitions},
    /* number theory */
    {"euclid_fib", NUM, "Steps of Euclid on (F(n+2), F(n+1))", 0, 0, ck_gen_euclid_fib},
    {"phi", NUM, "Euler's phi by counting with gcd", 0, 0, ck_gen_phi},
    {"primes", NUM, "pi(n) with the sieve of Eratosthenes", 0, 0, ck_gen_primes},
    {"sigma", NUM, "Sum of divisors", 0, 0, ck_gen_sigma},
    {"divisors", NUM, "Number of divisors", 0, 0, ck_gen_divisors},
    {"collatz", NUM, "Collatz steps down to 1", 0, 0, ck_gen_collatz},
    {"popcount", NUM, "Bits set in n (Kernighan)", 0, 0, ck_gen_popcount},
};

#define N_SEQ ((int)(sizeof(CATALOG) / sizeof(CATALOG[0])))

static const ck_seq *get(int id) { return id >= 0 && id < N_SEQ ? &CATALOG[id] : NULL; }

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

/* ---- recurrences with polynomial coefficients (P-recursive) ----------------------------
 *
 * Like the "order" column, each line declares the recurrence that the generator
 * implements LITERALLY (reading its loop is enough to check it):
 *
 *     p_0(n) a(n) + p_1(n) a(n+1) + ... + p_r(n) a(n+r) = 0   for every n >= 0
 *
 * Format: polynomials p_0; p_1; ...; p_r separated by ';', each one as a list of
 * coefficients c0,c1,... (c0 + c1 n + c2 n^2 + ...). The engine uses it to prove
 * formulas with sums (Zeilberger) and first checks it against the generator's terms. */
typedef struct {
    const char *name;
    const char *rec;
} ck_prec;

static const ck_prec PREC[] = {
    /* ck_gen_motzkin: (n+2) M(n) = (2n+1) M(n-1) + (3n-3) M(n-2), with n -> n+2 */
    {"motzkin", "-3,-3;-5,-2;4,1"},
    /* ck_gen_derangements: D(n) = (n-1) (D(n-2) + D(n-1)), with n -> n+2 */
    {"derangements", "-1,-1;-1,-1;1"},
    /* ck_gen_involutions: I(n) = I(n-1) + (n-1) I(n-2), with n -> n+2 */
    {"involutions", "-1,-1;-1;1"},
    /* ck_gen_factorial: f <- f * n after emitting f(n-1): f(n+1) = (n+1) f(n) */
    {"factorial", "-1,-1;1"},
    /* linear recurrences with constant coefficients (ck_recurrences.c) */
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
