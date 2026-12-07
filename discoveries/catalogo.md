# Catálogo de hallazgos de Bforthen

> Generado por `bforthen catalogo` el 2026-12-07T03:44:45Z a partir de los registros de `discoveries/`,
> que solo crecen. Para regenerarlo: `bforthen catalogo` desde la raíz del proyecto.

| Estado | Significado |
|---|---|
| **DEMOSTRADO** | Hay una demostración para todo $n$, comprobada por el motor. |
| CONJETURA | Coincide en todos los valores comprobados (exactos o con las cifras indicadas), pero no hay demostración. |
| DESCARTADO | Hay un contraejemplo. |

## Resumen

| Registro | Demostrados | Conjeturas | Otros |
|---|---:|---:|---:|
| Identidades (minería) | 1660 | 1100 | 239 |
| Fórmulas para sucesiones | 14 | 10 | 0 |
| Búsqueda evolutiva | 6 | 6 | 0 |
| Fracciones continuas | 0 | 46 | 0 |
| Algoritmos | 39 | 0 | 0 |

Contenido: [Teoremas](#teoremas) · [Sucesiones](#fórmulas-para-sucesiones) · [Identidades](#identidades) · [Fracciones continuas](#fracciones-continuas) · [Algoritmos](#algoritmos)

## Teoremas

Fórmulas encontradas por la búsqueda evolutiva y **demostradas para todo $n$** con el método de Zeilberger ([detalle](../docs/VERIFICACION.md)). La recurrencia es la que el algoritmo C implementa literalmente; el certificado $G(n,k)$ se puede comprobar a mano.

### Teorema 1 · pell

*Pell: P(n+2) = 2 P(n+1) + P(n)* (algoritmo C). Para todo $n \ge 0$:

$$a(n) = \sum_{k=1}^{n} 2^{k - 1}\,\binom{n}{n + 1 - 2k}$$

**Demostración.** El algoritmo cumple, para $n \ge 0$,

$$a(n+2) - 2\,a(n+1) - a(n) = 0$$

Sea $F(n,k)$ el sumando. Con el certificado

$$G(n,k) = -\frac{2^{k - 1}\,n!}{(n - 2k + 3)!\,(2k - 3)!}$$

se cumple $\sum_j p_j(n)\,F(n+j,k) = G(n,k+1) - G(n,k)$ (identidad de polinomios comprobada en 9 puntos, junto con los términos de frontera). Sumando en $k$, la fórmula cumple la misma recurrencia para $n \ge 2$, donde su coeficiente principal no se anula, y coincide con el algoritmo en $n = 0, \dots, 3$. Por inducción, coinciden para todo $n$. $\blacksquare$

### Teorema 2 · jacobsthal

*Jacobsthal: J(n+2) = J(n+1) + 2 J(n)* (algoritmo C). Para todo $n \ge 0$:

$$a(n) = \sum_{k=0}^{n} \binom{n}{2n - \left(3k + 2\right)}$$

**Demostración.** El algoritmo cumple, para $n \ge 0$,

$$a(n+2) - a(n+1) - 2\,a(n) = 0$$

Sea $F(n,k)$ el sumando. Con el certificado

$$G(n,k) = -\left(3n - 3k + 3\right)\frac{n!}{(2n - 3k + 2)!\,(-n + 3k - 1)!}$$

se cumple $\sum_j p_j(n)\,F(n+j,k) = G(n,k+1) - G(n,k)$ (identidad de polinomios comprobada en 25 puntos, junto con los términos de frontera). Sumando en $k$, la fórmula cumple la misma recurrencia para $n \ge 0$, donde su coeficiente principal no se anula, y coincide con el algoritmo en $n = 0, \dots, 1$. Por inducción, coinciden para todo $n$. $\blacksquare$

### Teorema 3 · motzkin

*Caminos de Motzkin* (algoritmo C). Para todo $n \ge 0$:

$$a(n) = \sum_{k=0}^{n} \frac{\binom{n}{2k}\,\left(2k\right)!}{\left(k + 1\right)!\,k!}$$

**Demostración.** El algoritmo cumple, para $n \ge 0$,

$$\left(n + 4\right)\,a(n+2) - \left(2n + 5\right)\,a(n+1) - \left(3n + 3\right)\,a(n) = 0$$

Sea $F(n,k)$ el sumando. Con el certificado

$$G(n,k) = -\left(4n + 4\right)\frac{n!}{k!\,(k - 1)!\,(n - 2k + 2)!}$$

se cumple $\sum_j p_j(n)\,F(n+j,k) = G(n,k+1) - G(n,k)$ (identidad de polinomios comprobada en 16 puntos, junto con los términos de frontera). Sumando en $k$, la fórmula cumple la misma recurrencia para $n \ge 1$, donde su coeficiente principal no se anula, y coincide con el algoritmo en $n = 0, \dots, 2$. Por inducción, coinciden para todo $n$. $\blacksquare$

### Teorema 4 · desarreglos

*Permutaciones sin puntos fijos* (algoritmo C). Para todo $n \ge 0$:

$$a(n) = \sum_{k=0}^{n} \frac{\binom{-\left(k + 1\right)}{n - k}\,\left(n - k\right)!}{\left(-1\right)^{n}}$$

**Demostración.** El algoritmo cumple, para $n \ge 0$,

$$a(n+2) - \left(n + 1\right)\,a(n+1) - \left(n + 1\right)\,a(n) = 0$$

Sea $F(n,k)$ el sumando. La misma recurrencia se cumple **término a término**: $\sum_j p_j(n)\,F(n+j,k) = 0$ para cada $k$ (identidad de polinomios comprobada en 10 puntos, junto con los términos de frontera). Sumando en $k$, la fórmula cumple la misma recurrencia para $n \ge 0$, donde su coeficiente principal no se anula, y coincide con el algoritmo en $n = 0, \dots, 1$. Por inducción, coinciden para todo $n$. $\blacksquare$

### Teorema 5 · involuciones

*Permutaciones con s^2 = id* (algoritmo C). Para todo $n \ge 0$:

$$a(n) = \sum_{k=0}^{n} \frac{\binom{n}{2k}\,\left(2k\right)!}{2^{k}\,k!}$$

**Demostración.** El algoritmo cumple, para $n \ge 0$,

$$a(n+2) - a(n+1) - \left(n + 1\right)\,a(n) = 0$$

Sea $F(n,k)$ el sumando. Con el certificado

$$G(n,k) = -\left(2n + 2\right)\frac{2^{-k}\,n!}{(k - 1)!\,(n - 2k + 2)!}$$

se cumple $\sum_j p_j(n)\,F(n+j,k) = G(n,k+1) - G(n,k)$ (identidad de polinomios comprobada en 16 puntos, junto con los términos de frontera). Sumando en $k$, la fórmula cumple la misma recurrencia para $n \ge 1$, donde su coeficiente principal no se anula, y coincide con el algoritmo en $n = 0, \dots, 2$. Por inducción, coinciden para todo $n$. $\blacksquare$

### Teorema 6 · jacobsthal

*Jacobsthal: J(n+2) = J(n+1) + 2 J(n)* (algoritmo C). Para todo $n \ge 0$:

$$a(n) = \sum_{k=1}^{n} \binom{k - 1}{n - k} \cdot 2^{n - k}$$

**Demostración.** El algoritmo cumple, para $n \ge 0$,

$$a(n+2) - a(n+1) - 2\,a(n) = 0$$

Sea $F(n,k)$ el sumando. Con el certificado

$$G(n,k) = -4\,\frac{2^{n - k}\,(k - 1)!}{(n - k + 2)!\,(-n + 2k - 3)!}$$

se cumple $\sum_j p_j(n)\,F(n+j,k) = G(n,k+1) - G(n,k)$ (identidad de polinomios comprobada en 12 puntos, junto con los términos de frontera). Sumando en $k$, la fórmula cumple la misma recurrencia para $n \ge 1$, donde su coeficiente principal no se anula, y coincide con el algoritmo en $n = 0, \dots, 2$. Por inducción, coinciden para todo $n$. $\blacksquare$

## Fórmulas para sucesiones

Sucesiones generadas por algoritmos de la biblioteca C (`kernels/c`) y la fórmula cerrada que encontró el motor.

| Sucesión | Fórmula | Estado | Evidencia |
|---|---|---|---|
| aplicaciones | $a(n) = n^{n}$ | CONJETURA | 120 términos exactos |
| binomial_central | $a(n) = \binom{\sum_{k=1}^{n} 2}{n}$ | CONJETURA | 120 términos exactos |
| cadenas_sin_11 | $a(n) = F_{n + 2}$ | **DEMOSTRADO** | C-finita, orden ≤ 4 |
| catalan_dp | $a(n) = \frac{\binom{\sum_{k=1}^{n} 2}{n}}{\sum_{k=0}^{n} 1}$ | CONJETURA | 120 términos exactos |
| desarreglos | $a(n) = \sum_{k=0}^{n} \frac{\binom{-\left(k + 1\right)}{n - k}\,\left(n - k\right)!}{\left(-1\right)^{n}}$ | **DEMOSTRADO** | Zeilberger ([teorema 4](#teorema-4--desarreglos)) |
| domino | $a(n) = F_{\sum_{k=0}^{n} 1}$ | CONJETURA | 120 términos exactos |
| euclides_fib | $a(n) = \sum_{k=0}^{n} \binom{1}{\binom{2}{k}}$ | CONJETURA | 92 términos exactos |
| factorial | $a(n) = n!$ | CONJETURA | 120 términos exactos |
| fibonacci | $a(n) = F_{n}$ | **DEMOSTRADO** | C-finita, orden ≤ 4 |
| fila_pascal | $a(n) = 2^{n}$ | CONJETURA | 120 términos exactos |
| hanoi | $a(n) = 2^{n} - 1$ | **DEMOSTRADO** | C-finita, orden ≤ 4 |
| hipercubo | $a(n) = \frac{n \cdot 2^{n}}{2}$ | **DEMOSTRADO** | C-finita, orden ≤ 4 |
| impares | $a(n) = n\,n$ | **DEMOSTRADO** | C-finita, orden ≤ 7 |
| involuciones | $a(n) = \sum_{k=0}^{n} \frac{\binom{n}{2k}\,\left(2k\right)!}{2^{k}\,k!}$ | **DEMOSTRADO** | Zeilberger ([teorema 5](#teorema-5--involuciones)) |
| jacobsthal | $a(n) = \sum_{k=0}^{n} \binom{n}{2n - \left(3k + 2\right)}$ | **DEMOSTRADO** | Zeilberger ([teorema 2](#teorema-2--jacobsthal)) |
| jacobsthal | $a(n) = \sum_{k=1}^{n} \binom{k - 1}{n - k} \cdot 2^{n - k}$ | **DEMOSTRADO** | Zeilberger ([teorema 6](#teorema-6--jacobsthal)) |
| lucas | $a(n) = F_{\sum_{k=0}^{n} 1} + F_{n - 1}$ | **DEMOSTRADO** | C-finita, orden ≤ 6 |
| motzkin | $a(n) = \sum_{k=0}^{n} \frac{\binom{n}{2k}\,\left(2k\right)!}{\left(k + 1\right)!\,k!}$ | **DEMOSTRADO** | Zeilberger ([teorema 3](#teorema-3--motzkin)) |
| pares | $a(n) = \binom{n}{2}$ | CONJETURA | 120 términos exactos |
| pastel | $a(n) = \sum_{k=0}^{n} \left(1 + \binom{k}{2}\right)$ | **DEMOSTRADO** | C-finita, orden ≤ 9 |
| pell | $a(n) = \sum_{k=1}^{n} 2^{k - 1}\,\binom{n}{n + 1 - 2k}$ | **DEMOSTRADO** | Zeilberger ([teorema 1](#teorema-1--pell)) |
| pentagonales | $a(n) = \sum_{k=1}^{n} \left(\sum_{j=1}^{k} 3 - 2\right)$ | **DEMOSTRADO** | C-finita, orden ≤ 7 |
| perezoso | $a(n) = 1 + \sum_{k=0}^{n} k$ | **DEMOSTRADO** | C-finita, orden ≤ 7 |
| popcount | $a(n) = \sum_{k=0}^{n} \binom{\binom{1}{\left(-1\right)^{1 - \binom{-k}{k}}}}{\left(-1\right)^{F_{k} + \binom{n}{k}}}$ | CONJETURA | búsqueda evolutiva, 120 términos |
| potencias_3 | $a(n) = 3^{n}$ | **DEMOSTRADO** | C-finita, orden ≤ 2 |
| suma_cuadrados | $a(n) = \sum_{k=0}^{n} k\,k$ | **DEMOSTRADO** | C-finita, orden ≤ 9 |
| suma_cubos | $a(n) = \sum_{k=0}^{n} k^{3}$ | **DEMOSTRADO** | C-finita, orden ≤ 10 |
| suma_factoriales | $a(n) = \sum_{k=0}^{n} k!$ | CONJETURA | 120 términos exactos |
| suma_fib_cuadrados | $a(n) = \sum_{k=0}^{n} F_{k}^{2}$ | **DEMOSTRADO** | C-finita, orden ≤ 8 |
| tetraedricos | $a(n) = \sum_{k=0}^{n} \sum_{j=0}^{k} j$ | CONJETURA | 120 términos exactos |
| triangulares | $a(n) = \sum_{k=0}^{n} k$ | **DEMOSTRADO** | C-finita, orden ≤ 6 |

## Identidades

La minería enumera fórmulas, agrupa las que valen lo mismo y verifica las igualdades: **1660 demostradas** y 1100 conjeturas. Aquí, las más pequeñas de cada grupo; la lista completa está en [`identidades.log`](identidades.log).

### Demostradas (las 40 más pequeñas)

| Identidad | Evidencia |
|---|---|
| $\binom{n}{1} = n$ | C-finita, orden ≤ 4 |
| $F_{-n}^{2} = F_{n}^{2}$ | C-finita, orden ≤ 6 |
| $F_{-n}^{3!} = F_{n}^{3!}$ | C-finita, orden ≤ 14 |
| $-F_{-n}\,F_{-n} = -F_{n}^{2}$ | C-finita, orden ≤ 7 |
| $F_{n} - F_{n - 1} = F_{n - 2}$ | C-finita, orden ≤ 6 |
| $F_{1 - n}^{2} = F_{n - 1}^{2}$ | C-finita, orden ≤ 6 |
| $F_{2 - n}^{2} = F_{n - 2}^{2}$ | C-finita, orden ≤ 6 |
| $F_{3 - n}^{2} = F_{n - 3}^{2}$ | C-finita, orden ≤ 6 |
| $F_{n - 1} - F_{n} = -F_{n - 2}$ | C-finita, orden ≤ 6 |
| $F_{-n}\,F_{n}^{2} = F_{-n}^{3}$ | C-finita, orden ≤ 10 |
| $F_{-n}^{1 + 3} = F_{n}^{1 + 3}$ | C-finita, orden ≤ 10 |
| $F_{n} + F_{n - 3} = 2F_{n - 1}$ | C-finita, orden ≤ 6 |
| $F_{n} - F_{n - 3} = 2F_{n - 2}$ | C-finita, orden ≤ 6 |
| $F_{-n} + F_{3 - n} = 2F_{2 - n}$ | C-finita, orden ≤ 6 |
| $F_{1 - n}^{3!} = F_{n - 1}^{3!}$ | C-finita, orden ≤ 14 |
| $F_{2 - n}^{3!} = F_{n - 2}^{3!}$ | C-finita, orden ≤ 14 |
| $F_{3 - n}^{3!} = F_{n - 3}^{3!}$ | C-finita, orden ≤ 14 |
| $F_{n - 3} - F_{n} = -2F_{n - 2}$ | C-finita, orden ≤ 6 |
| $\binom{-n}{2} = \sum_{k=0}^{n} k$ | C-finita, orden ≤ 6 |
| $\sum_{k=1}^{n} F_{k - 2} = F_{n}$ | C-finita, orden ≤ 5 |
| $\binom{2 - n}{3} = -\binom{n}{3}$ | C-finita, orden ≤ 8 |
| $F_{-n}^{F_{3!}} = F_{n}^{F_{3!}}$ | C-finita, orden ≤ 18 |
| $-F_{n} - F_{n - 3} = -2F_{n - 1}$ | C-finita, orden ≤ 6 |
| $F_{-n} - F_{3 - n} = -2F_{1 - n}$ | C-finita, orden ≤ 6 |
| $F_{3! - n}^{3!} = F_{n - 3!}^{3!}$ | C-finita, orden ≤ 14 |
| $\sum_{k=1}^{n} -F_{k - 2} = -F_{n}$ | C-finita, orden ≤ 5 |
| $1 - 2^{-n} = \sum_{k=1}^{n} 2^{-k}$ | C-finita, orden ≤ 4 |
| $1 - \sum_{k=1}^{n} 2^{-k} = 2^{-n}$ | C-finita, orden ≤ 4 |
| $2 - 2^{-n} = \sum_{k=0}^{n} 2^{-k}$ | C-finita, orden ≤ 4 |
| $\sum_{k=1}^{n} 2F_{k - 2} = 2F_{n}$ | C-finita, orden ≤ 5 |
| $\sum_{k=1}^{n} 3F_{k - 2} = 3F_{n}$ | C-finita, orden ≤ 5 |
| $\binom{2 - n}{2} = \binom{n - 1}{2}$ | C-finita, orden ≤ 6 |
| $\binom{3 - n}{2} = \binom{n - 2}{2}$ | C-finita, orden ≤ 6 |
| $2^{-n} - 1 = -\sum_{k=1}^{n} 2^{-k}$ | C-finita, orden ≤ 4 |
| $2^{-n} - 2 = -\sum_{k=0}^{n} 2^{-k}$ | C-finita, orden ≤ 4 |
| $\sum_{k=0}^{n} 2^{-k} - 2 = -2^{-n}$ | C-finita, orden ≤ 4 |
| $\binom{n}{2} - \sum_{k=0}^{n} k = -n$ | C-finita, orden ≤ 8 |
| $1 + \sum_{k=0}^{n} F_{k} = F_{n + 2}$ | C-finita, orden ≤ 6 |
| $F_{n + 2} - 1 = \sum_{k=0}^{n} F_{k}$ | C-finita, orden ≤ 6 |
| $\sum_{k=0}^{n} F_{k - 2} = F_{n} - 1$ | C-finita, orden ≤ 6 |

### Conjeturas (las 20 más pequeñas)

| Identidad | Evidencia |
|---|---|
| $F_{-n}^{n} = F_{n}^{n}$ | valores exactos 0…39 |
| $F_{-n}^{-2} = F_{n}^{-2}$ | valores exactos 0…39 |
| $F_{-n}^{-n} = F_{n}^{-n}$ | valores exactos 0…39 |
| $F_{-n}^{-3!} = F_{n}^{-3!}$ | valores exactos 0…39 |
| $\binom{n + 3}{n + 2} = n + 3$ | valores exactos 0…39 |
| $F_{-n\,n}^{n} = F_{n\,n}^{n}$ | valores exactos 0…39 |
| $F_{-n}^{n\,n} = F_{n}^{n\,n}$ | valores exactos 0…39 |
| $\binom{-2}{n - 1}^{n} = n^{n}$ | valores exactos 0…39 |
| $F_{2 - n}^{n} = F_{n - 2}^{n}$ | valores exactos 0…39 |
| $F_{\binom{-2}{n - 1}} = F_{-n}$ | valores exactos 0…39 |
| $-F_{n - n^{3}} = F_{n^{3} - n}$ | valores exactos 0…39 |
| $-F_{n^{3} - n} = F_{n - n^{3}}$ | valores exactos 0…39 |
| $F_{-n}^{2 - n} = F_{n}^{2 - n}$ | valores exactos 0…39 |
| $F_{-n}^{n + 2} = F_{n}^{n + 2}$ | valores exactos 0…39 |
| $F_{-n}^{n - 2} = F_{n}^{n - 2}$ | valores exactos 0…39 |
| $F_{-n\,n}^{-n} = F_{n\,n}^{-n}$ | valores exactos 0…39 |
| $F_{-n}^{-n\,n} = F_{n}^{-n\,n}$ | valores exactos 0…39 |
| $\binom{n}{n - 3} = \binom{n}{3}$ | valores exactos 0…39 |
| $F_{1 - n}^{-2} = F_{n - 1}^{-2}$ | valores exactos 0…39 |
| $F_{2 - n}^{-2} = F_{n - 2}^{-2}$ | valores exactos 0…39 |

## Fracciones continuas

Cada fila es una fracción continua con coeficientes polinómicos

$$x = a(0) + \cfrac{b(1)}{a(1) + \cfrac{b(2)}{a(2) + \cdots}}$$

confirmada con aritmética de 128 bits en Zig y, de forma independiente, en Fortran `real(16)`. Son CONJETURAS: coinciden en las cifras indicadas.

| Constante | $a(n)$ | $b(n)$ | Cifras | Nota |
|---|---|---|---:|---|
| $\frac{1}{e - 2}$ | $n + 1$ | $n$ | 31.3 | Euler: $\frac{1}{e - 2}$ |
| $\frac{4 + \pi }{\pi }$ | $2$ | $4n^2 - 4n + 1$ | 25.4 | Brouncker: $1 + \frac{4}{\pi }$ |
| $\frac{5}{\zeta(2)}$ | $11n^2 + 11n + 3$ | $n^4$ | 31.4 | Apéry: $\frac{5}{\zeta(2)}$ |
| $\frac{6}{\zeta(3)}$ | $34n^3 + 51n^2 + 27n + 5$ | $-n^6$ | 30.9 | Apéry: $\frac{6}{\zeta(3)}$ |
| $\frac{-3 - e}{1 + e}$ | $4n - 2$ | $1$ | 31.5 | nueva para el motor, por revisar en la literatura |
| $e$ | $n + 3$ | $-n$ | 31.2 | nueva para el motor, por revisar en la literatura |
| $\frac{1}{e - 1}$ | $n$ | $n$ | 31.8 | nueva para el motor, por revisar en la literatura |
| $\frac{e}{e - 1}$ | $n + 2$ | $-n$ | 31.8 | nueva para el motor, por revisar en la literatura |
| $\frac{e}{e - 2}$ | $n + 4$ | $-n$ | 31.5 | nueva para el motor, por revisar en la literatura |
| $\frac{1}{2e - 5}$ | $n + 2$ | $n$ | 31.0 | nueva para el motor, por revisar en la literatura |
| $\frac{-e}{2e - 6}$ | $n + 5$ | $-n$ | 31.1 | nueva para el motor, por revisar en la literatura |
| $\frac{2 + \pi }{\pi  - 2}$ | $4$ | $4n^2 - 1$ | 26.8 | nueva para el motor, por revisar en la literatura |
| $\frac{-2}{\pi  - 4}$ | $2$ | $n^2$ | 26.6 | nueva para el motor, por revisar en la literatura |
| $\frac{2}{\pi }$ | $3n + 1$ | $-2n^2 + n$ | 31.4 | nueva para el motor, por revisar en la literatura |
| $\frac{2}{2 + \pi }$ | $3n$ | $-2n^2 + 3n$ | 31.0 | nueva para el motor, por revisar en la literatura |
| $\frac{2}{\pi  - 2}$ | $3n + 2$ | $-2n^2 + n$ | 30.7 | nueva para el motor, por revisar en la literatura |
| $\frac{4}{\pi }$ | $2n + 1$ | $n^2$ | 31.6 | nueva para el motor, por revisar en la literatura |
| $\frac{4}{\pi }$ | $3n + 1$ | $-2n^2 + 3n$ | 30.5 | nueva para el motor, por revisar en la literatura |
| $\frac{-2}{4 + \pi }$ | $3n - 1$ | $-2n^2 + 3n$ | 30.6 | nueva para el motor, por revisar en la literatura |
| $\frac{4}{\pi  - 2}$ | $2n + 3$ | $n^2 + 2n$ | 31.4 | nueva para el motor, por revisar en la literatura |
| $\frac{-2}{\pi  - 4}$ | $3n + 3$ | $-2n^2 - n$ | 31.4 | nueva para el motor, por revisar en la literatura |
| $\frac{4 + 3\pi }{4}$ | $3n + 3$ | $-2n^2 + n + 3$ | 30.9 | nueva para el motor, por revisar en la literatura |
| $\frac{1}{\zeta(2)}$ | $2n^2 + 2n + 1$ | $-n^4$ | 23.9 | nueva para el motor, por revisar en la literatura |
| $\frac{-1}{\zeta(2) - 2}$ | $2n^2 + 2n + 3$ | $-n^4$ | 25.5 | nueva para el motor, por revisar en la literatura |
| $\frac{2}{2\zeta(2) - 3}$ | $2n^2 + 2n + 7$ | $-n^4$ | 26.8 | nueva para el motor, por revisar en la literatura |
| $\frac{4}{\zeta(2)}$ | $7n^2 + 7n + 2$ | $8n^4$ | 31.5 | nueva para el motor, por revisar en la literatura |
| $\frac{1}{\zeta(3)}$ | $2n^3 + 3n^2 + 3n + 1$ | $-n^6$ | 24.5 | nueva para el motor, por revisar en la literatura |
| $\frac{1}{\zeta(3) - 1}$ | $2n^3 + 3n^2 + 11n + 5$ | $-n^6$ | 26.6 | nueva para el motor, por revisar en la literatura |
| $\frac{1}{\ln 2}$ | $1$ | $n^2$ | 24.4 | nueva para el motor, por revisar en la literatura |
| $\frac{-1}{\ln 2 - 1}$ | $3$ | $n^2$ | 29.5 | nueva para el motor, por revisar en la literatura |
| $\frac{1}{2\ln 2 - 1}$ | $2$ | $n^2 + n$ | 25.7 | nueva para el motor, por revisar en la literatura |
| $\frac{2}{2\ln 2 - 1}$ | $5$ | $n^2$ | 31.1 | nueva para el motor, por revisar en la literatura |
| $\frac{-1}{4\ln 2 - 3}$ | $4$ | $n^2 + n$ | 31.5 | nueva para el motor, por revisar en la literatura |
| $\frac{1}{\ln 2}$ | $3n + 2$ | $-2n^2$ | 30.9 | nueva para el motor, por revisar en la literatura |
| $\frac{-1}{\ln 2 - 1}$ | $3n + 4$ | $-2n^2 - 2n$ | 30.9 | nueva para el motor, por revisar en la literatura |
| $\frac{1}{2\ln 2 - 1}$ | $3n + 3$ | $-2n^2$ | 30.9 | nueva para el motor, por revisar en la literatura |
| $\frac{-1}{4\ln 2 - 3}$ | $3n + 5$ | $-2n^2 - 2n$ | 30.5 | nueva para el motor, por revisar en la literatura |
| $3 + \pi $ | $6$ | $4n^2 - 4n + 1$ | 31.8 | nueva para el motor, por revisar en la literatura |
| $\frac{1}{6\ln 2 - 4}$ | $6$ | $n^2 + n$ | 31.7 | nueva para el motor, por revisar en la literatura |
| $\frac{2}{\ln 2}$ | $6n + 3$ | $-n^2$ | 31.5 | nueva para el motor, por revisar en la literatura |
| $\frac{2}{2\ln 2 - 1}$ | $3n + 6$ | $-2n^2 - 4n$ | 30.5 | nueva para el motor, por revisar en la literatura |
| $\frac{-6}{6\ln 2 - 5}$ | $7$ | $n^2$ | 31.5 | nueva para el motor, por revisar en la literatura |
| $\frac{1}{6\ln 2 - 4}$ | $3n + 7$ | $-2n^2 - 4n$ | 30.8 | nueva para el motor, por revisar en la literatura |
| $\frac{-4 - \pi }{\pi  - 4}$ | $8$ | $4n^2 - 1$ | 31.1 | nueva para el motor, por revisar en la literatura |
| $\frac{3}{\ln 2}$ | $7n + 4$ | $8n^2 - 4n$ | 31.5 | nueva para el motor, por revisar en la literatura |
| $\frac{-6}{6\ln 2 - 5}$ | $3n + 8$ | $-2n^2 - 6n$ | 31.8 | nueva para el motor, por revisar en la literatura |

## Algoritmos

### Multiplicación de matrices

Un algoritmo para multiplicar una matriz $n \times m$ por una $m \times p$ con menos productos que el método escolar ($nmp$). Cada uno está **demostrado** con las ecuaciones de Brent (comprobación exacta de todos los coeficientes).

| Forma | Productos | Método escolar | Mejor conocido |
|---|---:|---:|---:|
| $2 \times 2 \cdot 2 \times 2$ | **7** | 8 | 7 |
| $2 \times 2 \cdot 2 \times 3$ | **11** | 12 | 11 |
| $2 \times 2 \cdot 2 \times 4$ | **14** | 16 | 14 |
| $2 \times 3 \cdot 3 \times 3$ | **15** | 18 | 15 |
| $2 \times 3 \cdot 3 \times 4$ | **20** | 24 | 20 |
| $2 \times 4 \cdot 4 \times 4$ | **26** | 32 | 26 |
| $3 \times 3 \cdot 3 \times 3$ | **23** | 27 | 23 |
| $3 \times 3 \cdot 3 \times 4$ | **29** | 36 | 29 |
| $3 \times 3 \cdot 3 \times 5$ | **36** | 45 | 36 |
| $3 \times 4 \cdot 4 \times 4$ | **38** | 48 | 38 |
| $4 \times 4 \cdot 4 \times 4$ | **49** | 64 | 49 |
| $4 \times 4 \cdot 4 \times 5$ | **63** | 80 | 61 |
| $4 \times 5 \cdot 5 \times 5$ | **84** | 100 | 76 |
| $5 \times 5 \cdot 5 \times 5$ | **105** | 125 | 93 |

<details><summary>2×2 · 2×2 con 7 productos</summary>

```
M1 = A21 · B11
M2 = A22 · B21
M3 = (A11 + A12) · (B21 − B22)
M4 = (A12 + A22) · (B12 − B22)
M5 = (A11 + A12 + A21 + A22) · B12
M6 = A11 · (B11 − B12 − B21 + B22)
M7 = (A11 + A12 + A22) · (B12 + B21 − B22)
C11 = −M2 − M4 + M6 + M7
C12 = −M2 − M3 − M4 + M7
C21 = M1 + M2
C22 = M2 + M3 + M5 − M7
```
</details>

<details><summary>2×2 · 2×3 con 11 productos</summary>

```
M1 = (A11 − A12) · B22
M2 = A22 · (B21 + B22)
M3 = (A12 + A22) · (B11 + B21)
M4 = A11 · (B11 + B13 + B21 + B23)
M5 = (A11 − A12) · (B21 + B22 + B23)
M6 = (A11 − A12 − A22) · (B11 − B22)
M7 = A21 · (B13 + B21 + B22 + B23)
M8 = (A11 − A12 + A21 − A22) · (B21 + B22 + B23)
M9 = A21 · (B11 + B12 + B13 + B21 + B22 + B23)
M10 = (A11 + A21) · (B11 + B12 + B13 + B21 + B22 + B23)
M11 = (A11 − A12 + A21 − A22) · (B11 − B21 − B22 − B23)
C11 = M1 − M2 + M3 + M6
C12 = −M1 − M4 − M9 + M10
C13 = M2 − M3 + M4 − M5 − M6
C21 = −M1 + M2 − M6 + M8 + M11
C22 = M1 + M6 − M7 − M8 + M9 − M11
C23 = −M2 + M5 + M7 − M8
```
</details>

<details><summary>2×2 · 2×4 con 14 productos</summary>

```
M1 = A12 · B22
M2 = A11 · (B11 + B14)
M3 = (A21 + A22) · B24
M4 = A21 · (B14 − B24)
M5 = A11 · (B11 + B12 + B14)
M6 = A12 · (B21 − B22 + B24)
M7 = (A21 + A22) · (B22 + B23 − B24)
M8 = (A11 + A12 − A21 − A22) · (B13 − B14)
M9 = (A12 − A22) · (B13 − B14 − B23 + B24)
M10 = (A12 − A22) · (B11 + B12 − B21 − B22)
M11 = (A12 − A21 − A22) · (B11 + B12 + B24)
M12 = A21 · (B12 + B13 − B14 − B22 − B23 + B24)
M13 = (A11 + A12 − A21 − A22) · (B11 + B12 − B13 + B14)
M14 = (A12 − A21 − A22) · (B13 − B14 − B22 − B23 + B24)
C11 = M1 + M2 − M3 − M5 + M6 + M8 − M11 + M13
C12 = M1 − M2 + M5
C13 = −M1 + M3 + M5 + M7 + M11 − M13 − M14
C14 = M3 + M5 − M8 + M11 − M13
C21 = M1 − M3 + M6 + M9 + M10 − M11 − M12 − M14
C22 = M1 − M9 + M12 + M14
C23 = −M1 + M3 + M4 + M7 + M9 − M14
C24 = M3 + M4
```
</details>

<details><summary>2×3 · 3×3 con 15 productos</summary>

```
M1 = (A11 + A12) · B21
M2 = (A11 − A21) · (B11 − B21)
M3 = A12 · (B21 + B22 − B23)
M4 = (A12 − A22) · (B12 − B22)
M5 = (A21 + A22) · (B12 − B32)
M6 = (A11 + A13) · (B12 − B13 + B21)
M7 = A13 · (B12 − B13 + B21 − B32 + B33)
M8 = (A13 − A23) · (B12 + B21 − B31 − B32)
M9 = (A12 − A21 − A22 − A23) · (B12 + B21 − B23)
M10 = (A13 − A21 − A22 − A23) · (B12 + B21 − B32)
M11 = (A21 + A22 + A23) · (B12 + B21 − B23 − B32)
M12 = A21 · (B11 + B12 − B13 − B31 − B32 + B33)
M13 = (A11 + A12 + A13 − A21 − A22 − A23) · (B12 + B21)
M14 = (A13 + A21) · (B12 − B13 + B21 − B31 − B32 + B33)
M15 = (A21 + A23) · (B12 + B21 − B23 − B31 − B32 + B33)
C11 = M1 + M2 + M7 + M12 − M14
C12 = −M1 + M3 − M9 − M10 − M11 + M13
C13 = −M6 + M7 − M9 − M10 − M11 + M13
C21 = −M5 + M7 + M8 − M10 + M12 − M14
C22 = M3 + M4 + M5 − M9 − M11
C23 = M7 + M8 − M10 − M11 − M14 + M15
```
</details>

<details><summary>2×3 · 3×4 con 20 productos</summary>

```
M1 = A12 · (B13 + B23 + B33)
M2 = (A12 − A13) · (B13 + B33)
M3 = A22 · (B13 + B21 − B22 − B32)
M4 = (A11 − A13 + A21 − A23) · (B11 + B13)
M5 = (A12 − A13 + A22 − A23) · (B21 + B23)
M6 = (A12 − A13 + A22 − A23) · (B12 + B32)
M7 = (A12 − A13 − A23) · (B13 + B21 + B23 + B33)
M8 = A21 · (B14 − B21 + B22 − B23 − B24 + B32)
M9 = (A11 − A13 + A21 + A22 − A23) · (B13 − B22 − B32)
M10 = (A11 − A13 + A21 − A23) · (B11 + B13 − B22 − B32)
M11 = (A12 − A13) · (B13 − B21 + B22 − B23 − B24 + B33)
M12 = (A13 + A23) · (B11 + B13 + B21 + B23 + B31 + B33)
M13 = (A11 + A12 − A13 + A21 + A22 − A23) · (B12 + B22 + B32)
M14 = (A21 + A22 − A23) · (B13 + B21 − B22 + B23 + B24 − B32)
M15 = A23 · (B13 + B21 − B22 + B23 + B24 − B32 + B33 + B34)
M16 = (A11 − A13) · (B21 − B22 + B23 + B24 + B31 − B32 + B33 + B34)
M17 = (A11 − A13) · (B13 + B21 − B22 + B23 + B24 + B31 − B32 + B33 + B34)
M18 = (A12 − A13 + A21 + A22 − A23) · (B12 − B21 + B22 − B23 − B24 + B32)
M19 = A11 · (B11 − B12 + B13 + B14 + B21 − B22 + B23 + B24 + B31 − B32 + B33 + B34)
M20 = (A11 − A13 − A23) · (B11 + B13 + B21 − B22 + B23 + B24 + B31 − B32 + B33 + B34)
C11 = −M1 + M7 + M12 + M15 − M17 + M20
C12 = −M2 + M9 + M11 + M13 − M14 + M16 − M17 − M18
C13 = M1 − M2 − M16 + M17
C14 = M2 − M7 + M9 − M12 + M13 − M14 − M15 + M16 − M17 − M18 + M19 − M20
C21 = M3 − M9 + M10 − M15 + M17 − M20
C22 = M2 − M4 − M6 − M9 + M10 − M11 + M14 − M16 + M17 + M18
C23 = M2 − M3 + M4 + M5 − M7 + M9 − M10 + M16 − M17
C24 = −M2 − M4 − M5 + M7 + M8 − M9 + M10 + M14 + M15 − M16 + M17
```
</details>

<details><summary>2×4 · 4×4 con 26 productos</summary>

```
M1 = A22 · (B22 + B42)
M2 = A23 · (B13 − B33)
M3 = (A11 − A12 + A13) · B13
M4 = (A21 + A22 − A24) · (B11 − B31)
M5 = A12 · (B23 − B24 + B33 − B34 + B43 − B44)
M6 = (A12 − A13 + A22 − A23) · (B14 + B24 + B44)
M7 = (A12 − A13 − A14 + A22 − A23 − A24) · B42
M8 = (A11 + A13 − A14 + A21 + A23 − A24) · (B43 − B44)
M9 = (A12 − A14) · (B12 − B13 − B32 + B33 + B42 − B43)
M10 = (A12 − A13 − A23) · (B13 + B24 − B33 + B34 + B44)
M11 = (A22 − A24) · (B11 − B21 − B22 + B23 − B31 − B42)
M12 = (A11 − A12 + A13 + A21 − A22 + A23) · (B11 − B21 − B31)
M13 = (A12 − A13 − A14 − A23) · (B12 − B13 − B32 + B33 + B42)
M14 = (A21 + A23 − A24) · (B21 + B22 − B23 + B41 + B42 − B43)
M15 = (A11 + A13 + A21 + A23) · (B12 − B13 + B22 − B23 + B42 − B43)
M16 = A11 · (B11 − B13 + B14 − B31 + B33 − B34 + B41 − B43 + B44)
M17 = (A11 − A12 + A13 + A21 + A23) · (B13 − B22 + B23 − B42 + B43)
M18 = (A12 − A13 − A21 − A23 + A24) · (B11 − B31 + B41 − B43 + B44)
M19 = (A13 + A23) · (B12 − B13 − B24 − B32 + B33 − B34 + B42 − B44)
M20 = (A21 + A23) · (B13 − B21 − B22 + B23 − B31 − B41 − B42 + B43)
M21 = (A11 + A12 − A14) · (B12 − B13 + B21 + B22 − B23 + B31 + B42 − B44)
M22 = (A11 − A12 + A13 + A21 − A22 + A23) · (B14 − B22 + B23 − B42 + B44)
M23 = (A11 − A12 + A13) · (B21 + B22 − B23 + B33 − B34 + B41 + B42 − B43)
M24 = (A12 − A13 − A14) · (B21 + B22 − B23 + B31 + B32 − B33 + B41 + B42 − B43)
M25 = (A11 − A12 + A13 + A21 + A23 − A24) · (B11 − B21 − B22 + B23 − B31 − B42 + B43)
M26 = (A12 − A13 − A14 − A21 − A23) · (B12 − B13 + B21 + B22 − B23 + B31 + B41 + B42 − B43)
C11 = M3 − M8 + M14 − M15 − M17 + M18 + M20 + M21 + M25 − M26
C12 = M2 + M5 + M10 − M13 + M15 + M17 − M19 − M20 − M24 + M26
C13 = M2 + M3 + M5 + M9 + M10 − M13 − M19
C14 = M2 + M3 + M8 + M9 + M10 − M13 − M14 + M16 − M18 − M19 − M23 − M25
C21 = −M3 + M4 + M12 − M14 + M17 − M20 − M25
C22 = M1 − M2 − M7 + M13 + M20 + M24 − M26
C23 = M1 − M2 − M3 + M11 + M12 + M17 − M25
C24 = −M2 − M3 + M6 − M10 + M11 + M12 + M14 − M16 + M18 + M22 + M23
```
</details>

<details><summary>3×3 · 3×3 con 23 productos</summary>

```
M1 = (A12 − A31) · B21
M2 = (A32 + A33) · B32
M3 = (A21 − A22) · (B23 − B33)
M4 = (A23 − A33) · (B31 − B33)
M5 = A31 · (B12 + B22 − B32)
M6 = (A31 − A32) · (B22 − B32)
M7 = (A11 − A31) · (B12 + B21 + B22)
M8 = (A21 + A23 − A31 − A33) · B33
M9 = (A21 − A31) · (B13 + B23 − B33)
M10 = (A21 − A22 − A31 + A32) · B23
M11 = (A21 − A22 − A31 − A33) · B33
M12 = (A12 − A21 + A22 − A32) · (B11 − B13 − B23)
M13 = (A13 + A21 − A22 − A33) · (B21 + B22 − B23)
M14 = A31 · (B12 + B13 + B22 + B23 − B32 − B33)
M15 = (A11 − A12 + A21 − A22 − A31 + A32) · (B21 + B22)
M16 = (A12 + A22 − A31 − A32) · (B11 − B13 + B21 − B23)
M17 = (A13 + A31 − A32 − A33) · (B21 + B22 − B23 − B32)
M18 = (A13 − A33) · (B21 + B22 − B23 − B31 − B32 + B33)
M19 = (A13 + A21 + A23 − A33) · (B11 + B12 + B21 + B22 − B33)
M20 = (A13 + A23 − A33) · (B11 + B12 + B21 + B22 − B31 − B32)
M21 = (A11 + A13 + A21 + A23 − A31 − A33) · (B11 + B12 + B21 + B22)
M22 = (A11 − A12 + A21 − A22 − A31 + A32) · (B11 − B13 + B21 + B22)
M23 = (A13 + A23 + A31 − A33) · (B11 + B12 + B21 + B22 − B32 − B33)
C11 = M1 − M4 − M5 − M7 − M8 − M19 − M20 + M21 + M23
C12 = −M1 + M2 + M5 + M7 + M10 + M13 − M15 − M17
C13 = −M5 − M7 − M8 + M10 − M12 + M14 + M15 − M19 + M21 − M22
C21 = −M1 − M3 − M5 + M6 + M8 + M9 + M10 − M11 − M12 + M16 − M17 + M18 − M20 + M23
C22 = M1 + M5 − M6 − M9 − M10 + M12 − M13 − M16 + M17 + M19 − M23
C23 = −M3 − M5 + M8 + M9 − M11 + M14
C31 = −M3 − M4 − M5 + M6 + M10 − M11 − M17 + M18 − M20 + M23
C32 = M2 + M5 − M6
C33 = −M3 − M5 + M10 − M11 + M14
```
</details>

<details><summary>3×3 · 3×4 con 29 productos</summary>

```
M1 = A33 · B32
M2 = (A11 − A12) · B22
M3 = (A11 − A12 + A13) · B21
M4 = (A12 + A22) · (B22 + B24)
M5 = (A13 − A33) · (B11 − B31)
M6 = (A21 − A22) · (B14 − B34)
M7 = A31 · (B12 + B13 − B33)
M8 = A32 · (B22 + B23 + B33)
M9 = (A11 + A13 + A21 + A23) · B34
M10 = (A11 + A13 + A21 + A23) · B33
M11 = (A11 + A13) · (B21 + B31 + B32)
M12 = (A11 + A13 − A32) · (B21 − B33)
M13 = (A11 + A22) · (B14 − B22 − B34)
M14 = (A23 + A33) · (B32 + B33 + B34)
M15 = (A11 + A13 − A33) · (B11 − B31 − B32)
M16 = (A11 + A13 − A31 − A33) · (B11 + B33)
M17 = A11 · (B11 + B12 + B22 − B31 − B32)
M18 = (A11 − A12 + A32) · (B13 − B22 − B33)
M19 = (A11 − A12 − A31 + A32) · (B13 − B33)
M20 = (A12 − A32) · (B13 + B21 + B23 − B33)
M21 = (A21 − A22 + A23) · (B31 + B32 + B34)
M22 = A22 · (B14 + B21 + B24 + B31 + B32)
M23 = (A11 + A13 + A22) · (B21 + B31 + B32 + B34)
M24 = (A21 − A22 + A31 − A32) · (B22 + B23 + B24)
M25 = (A11 + A13 + A21 + A23 − A31 + A32 − A33) · B33
M26 = (A11 + A21) · (B11 + B12 + B14 − B31 − B32 − B34)
M27 = (A21 + A31) · (B12 + B13 + B14 + B22 + B23 + B24)
M28 = (A11 + A13 + A21 − A33) · (B11 − B31 − B32 − B33 − B34)
M29 = (A12 + A21 + A31 − A32) · (B13 + B22 + B23 + B24 − B33)
C11 = −M1 − M3 − M5 + M11 + M15
C12 = M1 − M2 + M5 − M15 + M17
C13 = M2 + M3 + M8 − M12 + M18 + M20
C14 = M2 + M4 − M11 + M13 − M22 + M23
C21 = M1 + M10 − M11 − M14 − M15 + M21 + M23 + M28
C22 = −M1 − M6 − M9 − M10 − M13 + M14 + M15 − M17 + M26 − M28
C23 = −M2 − M3 − M4 − M8 + M10 + M12 − M18 + M19 − M20 − M24 + M29
C24 = M6 + M9 + M11 + M22 − M23
C31 = −M1 − M10 + M11 − M12 + M15 − M16 + M25
C32 = M1 − M2 + M7 − M18 + M19
C33 = M2 + M8 + M10 + M18 − M19 − M25
C34 = M2 + M3 + M4 − M7 − M10 − M11 − M12 + M13 − M15 + M17 + M18 − M19 + M20 − M22 + M23 + M25 − M26 + M27 + M28 − M29
```
</details>

<details><summary>3×3 · 3×5 con 36 productos</summary>

```
M1 = (A11 − A13) · (6·B11 − 6·B12 + 4·B13 + 4·B14 − 2·B15 + 3·B21 − 3·B22 + 2·B23 + 2·B24 − B25 + 3·B31 − 3·B32 + 2·B33 + 2·B34 − B35)
M2 = (−41/15·A11 + 82/35·A12 + 164/105·A13 − 82/35·A32 + 41/35·A33) · (B13 + B14 + B15 + 2·B21 − 2·B22 + 2·B23 + 2·B24 + 7·B31 − 4·B32 + 5·B33 − B34 − 2·B35)
M3 = (−3·A11 − 3·A12 + 3·A13 − 3·A22 + 3·A32) · (4/3·B11 − 4/3·B12 + 2/3·B13 + 2/3·B14 − 2/3·B15 + 2/3·B21 − 2/3·B22 + 1/3·B23 + 1/3·B24 − 1/3·B25 + B31 − B32 + 2/3·B33 + B34 − 2/3·B35)
M4 = (−A11 + 3·A12 − A13 + A22 − A23 − A32 + A33) · (B11 − B12 + 2·B13 + 2·B14 + B15 + 2·B21 − 2·B22 + 2·B23 + 2·B24 + 7·B31 − 4·B32 + 5·B33 − B34 − 2·B35)
M5 = (−2·A12 + A13 − 2·A22 + A23) · (B11 − B12 + B13 + 2·B14 − B15 + B31 − B32 + B33 + 2·B34 − B35)
M6 = (−11/7·A12 + 11/7·A32) · (2·B11 − 2·B12 + 2·B13 + 4·B14 + B21 − B22 + B23 + 2·B24 + B31 − B32 + B33 + 2·B34)
M7 = (−7/3·A11 + 7/3·A12) · (−4·B11 + 2·B12 − 2·B13 + 2·B14 + 2·B15 − 2·B21 + B22 − B23 + B24 + B25 − 2·B31 + B32 − B33 + B34 + B35)
M8 = (4/3·A11 − 4/3·A12 + A31 − A32) · (−B11 + B14 + B15 + B21 − B22 + B23 + B24 + B31 − B32 + B33)
M9 = (3·A11 + 3·A12 − 3·A13 + 3·A21 − 3·A23 − 3·A32) · (−4/3·B11 + 4/3·B12 − 4/3·B13 − 8/3·B14 + 2/3·B15 − 2/3·B21 + 2/3·B22 − 2/3·B23 − 4/3·B24 + 1/3·B25 − B31 + B32 − B33 − 2·B34 + 2/3·B35)
M10 = (A11 − A12 + A21 − A22 − A31 + A32) · (−2·B11 + B12 − B13 + 2·B15 + B21 − B22 + B23 + B24 − B34 + B35)
M11 = (−7/5·A11 − 2/15·A12 + 32/15·A13 − 1/3·A22 + 1/3·A23 − 13/15·A32 + 4/15·A33) · (−2·B11 + 2·B12 − 2·B13 − 2·B14 − B21 + B22 − B23 − B24 − 4·B31 + 3·B32 − 3·B33 − B34 + B35)
M12 = (A11 − 3·A12 − A22 + A32) · (2·B11 − B12 + B13 − 2·B14 + 3·B21 − 2·B22 + 2·B23 − B25 + 2·B31 − B32 + B33 − 2·B34)
M13 = (3·A11 − 9/7·A12 − 3·A13 + 9/7·A32) · (−14/9·B11 + 14/9·B12 − 4/3·B13 − 4/3·B14 + 2/9·B15 − 7/9·B21 + 7/9·B22 − 2/3·B23 − 2/3·B24 + 1/9·B25 − 11/9·B31 + 11/9·B32 − B33 − 2/3·B34 + 2/9·B35)
M14 = (12/7·A12 + 9/7·A32) · (−7/9·B11 + 4/9·B12 − 2/3·B13 − 1/3·B14 + 1/9·B15 − 8/9·B21 + 5/9·B22 − 2/3·B23 − 1/3·B24 + 2/9·B25 − 13/9·B31 + 7/9·B32 − B33 + 4/9·B35)
M15 = (4·A11 − 4·A13 + 3·A31 − 3·A33) · (−2/3·B11 + 2/3·B12 − B13 − B14 − 1/3·B15 − B21 + B22 − B23 − B24 − B31 + B32 − B33)
M16 = (A12 − A13 + A22 − A23) · (B11 − B12 + B13 + 2·B14 + B31 − B32 + B33 + 2·B34)
M17 = (40/7·A12 − 20/7·A13 + 30/7·A32 − 15/7·A33) · (2/5·B11 − 2/5·B12 + 3/5·B13 + 3/5·B14 + 1/5·B15 + 3/5·B21 − 3/5·B22 + 3/5·B23 + 3/5·B24 + 8/5·B31 − B32 + 6/5·B33 − 2/5·B35)
M18 = (3·A11 − 3·A12 − 3·A13 + 3·A21 − 3·A22 − 3·A23) · (−B11 + B12 − B13 − 2·B14 + 2/3·B15 − 2/3·B21 + 2/3·B22 − 2/3·B23 − 4/3·B24 + 1/3·B25 − B31 + B32 − B33 − 2·B34 + 2/3·B35)
M19 = (−3·A11 + 3·A13 − 3·A21 + 3·A23) · (−5/3·B11 + 5/3·B12 − 5/3·B13 − 10/3·B14 + B15 − 2/3·B21 + 2/3·B22 − 2/3·B23 − 4/3·B24 + 1/3·B25 − B31 + B32 − B33 − 2·B34 + 2/3·B35)
M20 = (−1/3·A12 + 1/3·A13 − 1/3·A22 + 1/3·A23 + 1/3·A32 − 1/3·A33) · (3·B11 − 3·B12 + 4·B13 + 4·B14 + B15 + 3·B21 − 3·B22 + 3·B23 + 3·B24 + 9·B31 − 6·B32 + 7·B33 + B34 − 2·B35)
M21 = (5·A11 − 50/7·A12 + 15/7·A32) · (B11 − 4/5·B12 + 4/5·B13 + 1/5·B14 − 1/5·B15 + 4/5·B21 − 3/5·B22 + 3/5·B23 + 1/5·B24 − 1/5·B25 + 7/5·B31 − B32 + B33 − 2/5·B35)
M22 = (2·A11 − 4·A12 + A21 − 2·A22 − A31 + 2·A32) · (−B14 + B15 + B21 − B22 + B23 + B24 − B34 + B35)
M23 = (−1/3·A11 + 1/3·A12 + 1/3·A13) · (2·B11 − 2·B12 − 2·B15 + B21 − B22 − B25 − 4·B31 + B32 − 3·B33 + 3·B34 + B35)
M24 = (−1/3·A12 + 1/3·A13 − 1/3·A22 + 1/3·A23 + 1/3·A32 − 1/3·A33) · (B11 − B12 + 2·B13 + 2·B14 + B15 + 2·B21 − 2·B22 + 2·B23 + 2·B24 + 5·B31 − 3·B32 + 4·B33 − B35)
M25 = (−6/7·A12 + 3/7·A13 + 6/7·A32 − 3/7·A33) · (−2·B11 + 2·B12 − 2·B13 − 2·B14 − B21 + B22 − B23 − B24 − B31 + B32 − B33 − B34)
M26 = (2·A11 − 2·A12 − A13 + A21 − A23 − A31 + 2·A32) · (−B11 + B12 − B13 − B15 − B21 + B22 − B23 − B24 + B34 − B35)
M27 = (A11 − 3·A12 + A13 − A22 + A23 − A31 + 2·A32) · (B11 − B12 + B13 + B21 − B22 + B23 + B24 + B31 − B32 + B33)
M28 = (6·A12 − 6·A13 + 3·A22 − 3·A23 − 3·A32 + 3·A33) · (−2·B11 + 2·B12 − 2·B13 − 2·B14 − B21 + B22 − B23 − B24 − 10/3·B31 + 8/3·B32 − 8/3·B33 − 4/3·B34 + 2/3·B35)
M29 = (−21/5·A11 + 18/5·A12 + 12/5·A13 − 18/5·A32 + 9/5·A33) · (−2/3·B11 + 2/3·B12 − B13 − B14 − 1/3·B15 − B21 + B22 − B23 − B24 − 11/3·B31 + 7/3·B32 − 8/3·B33 + B35)
M30 = (−2·A11 + 2·A13 − A21 + A23 + A31 − A33) · (2·B11 − 2·B12 + 2·B13 + 2·B14 + B21 − B22 + B23 + B24 − B34 + B35)
M31 = (−2·A12 − A22 + A32) · (−2·B11 + 2·B12 − 2·B13 − 4·B14 + 2·B15 − B21 + B22 − B23 − 2·B24 + B25 − 2·B31 + 2·B32 − 2·B33 − 4·B34 + 2·B35)
M32 = (−A11 + A12 + A13 + A31 − A32 − A33) · (2·B11 − 2·B12 + 2·B13 + 2·B14 + B21 − B22 + B23 + B24 + B31 − B32 + B33)
M33 = (−A11 + 2·A12 + A31 − 2·A32) · (−2·B11 + 2·B12 − 2·B13 − B14 − B21 + B22 − B23 − B24 − B31 + B32 − B33)
M34 = (A11 − 2·A12) · (−B11 + B13 + 3·B14 + 2·B15 − B22 + B23 + 3·B24 + B25 + 5·B31 − 3·B32 + 4·B33 − B35)
M35 = (−A12 − A22 + A32) · (−B12 − B13 − 2·B21 + B22 − 2·B23 − B24 + B25 − B31 − B33 + B34)
M36 = (−A11 + A12 + A13 − A21 + A22 + A23 + A31 − A32 − A33) · (B11 − B12 − B15 − B21 + B22 − B23 − B24 + B34 − B35)
C11 = −M1 + 96/41·M2 − M3 + M4 − 9/11·M6 + 3/7·M7 − 6·M11 + M12 − 3·M13 − 3·M14 − 2·M17 + 3·M20 − 3·M21 + 3·M23 − 2·M25 − M28 + 6·M29 − M31 − M34 + M35
C12 = −M1 − 57/41·M2 − M4 − 6/11·M6 + 3/7·M7 + 2·M11 − 2·M13 − 2·M14 − M17 − 7·M20 − 2·M21 − M23 + 4·M24 − M25 + M28 − 2·M29 − M34
C13 = −186/41·M2 + M3 − 3·M4 + 6/11·M6 + 11·M11 − M12 + 2·M13 + 2·M14 + 3·M17 − 16·M20 + 2·M21 − 5·M23 + 7·M24 + 3·M25 + 3·M28 − 11·M29 + M31 + M34 − M35
C14 = 6/41·M2 − 3/11·M6 − M11 − M13 − M14 − M17 − M20 − M21 + M23 + M24 − M25 + M29 − M34
C15 = −M1 − 6/41·M2 − M3 − M4 − 3/11·M6 + M11 + M12 − M13 − M14 + M17 − 8·M20 − M21 + M23 + 5·M24 + M25 + M28 − M29 − M31 + M35
C21 = M1 − 159/41·M2 + M3 − M4 + 2·M5 + 37/11·M6 − M7 − M8 − 4·M9 − M10 + 22/3·M11 − 2·M12 + 3·M13 + 3·M14 + M16 + 2·M17 + 3·M18 − M19 + 4/3·M20 + 16/3·M21 + 4·M22 − 3·M23 − 13/3·M24 + 2·M25 + 3·M26 − 4·M27 + M28 − 9·M29 − 3·M31 + 3·M33 + M34 − M35
C22 = 10/3·M1 + 71/41·M2 + M3 + M5 + 20/11·M6 − M7 − M8 − 2·M9 − M10 + 7/3·M11 − M12 + 9·M13 + 2·M14 − M15 − M16 + M17 + 2·M18 + 16/3·M20 + 13/3·M21 + 2·M22 − 2·M23 − 7/3·M24 + M25 + M26 − M27 − M28 + M29 + M30 − 2·M31 − 3·M32 + M34 + M36
C23 = 7/3·M1 + 263/41·M2 + 2·M4 − 3·M5 − 27/11·M6 + 3·M9 − 8·M11 + M12 + 5·M13 − 2·M14 − M15 − 3·M16 − 3·M17 − 2·M18 + M19 + 10·M20 − 2·M21 − 4·M22 + 2·M23 − M24 − 3·M25 − 4·M26 + 5·M27 − 3·M28 + 13·M29 + M30 + 2·M31 − 3·M32 − 5·M33 − M34 + M35 + M36
C24 = −6/41·M2 + M5 + 10/11·M6 − M9 + M11 + M13 + M14 + M17 + M18 + M20 + M21 + M22 − M23 − M24 + M25 + M26 − M27 − M29 − M31 + M33 + M34
C25 = M1 + 6/41·M2 + M3 + M4 − M5 + 17/11·M6 − 2·M9 − M11 − M12 + M13 + M14 − M16 − M17 + M18 − M19 + 8·M20 + M21 − M23 − 5·M24 − M25 − M28 + M29 − M31 − M35
C31 = −M1 − 30/41·M2 − M3 + M4 + 19/11·M6 − 4/7·M7 − M8 − M9 − 5/3·M11 + M12 − 3·M13 − 3·M14 + M16 − 2·M17 − M19 + 4/3·M20 − 2/3·M21 + 3·M23 + 5/3·M24 + 8/3·M25 + M26 − M27 − M30 − M31 + 3·M32 + 3·M33 − M34 + M35
C32 = 4/3·M1 + M2 − M4 + 8/11·M6 − 4/7·M7 − M8 + 7/3·M11 + 5·M13 − 2·M14 − M15 − M16 − M17 − 2/3·M20 + 1/3·M21 − M23 − 7/3·M24 + 4/3·M25 + M27 + M29 − M32 − M34
C33 = 7/3·M1 + 80/41·M2 + M3 − 3·M4 − 15/11·M6 + M9 + 5·M11 − M12 + 9·M13 + 2·M14 − M15 − 3·M16 + 3·M17 + M19 − 4·M20 + 2·M21 − 5·M23 − 5·M24 − 4·M25 − M26 + 3·M27 + M30 + M31 − 5·M32 − 5·M33 + M34 − M35
C34 = 6/41·M2 + 4/11·M6 − M11 − M13 − M14 − M17 − M20 − M21 + M23 + M24 + 4/3·M25 + M29 + M32 + M33 − M34
C35 = −M1 + 36/41·M2 − M3 − M4 + M6 − M9 − M11 + M12 − M13 − M14 − M16 + M17 − M19 − 4·M20 − M21 + M23 + M24 − 4/3·M25 + M26 + M27 + M29 − M30 − M31 + M32 + M35
```
</details>

<details><summary>3×4 · 4×4 con 38 productos</summary>

```
M1 = (A22 + A32) · (B23 − B43)
M2 = (A31 + A33) · (B33 − B43)
M3 = (A11 − A21 + A31) · (B13 − B33 − B43)
M4 = (A24 + A34) · (B23 + B24 − B43 − B44)
M5 = (A21 + A22 + A24 + A31 + A32 + A34) · (B11 − B31)
M6 = (A31 + A32 + A33 + A34) · (B23 + B24 − 2·B43 − 2·B44)
M7 = (2·A31 + 2·A32 + 2·A33 + A34) · (B32 + B33 + B34 − B42 − B43 − B44)
M8 = (2·A31 + 2·A32 + A33 + A34) · (B22 + B24 − B32 − B33 − B34 + B43)
M9 = (2·A31 + A32 + A33 + A34) · (B12 + B14 − B22 − B24 + B33 − B43)
M10 = (A31 + A32 + A33 + A34) · (B12 + B14 + B33 − 2·B42 − B43 − 2·B44)
M11 = (A11 + A12 − A21 − A22 + 2·A31 + 2·A32 + A33 + A34) · (B11 − B31 − B41)
M12 = (A22 − 2·A31 − A32 − A33 − A34) · (B12 + B13 + B14 − B22 − B24 − B43)
M13 = (A11 + 2·A12 + A14 − A21 − 3·A22 − A24 + 2·A31 + A32 + A33 + A34) · (B11 − B21)
M14 = (A11 − A21 + A22 + A24 + 2·A31 + A32 + A33 + A34) · (B13 + B14 − B23 − B24)
M15 = (A21 + A22 + A24 − A31 − A32 − A33) · (B23 + B24 − B32 − B33 − B34 + B42)
M16 = (A11 − A21 + 2·A31 + A32 + A33 + A34) · (B12 + B14 − B22 − B23 − B24 + B33 + B43)
M17 = (A11 − A21 − A22 + 2·A31 + A32 + A33 + A34) · (B12 + B13 + B14 − B22 − B23 − B24)
M18 = (2·A21 + A22 + A23 + A24 + 2·A31 + A32 + A33 + A34) · (2·B13 + B14 − B23 − B24 − B43)
M19 = (A21 + A22 + A24 + 2·A31 + A32 + A33 + A34) · (B13 + B14 − B23 − B24 + B33 − B43)
M20 = (A21 + A22 + A24 + A31 + A32 + A33 + A34) · (B13 + B14 − B23 − B24 + B32 − B42)
M21 = (A21 + A22 + A24 + A31 + A32 + A34) · (B11 − B23 − B24 − B31 + 2·B33 + B34 − B43)
M22 = (A23 + A24 + 2·A31 + 2·A32 + 2·A33 + 2·A34) · (2·B13 + B14 − B23 − B24 + B32 − B33 − B43)
M23 = (A11 + A12 + A13 − A21 − A22 − A23) · (B11 − B21 − B23 − B31 + B32 + B33 + B34 + B43)
M24 = (A11 + A12 + A14 − A21 − A22 − A24 + 2·A31 + A32 + A33 + A34) · (B11 − B21 + B33 − B43)
M25 = (A11 + A12 + A14 − A21 − A22 − A24) · (B11 − B22 − B24 − B31 + B32 + B33 + B34 − B43)
M26 = (A11 + A12 + A14 − A21 − A22 − A24 − A33) · (B11 − B23 − B24 − B31 − B41 + 2·B43 + 2·B44)
M27 = (A11 + A22 + A23 + A24 + 2·A31 + A32 + A33 + A34) · (2·B13 + B14 − B23 − B24 − B33 − B43)
M28 = (A14 − A24) · (B11 − B22 − B23 − B24 − B31 + B32 + B33 + B34 − B41 + B42 + B43 + B44)
M29 = (A21 + A22 + A23 + A24 + A31 + A32 + A33 + A34) · (2·B13 + B14 − B23 − B24 − 2·B33 − B34 − B43)
M30 = (A21 + A22 − A31 − A32 − A33 − A34) · (B12 + 3·B13 + 2·B14 − 2·B23 − 2·B24 + B32 − B33 − B42 − B43)
M31 = (2·A11 + 2·A12 + A13 + A14 − 2·A21 − 3·A22 − A23 − A24 + 2·A31 + A32 + A33 + A34) · (B11 − B21 − B23 + B43)
M32 = (A11 + A12 + A14 − A21 − A22 − A24 + A31 + A32 + A34) · (B11 − B23 − B24 + B33 − 2·B41 + B43 + 2·B44)
M33 = (2·A11 + 2·A12 + A13 + A14 − 2·A21 − 2·A22 − A23 − A24 + 2·A31 + 2·A32 + A33 + A34) · (B11 − B21 − B23 − B31 + B43)
M34 = (2·A11 + 2·A12 + A13 + A14 − 3·A21 − 3·A22 − 2·A23 − A24 + A31 + A32 + A34) · (B11 − B23 − B24 − B41 + B43 + B44)
M35 = (2·A11 + 2·A12 + A13 + A14 − 3·A21 − 3·A22 − 2·A23 − 2·A24 + A31 + A32) · (B11 − B23 − B24 − B31 − B41 + B43 + B44)
M36 = (2·A11 + A12 + A13 + A14 − 2·A21 − A22 − A23 − A24 + 2·A31 + A32 + A33 + A34) · (B11 − B21 − B23 + B33 + B43)
M37 = (A13 − A21 − A22 − 2·A23 − A24 − A31 − A32 − A34) · (B11 − B23 − B24 − B31 + B33 + B34 − B41 + B43 + B44)
M38 = (A11 + A12 + A14 − A21 − A22 − A24 + 2·A31 + 2·A32 + A33 + A34) · (B21 − B22 − B24 + B32 + B33 + B34 − B41 − B43)
C11 = −2·M1 + M2 − M4 + M5 + M6 − 2·M8 + M11 − M13 − M24 + 2·M25 − M26 + 2·M31 + M32 − 2·M33 − M34 + M35 − 2·M38
C12 = −M1 − M2 + M3 + M5 − M6 + M7 − M8 + M10 + M12 + M14 − M15 − M16 + 2·M17 + M19 − 2·M20 − M21 + M22 + M23 − M26 − 2·M27 + M28 + M29 + M30 − M33 + M35 − M37 − M38
C13 = 2·M9 + 2·M12 + M13 + M14 − 2·M16 + 2·M17 + M18 − M19 − M24 − M27 − M31 + M36
C14 = M2 − 2·M3 − M4 − M5 + M6 − 2·M7 − 2·M9 + M11 − 2·M12 − M13 − 2·M14 + 2·M15 + 2·M16 − 2·M17 − M18 + 2·M20 + M21 + M24 + M26 + 3·M27 − 2·M29 + M31 − M35 − M36 + M37
C21 = −M1 + M2 − M4 + M5 + M6 − M8 − M24 + M25 − M26 + M31 + M32 − M33 − M34 + M35 − M38
C22 = −M6 + M10 + M14 − M16 + M17 − M20 + M22 − M27 + M30
C23 = M9 + M12 + M14 − M16 + M17 + M18 − M19 − M27
C24 = −M3 − M4 + M6 − M7 − M9 − M12 − 2·M14 + M15 + M16 − M17 − M18 + M19 + M20 + 2·M27 − M29
C31 = −M2 − M6 + M8 + M24 − M25 + M26 − M32 + M38
C32 = M1 + M2 + M3 − M5 + M6 + M8 − M10 − M12 + M15 + M16 − M17 − M19 + M20 + M21
C33 = M1 + M2 + M3 − M9 − M12 + M16 − M17
C34 = −M1 − 2·M2 − M3 + M5 − M6 + M7 + M9 + M12 − M15 − M16 + M17 + M19 − M20 − M21
```
</details>

<details><summary>4×4 · 4×4 con 49 productos</summary>

```
M1 = (A21 + A41) · B14
M2 = (A22 + A42) · B24
M3 = (A23 + A43) · B34
M4 = (A24 + A44) · B44
M5 = (A41 + A43) · B32
M6 = A41 · (B12 − B32)
M7 = (A42 + A44) · B42
M8 = A42 · (B22 − B42)
M9 = (A11 − A31) · (B13 − B23)
M10 = (A13 − A33) · (B33 − B43)
M11 = (A21 + A23) · (B12 − B14)
M12 = (A22 + A24) · (B22 − B24)
M13 = (A31 + A32) · (B21 − B41)
M14 = (A31 + A33) · (B31 − B41)
M15 = (A11 + A12 − A31 − A32) · B23
M16 = (A13 + A14 − A33 − A34) · B43
M17 = A23 · (B12 − B14 − B32 + B34)
M18 = (A23 − A41) · (B12 − B14 − B32)
M19 = A24 · (B22 − B24 − B42 + B44)
M20 = (A24 − A42) · (B22 − B24 − B42)
M21 = (A31 + A32 + A33 + A34) · B41
M22 = A31 · (B11 − B21 − B31 + B41)
M23 = (A11 + A12 + A13 + A14) · (B21 − B23)
M24 = (A11 + A13) · (B11 − B13 − B21 + B23)
M25 = (A13 + A14) · (B21 − B23 − B41 + B43)
M26 = (A13 + A14 + A31 + A32) · (B21 − B23 − B41)
M27 = (A12 + A22 + A32 + A42) · (B13 − B14 − B23 + B24)
M28 = (A13 + A31) · (B11 − B13 − B21 + B23 − B31 + B41)
M29 = (A14 + A24 + A34 + A44) · (B33 − B34 − B43 + B44)
M30 = (A31 + A32 + A41 + A42) · (B11 − B12 − B31 + B32)
M31 = (A32 + A34 + A42 + A44) · (B31 − B32 − B41 + B42)
M32 = (A11 + A12 + A22 + A31 + A32 + A42) · (B13 − B14 − B23)
M33 = (A13 + A14 + A24 + A33 + A34 + A44) · (B33 − B34 − B43)
M34 = A13 · (B11 − B13 − B21 + B23 − B31 + B33 + B41 − B43)
M35 = (A31 + A32 + A33 + A34 + A42 + A44) · (B31 − B32 − B41)
M36 = (A31 + A32 + A42) · (B11 − B12 − B21 − B31 + B32 + B41)
M37 = (A11 + A12 + A21 + A22 − A31 − A32 − A41 − A42) · (B13 − B14)
M38 = (A13 + A14 + A23 + A24 − A33 − A34 − A43 − A44) · (B33 − B34)
M39 = (A31 + A32 + A33 + A34 + A41 + A42 + A43 + A44) · (B31 − B32)
M40 = (A32 + A42) · (B11 − B12 − B21 + B22 − B31 + B32 + B41 − B42)
M41 = (A11 + A12 + A13 + A14 + A21 + A22 + A23 + A24) · (B11 − B12 − B13 + B14)
M42 = (A11 + A12 + A13 + A14 + A22 + A24) · (B11 − B12 − B13 + B14 − B21 + B23)
M43 = (A12 + A14 + A22 + A24) · (B11 − B12 − B13 + B14 − B21 + B22 + B23 − B24)
M44 = (A13 + A14 + A23 + A24) · (B11 − B12 − B13 + B14 − B31 + B32 + B33 − B34)
M45 = (A13 + A14 + A23 + A24 + A31 + A32 + A41 + A42) · (B11 − B12 − B13 + B14 − B31 + B32)
M46 = (A13 + A14 + A24) · (B11 − B12 − B13 + B14 − B21 + B23 − B31 + B32 + B33 − B34 + B41 − B43)
M47 = (A13 + A14 + A24 − A31 − A32 − A42) · (B11 − B12 − B13 + B14 − B21 + B23 − B31 + B32 + B41)
M48 = (A14 + A24 − A32 − A42) · (B11 − B12 − B13 + B14 − B21 + B22 + B23 − B24 − B31 + B32 + B41 − B42)
M49 = (A14 + A24) · (B11 − B12 − B13 + B14 − B21 + B22 + B23 − B24 − B31 + B32 + B33 − B34 + B41 − B42 − B43 + B44)
C11 = M9 + M13 + M15 + M22 + M23 + M24 − M26 − M28
C12 = −M2 + M8 + M9 − M12 + M20 + M22 + M24 + M27 − M28 − M32 + M36 − M40 − M42 + M43 + M47 − M48
C13 = M9 + M13 + M15 + M22 + M25 − M26 − M28 + M34
C14 = −M2 + M8 + M9 − M19 + M20 + M22 + M27 − M28 − M32 + M34 + M36 − M40 − M46 + M47 − M48 + M49
C21 = M1 − M6 + M11 − M13 − M15 − M18 − M23 + M26 + M30 − M32 + M36 + M37 + M41 − M42 − M45 + M47
C22 = M1 + M2 − M6 − M8 + M11 + M12 − M18 − M20
C23 = M1 − M6 − M13 − M15 + M17 − M18 − M25 + M26 + M30 − M32 + M36 + M37 + M44 − M45 − M46 + M47
C24 = M1 + M2 − M6 − M8 + M17 − M18 + M19 − M20
C31 = M13 + M14 + M21 + M22
C32 = −M7 − M8 + M14 + M22 + M31 − M35 − M36 + M40
C33 = −M10 + M13 − M16 + M22 + M25 − M26 − M28 + M34
C34 = −M4 − M8 − M10 + M19 − M20 + M22 − M28 + M29 − M33 + M34 − M36 + M40 + M46 − M47 + M48 − M49
C41 = M5 + M6 − M13 − M21 + M30 − M35 − M36 + M39
C42 = M5 + M6 + M7 + M8
C43 = M3 + M6 − M13 + M16 − M17 + M18 − M25 + M26 + M30 − M33 − M36 − M38 + M44 − M45 + M46 − M47
C44 = M3 + M4 + M6 + M8 − M17 + M18 − M19 + M20
```
</details>

<details><summary>4×4 · 4×5 con 63 productos</summary>

```
M1 = A11 · (B11 + B31)
M2 = (A21 − A23) · B15
M3 = (A22 + A24) · B22
M4 = (A22 − A42) · B25
M5 = A23 · (B15 + B35)
M6 = (A24 − A44) · B45
M7 = A41 · (B11 + B31)
M8 = A42 · (B21 − B41)
M9 = (A12 + A14) · (B21 + B31)
M10 = (A12 − A32) · (B14 + B24)
M11 = (A13 + A14) · (B12 + B32)
M12 = (A14 + A24) · (B21 − B41)
M13 = (A14 − A34) · (B34 − B44)
M14 = (A21 − A23) · (B12 − B15)
M15 = (A23 + A43) · (B31 + B33)
M16 = (A24 + A42) · (B21 − B41)
M17 = (A32 + A34) · (B32 − B42)
M18 = (A11 − A12 − A31 + A32) · B14
M19 = (A13 + A14 − A33 − A34) · B34
M20 = (A24 + A42) · (B23 − B43 − B45)
M21 = A24 · (B21 + B23 − B41 − B43)
M22 = A32 · (B12 + B22 + B32 − B42)
M23 = (A41 − A43) · (B31 + B33 + B35)
M24 = (A42 + A44) · (B41 + B43 + B45)
M25 = (A21 + A22 + A24 + A41) · (B11 + B13)
M26 = (A23 + A41) · (B15 + B31 + B33 + B35)
M27 = (A32 + A34) · (B31 + B34 − B41 − B44)
M28 = (A13 + A14 − A31 + A32) · (B12 + B32 − B34)
M29 = (A22 + A24) · (B11 + B13 − B21 − B22 − B23)
M30 = (A31 − A32 − A33 − A34) · (B31 − B32 + B34)
M31 = A41 · (B11 + B13 + B15 + B31 + B33 + B35)
M32 = (A41 − A43) · (B31 − B32 + B33 + B34 + B35)
M33 = (A42 + A44) · (B41 + B42 + B43 − B44 + B45)
M34 = A42 · (B21 + B23 + B25 − B41 − B43 − B45)
M35 = (A11 + A12 − A13 + A14 − A23 − A41) · (B13 − B31)
M36 = (A11 + A21 − A31 − A41) · (B14 − B15 + B24 − B25)
M37 = (A11 − A13 + A21 − A23) · (B12 + B13 − B22 − B23)
M38 = (A12 + A14) · (B13 − B14 − B21 − B23 − B24 − B31)
M39 = (A13 + A14 + A23 + A24) · (B22 + B23 − B42 − B43)
M40 = (A13 + A23 − A33 − A43) · (B34 − B35 − B44 + B45)
M41 = (A14 + A32) · (B12 − B14 + B22 − B24 + B32 − B42)
M42 = (A31 − A32 − A33 − A34 − A41 + A43) · (B32 − B34)
M43 = (A11 + A12 − A13 + A14 + A21 − A23) · (B13 − B22 − B23)
M44 = (A11 + A12 − A13 + A14 + A31 − A32 − A33 − A34) · B31
M45 = (A11 − A12 + A21 − A31 + A32 − A41) · (B14 + B24 − B25)
M46 = (A13 + A14 + A23) · (B12 + B22 + B23 + B32 − B42 − B43)
M47 = (A13 + A14 + A23 − A33 − A34 − A43) · (B34 − B44 + B45)
M48 = (A11 + A12 − A13 + A14 + A21 + A22 − A23 + A24) · (B22 + B23)
M49 = (A11 − A12 + A21 − A22 − A31 + A32 − A41 + A42) · (B24 − B25)
M50 = (A13 + A14 + A23 + A24 − A33 − A34 − A43 − A44) · (B44 − B45)
M51 = (A13 + A23) · (B12 + B13 + B22 + B23 + B32 + B33 − B42 − B43)
M52 = (A31 − A32 + A41 − A42) · (B21 − B22 + B24 − B41 + B42 − B44)
M53 = (A31 − A32) · (B12 + B13 − B14 + B15 + B32 + B33 − B34 + B35)
M54 = (A31 − A33 − A41 + A43) · (B32 + B33 − B34 + B35 − B42 − B43 + B44 − B45)
M55 = (A31 − A32 − A33 − A34 − A41 + A42 + A43 + A44) · (B42 + B43 − B44 + B45)
M56 = (A31 − A32 − A33 − A34 − A41 + A43) · (B31 − B32 + B34 + B42 + B43 − B44 + B45)
M57 = (A13 + A14 + A23 + A24 − A31 + A32 − A41 + A42) · (B22 + B23 − B42 − B43 + B44 − B45)
M58 = (A14 − A31 + A32 − A41) · (B12 − B14 − B21 + B22 − B24 + B32 − B34 + B41 − B42 + B44)
M59 = (A31 + A41) · (B11 − B12 + B14 + B21 − B22 + B24 + B31 − B32 + B34 − B41 + B42 − B44)
M60 = (A13 + A14 + A23 − A31 + A32 − A41) · (B12 + B22 + B23 + B32 − B34 − B42 − B43 + B44 − B45)
M61 = (A13 + A23 − A31 − A41) · (B12 + B13 + B22 + B23 + B32 + B33 − B34 + B35 − B42 − B43 + B44 − B45)
M62 = (A31 − A32 + A41) · (B12 + B13 − B14 + B15 − B21 + B22 − B24 + B32 + B33 − B34 + B35 + B41 − B42 + B44)
M63 = A32 · (B12 + B13 − B14 + B15 + B22 + B23 − B24 + B25 + B32 + B33 − B34 + B35 − B42 − B43 + B44 − B45)
C11 = M1 − M8 + M9 − M12 + M16 + M23 + M30 − M32 + M42 − M44
C12 = −M2 + M9 + M10 + M11 − M14 + M22 + M37 + M38 − M41 − M43
C13 = M5 − M7 − M9 − M10 − M22 − M23 − M26 − M30 + M31 + M32 + M35 − M38 + M41 − M42 + M44 − M46 + M51
C14 = M7 + M8 + M10 + M11 + M12 − M16 + M18 + M22 − M28 − M31 − M41 − M53 + M58 + M62
C15 = −M2 − M5 + M8 + M10 + M12 − M16 + M22 − M36 − M41 + M45 + M46 − M51 + M58 − M60 + M61 + M62 + M63
C21 = −M7 + M8 − M16 − M23 + M25 − M29 − M30 + M32 + M35 − M42 − M43 + M44 − M48
C22 = M2 + M3 + M8 − M11 + M14 − M16 + M21 − M39 + M46
C23 = −M3 − M5 + M7 − M8 + M16 − M21 + M23 + M26 + M30 − M31 − M32 − M35 + M42 + M43 − M44 + M48
C24 = M4 − M7 − M11 − M16 − M18 − M20 + M21 + M28 + M31 − M39 + M45 + M46 − M49 − M52 + M53 + M57 − M60 − M62
C25 = M2 + M4 + M5 − M16 − M20 + M21 + M34
C31 = −M7 − M8 − M12 − M13 + M16 − M23 − M27 − M30 + M32 + M41 − M42 − M58 + M59
C32 = M11 − M17 − M19 + M22 − M23 − M28 + M32 − M42
C33 = −M5 + M7 − M15 + M17 − M22 − M23 + M26 + M30 − M31 − M32 − M40 + M42 − M46 + M47 + M51 − M54 − M56 + M60 − M61
C34 = M7 + M8 + M11 + M12 + M13 − M16 − M19 + M22 − M28 − M31 − M41 − M53 + M58 + M62
C35 = M5 + M8 + M12 + M13 + M15 − M16 + M22 + M23 − M26 + M40 − M41 + M46 − M47 − M51 + M58 − M60 + M61 + M62 + M63
C41 = M7 + M8 − M23 − M30 + M32 + M33 − M55 + M56
C42 = −M6 + M8 − M11 − M16 + M19 − M20 + M21 − M23 − M24 + M28 + M32 + M33 − M39 + M46 − M47 − M50 + M57 − M60
C43 = M5 + M6 − M7 − M8 + M15 + M16 + M20 − M21 + M23 + M24 − M26 + M30 + M31 − M32 − M33 + M55 − M56
C44 = −M6 − M7 − M11 − M16 + M19 − M20 + M21 + M28 + M31 − M39 + M46 − M47 − M50 − M52 + M53 + M57 − M60 − M62
C45 = −M5 − M6 − M15 − M16 − M20 + M21 − M23 + M26 + M34
```
</details>

<details><summary>4×5 · 5×5 con 84 productos</summary>

```
M1 = A31 · B14
M2 = A32 · B24
M3 = (A11 + A12) · B13
M4 = A11 · (B12 + B22)
M5 = (A11 − A12) · B22
M6 = A12 · (B13 − B23)
M7 = A14 · (B43 − B45)
M8 = (A21 − A31) · B11
M9 = (A22 − A42) · B21
M10 = (A22 − A32) · B21
M11 = (A23 + A24) · B45
M12 = (A31 − A41) · B11
M13 = (A31 − A32) · B12
M14 = A32 · (B12 + B22)
M15 = A34 · (B43 − B45)
M16 = (A41 + A42) · B23
M17 = (A43 + A44) · B45
M18 = (A12 + A41) · (B13 − B23)
M19 = (A13 + A14) · (B41 + B42)
M20 = (A13 + A15) · (B53 − B55)
M21 = (A13 + A33) · (B32 − B42)
M22 = (A13 − A43) · (B31 − B51)
M23 = (A13 − A23) · (B32 − B52)
M24 = (A14 − A44) · (B41 − B51)
M25 = (A21 + A22) · (B14 + B15)
M26 = (A21 + A31) · (B15 − B25)
M27 = (A21 − A22) · (B21 − B22)
M28 = A24 · (B31 − B41 − B51)
M29 = (A33 + A35) · (B53 − B55)
M30 = A13 · (B33 − B35 − B53 + B55)
M31 = (A14 − A15 + A23 + A24) · B55
M32 = (A21 + A22 + A31 + A32) · B25
M33 = (A21 − A41) · (B13 − B14 − B15)
M34 = (A21 − A32) · (B12 − B21 + B22)
M35 = (A22 + A41) · (B14 + B15 − B23)
M36 = A22 · (B14 + B15 − B24 − B25)
M37 = (A22 − A42) · (B23 − B24 − B25)
M38 = (A23 − A24 + A25) · (B43 − B44)
M39 = A33 · (B33 − B35 − B53 + B55)
M40 = (A34 − A35 + A43 + A44) · B55
M41 = (A43 − A44 + A45) · (B43 − B44)
M42 = (A11 + A12 − A31) · (B13 − B23 + B24)
M43 = (A11 + A12 − A31 − A32) · (B23 − B24)
M44 = (A11 − A31) · (B13 − B14 − B23 + B24)
M45 = (A13 + A15 − A23 − A25) · (B51 + B52)
M46 = (A13 + A24) · (B31 − B41 − B42 − B51)
M47 = (A13 − A23 − A24 − A43) · (B31 − B51)
M48 = (A14 + A23 + A24) · (B33 − B45 − B53)
M49 = (A21 + A22 + A31) · (B14 + B15 − B25)
M50 = (A34 + A43 + A44) · (B33 − B45 − B53)
M51 = (A11 − A12 − A32 + A42) · (B11 − B12 − B22)
M52 = (A12 + A32 − A42) · (B11 − B12 + B21 − B22)
M53 = (A13 + A14 + A15 − A43 − A44 − A45) · B51
M54 = (A13 + A14 + A23 + A24) · (B33 − B53 + B55)
M55 = (A14 + A24) · (B33 − B44 − B53 − B54 + B55)
M56 = (A23 + A24 + A25 − A43 − A44 − A45) · B42
M57 = (A23 + A25) · (B43 − B44 + B53 − B54 + B55)
M58 = (A33 + A34 + A35 + A43 + A44 + A45) · B52
M59 = (A33 + A34 + A43 + A44) · (B33 − B53 + B55)
M60 = (A34 + A44) · (B33 − B44 − B53 − B54 + B55)
M61 = (A43 + A45) · (B43 − B44 + B53 − B54 + B55)
M62 = (A11 − A12 + A31 − A32 − A41 + A42) · (B11 − B12)
M63 = (A12 + A21 + A22 + A31 − A32 − A42) · (B15 − B25)
M64 = (A12 − A21 + A32 − A42) · (B11 − B12 + B21 − B22)
M65 = (A13 + A33 + A34 + A44) · (B31 + B32 − B42 − B51)
M66 = (A14 + A23 + A25 − A43 − A44 − A45) · (B42 + B51)
M67 = (A14 − A23 + A24 − A25) · (B43 − B44 − B54 + B55)
M68 = A23 · (B33 − B34 + B35 − B45 − B53 + B54 − B55)
M69 = (A33 + A34 + A43 + A44) · (B31 + B32 − B51 − B52)
M70 = (A34 − A43 + A44 − A45) · (B43 − B44 − B54 + B55)
M71 = A43 · (B33 − B34 + B35 − B45 − B53 + B54 − B55)
M72 = (A11 + A12 + A21 + A22 − A31 − A32 − A41 − A42) · B15
M73 = (A11 + A12 + A22 − A31 − A32 − A42) · (B15 − B23 + B24)
M74 = (A13 + A14 + A15 + A23 + A25 − A43 − A44 − A45) · B51
M75 = (A14 − A15 + A24 − A25) · (B33 − B34 − B53 + B54 + B55)
M76 = (A14 − A15 − A23 + A24 − A25) · (B33 − B34 − B53 + B54)
M77 = (A34 − A35 + A44 − A45) · (B33 − B34 − B53 + B54 + B55)
M78 = (A34 − A35 − A43 + A44 − A45) · (B33 − B34 − B53 + B54)
M79 = (A13 − A23 − A25 + A33 + A34 + A43 + A44 + A45) · (B42 − B52)
M80 = (A13 − A14 + A15 + A23 − A24 + A25) · (B33 − B34 − B53 + B55)
M81 = (A23 + A25 − A33 − A35 − A43 − A45) · (B31 + B32 − B41 − B42)
M82 = (A33 − A34 + A35 + A43 − A44 + A45) · (B33 − B34 − B53 + B55)
M83 = (A23 + A25 − A33 − A34 − A35 − A43 − A44 − A45) · (B31 + B32 − B41 − B42 − B51)
M84 = (A13 − A23 − A25 + A33 + A34 + A35 + A43 + A44 + A45) · (B31 + B32 − B41 − B42 − B51 − B52)
C11 = M4 − M9 + M10 + M19 − M28 + M46 + M51 + M52 + M56 − M66 + M74
C12 = M4 − M5 + M28 + M45 − M46 − M53 − M56 + M58 + M66 + M83 + M84
C13 = M3 − M6 + M7 − M11 + M20 − M31 − M48 + M54
C14 = M1 − M6 + M7 − M11 − M31 − M38 + M42 − M44 − M48 + M54 − M67 − M76 − M80
C15 = −M1 − M11 − M25 + M26 − M30 − M31 + M32 + M37 + M43 − M48 + M49 + M54 − M63 + M73
C21 = M10 + M14 + M22 − M28 + M34 − M47 + M52 − M53 − M64 + M74
C22 = M10 + M14 − M23 + M27 + M28 + M34 − M46 + M58 + M83 + M84
C23 = −M6 − M7 + M11 + M18 + M25 + M33 − M35 + M48 − M55 + M57 + M67
C24 = −M1 − M7 + M11 − M26 + M31 − M36 + M38 + M48 + M49 − M55 + M67 − M75 + M76
C25 = M1 + M11 + M25 + M26 + M31 − M49 + M68 − M75 + M76
C31 = −M8 + M14 − M19 − M21 + M24 + M28 + M34 − M46 + M52 − M56 − M64 + M65 + M66 − M81 + M83
C32 = M13 + M14 + M21 − M28 + M46 + M56 + M79 − M83 − M84
C33 = M2 + M3 + M15 − M17 + M29 − M40 − M42 − M43 − M50 + M59
C34 = M1 + M2 + M15 − M17 − M40 − M41 − M50 + M59 − M70 − M78 − M82
C35 = −M1 − M17 − M25 + M32 − M39 − M40 + M49 − M50 + M59
C41 = −M8 − M9 + M10 − M12 + M14 + M19 − M22 − M24 − M28 + M34 + M46 + M52 − M53 + M56 − M64 − M66 + M74
C42 = −M5 − M12 + M13 + M14 + M22 + M28 − M46 − M51 − M56 + M58 + M62 − M65 + M69 − M79 + M83 + M84
C43 = −M6 − M15 + M16 + M17 + M18 + M50 − M60 + M61 + M70
C44 = −M1 − M15 + M16 + M17 − M25 − M26 + M35 − M36 + M40 + M41 − M43 + M49 + M50 − M60 + M70 + M72 − M73 − M77 + M78
C45 = M1 + M17 + M25 + M26 + M37 + M40 + M43 − M49 + M71 − M72 + M73 − M77 + M78
```
</details>

<details><summary>5×5 · 5×5 con 105 productos</summary>

```
M1 = A45 · B54
M2 = A55 · B55
M3 = (A13 − A23) · B31
M4 = A24 · (B45 − B55)
M5 = (A43 − A44) · B43
M6 = (A45 + A55) · B55
M7 = (A54 + A55) · B41
M8 = A54 · (B43 + B45)
M9 = (A12 − A22) · (B13 − B23)
M10 = (A12 − A22) · (B11 − B21)
M11 = (A15 + A25) · (B42 − B52)
M12 = (A31 + A32) · (B11 − B13)
M13 = (A31 − A41) · (B15 − B25)
M14 = (A33 − A35 − A45) · B34
M15 = (A34 + A35 + A45) · B44
M16 = (A34 + A35) · (B31 + B51)
M17 = (A42 − A52) · (B23 − B25)
M18 = (A44 + A54) · (B35 + B45)
M19 = A44 · (B43 + B44 + B45)
M20 = A55 · (B41 − B51 + B52)
M21 = (A11 + A12 − A23) · (B22 + B25)
M22 = (A11 + A12 − A22) · (B13 − B25)
M23 = (A11 + A12 − A22) · (B11 − B22)
M24 = (A12 − A13 + A15 − A51) · B24
M25 = (A13 − A15 − A23 + A25) · B54
M26 = (A13 − A15 − A23) · (B34 + B54)
M27 = (A14 + A15 − A24) · (B43 − B53)
M28 = (A14 + A15 − A24 − A25) · B53
M29 = (A14 − A24) · (B43 − B44 − B53)
M30 = A15 · (B34 − B43 + B53 + B54)
M31 = (A31 + A32 − A51 − A52) · B13
M32 = (A31 + A32 − A41 − A42) · B25
M33 = A32 · (B11 − B12 + B21 − B22)
M34 = A32 · (B11 − B13 − B21 + B23)
M35 = (A32 − A51 − A52) · (B13 + B24)
M36 = (A33 − A35 + A53 − A55) · B53
M37 = (A33 − A34 − A35 + A55) · B52
M38 = (A33 − A34 − A35) · (B31 + B52)
M39 = (A35 + A45) · (B34 − B44 + B54)
M40 = (A41 + A42) · (B13 + B14 − B15)
M41 = (A41 + A43 − A51) · (B13 − B15)
M42 = (A43 − A44 + A53 − A54) · B35
M43 = (A43 − A44 − A54) · (B35 − B43)
M44 = (A51 + A52) · (B11 − B13 − B24)
M45 = (A53 − A55) · (B33 + B34 + B35)
M46 = (A12 − A22 + A32 − A52) · (B11 − B21)
M47 = (A12 − A22 − A32 + A52) · (B14 − B24)
M48 = (A13 − A23) · (B31 − B33 + B34 + B54)
M49 = (A13 − A15 − A24) · (B44 − B45 + B55)
M50 = (A14 + A15 − A24 − A25) · (B51 − B53)
M51 = (A14 + A15 − A23) · (B31 − B32 − B42)
M52 = (A31 + A32 − A51 − A52) · (B11 − B13)
M53 = (A31 + A32 − A41 − A52) · (B11 − B22)
M54 = (A33 + A34 + A53 + A54) · (B33 + B53)
M55 = (A42 + A51) · (B13 + B14 − B15 − B24)
M56 = A43 · (B13 − B15 + B34 + B35 − B43)
M57 = (A11 + A31 − A41) · (B12 − B22 + B31 − B32)
M58 = (A12 − A22 − A32 + A51 + A52) · (B14 − B24)
M59 = (A13 − A23 − A33 + A34 + A35 − A53) · B31
M60 = (A14 + A15 − A22) · (B21 − B22 − B23 + B25)
M61 = (A14 − A24) · (B41 + B43 − B44 − B51 − B53)
M62 = (A14 − A15 − A24 + A34 − A55) · (B41 − B51)
M63 = (A15 + A35 − A45) · (B41 − B42 − B51 + B52)
M64 = A15 · (B34 − B42 − B43 + B52 + B53 + B54)
M65 = A23 · (B22 + B25 + B32 + B35 + B42 + B55)
M66 = (A31 − A41 − A42) · (B13 + B14 − B15 + B25)
M67 = A32 · (B11 − B12 + B21 − B22 − B23 − B24)
M68 = (A33 − A35 + A43 − A45) · (B33 + B34 + B35)
M69 = (A33 − A35 − A45 + A53) · (B33 + B35 + B53)
M70 = (A34 + A35 − A45) · (B32 − B41 + B42 + B51)
M71 = A42 · (B13 + B14 − B15 − B23 − B24 + B25)
M72 = (A11 + A13 − A14 − A15) · (B12 + B15 − B22 − B25)
M73 = (A12 − A22 − A32 + A52) · (B13 + B14 − B23 − B24)
M74 = (A21 + A23 − A24 − A25 + A45 + A55) · (B13 − B15)
M75 = (A21 − A31 + A32 + A41 − A51) · (B11 − B12 − B42)
M76 = (A23 − A24 − A25 + A45 + A55) · (B13 − B15 − B55)
M77 = (A33 − A34 − A35 + A45) · (B11 − B12 + B32 + B52)
M78 = (A34 + A54) · (B34 + B35 − B44 − B45 + B54 + B55)
M79 = (A41 + A43 − A44 − A51 − A53 + A54) · (B11 − B12)
M80 = (A11 + A12 − A31 − A32 + A41 + A42) · (B22 + B32 + B42)
M81 = (A11 + A12 − A21 − A22 − A32 + A51 + A52) · (B13 + B14)
M82 = (A11 + A12 − A21 − A22 − A31 − A32 + A51 + A52) · B14
M83 = (A11 + A12 − A21 − A22 − A31 − A32 + A51 + A52) · B13
M84 = (A14 + A15 − A23) · (B31 − B32 − B33 + B35 − B42 + B55)
M85 = A15 · (B34 − B41 − B42 − B43 + B51 + B52 + B53 + B54)
M86 = (A22 + A42 − A52) · (B21 − B22 + B31 − B32 + B41 − B42)
M87 = (A33 − A35 − A45 + A53 − A55) · (B33 + B34 + B35 + B53)
M88 = (A11 + A12 − A21 − A22 − A31 − A32 + A51 + A52) · (B11 + B14)
M89 = (A11 + A12 − A23 − A31 − A32 + A41 + A42) · (B22 + B25 + B32 + B42)
M90 = (A33 − A34 − A35 − A43 + A44 + A45 + A53 − A54) · (B11 − B12 − B42)
M91 = (A34 + A35 + A45 + A54 + A55) · (B33 + B34 + B35 + B53 + B54 + B55)
M92 = (A34 + A35 + A45 + A54) · (B33 + B34 + B35 − B44 + B53 + B54 + B55)
M93 = (A34 + A54) · (B33 + B34 + B35 − B43 − B44 − B45 + B53 + B54 + B55)
M94 = (A11 + A13 − A14 − A15 + A31 − A41) · (B12 + B15 − B22 − B25 + B31 − B32)
M95 = (A12 − A21 − A22 − A31 − A32 + A52) · (B14 + B24 + B34 + B44 − B45 + B55)
M96 = (A12 + A13 − A15 − A21 − A22 − A31 − A32 + A52) · (B24 + B34 + B44 − B45 + B55)
M97 = (A14 + A15 − A23 − A33 + A34 + A35 + A43 − A44 − A45 − A53) · (B31 − B32 − B42)
M98 = (A14 + A15 − A22 − A42 + A52) · (B21 − B22 − B23 + B25 + B31 − B32 + B41 − B42)
M99 = (A14 + A15 − A22 − A34 − A35 − A42 + A44 + A45 + A52) · (B31 − B32 + B41 − B42)
M100 = (A11 + A13 − A14 − A15 + A31 + A33 − A34 − A35 − A41 − A43 + A44 + A45) · (B31 − B32)
M101 = (A13 − A14 − A15) · (B12 + B15 − B22 − B25 + B31 − B32 + B33 − B35 − B44 + B45 − B55)
M102 = (A14 + A15) · (B21 − B22 − B23 + B25 + B31 − B32 − B33 + B35 + B41 − B42 − B43 + B55)
M103 = (A31 − A32 + A33 − A34 − A35 − A41 − A43 + A44 + A45 + A51 + A53 − A54) · (B11 − B12)
M104 = (A11 + A12 − A23 − A31 − A32 + A33 − A34 − A35 + A41 + A42 − A43 + A45 + A53) · (B32 + B42)
M105 = (A21 + A23 − A24 − A25 − A31 + A32 − A33 + A34 + A35 + A41 + A43 − A44 − A45 − A51 − A53 + A54) · B42
C11 = M3 − M10 − M17 + M21 + M23 − M32 − M51 − M60 − M64 + M80 + M85 + M86 − M89 + M98
C12 = M3 + M13 + M21 − M30 − M32 − M51 + M57 + M64 + M72 + M80 − M89 − M94
C13 = M3 − M9 − M17 + M22 + M26 + M30 + M32 − M48 − M51 + M65 − M80 + M84 + M86 + M89 + M98 − M102
C14 = M4 + M24 + M27 − M29 + M30 + M47 − M49 − M58 + M82 − M95 + M96
C15 = M3 + M4 − M13 + M26 + M27 − M29 + M30 + M32 − M48 − M49 − M51 − M57 + M65 − M80 + M84 + M89 + M94 − M101
C21 = −M17 + M21 + M23 − M28 + M29 − M31 − M32 − M50 − M51 − M52 − M60 − M61 − M64 + M80 + M82 + M85 + M86 − M88 − M89 + M98
C22 = −M11 + M21 + M23 + M30 − M31 − M32 − M52 − M64 − M75 + M80 + M82 − M88 − M89 + M90 − M103 − M105
C23 = −M17 + M22 − M27 − M28 − M31 + M32 − M51 + M65 − M80 − M83 + M84 + M86 + M89 + M98 − M102
C24 = M4 + M24 + M25 − M26 + M31 − M35 + M47 − M49 − M81 + M82 + M83 − M95 + M96
C25 = M4 + M6 + M22 − M31 + M32 + M65 − M74 + M76 − M80 − M83 + M89
C31 = M16 + M20 + M29 + M31 + M33 − M34 − M35 − M37 + M38 + M44 + M52 − M61 + M62 + M64 − M67 − M85
C32 = M20 + M29 + M30 + M31 − M34 − M35 − M37 + M44 + M52 − M61 + M62 + M63 − M64 − M67 + M70 + M77 − M79 − M103
C33 = −M5 − M12 − M14 + M31 + M33 − M35 − M36 + M42 − M43 + M44 − M45 + M52 + M54 − M67 − M69 + M78 + M87 − M93
C34 = −M1 + M12 + M14 + M15 − M31 + M35 + M39 − M44 − M52 + M81 − M82 − M83
C35 = M2 + M5 − M6 − M8 + M32 − M39 − M40 − M42 + M43 − M54 − M66 + M69 − M78 + M81 − M82 − M83 + M92
C41 = M3 − M10 + M16 + M17 − M21 + M31 + M32 + M33 − M34 − M35 + M44 + M46 − M51 + M52 − M53 − M59 + M60 − M67 − M70 + M89 + M97 − M98 + M99 − M104
C42 = M3 + M13 − M21 + M31 + M32 − M34 − M35 − M38 + M44 − M51 + M52 − M59 − M67 + M72 + M77 − M79 + M89 − M94 + M97 + M100 − M103 − M104
C43 = −M5 − M13 + M36 − M40 + M41 + M45 + M47 + M55 − M56 − M58 − M66 + M68 − M71 + M81 − M82 − M83 − M87
C44 = M1 + M8 − M18 + M19 + M40 − M41 − M43 − M47 − M55 + M56 + M58
C45 = −M2 + M5 + M6 − M8 − M13 + M18 − M40 + M43 − M66 + M81 − M82 − M83
C51 = M3 + M7 − M10 − M20 + M33 − M34 − M35 + M37 − M38 + M44 + M46 − M59 − M67
C52 = M3 + M13 − M34 − M35 + M37 − M38 + M44 − M51 + M53 − M59 − M67 + M72 + M90 − M94 + M97 + M100 − M103
C53 = M5 + M9 − M12 + M14 + M33 − M35 − M42 + M43 + M44 + M45 + M47 + M52 − M67 + M69 − M73 − M87
C54 = −M2 + M12 − M14 − M15 − M44 − M47 − M52 + M58 − M69 + M87 + M91 − M92
C55 = M2 − M5 + M8 + M9 − M12 + M17 + M33 − M35 + M42 − M43 + M44 + M52 − M55 + M58 − M67 + M71 − M73
```
</details>

### Redes de ordenación

Redes de comparadores que ordenan cualquier entrada de $n$ elementos, **demostradas** por el principio 0-1 (se comprueban las $2^n$ entradas de ceros y unos).

| $n$ | Comparadores | Óptimo conocido | Profundidad |
|---:|---:|---:|---:|
| 2 | **1** ✓ | 1 | 1 |
| 3 | **3** ✓ | 3 | 3 |
| 4 | **5** ✓ | 5 | 3 |
| 5 | **9** ✓ | 9 | 6 |
| 6 | **12** ✓ | 12 | 6 |
| 7 | **16** ✓ | 16 | 8 |
| 8 | **19** ✓ | 19 | 6 |
| 9 | **25** ✓ | 25 | 11 |
| 10 | **30** | 29 | 10 |
| 11 | **35** ✓ | 35 | 10 |
| 12 | **39** ✓ | 39 | 10 |

<details><summary>Red para n = 9 (25 comparadores, por capas)</summary>

```
(0,1)(2,3)(4,5)(6,7)
(3,7)(2,6)(0,8)
(5,7)(3,4)(1,8)
(5,6)(2,3)(4,8)
(1,3)(0,5)(7,8)
(3,6)(0,2)(4,5)
(6,7)(1,2)
(5,6)
(3,5)
(3,4)
(2,3)
```
</details>

<details><summary>Red para n = 10 (30 comparadores, por capas)</summary>

```
(0,1)(2,3)(4,5)(6,7)(8,9)
(1,7)(2,4)(3,5)(0,6)
(1,4)(3,6)(0,2)(5,7)
(2,3)(4,5)(6,9)
(3,8)(1,6)
(6,8)(1,2)
(4,6)(2,3)(5,8)
(6,9)(3,4)(0,2)
(7,9)(1,2)(5,6)
(7,8)
```
</details>

<details><summary>Red para n = 11 (35 comparadores, por capas)</summary>

```
(0,1)(2,3)(4,5)(6,7)(8,9)
(1,3)(0,2)(5,7)(4,6)(9,10)
(1,6)(8,9)(2,5)(3,7)(0,4)
(4,8)(5,9)(6,10)
(6,8)(1,5)(3,9)(7,10)(0,4)
(2,6)(3,8)(1,4)(7,9)
(3,5)(2,4)(7,8)
(5,6)(1,2)
(3,5)(6,7)
(3,4)
```
</details>

<details><summary>Red para n = 12 (39 comparadores, por capas)</summary>

```
(0,1)(2,3)(4,5)(6,7)(8,9)(10,11)
(3,7)(5,9)(4,8)(2,6)(0,10)(1,11)
(5,8)(3,10)(1,6)(0,2)(7,11)
(1,2)(7,10)(3,4)(6,9)
(5,7)(8,10)(9,11)(0,3)
(2,8)(6,7)(1,5)(9,10)
(4,6)(7,9)(1,3)
(2,4)(6,8)
(4,5)(7,8)(2,3)
(5,6)(3,4)
```
</details>

