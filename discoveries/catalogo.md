# Catálogo de hallazgos de Bforthen

> Generado por `bforthen catalogo` el 2026-12-04T23:50:28Z a partir de los registros de `discoveries/`,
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
| Búsqueda evolutiva | 6 | 5 | 0 |
| Fracciones continuas | 0 | 46 | 0 |
| Algoritmos | 28 | 0 | 0 |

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
| $2 \times 4 \cdot 4 \times 4$ | **28** | 32 | 26 |
| $3 \times 3 \cdot 3 \times 3$ | **23** | 27 | 23 |
| $3 \times 3 \cdot 3 \times 4$ | **30** | 36 | 29 |
| $3 \times 4 \cdot 4 \times 4$ | **43** | 48 | 38 |
| $4 \times 4 \cdot 4 \times 4$ | **59** | 64 | 49 |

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

<details><summary>2×4 · 4×4 con 28 productos</summary>

```
M1 = A22 · B21
M2 = (A11 + A12) · B12
M3 = (A13 + A23) · B34
M4 = (A21 − A23) · B31
M5 = A12 · (B13 − B23 + B44)
M6 = A21 · (B11 + B31 − B41)
M7 = (A22 + A23 − A24) · B32
M8 = A22 · (B23 + B24 + B33)
M9 = (A11 + A12 + A21 + A22) · B24
M10 = (A11 + A14 + A21 + A24) · B44
M11 = (A11 + A21) · (B14 − B24 − B44)
M12 = (A12 + A13) · (B12 − B22 + B42)
M13 = (A12 + A14) · (B12 − B22 + B32)
M14 = (A21 + A22 − A23 + A24) · B33
M15 = (A21 + A24) · (B12 − B13 − B33)
M16 = (A22 − A24) · (B22 + B24 − B32)
M17 = (A11 + A12 + A21) · (B13 + B24 − B43)
M18 = (A11 + A12 − A13 + A14) · (B43 + B44)
M19 = (A13 + A21 + A24) · (B33 + B43 + B44)
M20 = (A21 + A24) · (B12 − B13 − B33 + B41)
M21 = (A11 + A12 + A21 + A24) · (B12 − B13 + B43)
M22 = (A12 + A13 + A14) · (B12 − B22 + B32 + B42)
M23 = A24 · (B12 − B13 − B22 − B24 − B42 + B43)
M24 = (A11 + A14 + A21 + A24) · (B11 + B13 + B14 − B43)
M25 = A12 · (B11 + B13 + B14 − B21 − B23 − B24 − B41)
M26 = A13 · (B11 + B13 + B14 + B31 + B33 + B34 − B41)
M27 = (A13 + A21) · (B11 + B13 + B14 + B31 − B41 − B43 − B44)
M28 = (A12 − A13 − A14 − A21 − A24) · (B11 + B13 + B14 − B41 − B43 − B44)
C11 = M5 − M6 − M10 − M11 + M15 − M17 − M20 + M24 − M25 + M27 + M28
C12 = M2 − M12 − M13 + M22
C13 = M2 − M5 − M10 + M15 + M18 + M19 − M21
C14 = −M2 + M6 + M10 + M11 − M15 + M17 − M19 + M21 + M26 − M27
C21 = M1 − M4 + M6 − M15 + M20
C22 = −M2 + M7 − M9 + M16 + M17 + M21 − M23
C23 = −M2 + M8 − M9 − M14 − M15 + M17 + M21
C24 = M2 + M3 − M6 + M9 + M15 − M17 + M19 − M21 − M26 + M27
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

<details><summary>3×3 · 3×4 con 30 productos</summary>

```
M1 = A11 · (B12 − B13)
M2 = (A23 − A33) · B32
M3 = A11 · (B11 + B12 − B13)
M4 = (A12 + A21 − A22) · B21
M5 = (A12 − A13) · (B22 − B23)
M6 = (A13 + A21 − A23) · B31
M7 = (A21 − A31) · (B12 + B22)
M8 = (A21 − A22) · (B24 + B34)
M9 = (A22 − A23) · (B33 + B34)
M10 = (A11 − A12 − A31 + A32) · B13
M11 = (A12 + A21 − A32) · (B13 + B23)
M12 = (A13 + A31 − A32) · (B21 − B24)
M13 = A13 · (B21 − B24 + B31 − B34)
M14 = (A13 − A33) · (B14 + B24 + B34)
M15 = (A21 − A22 − A31 + A32) · B22
M16 = (A11 − A12 − A31 + A32) · (B13 − B14)
M17 = (A12 + A31 − A32) · (B14 − B21 + B24)
M18 = (A12 − A13 − A32 + A33) · (B14 + B24)
M19 = (A13 + A21 − A22 + A23 − A33) · B33
M20 = (A13 + A21 − A22) · (B21 − B24 − B34)
M21 = (A21 − A22) · (B23 − B24 + B33 − B34)
M22 = A21 · (B13 + B14 + B23 + B24 + B33 + B34)
M23 = (A12 + A31 − A32) · (B13 − B14 + B21 + B22 − B24)
M24 = (A13 + A21 − A33) · (B11 − B12 + B21 − B22 + B31)
M25 = (A13 − A33) · (B11 − B12 + B21 − B22 + B31 − B32)
M26 = (A13 + A21 − A22) · (B21 − B22 + B23 − B24 + B33 − B34)
M27 = (A13 + A31 − A33) · (B11 − B12 − B14 + B21 − B22 − B24)
M28 = A13 · (B21 − B22 + B23 − B24 + B31 − B32 + B33 − B34)
M29 = A21 · (B11 + B13 + B14 + B21 + B23 + B24 + B31 + B33 + B34)
M30 = (A13 + A21 − A33) · (B11 − B12 − B14 + B21 − B22 − B24 + B31 − B33 − B34)
C11 = −M1 + M3 + M4 − M8 + M13 − M20
C12 = M1 − M8 + M10 + M13 + M15 + M17 − M20 − M21 + M23 + M26 − M28
C13 = −M5 − M8 + M10 + M15 + M17 − M20 − M21 + M23 + M26
C14 = M4 − M8 + M10 + M12 − M16 + M17 − M20
C21 = −M6 − M8 + M13 − M20 − M22 + M29
C22 = M2 − M8 + M13 − M20 − M21 − M22 − M24 + M25 + M26 − M28 + M29
C23 = −M8 + M14 + M19 − M21 + M22 − M24 + M30
C24 = −M8 − M9 − M14 − M19 + M24 − M30
C31 = M4 − M7 − M8 + M13 + M17 − M18 − M20 − M22 − M24 + M27 + M29
C32 = −M7 − M8 + M13 + M15 − M20 − M21 − M22 − M24 + M25 + M26 − M28 + M29
C33 = −M5 − M8 − M11 + M14 + M15 + M17 − M20 − M21 + M22 + M23 − M24 + M26 + M30
C34 = M4 − M8 + M12 − M14 + M17 − M18 − M20
```
</details>

<details><summary>3×4 · 4×4 con 43 productos</summary>

```
M1 = (A21 − A23) · B11
M2 = A22 · (B21 + B41)
M3 = (A11 − A12 + A14) · B23
M4 = (A12 − A22) · (B12 + B22)
M5 = (A22 + A23 − A24) · B44
M6 = A23 · (B11 + B31 + B41)
M7 = A31 · (B12 − B22 + B32)
M8 = (A32 + A33) · (B32 − B41)
M9 = (A33 − A34) · (B41 − B44)
M10 = (A11 − A12 + A14) · (B22 + B24)
M11 = (A13 − A14 − A23 + A24) · B32
M12 = A14 · (B22 + B24 + B42 + B44)
M13 = (A22 + A23 − A24) · (B41 + B44)
M14 = A22 · (B21 − B24 + B41 − B44)
M15 = (A11 − A13) · (B12 + B14 + B22 + B24)
M16 = (A11 − A12 + A22) · (B11 + B13 + B23)
M17 = (A21 + A31 + A32) · (B14 + B34 + B44)
M18 = (A21 − A23 + A31 − A33) · (B34 + B44)
M19 = A32 · (B14 − B24 + B34 − B41 + B44)
M20 = (A11 − A12 − A21 + A22) · (B12 + B32 + B42)
M21 = A13 · (B12 + B14 + B22 + B24 + B32 + B34)
M22 = A14 · (B22 − B23 + B24 + B42 − B43 + B44)
M23 = (A21 − A23 + A31 + A32) · (B11 + B34 + B44)
M24 = (A22 + A23 − A24 − A32 − A33 + A34) · B41
M25 = (A31 + A32 + A34) · (B11 − B14 − B22 + B32)
M26 = A34 · (B11 − B14 − B22 + B32 + B41 + B42)
M27 = (A11 + A13) · (B12 − B13 + B14 + B22 − B23 + B24)
M28 = (A11 − A12 − A14 − A21 + A22 + A24) · (B32 + B42)
M29 = (A31 + A32) · (B22 − B23 − B32 − B42 + B43 + B44)
M30 = (A32 + A33) · (B11 − B14 − B21 + B24 − B32 + B41)
M31 = (A32 − A33 + A34) · (B12 + B13 − B22 − B23 + B32 + B41)
M32 = A33 · (B11 − B14 − B21 + B24 + B31 − B34 + B41 − B44)
M33 = (A11 − A12 + A14 − A21 + A22 − A24) · (B31 + B33 + B41 + B43)
M34 = A13 · (B12 − B13 + B14 + B22 − B23 + B24 − B32 + B33 − B34)
M35 = (A31 + A32) · (B11 − B14 − B22 + B23 + B32 + B42 − B43 − B44)
M36 = (A14 + A23 − A24) · (B11 − B12 + B13 − B22 + B23 − B24 − B32 + B44)
M37 = A33 · (B21 − B22 − B24 − B31 + B32 − B33 + B34 + B42 − B43 + B44)
M38 = (A11 − A12 − A14 + A22 − A23 + A24) · (B11 − B12 + B13 − B22 + B23 − B24)
M39 = (A12 + A13 − A14 − A22 − A23 + A24) · (B11 + B12 + B13 + B21 + B22 + B23)
M40 = (A13 − A14 − A23 + A24) · (B11 + B12 + B13 + B21 + B22 + B23 − B31 − B33)
M41 = (A31 + A32 − A33 + A34) · (B11 − B12 − B13 − B14 + B23 + B42 − B43 − B44)
M42 = (A11 − A12 − A21 + A22) · (B11 + B12 + B13 − B31 + B32 − B33 − B41 + B42 − B43)
M43 = (A14 + A23 − A24) · (B11 − B12 + B13 − B22 + B23 − B24 − B31 − B32 − B33 − B41 + B44)
C11 = M2 − M4 + M5 − M13 − M15 + M16 − M21 + M27 − M34 + M36 + M39 − M40 − M43
C12 = −M2 + M4 + M5 − M10 + M11 + M12 + M14 + M16 − M36 − M38
C13 = −M3 + M12 + M15 + M21 − M22 − M27 + M34
C14 = M2 − M4 − M5 − M11 − M14 + M15 − M16 + M21 + M36 + M38
C21 = M1 + M2 + M5 + M6 − M13
C22 = −M2 + M5 − M10 + M12 + M14 + M16 − M20 + M28 − M36 − M38
C23 = −M1 − M3 − M6 + M12 + M16 + M20 − M22 − M33 + M36 − M42 − M43
C24 = M1 + M2 − M5 − M14 + M17 − M23 + M29 + M35
C31 = −M1 + M5 − M8 − M13 − M18 − M19 + M23 + M24 − M30 + M32
C32 = −M5 + M7 + M8 + M13 − M24 − M25 + M26 + M29 + M35
C33 = −M5 − M7 − M9 + M13 − M24 + M26 − M31 − M32 + M35 − M37 − M41
C34 = −M1 + M5 + M9 − M13 − M18 − M19 + M23 + M24 − M29 − M35
```
</details>

<details><summary>4×4 · 4×4 con 59 productos</summary>

```
M1 = A24 · B43
M2 = A41 · B13
M3 = (A11 − A41) · B11
M4 = A12 · (B23 + B43)
M5 = (A21 + A41) · B13
M6 = (A22 − A23) · B33
M7 = A24 · (B42 − B43)
M8 = (A11 + A21 − A41) · B12
M9 = (A11 − A41) · (B12 − B13)
M10 = (A11 − A41) · (B11 − B13)
M11 = (A13 − A22 + A23) · B33
M12 = (A14 − A24 − A44) · B42
M13 = A21 · (B13 − B14 − B44)
M14 = (A23 + A33) · (B31 − B32)
M15 = (A31 − A32 − A33) · B34
M16 = (A42 − A44) · (B41 − B42)
M17 = (A12 + A13 − A42 − A43) · B32
M18 = (A12 + A22 − A42) · (B22 − B32)
M19 = A22 · (B23 − B24 + B33 − B44)
M20 = A22 · (B22 − B24 − B32 − B44)
M21 = (A23 + A31 − A32 − A33) · B34
M22 = (A31 − A32) · (B24 − B34 − B44)
M23 = (A42 − A43) · (B31 − B32 + B33)
M24 = (A12 − A41) · (B21 − B23 + B41 − B43)
M25 = (A12 − A14 + A21 + A22 − A24) · B44
M26 = (A12 − A14) · (B41 − B42 − B43 − B44)
M27 = (A12 − A14 − A42 + A44) · (B41 − B42)
M28 = A13 · (B11 − B12 + B13 − B14 + B34)
M29 = A31 · (B11 − B12 + B13 − B14 − B24)
M30 = (A11 − A12 + A13) · (B11 − B12 + B13 − B14)
M31 = (A12 + A13 + A22 + A23 − A42 − A43) · B32
M32 = A12 · (B11 − B12 + B13 − B14 − B24 − B44)
M33 = (A12 − A14 − A24 − A32 + A33 + A34) · B43
M34 = (A21 + A22 − A24 − A31 + A32 + A34) · B44
M35 = A22 · (B22 + B23 − B24 − B32 + B33 − B44)
M36 = (A12 − A13 − A42 + A43) · (B21 − B22 + B41 − B42)
M37 = (A13 − A43) · (B21 − B22 + B31 − B32 + B41 − B42)
M38 = (A22 + A33) · (B21 − B22 + B23 + B33 + B41 − B42)
M39 = (A32 − A33) · (B21 − B22 + B23 + B41 − B42 + B43)
M40 = (A12 − A14 + A21 + A22 − A24 − A31 + A32 + A34) · B44
M41 = (A14 + A34 − A44) · (B22 + B24 − B32 − B34 − B42 − B44)
M42 = (A14 − A31 + A32 + A34 − A44) · (B12 + B14 + B34 + B44)
M43 = (A12 + A13 + A32 + A33 − A42 − A43) · (B12 + B14 + B22 + B24)
M44 = (A12 − A13 − A21 − A22 − A31 − A32 − A41 − A42 + A43) · B13
M45 = (A13 + A42 − A43) · (B21 − B22 + B31 − B32 + B33 + B41 − B42)
M46 = (A21 − A22 + A24 − A32 + A34 + A42 − A44) · (B11 − B12 + B13)
M47 = (A32 − A34 − A42 + A44) · (B21 − B22 + B23 + B31 − B32 + B33)
M48 = (A11 + A21 − A22 + A24 − A32 + A34 + A42 − A44) · (B11 − B12 + B13)
M49 = (A12 − A13 − A22 − A32 − A42 + A43) · (B13 + B21 − B22 + B41 − B42)
M50 = (A12 − A13 − A14) · (B12 − B13 + B21 − B23 + B41 + B42 − B43 + B44)
M51 = (A22 − A24 + A32 − A34 − A42 + A44) · (B11 − B12 + B13 − B41 + B42)
M52 = (A12 − A14 + A41) · (B11 − B12 + B13 − B14 − B31 − B33 + B34 + B42 + B44)
M53 = (A11 + A21 − A22 + A24 − A31 − A32 + A34 − A41 + A42 − A44) · (B11 − B12 + B13)
M54 = (A11 − A12 − A14 + A31 − A32 − A34 − A41 + A42 + A44) · (B22 + B24 − B32 − B34)
M55 = (A12 + A13 − A14 + A33 − A34 − A42 − A43 + A44) · (B12 + B14 + B22 + B24 − B32)
M56 = (A32 − A33 − A34 + A44) · (B21 − B22 + B23 + B31 − B32 + B33 + B41 − B42 + B43)
M57 = (A32 − A33 − A34 − A42 + A44) · (B21 − B22 + B23 + B31 − B32 + B33 + B41 − B42)
M58 = (A11 − A12 − A13 + A31 − A32 − A33 − A41 + A42 + A43) · (B12 + B14 + B22 + B24 − B32 − B34)
M59 = (A12 − A13 − A14 + A41) · (B11 − B14 + B21 − B23 − B31 − B33 + B34 + B41 + B42 − B43 + B44)
C11 = M4 − M6 + M9 − M11 − M16 + M24 − M27 + M28 − M34 + M40 − M46 + M48 − M50 − M52 + M59
C12 = M2 + M3 + M4 + M9 − M10 + M23 + M24 + M28 − M34 − M36 + M40 − M45 − M50 − M52 + M59
C13 = M2 + M3 + M4 + M6 − M10 + M11 − M16 + M26 − M27 − M34 + M40
C14 = M28 − M30 − M32 + M34 − M40 − M46 + M48
C21 = M1 + M2 − M3 − M5 + M7 + M8 − M9 + M10 + M14 − M17 − M19 + M20 + M31 + M38 + M46 − M47 + M51 + M57
C22 = M1 − M3 + M7 + M8 − M9 + M10 − M17 − M19 + M31 + M35
C23 = M1 − M2 + M5 − M6 − M20 + M35
C24 = −M2 + M5 − M13 − M15 − M19 − M20 + M21 − M25 − M34 + M35 + M40
C31 = −M1 + M5 − M7 − M12 − M16 − M17 − M20 + M22 + M29 + M35 + M36 − M38 − M41 − M42 + M43 + M44 + M47 − M49 − M55 − M57
C32 = −M1 − M3 − M7 + M9 − M12 − M17 + M22 + M29 − M41 − M42 + M43 − M46 + M53 − M55
C33 = M1 − M5 − M16 + M20 + M26 − M27 + M33 − M34 − M35 − M36 + M38 + M39 + M40 − M44 + M49
C34 = M3 − M9 − M15 − M22 − M25 − M29 + M40 + M46 − M53
C41 = −M1 − M3 + M4 − M6 − M7 + M9 − M11 − M12 − M16 − M17 − M18 − M19 + M24 + M28 − M34 + M35 − M36 − M37 + M40 − M46 + M48 − M50 − M52 + M59
C42 = −M1 + M2 + M4 − M7 − M12 − M17 − M18 − M19 + M23 + M24 + M28 − M34 + M35 − M36 + M40 − M45 − M50 − M52 + M59
C43 = M1 + M2 + M6 + M11 − M16 + M26 − M27 + M33 − M34 + M37 + M40 − M45 + M56 − M57
C44 = M3 + M9 − M10 − M15 + M18 + M19 − M25 + M28 − M30 − M32 + M34 − M35 − M42 − M46 + M48 + M54 − M55 − M58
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

