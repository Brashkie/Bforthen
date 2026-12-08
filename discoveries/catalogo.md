# Catálogo de hallazgos de Bforthen

> Generado por `bforthen catalogo` el 2026-12-08T13:14:43Z a partir de los registros de `discoveries/`,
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
| Algoritmos | 52 | 0 | 0 |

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
| $2 \times 3 \cdot 3 \times 5$ | **25** | 30 | 25 |
| $2 \times 4 \cdot 4 \times 4$ | **26** | 32 | 26 |
| $2 \times 4 \cdot 4 \times 5$ | **33** | 40 | 32 |
| $2 \times 5 \cdot 5 \times 5$ | **41** | 50 | 40 |
| $3 \times 3 \cdot 3 \times 3$ | **23** | 27 | 23 |
| $3 \times 3 \cdot 3 \times 4$ | **29** | 36 | 29 |
| $3 \times 3 \cdot 3 \times 5$ | **36** | 45 | 36 |
| $3 \times 4 \cdot 4 \times 4$ | **38** | 48 | 38 |
| $3 \times 4 \cdot 4 \times 5$ | **48** | 60 | 47 |
| $3 \times 5 \cdot 5 \times 5$ | **59** | 75 | 58 |
| $4 \times 4 \cdot 4 \times 4$ | **49** | 64 | 48 |
| $4 \times 4 \cdot 4 \times 5$ | **62** | 80 | 61 |
| $4 \times 5 \cdot 5 \times 5$ | **76** | 100 | 76 |
| $5 \times 5 \cdot 5 \times 5$ | **93** | 125 | 93 |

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

<details><summary>2×3 · 3×5 con 25 productos</summary>

```
M1 = (A21 + A23) · (B32 − B34)
M2 = (A21 − A22) · (B21 − B25)
M3 = A11 · (B11 − B12 + B14 − B15)
M4 = A12 · (B21 − B22 + B24 − B25)
M5 = (A13 − A23) · (B32 + B33 + B35)
M6 = A13 · (2·B22 − B24 + B25 − B31 − B32)
M7 = (A21 + A22 + A23) · (B32 − B33 − B34)
M8 = (A11 + A12 − A21 − A22) · (B12 + B13 + B15)
M9 = A13 · (2·B22 − B24 + B25 − 2·B32 + B34 − B35)
M10 = A21 · (2·B12 − B14 + B15 − 2·B22 + B24 − B25)
M11 = (A12 − A22) · (B12 + B13 + B15 − B22 − B23 − B25)
M12 = (A21 + A22) · (B21 − B23 − B25 − B32 + B33 + B34)
M13 = (A12 + A13 − A22 − A23) · (2·B21 + B22 − B23 − B24 − B25)
M14 = (A13 + A21 + A22) · (2·B22 − B24 + B25 − B32 + B33 + B34)
M15 = (A13 − A23) · (B11 − B15 + B21 − B25 − B31 − B32 − B33)
M16 = (A13 − A21 − A23) · (B11 − B15 + B21 − B25 − B32 + B34)
M17 = (A11 − A12) · (B21 + B22 − B23 − B24 − B31 − B32 + B33 + B34)
M18 = (A12 − A21 − A22) · (B12 + B13 + B15 + B21 − 2·B22 − B23 + B24 − 2·B25)
M19 = A21 · (2·B12 + B13 − B14 + B15 + 2·B21 − 2·B22 − B23 + B24 − 3·B25 − B32 + B34)
M20 = (A12 + A13 − A21 − A23) · (2·B21 + B22 − B23 − B24 − B25 − B31 − B32 + B33 + B34)
M21 = (A11 + A13 − A21 − A23) · (B11 − B15 − B21 − B22 + B23 + B24 + B31 + B32 − B33 − B34)
M22 = (A11 − A21) · (B11 + B12 − B13 − B14 + B21 + B22 − B23 − B24 − B31 − B32 + B33 + B34)
M23 = (A11 + A12 + A13) · (B11 − B12 − B13 − B15 + B21 + B22 − B23 − B24 − B31 − B32 + B33 + B34)
M24 = (A12 + A13) · (B11 − B12 − B13 − B15 + B21 + 3·B22 − B23 − 2·B24 + B25 − 2·B31 − 2·B32 + 2·B33 + 2·B34)
M25 = (A12 + A13 + A21) · (B11 − B12 − B13 − B15 + B21 + 3·B22 − B23 − 2·B24 + B25 − B31 − B32 + B33 + B34)
C11 = M4 + M8 − M12 + M14 − M17 − M18 + M23 − M24
C12 = M3 − M6 − M8 + M10 + M12 − M14 + M17 + M18 + M22 − 2·M23 + M24 + M25
C13 = M1 − M3 + M8 − M10 − M12 + M14 − M16 + M17 − M18 + M20 + M21 − M22 + M23 − M25
C14 = −M1 + 2·M3 + M4 − M6 − M8 + M10 + M12 − M14 + M16 + M18 − M20 − M21 + M22 − 2·M23 + M24 + M25
C15 = −M1 + M4 + M6 + M8 − M9 − M12 + M14 + M16 − 2·M17 − M18 − M20 − M21 + M23 − M24
C21 = M2 + M4 − M7 + M11 − M12 − M13 − M18 + M20 − M24 + M25
C22 = −M2 − M6 + 2·M7 + M10 + M12 + M13 + M14 + M15 − M16 − M19 − M20 + M24 − M25
C23 = M1 − M2 − M7 − M10 − M12 + M19
C24 = −M1 + M4 − M6 + 2·M7 + M10 + M11 + M12 + M13 + M14 + M15 − M16 − M18 − 2·M19 − M20 + M24 − M25
C25 = −M1 + 2·M2 + M4 − M5 + M6 − M7 − M9 + M11 − M12 − M13 − M15 + M16 − M18 + M20 − M24 + M25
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

<details><summary>2×4 · 4×5 con 33 productos</summary>

```
M1 = A23 · B34
M2 = (A11 + A21) · B14
M3 = A11 · (B12 − B43)
M4 = (A11 − A12) · B25
M5 = (A12 + A13) · B22
M6 = (A12 − A14) · B21
M7 = A13 · (B31 + B35)
M8 = (A11 + A13 − A14) · B43
M9 = A13 · (B22 − B32 − B42)
M10 = (A13 − A14) · (B42 + B43)
M11 = A14 · (B21 + B41 + B45)
M12 = (A23 − A24) · (B42 + B43)
M13 = (A23 − A24) · (B31 − B42)
M14 = A24 · (B31 + B41 − B44)
M15 = (A12 − A14 + A22) · (B21 + B44)
M16 = (A12 − A14 + A22 − A24) · B44
M17 = (A13 + A23 − A24) · (B31 − B45)
M18 = A21 · (B13 + B15 + B23 + B25)
M19 = (A21 − A22 − A23) · (B33 + B43)
M20 = (A11 + A22) · (B11 − B14 + B15 + B25)
M21 = A11 · (B11 + B12 + B15 + B25 − B43)
M22 = (A11 + A13 − A14 + A21 + A23 − A24) · B11
M23 = (A11 + A13 − A14 + A23 − A24) · (B11 + B43)
M24 = (A12 + A13 + A22) · (B22 − B32 − B34 − B42)
M25 = A22 · (B11 − B14 + B15 + B21 − B24 + B25)
M26 = (A12 + A22) · (B22 + B24 − B32 − B34 − B42 + B44)
M27 = (A13 + A23) · (B23 + B25 − B33 − B35 − B43 − B45)
M28 = (A13 − A21 + A22 + A23) · (B23 + B25 − B33 − B43)
M29 = (A13 − A14 + A23 − A24) · (B11 + B42 + B43 − B45)
M30 = (A21 − A22) · (B11 − B14 + B15 + B23 + B25 − B33 − B43)
M31 = (A11 − A12 − A13 + A21 − A22 − A23) · (B11 + B12 + B13 + B15)
M32 = (A12 + A13 − A21 + A22 + A23) · (B11 + B12 + B13 + B15 + B23 + B25)
M33 = (A12 + A13 + A22 + A23) · (B11 + B12 + B13 + B15 + B23 + B25 + B32 + B34 + B42)
C11 = M6 − M8 + M10 + M11 − M13 + M17 + M23 − M29
C12 = M3 + M5 + M8 − M9 − M10
C13 = M4 − M8 + M19 − M21 − M28 + M31 + M32
C14 = −M3 + M6 + M9 − M15 − M20 + M21 − M24 + M25 + M26
C15 = −M3 − M4 + M7 + M8 − M10 + M13 − M17 + M21 − M23 + M29
C21 = −M6 + M8 + M12 + M13 + M14 + M15 − M16 + M22 − M23
C22 = −M1 − M5 − M8 − M12 − M18 − M22 + M23 + M24 − M32 + M33
C23 = −M2 − M3 + M8 + M18 − M19 − M20 + M21 + M22 − M23 − M30
C24 = M1 + M2 + M3 − M6 + M15 − M16 + M20 − M21 − M25
C25 = M2 + M3 − M7 − M8 − M12 − M13 + M17 + M20 − M21 − M22 + M23 − M27 + M28 + M30
```
</details>

<details><summary>2×5 · 5×5 con 41 productos</summary>

```
M1 = (A21 + A22) · B12
M2 = (A12 − A14) · (B35 + B45)
M3 = (A21 + A23 − A24) · B15
M4 = A25 · (B52 + B53 + B55)
M5 = (A11 + A12 − A15) · (B41 + B51)
M6 = (A11 − A21) · (B13 − B44 − B54)
M7 = (A13 − A14 + A15) · (B53 + B54)
M8 = (A22 − A23 + A24 − A25) · B53
M9 = (A11 + A13 + A22 − A23) · (B32 + B42)
M10 = (A13 − A14) · (B35 + B44 + B54 − B55)
M11 = (A14 − A24) · (B31 + B32 + B41 + B42)
M12 = (A11 + A12 + A13) · (B31 + B32 + B41 + B42)
M13 = (A11 − A22 + A23) · (B13 + B14 − B34 − B44)
M14 = (A11 − A21 − A23 + A24) · (B15 + B44 + B54)
M15 = (A11 − A12 + A13) · (B23 + B24 + B33 + B43)
M16 = (A13 − A14 + A15 − A25) · (B42 − B53 − B55)
M17 = (A13 − A14 + A15 − A23 + A24 − A25) · B42
M18 = (A12 − A22) · (B23 + B25 + B33 + B35 + B43 + B45)
M19 = (A12 − A14 − A22 + A24) · (B43 + B44 + B53 + B54)
M20 = (A12 − A13 + A14 − A15) · (B11 + B12 − B21 − B22)
M21 = (A12 − A13 − A22 + A23) · (B33 − B44 − B53 − B54)
M22 = (A13 − A14 + A15 − A22) · (B25 + B35 + B45 − B53)
M23 = (A15 − A25) · (B11 + B12 − B31 − B32 + B51 + B52)
M24 = (A23 − A24) · (B15 + B42 + B43 + B44 + B45 + B54)
M25 = (A11 + A13 − A22) · (B23 + B24 + B33 + B34 + B43 + B44)
M26 = (A13 − A14 + A15 + A21 − A22 + A24 − A25) · (B13 + B14)
M27 = (A11 + A12 − A15 + A25) · (B11 + B12 − B31 − B32 − B42 + B51)
M28 = (A11 + A13) · (B23 + B24 − B32 + B33 + B34 − B42 + B43 + B44)
M29 = (A12 − A14 − A22 + A23) · (B35 + B43 + B44 + B45 + B53 + B54)
M30 = (A13 − A14 + A15) · (B11 + B12 − B21 − B22 + B41 + B53 + B55)
M31 = (A13 − A14 + A15 − A23 + A24 − A25) · (B13 + B14 − B42 + B53 + B54)
M32 = (A11 + A22) · (B12 − B22 − B23 − B25 − B32 − B33 − B35 − B42 − B43 − B45)
M33 = (A13 − A14 + A15) · (B11 + B12 − B21 − B22 − B25 − B35 + B41 − B45 − B54)
M34 = (A22 − A23) · (B13 + B14 − B32 − B33 − B34 − B35 − B42 − B43 − B44 − B45)
M35 = (A11 + A12 − A15 − A21 − A23 + A24) · (B11 + B12 − B21 − B22 − B25 − B35 − B45)
M36 = (A11 + A12 − A15 − A21 − A22 + A25) · (B11 + B12 − B13 − B14 − B31 − B32 + B42 − B54)
M37 = (A11 + A12) · (B11 + B12 − B22 − B23 − B25 − B31 − B32 − B33 − B35 − B42 − B43 − B45 + B51)
M38 = (A11 + A13 − A14 − A21 − A23 + A24) · (B11 + B12 − B21 − B22 − B25 − B35 − B44 − B45 − B54)
M39 = A11 · (B12 − B14 + B15 − B22 − B23 − B25 − B32 − B33 + B34 − B35 − B42 − B43 + B44 − B45)
M40 = A22 · (B12 − B22 − B23 − B24 − B25 − B32 − B33 − B34 − B35 − B42 − B43 − B44 − B45 + B53)
M41 = (A11 + A12 + A13 − A14 − A21 − A22 − A23 + A24) · (B11 + B12 − B13 − B14 − B21 − B22 − B25 − B31 − B32 − B35 + B42 − B45 − B54)
C11 = −M5 − M7 + M12 + M18 − M20 − M22 − M25 + M28 − M32 − M33 + M37 + M40
C12 = M4 + M7 − M16 − M18 + M22 + M23 + M25 + M27 − M28 − M30 + M32 + M33 − M37 − M40
C13 = M2 − M3 + M9 + M13 − M14 + M18 − M20 − M21 − M22 − M25 + M28 − M29 − M32 + M34 + M35 − M38 + M39 + M40
C14 = M3 + M7 + M14 − M15 − M18 + M20 + M22 + M25 + M32 − M35 + M38 − M39 − M40
C15 = −M2 + M3 − M7 + M10 + M14 + M20 + M30 − M33 − M35 + M38
C21 = −M1 − M5 − M7 − M8 + M9 − M11 + M12 − M17 − M25 + M27 + M28 + M31 − M33 − M35 − M36 + M40 + M41
C22 = M1 + M4 + M7 − M9 − M16 + M17 + M22 + M25 − M28 − M30 + M33 − M40
C23 = M2 − M3 − M6 − M8 + M9 + M13 − M14 + M19 − M25 + M28 − M29 − M32 + M34 + M39 + M40
C24 = M3 + M6 + M7 + M8 − M13 + M14 − M17 + M26 − M31 + M32 − M39 − M40
C25 = −M2 + M3 − M7 + M8 + M16 − M17 − M19 − M22 − M24 + M29 + M30 − M33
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
M1 = (A11 + A12) · B25
M2 = (2·A11 + A13 − 2·A31 − A33) · (B15 − B25 − B35)
M3 = (A11 + A12 + A13) · (B21 − B22 − 2·B23 + B24 − B25)
M4 = (A31 + A32) · (B22 + B23 − B24 − B32 − B33 + B34)
M5 = (2·A12 + A22 − A32) · (B22 + 2·B23 − B25 − B32 − 2·B33 + B35)
M6 = A11 · (B11 − B12 − 2·B13 + B14 − B25 − B31 + B32 + 2·B33 − B34)
M7 = A21 · (2·B12 + 2·B13 − B14 + B22 + B23 − B25 − 3·B32 − 3·B33 + B34)
M8 = (A11 + A13) · (B21 − B22 − 2·B23 + B24 − B25 − B31 + B32 + 2·B33 − B34)
M9 = (2·A31 + A32 + A33) · (B21 − B22 − 2·B23 + B24 − B25 + B32 + B33 − B34)
M10 = (A11 + A13 + A21 + A23 − A31 − A33) · (B22 + B23 − B25 − B32 − B33 + B35)
M11 = (A11 + A13 − A31 − A33) · (B15 − B22 − B23 + B24 + B32 + B33 − B34 − 2·B35)
M12 = (A11 + A13 − 2·A31 − A32 − A33) · (B22 + B23 − B24 − B25 − B32 − B33 + B34)
M13 = (A11 + A13 − A21 − A31 − A33) · (B15 + B22 + B23 − B25 − B32 − B33 − B35)
M14 = (A11 + A21 − A31) · (B12 + B13 − B15 − B22 − B23 + B25 − B32 − B33 + B35)
M15 = A22 · (B11 − B12 − B13 + B14 − B15 + B21 − 2·B31 + B32 + B33 − B34 + 2·B35)
M16 = (2·A31 + A33) · (B21 − B22 − 2·B23 + B24 − B25 − B31 + B32 + 2·B33 − B34 + B35)
M17 = A31 · (B11 − B13 − B15 − B22 − B23 + B24 − 2·B31 + B32 + 3·B33 − B34 + 2·B35)
M18 = (2·A11 + A12 + A13 − 2·A31 − A32 − A33) · (B12 + B13 − B14 − B25 − B32 − B33 + B34)
M19 = (A11 + A12) · (B11 − B12 − B13 + B14 − B15 + B25 − B31 + B32 + B33 − B34 + B35)
M20 = (A11 + A13) · (B11 − B12 − B13 + B14 − B15 + B22 + B23 − B25 − B31 − B34 + B35)
M21 = (A11 + A13 − 2·A31 − A33) · (B15 − B21 + B22 + 2·B23 − B24 + B31 − B32 − 2·B33 + B34 − 2·B35)
M22 = (4·A11 + 2·A12 + 2·A13 + 2·A21 + A22 + A23 − 2·A31 − A32 − A33) · (B12 + 2·B13 − B15 − B32 − 2·B33 + B35)
M23 = (2·A11 + 2·A12 + 2·A13 + A21 + A22 + A23 − A31 − A32 − A33) · (B12 + 2·B13 − B15 − 2·B32 − 4·B33 + 2·B35)
M24 = (A11 + A12 + A13 − A31 − A32 − A33) · (B12 + B13 − B14 − B22 − B23 + B24 − B32 − B33 + B34)
M25 = (A11 + A12 + A13 − 2·A31 − A32 − A33) · (B12 + B13 − B14 − B21 + B23 + B25 − B32 − B33 + B34)
M26 = (2·A21 + A23) · (B11 − B12 − B13 + B14 − B15 − B22 − B23 + B25 − B31 + 2·B32 + 2·B33 − B34 + B35)
M27 = (2·A11 + A12 + A13 + A21 − 2·A31 − A32 − A33) · (B12 + B13 − B14 + B22 + B23 − B25 − B32 − B33 + B34)
M28 = (A21 + A22 + A23) · (B11 − B12 − B13 + B14 − B15 − B22 − B23 + B25 − 2·B31 + B32 + B33 − B34 + 2·B35)
M29 = (A11 + A13 + A22 − 2·A31 − A32 − A33) · (B11 − B12 − B13 + B14 − B15 + B25 − B31 + B32 + B33 − B34 + B35)
M30 = (A11 + 2·A12 + A13 + A22 − A32) · (B11 − B12 − B13 + B14 − B15 − B21 + 2·B22 + 3·B23 − B24 − B31 − B33 − B34 + 2·B35)
M31 = (A11 + A13 − A22 − A31 − A33) · (B11 − B12 − B13 + B14 − B15 + B22 + B23 − B24 − 2·B31 + B32 + B33 − B34 + 2·B35)
M32 = (A12 + A22 − A32) · (B11 − B12 − B13 + B14 − B15 − B21 + B22 + B23 − B24 + B25 − B31 + B32 + B33 − B34 + B35)
M33 = (2·A11 + A12 + A13 + 2·A21 + A22 + A23 − 2·A31 − A32 − A33) · (B11 − B12 − B13 + B14 − B15 − B31 + B32 + B33 − B34 + B35)
M34 = (A11 + A13 + A21 + A23 − A31 − A33) · (B11 − B12 − B13 + B14 − B15 − 3·B22 − 3·B23 + 3·B25 − 2·B31 + 5·B32 + 5·B33 − 2·B34 − B35)
M35 = (3·A11 + 2·A12 + 2·A13 + 2·A21 + A22 + A23 − 2·A31 − A32 − A33) · (B11 − 2·B12 − 3·B13 + B14 + B22 + B23 − B25 − B31 + 2·B32 + 3·B33 − B34)
M36 = (2·A11 + A12 + A13 + 2·A21 + A22 + A23 − 2·A31 − A32 − A33) · (B11 − B12 − B13 + B14 − B15 + B22 + B23 − B25 − B31 + B32 + B33 − B34 + B35)
C11 = M1 + M2 − M3 + M5 − 2·M8 + M9 − M12 + M16 + M18 + M19 + M20 − M21 − M25 − M30 + M32
C12 = 3·M1 − M2 + M3 − M5 + 2·M6 + M8 − M16 − 2·M19 − 2·M20 + M21 + M22 + M30 − M32 + M35 − M36
C13 = −M1 + M2 − M3 + M5 − M6 − M8 + M16 + M19 + M20 − M21 − M30 + M32
C14 = M1 + M3 + M6 − M9 + M12 − M18 − M19 − M20 + M22 + M25 + M35 − M36
C15 = M1 + M2 − M8 + M16 − M21
C21 = −M1 + M4 + M10 + M11 + M12 − M13 + M15 − M18 + M26 + M27 − M28 + M33 − M36
C22 = −M1 + M2 − M3 + M4 − M6 + M7 − M10 + M12 + M14 − M15 + M17 + M18 + 2·M19 − M21 + M23 − M24 + M25 + M26 − M27 + 2·M29 − M30 − M31 − 3·M33 + M35 + M36
C23 = M1 − M2 + M3 − M4 + M6 + M10 − M12 − M14 + M15 − M17 − M19 + M21 − M23 + M24 − M25 − M29 + M30 + M31 + M33 − M35
C24 = M1 − M4 + M7 − 3·M10 − M12 + 2·M18 + M19 + M26 − 2·M27 + M28 + M29 + M31 − 3·M33 − M34 + 2·M36
C25 = −M1 + M4 + M10 + M11 + M12 − M13 + M19 + M26 + M29 − M33
C31 = −M3 + M4 + M5 − 2·M8 + M9 + M11 + M15 + M16 + M20 − M21 + M24 − M25 − M29 − M30 + M31 + 2·M32
C32 = 2·M1 − M2 + M3 + M4 − M5 + M6 + M7 + M8 + M12 + M13 − M14 − M15 − M16 + M17 + M18 − M19 − 2·M20 + M22 − M24 + M25 − M27 + M29 + M30 − M31 − 2·M32 + M35 − M36
C33 = −M3 − M4 + M5 − M8 − M12 + M15 + M16 − M17 + M20 + M24 − M25 − M29 − M30 + M31 + 2·M32
C34 = 2·M1 − M2 + M3 − M4 + M6 + M7 − M9 + M13 − M14 + M18 − M19 − M20 + M22 − M24 + M25 − M27 + M35 − M36
C35 = M4 − M8 + M11 + M12 + M16 − M21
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

<details><summary>3×4 · 4×5 con 48 productos</summary>

```
M1 = A12 · B25
M2 = A11 · (B12 − B14)
M3 = (A12 + A14) · B21
M4 = (A21 + A23) · B34
M5 = (A23 + A24) · B31
M6 = (A31 + A33) · B12
M7 = A32 · (B21 + B22)
M8 = A33 · (B12 − B32)
M9 = A11 · (B11 + B12 − B15)
M10 = A14 · (B21 − B41 + B45)
M11 = (A21 − A33) · (B12 − B34)
M12 = (A22 + A32) · (B21 + B24)
M13 = (A11 + A21 + A31) · (B12 − B14)
M14 = (A12 + A14 + A32 + A34) · B42
M15 = (A12 + A14 + A32) · (B21 + B42)
M16 = (A12 − A13 + A32) · (B22 − B42)
M17 = (A21 − A24) · (B31 − B41 − B44)
M18 = (A23 + A24 + A33 + A34) · B43
M19 = (A31 + A33) · (B12 − B31 + B33)
M20 = (A31 − A34) · (B11 − B31 + B43)
M21 = (A31 − A32) · (B13 − B33 + B43)
M22 = A32 · (B13 + B23 − B33 + B43)
M23 = A34 · (B11 − B31 + B41 + B42)
M24 = (A11 + A13 + A31 + A33) · (B31 − B35)
M25 = (A11 + A31 + A33) · (B12 + B31 − B35)
M26 = (A11 + A31 − A34) · (B11 − B31 + B45)
M27 = (A12 + A14 + A22 + A32) · (B21 + B44)
M28 = A13 · (B22 + B31 + B32 − B35 − B42)
M29 = (A21 + A34) · (B11 − B31 + B41 + B44)
M30 = (A22 + A23 + A31 + A33) · (B33 − B43)
M31 = (A23 + A24 + A31 + A33) · (B31 − B43)
M32 = (A12 + A14 + A22 + A24 + A32 + A34) · B44
M33 = (A21 − A22) · (B21 + B23 + B24 − B33 + B43)
M34 = (A11 + A13 + A23 + A24 + A31 + A33) · (B31 − B45)
M35 = (A11 + A31 − A32) · (B13 + B23 + B25 − B33 + B43)
M36 = (A12 − A14 + A22 − A24 + A32 − A34) · (B23 + B25)
M37 = (A12 − A13 + A22 + A32) · (B22 + B32 − B34 − B42)
M38 = (A21 + A32) · (B13 + B21 + B23 + B24 − B33 + B43)
M39 = (A12 + A14 + A22 + A24 + A32 + A34) · (B32 − B34 − B42)
M40 = (A12 + A22 + A32) · (B22 − B24 + B32 − B34 − B42 + B44)
M41 = (A13 + A14 + A23 + A24 + A33 + A34) · (B32 − B34 − B45)
M42 = (A13 + A14 + A23 + A24 + A33 + A34) · (B23 + B25 + B43)
M43 = A21 · (B13 + B15 + B23 + B25 − B33 − B35 + B43 + B45)
M44 = (A11 + A13 + A22 + A23 + A31 + A33) · (B23 + B25 − B33 + B43)
M45 = (A13 + A14 + A23 + A24 + A33 + A34) · (B23 + B25 + B43 − B45)
M46 = (A11 + A13 + A21 + A23 + A31 + A33) · (B23 + B25 − B33 − B35 + B43 + B45)
M47 = (A11 + A21 + A31) · (B12 − B13 − B14 − B15 − B23 − B25 + B33 + B35 − B43 − B45)
M48 = A21 · (B11 + B13 + B14 + B21 + B23 + B24 − B31 − B33 − B34 + B41 + B43 + B44)
C11 = M3 − M10 − M18 − M20 + M26 − M31 + M34 + M42 − M45
C12 = −M3 − M6 − M7 + M15 + M16 − M24 + M25 + M28
C13 = −M1 − M18 − M21 − M30 + M35 + M36 + M42 − M44
C14 = −M2 − M3 − M6 − M12 − M24 + M25 + M27 + M28 + M37 − M40
C15 = M1 − M6 − M9 − M18 − M20 − M24 + M25 + M26 − M31 + M34 + M42 − M45
C21 = M5 + M14 − M15 + M17 − M23 + M27 + M29 − M32
C22 = M4 + M8 + M11 − M14 − M16 + M37 − M39 + M41 + M42 − M45
C23 = M5 + M6 − M12 − M19 − M22 + M30 − M31 − M33 + M38
C24 = M4 + M12 − M14 + M15 + M22 + M23 − M27 − M29 + M32 − M38 + M48
C25 = M5 + M12 + M22 + M24 + M33 − M34 − M38 + M43 + M44 − M46
C31 = −M3 − M5 − M14 + M15 + M18 + M20 + M23 + M31
C32 = M3 + M6 + M7 − M8 + M14 − M15
C33 = −M5 − M6 + M18 + M19 + M21 + M22 + M31
C34 = M2 + M3 + M6 + M11 − M13 + M14 − M15 − M22 − M23 + M29 + M38 − M48
C35 = −M5 + M6 + M9 + M13 + M18 + M20 − M22 − M25 − M26 + M31 − M35 − M43 − M47
```
</details>

<details><summary>3×5 · 5×5 con 59 productos</summary>

```
M1 = (A22 − A24) · B44
M2 = (A23 − A25) · B52
M3 = (A32 − A34) · B22
M4 = A34 · (B22 + B42)
M5 = (A11 + A14 + A31) · B12
M6 = (A11 + A15) · (B11 − B55)
M7 = (A13 + A15) · (B11 − B51)
M8 = (A13 + A33) · (B31 + B32)
M9 = A13 · (B13 − B33 − B53)
M10 = A13 · (B11 + B31 − B51)
M11 = (A21 + A24 + A25) · B41
M12 = (A22 − A34) · (B22 + B44)
M13 = (A22 − A32) · (B22 − B24)
M14 = (A32 − A34) · (B41 − B43)
M15 = (A13 − A23 + A33) · (B31 + B34)
M16 = A14 · (B12 + B41 − B42 − B45)
M17 = (A15 − A31) · (B11 − B51 − B52)
M18 = (A15 − A25 + A35) · (B31 − B54)
M19 = (A11 + A13) · (B13 − B33 − B35 − B53)
M20 = (A12 + A32 − A34) · (B22 + B41 − B45)
M21 = (A12 − A14 + A32 − A34) · (B41 − B45)
M22 = (A15 + A21 − A31) · (B11 − B51 − B54)
M23 = (A15 + A23 − A25 + A35) · (B31 − B52)
M24 = (A21 + A22 + A25) · (B41 − B51 − B54)
M25 = (A31 + A32 + A33) · (B23 + B43 − B53)
M26 = (A31 + A32 + A35) · (B21 + B41 − B53)
M27 = (A31 + A35) · (B21 + B41 − B51 − B52)
M28 = (A11 + A14 − A21 + A31) · (B12 − B42 + B44)
M29 = A11 · (B13 + B15 − B33 − B35 − B53 − B55)
M30 = (A12 + A31 + A32 + A35) · (B21 + B41 − B55)
M31 = A12 · (B12 − B14 − B22 + B24 − B42 + B44)
M32 = (A13 − A31) · (B13 − B31 − B32 − B33 − B53)
M33 = (A13 − A15 − A23 + A25 + A33 − A35) · B31
M34 = (A21 + A23 + A24 + A32 − A34) · (B43 − B53)
M35 = (A21 + A24 + A25 + A32 − A34) · (B41 − B53)
M36 = (A21 + A24 + A25 − A31 − A34 − A35) · B53
M37 = (A22 + A31 + A35) · (B21 + B41 − B51 − B54)
M38 = A31 · (B13 + B15 − B23 − B25 − B43 − B45)
M39 = (A11 + A12 − A21 + A31) · (B12 − B14 − B42 + B44)
M40 = A12 · (B12 − B14 − B21 + B24 + B25 − B42 + B44)
M41 = (A13 + A21 − A31) · (B13 − B31 − B33 − B34 − B53)
M42 = (A21 + A22 + A23) · (B31 + B33 + B34 − B43 + B53)
M43 = (A31 + A33) · (B23 − B31 − B32 − B33 + B43 − B53)
M44 = (A11 + A14 − A21 − A23 − A24 + A31 + A34) · (B32 + B52)
M45 = (A12 + A31 + A32 + A33) · (B23 − B33 − B35 + B43 − B53)
M46 = (A12 − A14 + A21 + A24 + A25 + A32 − A34) · (B41 − B55)
M47 = (A22 + A31 + A33) · (B23 − B31 − B33 − B34 + B43 − B53)
M48 = (A11 + A14 − A21 − A24 + A31 + A34) · (B32 − B42 + B44 + B52)
M49 = A22 · (B11 + B14 − B15 − B21 − B24 + B25 − B41 − B44 + B45)
M50 = A31 · (B11 + B12 + B13 − B31 − B32 − B33 − B51 − B52 − B53)
M51 = (A11 + A14 + A15 − A21 − A24 − A25 + A31 + A34 + A35) · (B52 − B53)
M52 = (A12 + A31 + A32) · (B23 + B25 − B33 − B35 + B43 + B45 − B53 − B55)
M53 = (A12 − A14 + A21 + A23 + A24 + A32 − A34) · (B33 + B35 − B43 + B53)
M54 = (A21 − A31) · (B11 + B13 + B14 − B31 − B33 − B34 − B51 − B53 − B54)
M55 = (A11 + A13 + A14 − A21 − A23 − A24 + A31 + A33 + A34) · (B32 − B33 − B35)
M56 = (A11 + A14 + A15 − A21 − A24 − A25 + A31 + A34 + A35) · (B52 − B53 − B55)
M57 = (A12 − A14 + A21 + A24 + A32 − A34) · (B11 + B14 − B15 − B31 − B34 + B35 − B51 − B54 + B55)
M58 = (A22 + A31) · (B11 + B14 − B15 + B23 + B25 − B31 − B33 − B34 + B43 + B45 − B51 − B53 − B54)
M59 = (A12 − A14 − A22 + A24 + A32 − A34) · (B11 + B14 − B15 − B31 − B33 − B34 + B43 + B45 − B51 − B53 − B54)
C11 = M6 − M7 + M10 − M26 + M30 + M35 + M36 − M46 + M51 − M56
C12 = −M3 + M5 + M7 + M9 − M10 − M16 − M17 + M20 − M21 − M32 − M50
C13 = M8 − M9 + M19 − M23 − M25 − M33 + M34 + M36 + M44 + M45 − M51 + M53 − M55
C14 = −M3 + M7 + M9 − M10 − M16 + M20 − M21 − M22 + M28 + M31 − M39 − M41 + M54
C15 = M3 + M9 − M19 − M20 + M21 − M26 + M29 + M30 − M31 + M35 + M36 + M40 − M46 + M51 − M56
C21 = M2 + M11 − M17 − M18 + M22 + M23 − M24 − M27 + M37
C22 = −M1 − M2 + M4 + M5 + M12 − M28 − M44 + M48
C23 = −M8 + M11 + M14 + M15 − M32 + M34 − M35 + M41 + M42 − M43 + M47
C24 = −M1 − M2 + M8 − M15 + M17 + M18 − M22 − M23 + M27 + M32 − M37 + M38 − M41 + M43 − M47 − M49 + M54 + M58
C25 = M8 + M11 − M15 + M21 + M32 + M38 − M41 − M42 + M43 − M46 − M47 + M53 + M54 − M57 + M58 + M59
C31 = M2 + M7 − M10 + M11 − M17 + M23 + M26 − M27 + M33 − M35 − M36
C32 = −M2 + M3 + M4 − M7 + M8 − M9 + M10 + M17 − M23 + M32 − M33 + M50
C33 = −M8 + M9 + M11 + M14 + M25 − M32 − M35 − M36 − M43
C34 = −M2 + M3 − M7 + M8 − M9 + M10 − M12 + M13 + M17 − M23 + M27 + M32 − M33 − M37 + M38 + M43 − M47 − M49 + M58
C35 = −M3 + M8 − M9 + M11 + M20 + M26 − M30 + M31 + M32 − M35 − M36 + M38 − M40 + M43 − M45 + M52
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

<details><summary>4×4 · 4×5 con 62 productos</summary>

```
M1 = A12 · B25
M2 = A32 · B23
M3 = (A21 + A23) · B34
M4 = (A32 + A34) · B21
M5 = (A41 + A43) · B31
M6 = A42 · (B21 + B22)
M7 = A43 · (B12 − B32)
M8 = A11 · (B11 + B12 + B15)
M9 = (A21 + A41) · (B12 + B14)
M10 = (A21 − A43) · (B12 + B34)
M11 = (A22 + A42) · (B21 + B24)
M12 = A31 · (B11 + B12 + B13)
M13 = A34 · (B21 − B41 − B43)
M14 = (A41 + A43) · (B12 + B31)
M15 = (A41 + A44) · (B11 − B31)
M16 = (A21 + A24) · (B31 + B41 + B44)
M17 = (A23 − A24 + A41 + A43) · B31
M18 = (A32 + A33 + A42) · (B22 − B42)
M19 = (A32 + A34 + A42 + A44) · B42
M20 = (A32 + A34 + A42) · (B21 + B42)
M21 = A44 · (B11 − B31 − B41 − B42)
M22 = (A11 + A13 − A41 − A43) · (B31 + B35)
M23 = (A11 − A41 − A44) · (B11 − B31 + B45)
M24 = (A11 − A41 − A43) · (B12 + B31 + B35)
M25 = (A12 + A14 + A32 + A34) · (B41 + B45)
M26 = (A12 + A32 + A34) · (B21 − B41 − B45)
M27 = (A13 − A14 + A33 − A34) · (B42 − B43)
M28 = (A21 − A44) · (B11 − B31 − B41 − B44)
M29 = (A22 + A32 + A34 + A42) · (B21 + B44)
M30 = (A31 + A33 + A41 + A43) · (B31 + B33)
M31 = (A31 + A41 + A42) · (B13 − B33 − B43)
M32 = (A31 + A41 + A43) · (B12 + B31 + B33)
M33 = (A31 + A41 + A44) · (B11 − B31 + B43)
M34 = A33 · (B22 − B31 − B32 − B33 − B42)
M35 = (A11 − A12 + A31 − A32) · (B11 − B14 + B15)
M36 = (A13 − A14 − A23 + A24 − A43 + A44) · B45
M37 = (A21 + A22) · (B21 − B23 + B24 − B33 − B43)
M38 = (A22 + A24 + A32 + A34 + A42 + A44) · B44
M39 = (A23 − A24 + A33 − A34 + A43 − A44) · B43
M40 = A42 · (B13 − B21 − B22 − B23 − B33 − B43)
M41 = (A11 + A13 − A23 + A24 − A41 − A43) · (B31 − B45)
M42 = (A11 − A41 − A42) · (B13 − B23 − B25 − B33 − B43)
M43 = (A12 + A13 + A32 + A33) · (B31 + B32 + B35 + B42)
M44 = (A12 + A32 + A33) · (B22 − B31 − B32 − B35 − B42)
M45 = (A12 − A13 − A22 + A23 − A42 + A43) · (B23 + B25)
M46 = (A13 − A14 − A23 + A24 − A43 + A44) · (B43 + B45)
M47 = (A21 − A42) · (B13 + B21 − B23 + B24 − B33 − B43)
M48 = (A22 + A32 + A33 + A42) · (B22 − B32 − B34 − B42)
M49 = (A22 − A23 − A31 − A33 − A41 − A43) · (B33 + B43)
M50 = (A23 − A24 + A31 + A33 + A41 + A43) · (B31 − B43)
M51 = A21 · (B13 + B15 − B23 − B25 − B33 − B35 − B43 − B45)
M52 = A31 · (B12 + B14 + B22 + B24 − B32 − B34 − B42 − B44)
M53 = (A11 + A13 + A22 − A23 − A41 − A43) · (B23 + B25 + B33 + B43)
M54 = (A12 + A14 − A22 − A24 − A42 − A44) · (B32 + B34 + B42 + B44)
M55 = (A13 − A14 − A23 + A24 − A43 + A44) · (B32 + B34 + B43 + B45)
M56 = (A22 − A31 + A32 + A42) · (B22 + B24 − B32 − B34 − B42 − B44)
M57 = (A11 + A21 − A41) · (B13 + B15 − B23 − B25 − B33 − B35 − B43 − B45)
M58 = (A13 − A14 + A22 + A24 + A32 + A33 + A42 + A44) · (B32 + B34 + B42)
M59 = (A11 + A13 − A21 − A23 − A41 − A43) · (B23 + B25 + B33 + B35 + B43 + B45)
M60 = (A12 − A31 + A32) · (B11 − B14 + B15 − B22 − B24 + B32 + B34 + B42 + B44)
M61 = A21 · (B11 + B14 + B15 − B21 − B24 − B25 − B31 − B34 − B35 − B41 − B44 − B45)
M62 = (A12 + A32) · (B11 − B14 + B15 + B21 − B24 + B25 − B31 + B34 − B35 − B41 + B44 − B45)
C11 = −M4 + M15 + M17 + M23 + M25 + M26 + M36 + M41
C12 = M4 − M5 + M6 + M14 − M18 − M20 − M22 + M24 − M27 + M36 − M39 + M43 + M44 − M46
C13 = −M1 + M5 − M12 − M14 − M15 − M17 − M30 + M31 + M32 + M33 + M36 + M42 + M45 − M46 − M49 + M50 + M53
C14 = M4 + M5 + M8 + M11 − M14 + M22 − M24 − M29 − M35 + M38 − M43 − M44 + M48 + M54 − M56 + M58 − M60
C15 = M1 + M5 + M8 − M14 − M15 − M17 + M22 − M23 − M24 − M36 − M41
C21 = −M5 + M16 + M17 + M19 − M20 + M21 + M28 + M29 − M38
C22 = −M3 + M7 + M10 − M18 − M19 − M27 + M36 − M39 + M48 − M55 + M58
C23 = M5 + M6 + M11 − M17 − M30 − M37 + M40 + M47 − M49 + M50
C24 = M3 + M6 + M11 − M19 + M20 − M21 − M28 − M29 + M38 + M40 + M47 − M51 + M61
C25 = M5 − M6 − M11 − M17 + M22 + M37 − M40 − M41 − M47 + M51 + M53 − M59
C31 = M4 − M13 − M15 − M17 + M33 + M39 + M50
C32 = −M4 + M5 − M6 − M14 + M18 + M20 − M30 + M32 − M34
C33 = M2 − M5 + M12 + M14 + M15 + M17 + M30 − M32 − M33 − M39 − M50
C34 = −M4 − M5 − M11 + M14 + M29 + M30 − M32 + M34 − M48 + M52 + M56
C35 = −M1 − M5 + M13 + M14 + M15 + M17 − M26 + M30 − M32 − M33 + M34 − M39 − M44 − M50 + M52 − M60 + M62
C41 = −M4 + M5 + M15 − M19 + M20 − M21
C42 = M4 − M5 + M6 − M7 + M14 + M19 − M20
C43 = −M6 − M12 − M14 − M15 + M31 + M32 + M33 − M40
C44 = M4 + M5 − M6 + M9 − M10 − M14 + M19 − M20 + M21 + M28 − M40 − M47 + M51 − M61
C45 = M6 + M8 − M14 − M15 − M23 − M24 + M40 + M42 + M51 − M57
```
</details>

<details><summary>4×5 · 5×5 con 76 productos</summary>

```
M1 = (A13 − A33) · B35
M2 = (A22 − A24) · B44
M3 = (A42 − A44) · B22
M4 = A44 · (B22 + B42)
M5 = (A11 + A35) · (B11 + B55)
M6 = A12 · (B21 + B22 + B25)
M7 = (A21 − A24 + A25) · B41
M8 = (A22 − A44) · (B22 + B44)
M9 = (A22 − A42) · (B22 − B24)
M10 = (A31 + A35) · (B11 + B53)
M11 = (A31 − A34 + A41) · B12
M12 = (A31 − A33) · (B13 − B53)
M13 = A32 · (B21 + B22 + B23)
M14 = (A33 + A35) · (B11 − B51)
M15 = (A33 + A43) · (B31 + B32)
M16 = (A13 + A15 + A43 + A45) · B52
M17 = (A13 + A15 − A33 − A35) · B31
M18 = (A15 − A35) · (B31 − B51 − B55)
M19 = (A23 − A33 − A43) · (B31 + B34)
M20 = (A33 + A42 − A44) · (B22 − B41)
M21 = A34 · (B12 + B41 + B42 + B43)
M22 = (A35 − A41) · (B11 − B51 − B52)
M23 = (A11 − A33) · (B13 + B33 − B35 − B53)
M24 = (A12 + A42 − A44) · (B22 − B41 − B45)
M25 = (A12 − A14 + A42 − A44) · (B41 + B45)
M26 = (A13 + A15 − A35 + A43) · (B31 + B52)
M27 = (A21 + A35 − A41) · (B11 − B51 − B54)
M28 = (A21 − A22 + A25) · (B41 + B51 + B54)
M29 = (A32 + A42 − A44) · (B22 − B41 − B43)
M30 = (A32 − A34 + A42 − A44) · (B41 + B43)
M31 = A33 · (B13 − B21 − B22 + B33 − B53)
M32 = (A33 − A41 + A42 − A45) · (B21 + B41)
M33 = (A41 + A45) · (B21 + B41 + B51 + B52)
M34 = A11 · (B13 − B15 + B33 − B35 − B53 + B55)
M35 = (A11 − A31 + A34) · (B12 + B41 + B42 + B45)
M36 = (A11 − A12 − A31 + A32) · (B21 + B24 + B25)
M37 = (A12 − A41 + A42 − A45) · (B21 + B41 − B55)
M38 = (A13 + A15 − A23 − A35 + A43) · (B31 + B54)
M39 = (A21 − A31 + A34 − A41) · (B12 + B42 − B44)
M40 = (A22 − A41 − A45) · (B21 + B41 + B51 + B54)
M41 = A32 · (B12 − B14 + B22 − B24 + B42 − B44)
M42 = (A32 − A41 + A42 + A43) · (B23 + B43 + B53)
M43 = (A32 − A41 + A42 − A45) · (B21 + B41 − B53)
M44 = (A33 + A41) · (B13 + B31 + B32 + B33 − B53)
M45 = A33 · (B11 + B13 + B31 + B33 − B51 − B53)
M46 = A41 · (B13 − B15 + B23 − B25 + B43 − B45)
M47 = (A11 − A13 − A14 − A31 + A34 − A43) · (B32 − B52)
M48 = (A21 − A33 − A41) · (B13 + B31 + B33 + B34 − B53)
M49 = (A21 − A31 + A32 − A41) · (B12 − B14 + B42 − B44)
M50 = (A21 − A22 − A23) · (B31 + B33 + B34 − B43 − B53)
M51 = (A41 − A43) · (B23 − B31 − B32 − B33 + B43 + B53)
M52 = (A11 − A14 − A31 + A34) · (B32 − B41 − B42 − B45 − B52)
M53 = (A12 − A41 + A42 + A43) · (B23 − B33 + B35 + B43 + B53)
M54 = (A12 − A14 − A21 + A24 − A25 + A42 − A44) · (B41 − B55)
M55 = (A13 + A15 − A23 − A25 + A43 + A45) · (B42 − B44 + B52)
M56 = (A13 − A23 + A43) · (B32 − B34 − B42 + B44 − B52 + B54)
M57 = (A21 − A24 + A25 + A32 − A34 + A42 − A44) · (B41 − B53)
M58 = (A21 − A23 − A24 + A32 − A34 + A42 − A44) · (B43 + B53)
M59 = (A22 − A41 + A43) · (B23 − B31 − B33 − B34 + B43 + B53)
M60 = (A11 − A31 + A32) · (B12 − B14 − B21 − B24 − B25 + B42 − B44)
M61 = (A21 − A24 + A25 + A31 − A34 + A35 + A41 − A44 + A45) · B53
M62 = A41 · (B11 + B12 + B13 + B31 + B32 + B33 − B51 − B52 − B53)
M63 = (A11 − A31) · (B11 + B14 + B15 + B21 + B24 + B25 + B41 + B44 + B45)
M64 = (A11 − A14 + A15 − A21 + A24 − A25 + A41 − A44 + A45) · (B42 − B44)
M65 = (A11 − A13 − A14 + A23 − A31 + A34 − A43) · (B32 − B42 + B44 − B52)
M66 = (A12 − A41 + A42) · (B23 − B25 − B33 + B35 + B43 − B45 + B53 − B55)
M67 = (A12 − A14 − A21 + A23 + A24 + A42 − A44) · (B33 − B35 − B43 − B53)
M68 = (A13 + A15 − A23 − A25 + A43 + A45) · (B33 − B35 − B42 + B44 − B52)
M69 = (A21 − A41) · (B11 + B13 + B14 + B31 + B33 + B34 − B51 − B53 − B54)
M70 = (A11 − A22 − A31) · (B11 + B14 + B15 + B21 + B24 + B25 + B41 + B44 + B45)
M71 = (A11 − A14 + A15 − A21 + A24 − A25 + A41 − A44 + A45) · (B42 − B44 − B55)
M72 = (A13 + A15 − A23 − A25 + A43 + A45) · (B33 − B35 − B42 + B44 − B52 − B54)
M73 = (A11 − A14 + A15 − A21 + A24 − A25 + A41 − A44 + A45) · (B33 − B35 + B42 − B44 − B53 − B55)
M74 = (A12 − A14 − A21 + A24 + A42 − A44) · (B11 + B14 + B15 + B31 + B34 + B35 − B51 − B54 − B55)
M75 = (A22 − A41) · (B11 + B14 + B15 − B23 + B25 + B31 + B33 + B34 − B43 + B45 − B51 − B53 − B54)
M76 = (A12 − A14 − A22 + A24 + A42 − A44) · (B11 + B14 + B15 + B31 + B33 + B34 − B43 + B45 − B51 − B53 − B54)
C11 = M3 + M5 − M7 − M14 + M17 − M18 − M20 − M31 − M32 + M37 + M45 − M54 − M64 + M71
C12 = −M3 + M11 + M14 − M15 − M17 − M22 + M24 + M25 + M26 + M35 + M44 − M45 − M47 + M52 − M62
C13 = M1 + M7 + M13 + M20 + M23 − M29 + M30 + M31 + M32 − M42 − M43 + M53 + M55 − M57 − M58 + M67 + M68 + M71 − M73
C14 = −M3 − M6 + M14 − M17 + M19 + M24 + M25 − M27 + M35 − M36 + M38 − M39 − M45 − M48 + M49 + M52 − M56 − M60 − M65 + M69
C15 = M1 + M6 + M7 + M20 + M23 − M24 − M25 + M31 + M32 − M34 − M37 + M54 + M64 − M71
C21 = −M7 − M16 − M22 + M26 + M27 + M28 + M33 − M38 + M40 + M68 − M72
C22 = −M2 + M4 + M8 + M11 + M16 + M39 − M47 − M55 + M64 + M65
C23 = M7 − M15 − M19 + M30 + M44 + M48 − M50 + M51 − M57 − M58 + M59
C24 = −M2 + M15 + M16 + M19 + M22 − M26 − M27 − M33 + M38 − M40 − M44 + M46 − M48 − M51 − M59 + M63 − M68 + M69 − M70 + M72 − M75
C25 = M7 − M15 − M19 − M25 + M44 − M46 + M48 − M50 + M51 + M54 + M59 − M67 − M69 − M74 + M75 + M76
C31 = M3 + M7 + M10 − M14 − M20 − M31 − M32 + M43 + M45 − M57 − M61
C32 = −M3 + M11 + M14 + M21 − M22 + M29 + M30 + M44 − M45 − M62
C33 = −M7 + M12 + M13 + M20 − M29 − M30 + M31 + M32 − M43 + M57 + M61
C34 = −M3 + M14 + M21 − M27 + M29 + M30 − M39 − M41 − M45 − M48 + M49 + M69
C35 = M5 − M7 − M10 + M20 − M21 + M23 − M29 − M30 + M31 + M32 − M34 + M35 + M41 − M43 + M57 − M60 + M61 − M63
C41 = −M3 + M14 − M16 − M17 + M20 − M22 + M26 + M31 + M32 + M33 − M45
C42 = M3 + M4 − M14 + M15 + M16 + M17 + M22 − M26 − M44 + M45 + M62
C43 = −M13 − M15 − M20 + M29 − M31 − M32 + M42 + M43 + M44 + M51
C44 = M3 − M8 + M9 − M14 + M15 + M16 + M17 + M22 − M26 − M33 − M40 − M44 + M45 + M46 − M51 − M59 + M63 − M70 − M75
C45 = −M6 − M15 − M20 + M24 − M31 − M32 + M37 + M44 − M46 + M51 + M53 − M66
```
</details>

<details><summary>5×5 · 5×5 con 93 productos</summary>

```
M1 = A33 · B33
M2 = (A13 − A53) · B35
M3 = (A22 + A24) · B44
M4 = (A33 + A35) · B31
M5 = (A42 + A44) · B22
M6 = A44 · (B22 − B42)
M7 = (A51 + A55) · B11
M8 = (A11 + A55) · (B11 + B55)
M9 = A12 · (B21 + B22 + B25)
M10 = (A22 + A44) · (B22 + B44)
M11 = (A22 − A42) · (B22 + B24)
M12 = A35 · (B31 − B51 − B53)
M13 = (A41 + A51 − A54) · B12
M14 = (A43 + A53) · (B31 + B32)
M15 = (A52 − A53) · (B21 + B22)
M16 = A54 · (B12 + B41 + B42)
M17 = (A23 − A43 − A53) · (B31 − B34)
M18 = (A31 + A51 + A55) · (B11 + B53)
M19 = (A31 + A51 − A53) · (B13 − B53)
M20 = (A32 + A52) · (B21 + B22 + B23)
M21 = (A41 − A55) · (B11 − B51 − B52)
M22 = (A42 + A44 + A52 + A54) · B41
M23 = (A42 + A44 + A52) · (B22 + B41)
M24 = (A53 − A55) · (B21 + B22 + B31)
M25 = (A11 − A53) · (B13 + B33 − B35 − B53)
M26 = (A12 + A14 + A42 + A44) · (B41 + B45)
M27 = (A12 + A42 + A44) · (B22 + B41 + B45)
M28 = (A21 + A22 + A25) · (B41 + B51 − B54)
M29 = (A21 − A41 + A55) · (B11 − B51 + B54)
M30 = (A31 + A54) · (B12 + B41 + B42 + B43)
M31 = (A33 + A35 + A43 + A53) · (B31 + B52)
M32 = (A41 + A42 + A45 + A52) · (B21 − B41)
M33 = (A41 + A45) · (B21 − B41 − B51 − B52)
M34 = A53 · (B13 − B21 − B22 + B33 − B53)
M35 = A55 · (B11 − B21 − B22 − B31 − B51)
M36 = A11 · (B13 − B15 + B33 − B35 − B53 + B55)
M37 = (A11 − A51 + A54) · (B12 + B41 + B42 + B45)
M38 = (A12 + A41 + A42 + A45) · (B21 − B41 + B55)
M39 = (A13 − A33 − A35 − A53) · (B31 − B51 − B55)
M40 = (A21 − A41 − A51 + A54) · (B12 + B42 + B44)
M41 = (A22 + A41 + A45) · (B21 − B41 − B51 + B54)
M42 = (A23 − A33 − A35 − A43 − A53) · (B31 − B54)
M43 = (A31 − A34) · (B32 − B41 − B42 − B43 − B52)
M44 = (A31 − A33 − A34 − A43 − A53) · (B32 − B52)
M45 = (A32 + A42 + A44 + A52) · (B22 + B41 + B43)
M46 = (A33 + A35 + A43 + A45 + A53 + A55) · B52
M47 = (A41 + A53) · (B13 + B31 + B32 + B33 − B53)
M48 = A52 · (B12 + B14 + B22 + B24 + B42 + B44)
M49 = (A13 + A15 − A33 − A35 − A53 − A55) · (B51 + B55)
M50 = (A21 + A22 − A23) · (B31 + B33 − B34 − B43 − B53)
M51 = (A21 − A41 − A53) · (B13 + B31 + B33 − B34 − B53)
M52 = (A21 − A41 − A51 + A52) · (B12 + B14 + B42 + B44)
M53 = (A21 − A24 + A25 − A42 − A44 − A52 − A54) · B41
M54 = (A32 + A34 + A42 + A44 + A52 + A54) · (B41 + B43)
M55 = (A32 + A41 + A42 + A45 + A52) · (B21 − B41 + B53)
M56 = (A32 + A41 + A42 − A43 + A52) · (B23 − B43 − B53)
M57 = (A41 − A43) · (B23 + B31 + B32 + B33 − B43 − B53)
M58 = (A12 + A14 − A21 + A24 − A25 + A42 + A44) · (B41 − B55)
M59 = (A12 + A41 + A42 − A43) · (B23 + B33 − B35 − B43 − B53)
M60 = (A22 + A41 − A43) · (B23 + B31 + B33 − B34 − B43 − B53)
M61 = (A23 + A25 − A33 − A35 − A43 − A45 − A53 − A55) · B54
M62 = (A31 + A52) · (B12 + B14 − B21 − B23 + B24 + B42 + B44)
M63 = (A11 − A51 + A52) · (B12 + B14 − B21 + B24 − B25 + B42 + B44)
M64 = (A11 − A14 + A15 + A21 − A24 + A25 + A41 − A44 + A45) · B55
M65 = (A13 + A31 − A33 − A34 − A53) · (B32 − B41 − B42 − B45 − B52)
M66 = A22 · (B11 − B14 + B15 − B21 + B24 − B25 + B41 − B44 + B45)
M67 = (A23 + A31 − A33 − A34 − A43 − A53) · (B32 − B42 − B44 − B52)
M68 = A31 · (B11 + B13 − B14 + B21 + B23 − B24 + B41 + B43 − B44)
M69 = A41 · (B11 + B12 + B13 + B31 + B32 + B33 − B51 − B52 − B53)
M70 = (A11 − A14 + A15 + A21 − A24 + A25 + A41 − A44 + A45) · (B53 + B55)
M71 = (A11 − A14 + A15 − A31 + A34 − A35 − A51 + A54 − A55) · (B52 + B53)
M72 = (A11 − A14 + A15 − A21 + A24 − A25 + A41 − A44 + A45) · (B42 + B44)
M73 = (A11 − A13 − A14 + A21 − A23 − A24 + A41 − A43 − A44) · (B33 − B35)
M74 = (A12 + A14 − A21 + A23 + A24 + A42 + A44) · (B33 − B35 − B43 − B53)
M75 = (A12 + A41 + A42) · (B23 − B25 + B33 − B35 − B43 + B45 − B53 + B55)
M76 = (A21 + A22) · (B11 − B14 + B15 + B31 − B34 + B35 − B51 + B54 − B55)
M77 = (A21 − A41) · (B11 + B13 − B14 + B31 + B33 − B34 − B51 − B53 + B54)
M78 = (A21 − A24 + A25 − A32 − A34 − A42 − A44 − A52 − A54) · (B41 − B53)
M79 = (A21 − A23 − A24 − A32 − A34 − A42 − A44 − A52 − A54) · (B43 + B53)
M80 = (A31 − A32) · (B21 + B23 − B24 + B32 + B34 − B42 − B44 − B52 − B54)
M81 = (A12 + A14 + A22 + A24 + A42 + A44) · (B33 − B35 − B43 + B45 − B53 + B55)
M82 = (A21 + A22 − A31) · (B11 − B14 + B15 + B21 − B24 + B25 + B41 − B44 + B45)
M83 = (A23 + A31 − A32 − A33 − A43 − A53) · (B32 + B34 − B42 − B44 − B52 − B54)
M84 = (A11 − A13 − A14 − A31 + A33 + A34 − A51 + A53 + A54) · (B41 + B42 + B45 + B52)
M85 = (A21 − A24 + A25 + A31 − A34 + A35 + A41 − A44 + A45 + A51 − A54 + A55) · B53
M86 = (A11 + A21 + A22 − A31 − A51) · (B11 − B14 + B15 + B21 − B24 + B25 + B41 − B44 + B45)
M87 = (A13 + A31 − A32 − A33 − A53) · (B21 − B24 + B25 + B32 + B34 − B42 − B44 − B52 − B54)
M88 = A41 · (B11 + B12 + B15 + B23 − B25 + B31 + B32 + B33 − B43 + B45 − B51 − B52 − B53)
M89 = (A22 + A41) · (B11 − B14 + B15 + B23 − B25 + B31 + B33 − B34 − B43 + B45 − B51 − B53 + B54)
M90 = (A11 − A14 + A15 − A23 − A25 − A31 + A33 + A34 + A43 + A45 − A51 + A53 + A54) · (B42 + B44 + B52)
M91 = (A11 − A12 − A13 − A31 + A32 + A33 − A51 + A52 + A53) · (B21 − B24 + B25 − B42 − B44 − B52 − B54)
M92 = (A11 − A12 + A15 − A23 − A25 − A31 + A32 + A33 + A43 + A45 − A51 + A52 + A53) · (B42 + B44 + B52 + B54)
M93 = (A13 + A21 + A22 − A33 − A53) · (B21 − B24 + B25 − B31 + B34 − B35 + B41 − B44 + B45 + B51 − B54 + B55)
C11 = M4 + M5 + M8 + M15 + M22 − M23 + M24 − M32 − M35 + M38 + M39 + M49 + M53 + M58 − M64
C12 = −M4 − M5 + M13 − M14 + M21 − M24 − M26 + M27 + M31 − M34 + M35 + M37 − M44 + M47 + M64 + M65 − M69 − M70 + M71 − M84 + M85
C13 = M2 − M15 + M20 − M22 + M23 + M25 + M32 + M34 − M45 − M53 + M54 − M55 − M56 + M59 − M64 + M70 − M73 − M74 + M78 + M79
C14 = M4 + M5 + M9 − M17 + M24 + M26 − M27 + M29 + M34 − M35 − M37 + M40 + M42 + M51 − M52 + M61 + M63 − M65 + M67 − M77 − M83 + M84 + M87 − M90 + M91 + M92
C15 = M2 + M9 − M15 − M22 + M23 + M25 + M26 − M27 + M32 + M34 − M36 − M38 − M53 − M58 + M64
C21 = M21 − M22 + M28 + M29 + M31 − M33 + M41 + M42 − M46 − M53 + M61
C22 = −M3 − M6 + M10 + M13 + M40 − M44 + M46 + M64 + M67 − M70 + M71 + M72 + M85 − M90
C23 = −M14 − M17 + M22 + M47 − M50 + M51 + M53 − M54 − M57 + M60 − M78 − M79
C24 = M3 − M14 − M17 + M21 + M29 + M31 − M33 + M41 + M42 − M46 + M47 + M51 − M57 + M60 + M61 + M66 − M69 − M77 + M88 − M89
C25 = −M14 − M17 + M22 − M26 + M47 − M50 + M51 + M53 − M57 + M58 + M60 − M69 − M74 + M76 − M77 + M81 + M88 − M89
C31 = M4 − M7 − M12 + M18 − M32 + M53 + M55 − M78 − M85
C32 = −M4 − M14 − M16 + M22 − M23 + M30 + M31 + M43 − M44 + M45 − M54
C33 = M1 + M7 + M16 − M18 + M20 − M22 + M23 − M30 + M32 − M45 − M48 − M53 + M54 − M55 + M62 + M68 + M78 + M85
C34 = M4 + M16 − M17 + M20 − M22 + M23 − M30 + M42 − M43 − M45 − M48 + M54 + M62 + M67 + M80 − M83
C35 = M2 + M7 + M12 + M16 − M18 + M20 − M22 + M23 − M30 + M32 + M39 − M43 − M45 − M48 − M53 + M54 − M55 + M62 + M65 + M76 + M78 + M80 − M82 + M85 − M87 + M93
C41 = −M4 − M5 − M15 + M21 + M23 − M24 + M31 + M32 − M33 + M35 − M46
C42 = M4 + M5 − M6 + M14 − M21 + M24 − M31 + M34 − M35 + M46 − M47 + M69
C43 = −M14 + M15 − M20 − M23 − M32 − M34 + M45 + M47 + M55 + M56 − M57
C44 = −M4 − M5 + M10 − M11 − M14 + M21 − M24 + M31 − M33 − M34 + M35 + M41 − M46 + M47 − M57 + M60 + M66 − M69 + M88 − M89
C45 = −M9 − M14 + M15 − M23 + M27 − M32 − M34 + M38 + M47 − M57 + M59 − M69 − M75 + M88
C51 = M5 + M7 + M15 + M22 − M23 + M24 − M35
C52 = −M5 + M13 + M16 + M21 − M22 + M23 − M24 − M34 + M35 + M47 − M69
C53 = −M7 − M15 − M16 + M18 + M19 + M30 + M34 + M48 − M62 − M68
C54 = M5 − M16 + M22 − M23 + M24 + M29 + M34 − M35 + M40 + M48 + M51 − M52 − M77
C55 = −M7 + M8 − M15 − M16 + M25 + M34 − M36 + M37 + M48 − M63 + M82 − M86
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

