// SPDX-License-Identifier: GPL-3.0-or-later
/*
 * ck_big.c: enteros grandes con signo en base 10^9 (propios, sin dependencias)
 * y escritura de términos en decimal.
 *
 * Todas las operaciones admiten que el resultado sea también uno de los operandos.
 */
#include "ck_internal.h"

/* ---- magnitudes ---------------------------------------------------------------------- */

static int mag_cmp(const ck_big *a, const ck_big *b) {
    if (a->len != b->len) return a->len < b->len ? -1 : 1;
    for (int i = a->len - 1; i >= 0; i--) {
        if (a->d[i] != b->d[i]) return a->d[i] < b->d[i] ? -1 : 1;
    }
    return 0;
}

/* |r| = |a| + |b|. Primero las cifras comunes, luego la cola del más largo; el acarreo se
 * calcula sin saltos (x < 2·10^9 < 2^32). */
static int mag_add(ck_big *r, const ck_big *a, const ck_big *b) {
    if (a->len < b->len) {
        const ck_big *s = a;
        a = b;
        b = s;
    }
    int n = a->len;
    uint32_t carry = 0;
    int i = 0;
    for (; i < b->len; i++) {
        uint32_t x = a->d[i] + b->d[i] + carry;
        carry = x >= CK_BASE;
        r->d[i] = x - (carry ? CK_BASE : 0u);
    }
    for (; i < n; i++) {
        uint32_t x = a->d[i] + carry;
        carry = x >= CK_BASE;
        r->d[i] = x - (carry ? CK_BASE : 0u);
    }
    if (carry) {
        if (n >= CK_LIMBS) return CK_ERR;
        r->d[n++] = 1;
    }
    r->len = n;
    return CK_OK;
}

/* |r| = |a| − |b|, con |a| ≥ |b| (mismo esquema que mag_add). */
static void mag_sub(ck_big *r, const ck_big *a, const ck_big *b) {
    int n = a->len;
    uint32_t borrow = 0;
    int i = 0;
    for (; i < b->len; i++) {
        uint32_t s = b->d[i] + borrow;
        borrow = a->d[i] < s;
        r->d[i] = a->d[i] - s + (borrow ? CK_BASE : 0u);
    }
    for (; i < n; i++) {
        uint32_t s = borrow;
        borrow = a->d[i] < s;
        r->d[i] = a->d[i] - s + (borrow ? CK_BASE : 0u);
    }
    while (n > 0 && r->d[n - 1] == 0) n--;
    r->len = n;
}

/* ---- operaciones con signo ----------------------------------------------------------- */

void ck_big_set(ck_big *r, int64_t v) {
    uint64_t m = v < 0 ? (uint64_t)0 - (uint64_t)v : (uint64_t)v;
    r->neg = v < 0;
    r->len = 0;
    while (m) {
        r->d[r->len++] = (uint32_t)(m % CK_BASE);
        m /= CK_BASE;
    }
}

int ck_big_is_zero(const ck_big *a) { return a->len == 0; }

int ck_big_add(ck_big *r, const ck_big *a, const ck_big *b) {
    int an = a->neg, bn = b->neg;
    if (an == bn) {
        if (mag_add(r, a, b) != CK_OK) return CK_ERR;
        r->neg = r->len ? an : 0;
    } else if (mag_cmp(a, b) >= 0) {
        mag_sub(r, a, b);
        r->neg = r->len ? an : 0;
    } else {
        mag_sub(r, b, a);
        r->neg = r->len ? bn : 0;
    }
    return CK_OK;
}

int ck_big_sub(ck_big *r, const ck_big *a, const ck_big *b) {
    ck_big nb = *b;
    nb.neg = nb.len ? !nb.neg : 0;
    return ck_big_add(r, a, &nb);
}

int ck_big_mul_small(ck_big *r, const ck_big *a, int64_t m) {
    int mneg = m < 0;
    uint64_t um = mneg ? (uint64_t)(-m) : (uint64_t)m;
    int neg = a->neg ^ mneg;
    if (um == 0 || a->len == 0) {
        r->len = 0;
        r->neg = 0;
        return CK_OK;
    }
    uint64_t carry = 0;
    int n = a->len;
    for (int i = 0; i < n; i++) {
        uint64_t x = (uint64_t)a->d[i] * um + carry;
        r->d[i] = (uint32_t)(x % CK_BASE);
        carry = x / CK_BASE;
    }
    while (carry) {
        if (n >= CK_LIMBS) return CK_ERR;
        r->d[n++] = (uint32_t)(carry % CK_BASE);
        carry /= CK_BASE;
    }
    r->len = n;
    r->neg = neg;
    return CK_OK;
}

int ck_big_div_small(ck_big *r, const ck_big *a, int64_t m) {
    if (m == 0) return CK_ERR;
    int mneg = m < 0;
    uint64_t um = mneg ? (uint64_t)(-m) : (uint64_t)m;
    int neg = a->neg ^ mneg;
    uint64_t rem = 0;
    int n = a->len;
    for (int i = n - 1; i >= 0; i--) {
        uint64_t x = rem * CK_BASE + a->d[i];
        r->d[i] = (uint32_t)(x / um);
        rem = x % um;
    }
    if (rem != 0) return CK_ERR;
    while (n > 0 && r->d[n - 1] == 0) n--;
    r->len = n;
    r->neg = n ? neg : 0;
    return CK_OK;
}

/* Propaga los acarreos de t[0..n−1]: cada cifra queda < 10^9. */
static void carry_pass(uint64_t *t, int n) {
    uint64_t carry = 0;
    for (int k = 0; k < n; k++) {
        uint64_t x = t[k] + carry;
        t[k] = x % CK_BASE;
        carry = x / CK_BASE;
    }
}

/* Filas de productos parciales que se acumulan antes de propagar acarreos: con cifras
 * < 10^9, cada producto es < 10^18 y 16·(10^9 − 1)² + 10^9 < 2^64, así que ninguna cifra
 * de 64 bits se desborda. */
#define CK_MUL_ROWS 16

int ck_big_mul(ck_big *r, const ck_big *a, const ck_big *b) {
    if (a->len == 0 || b->len == 0) {
        r->len = 0;
        r->neg = 0;
        return CK_OK;
    }
    if (a->len + b->len - 1 > CK_LIMBS) return CK_ERR;
    uint64_t t[2 * CK_LIMBS];
    int n = a->len + b->len;
    for (int i = 0; i < n; i++) t[i] = 0;
    for (int i = 0; i < a->len; i++) {
        uint64_t ai = a->d[i];
        uint64_t *ti = t + i;
        for (int j = 0; j < b->len; j++) ti[j] += ai * b->d[j];
        if (i % CK_MUL_ROWS == CK_MUL_ROWS - 1) carry_pass(t, n);
    }
    /* el producto cabe en n cifras: tras la última pasada no queda acarreo */
    carry_pass(t, n);
    while (n > 0 && t[n - 1] == 0) n--;
    if (n > CK_LIMBS) return CK_ERR;
    int neg = a->neg ^ b->neg;
    for (int i = 0; i < n; i++) r->d[i] = (uint32_t)t[i];
    r->len = n;
    r->neg = neg;
    return CK_OK;
}

int ck_big_to_dec(const ck_big *a, char *buf, size_t cap) {
    char tmp[CK_LIMBS * 9 + 2];
    size_t k = 0;
    if (a->len == 0) {
        tmp[k++] = '0';
    } else {
        /* cifras de menor a mayor peso, luego se invierten */
        for (int i = 0; i < a->len; i++) {
            uint32_t x = a->d[i];
            int last = i == a->len - 1;
            for (int j = 0; j < 9; j++) {
                if (last && x == 0) break;
                tmp[k++] = (char)('0' + x % 10);
                x /= 10;
            }
        }
        if (a->neg) tmp[k++] = '-';
    }
    if (k > cap) return CK_ERR;
    for (size_t i = 0; i < k; i++) buf[i] = tmp[k - 1 - i];
    return (int)k;
}

/* ---- salida -------------------------------------------------------------------------- */

void ck_emit(ck_out *o, const ck_big *x) {
    if (!ck_more(o)) return;
    /* hace falta sitio para el número, '\n' y el '\0' final */
    if (o->pos + 2 > o->cap) {
        o->err = 1;
        return;
    }
    int len = ck_big_to_dec(x, o->buf + o->pos, o->cap - o->pos - 2);
    if (len < 0) {
        o->err = 1;
        return;
    }
    o->pos += (size_t)len;
    o->buf[o->pos++] = '\n';
    o->count++;
}

void ck_emit_i64(ck_out *o, int64_t v) {
    ck_big x;
    ck_big_set(&x, v);
    ck_emit(o, &x);
}
