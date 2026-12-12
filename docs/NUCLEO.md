# Núcleo (`core/`, Rust + ASM)

Núcleo del motor: representación de fórmulas, evaluación exacta, forma canónica y, en fases
siguientes, enumeración, huellas y orquestación.

**Estado:** fases 0.1 a 1.0 completadas (ver [ROADMAP.md](ROADMAP.md)).

## Uso

Comandos que se ejecutan desde `core/`:

```text
cargo build --release                                           (compila también kernels/c, kernels/zig, verify/fortran y verify/spark)
target/release/bforthen eval  "sum(k, 1, n, k^3)" n=10        → 3025
target/release/bforthen canon "sum(j, 1, n, j) + sum(i, 1, n, i)"  → 2*sum(k, 1, n, k)
target/release/bforthen huella "n!"                             → traza en n = 0..23 y hash
target/release/bforthen igual "sum(k,1,n,k^3)" "(n*(n+1)/2)^2"  → MISMA HUELLA
target/release/bforthen selftest 1000000                        → comprobación masiva (0.1)
target/release/bforthen selftest-huellas 100000000 1000000      → comprobación masiva (0.2)
target/release/bforthen enumerar 9 1400                         → todas las fórmulas hasta tamaño 9 (0.3)
target/release/bforthen verificar "fib(n+1)*fib(n-1) - fib(n)^2" "(-1)^n"  → DEMOSTRADO (0.4)
target/release/bforthen minar 8                                 → minería de identidades (0.4)
target/release/bforthen sucesiones                              → catálogo de algoritmos C (0.5)
target/release/bforthen ajustar 9                               → fórmula cerrada de cada sucesión (0.5)
target/release/bforthen comparar jacobsthal "(2^n - (-1)^n)/3"  → DEMOSTRADO (0.5)
target/release/bforthen fracciones 5                            → fracciones continuas para constantes (0.6)
target/release/bforthen fraccion "34*n^3+51*n^2+27*n+5" "-n^6"  → x = 6/ζ(3), 30,9 cifras (0.6)
target/release/bforthen selftest-spark 10000000                 → ASM contra la referencia SPARK demostrada (0.7)
target/release/bforthen selftest-asm                            → kernels de kernels/asm contra referencias Rust
target/release/bforthen zeilberger motzkin "sum(k, 0, n, C(n, 2*k)*(2*k)!/((k+1)!*k!))"  → demostración por Zeilberger
target/release/bforthen zeilberger "C(2*n, n)" "sum(k, 0, n, C(n, k)^2)"   → con lado derecho cerrado
target/release/bforthen zeilberger registro                       → demuestra las CONJETURAS de evolutiva.log
target/release/bforthen selftest-zeilberger 3000                 → solidez: ninguna afirmación falsa demostrada
target/release/bforthen catalogo                                 → discoveries/catalogo.md con todos los hallazgos (GitHub)
target/release/bforthen matrices 2 2 2                          → algoritmo de 7 productos (Strassen), DEMOSTRADO (0.8)
target/release/bforthen matrices 3 3 3 23                       → 23 productos (Laderman), ~5 min (0.8)
target/release/bforthen simetrica 5 300                         → 5×5 con simetría Z₃: 93 productos en ~1,5 min (0.8)
target/release/bforthen restringir 4 5 5 120                    → 4×5·5×5 desde el 93 restringido: 79 productos (0.8)
target/release/bforthen restringir 3 4 5 60 7 2                → empieza desde la 2.ª restricción (récords y variantes, de menos a más productos)
target/release/bforthen variantes 5 5 5 8 100000              → 8 algoritmos distintos de 93 productos (paseo aleatorio de flips), a discoveries/variantes.log
target/release/bforthen torres 15 256                          → OEIS A198683 hasta a(15), con 256 y 512 bits
target/release/bforthen potencias 3 18                          → A003018 (y bases 2 a 9): valores de a^a^…^a, formas exactas
target/release/bforthen ordenacion 8                            → redes de ordenación óptimas n ≤ 8 (0.8)
target/release/bforthen evolucionar todas 150                    → búsqueda evolutiva para las sucesiones sin fórmula (0.9)
target/release/bforthen evolucionar motzkin 60                  → Σ C(n,2k)(2k)!/(k!(k+1)!), tamaño 19 (0.9)
target/release/bforthen autonomo 24 3                           → 24 h en total, sesión de 3 h (1.0)
target/release/bforthen autonomo reanudar 3                     → otra sesión de 3 h, hasta completar las 24 (1.0)
cargo test --release                                            → pruebas
```

Sintaxis: `+ - * / ^ !`, paréntesis, `fib(x)`, `C(n, k)` o `binom(n, k)`, `fact(x)`,
`sum(k, desde, hasta, cuerpo)`. Los valores pueden ser enteros o racionales (`x=3/4`).

## Estructura

```
core/
├── Cargo.toml          sin dependencias externas
├── build.rs            compila kernels/c (zig cc), kernels/zig (zig), verify/fortran (gfortran) y verify/spark (gnatmake), sin crates
├── src/
│   ├── lib.rs
│   ├── main.rs         CLI (ver «Uso»)
│   ├── rational.rs     racionales exactos sobre i128 con aritmética comprobada
│   ├── expr.rs         nodos, arena con hash-consing, impresión, sustitución
│   ├── parse.rs        texto → expresión
│   ├── eval.rs         evaluador exacto (fib, C(n,k), n!, sum…)
│   ├── canon.rs        forma canónica
│   ├── modp.rs         cuerpo finito 𝔽ₚ, p = 2⁶¹ − 1 (inverso, potencia, Fibonacci rápido)
│   ├── fingerprint.rs  huellas: evaluación doble residuo + exacto en n = 0..23
│   ├── rng.rs          generador pseudoaleatorio propio (xorshift64*)
│   ├── testgen.rs      expresiones aleatorias y variantes equivalentes
│   ├── selftest.rs     comprobación masiva de la fase 0.1
│   ├── selftest_fp.rs  comprobación masiva de la fase 0.2
│   ├── enumerate.rs    enumerador paralelo con equivalencia observacional
│   ├── selftest_enum.rs validación cruzada del enumerador
│   ├── bigint.rs       enteros y racionales de precisión arbitraria (propios)
│   ├── bola.rs         aritmética de bolas: reales y complejos con cota de error (exp, ln, sen, cos, atan2, π)
│   ├── formas.rs       formas exactas de los exponentes de i^i^…^i: igualdades demostradas
│   ├── exact.rs        evaluador exacto sin límite de 128 bits
│   ├── potencias.rs    valores distintos de a^a^…^a: formas canónicas exactas en base a (A003018 y familia)
│   ├── prove.rs        demostración por el método C-finito y verificación exacta
│   ├── mine.rs         minería de identidades con embudo de filtros
│   ├── ck.rs           enlace con la biblioteca C de algoritmos (prefijo ck_)
│   ├── fit.rs          fórmulas cerradas para sucesiones de algoritmos
│   ├── zk.rs           enlace con los kernels Zig (prefijo zk_)
│   ├── cf.rs           fracciones continuas para constantes + verificador Fortran
│   ├── spark.rs        validación cruzada contra la referencia Ada/SPARK demostrada
│   ├── tensor.rs       algoritmos de multiplicación de matrices (grafo de flips, ecuaciones de Brent)
│   ├── torres.rs       OEIS A198683: valores distintos de i^i^…^i (bolas, formas, monstruos, E₀ + δ, horquilla)
│   ├── zeil.rs         demostrador de Zeilberger: certificados, frontera, dominio simbólico
│   ├── latex.rs        notación LaTeX (Markdown de GitHub) para fórmulas y registros
│   ├── catalogo.rs     catálogo de hallazgos: discoveries/catalogo.md
│   ├── sortnet.rs      redes de ordenación (búsqueda en haz, kernel Zig, principio 0-1)
│   ├── gp.rs           búsqueda evolutiva: árboles libres y sumas hipergeométricas, búsqueda local
│   ├── autonomo.rs     ejecución autónoma: ciclos de tareas, estado reanudable, informe
│   ├── registro.rs     registros de discoveries/ (solo se añade, sin duplicados), huella del ejecutable
│   └── arch/
│       ├── mod.rs      selección de kernel por arquitectura
│       └── x86_64.rs   ASM: mulmod61 incrustado y enlace con kernels/asm/bf_x86_64.S
└── tests/
    ├── fase01.rs       pruebas de la fase 0.1
    ├── fase02.rs       pruebas de la fase 0.2
    ├── fase03.rs       pruebas de la fase 0.3
    ├── fase04.rs       pruebas de la fase 0.4
    ├── fase05.rs       pruebas de la fase 0.5
    ├── fase06.rs       pruebas de la fase 0.6
    ├── fase07.rs       pruebas de la fase 0.7
    ├── fase08.rs       pruebas de la fase 0.8
    ├── fase09.rs       pruebas de la fase 0.9
    ├── fase10.rs       pruebas de la fase 1.0
    ├── fase11.rs       pruebas de la optimización (kernels ASM y caminos rápidos)
    ├── fase12.rs       pruebas del demostrador de Zeilberger (verdaderas, falsas, solidez)
    └── fase13.rs       pruebas del catálogo y de la notación LaTeX
```

## Garantías de la forma canónica

1. **Valor:** `canon(e)` vale lo mismo que `e`.
2. **Errores:** si `e` falla (división entre cero, dominio), `canon(e)` también falla.
   `1/n − 1/n` **no** se convierte en `0`.
3. **Idempotencia:** `canon(canon(e)) = canon(e)`.
4. **Canonicidad módulo AC:** el orden y la agrupación de sumas y productos, `a−b` frente a
   `a+(−b)`, `a/b` frente a `a·b⁻¹` y los nombres de las variables ligadas no cambian el resultado.

Las garantías 3 y 4 exigen que todas las constantes quepan en `i64`. Si no caben, la
expresión se marca **fuera de rango** (`canon_checked(..).in_range == false`); las garantías
1 y 2 se mantienen siempre.

## Resultados de la fase 0.1 (2026-11-30)

| Corrida | Expresiones | Evaluaciones comparadas | Fallos |
|---|---|---|---|
| 9 semillas | 29 000 000 | 87 000 000 | **0** |

~300 000–420 000 expresiones/s en 12 hilos (i5-10400). Un 0,44 % de las expresiones
queda fuera de rango (constantes de más de 19 cifras).

## Huellas (fase 0.2)

Cada expresión se evalúa en n = 0…23 de dos formas a la vez: el residuo módulo p = 2⁶¹ − 1
(nunca se desborda) y el valor exacto mientras cabe en `i128`, necesario para argumentos que deben
ser enteros reales como exponentes, `n!`, `fib`, `C` y los límites de `sum`. Cada punto da
**valor**, **indefinido** o **desconocido**, y la traza se resume con un hash polinómico universal.

Dominio n ≥ 0: con n negativo, identidades clásicas como `Σk³ = (n(n+1)/2)²` dejan de valer (la
suma vacía da 0 y el lado derecho no). La huella también detecta el punto exacto donde una
identidad deja de valer; por ejemplo, la recurrencia de Catalan falla solo en n = 0.

### Kernel ASM

`arch/x86_64.rs`: `mul` (producto de 128 bits), reducción de Mersenne con `shrd` y una sola resta
condicional sin saltos (`cmov`). Medido en un i5-10400:

| Variante | Latencia | Rendimiento |
|---|---|---|
| ASM | 2,54 ns | 1,03 ns/op |
| Rust puro, reducción de Mersenne | 2,95 ns | 1,27 ns/op |
| Rust puro, `%` | 4,1 ns | 1,66 ns/op |

`kernels/asm/bf_x86_64.S`, `bf_gcd_u64`: MCD binario de Stein. En cada vuelta calcula `tz(b − a)` antes
que el valor absoluto (la negación conserva los ceros finales), así que `bsf` y la selección mín/abs con
`cmov` van en paralelo. `bforthen selftest-asm`: 20 000 000 de casos, 0 discrepancias frente a Stein
en Rust y a Euclides.

| Variante | Tiempo por llamada |
|---|---|
| ASM `bf_gcd_u64` | 49,8 ns |
| Rust, Stein | 56,2 ns |
| Rust, Euclides con `%` | 189,4 ns |

### Resultados de la fase 0.2 (2026-12-01)

| Comprobación | Cantidad | Fallos |
|---|---|---|
| ASM frente a referencia u128: pares aleatorios | 100 000 000 | **0** |
| ASM frente a referencia u128: pares de casos límite | 400 | **0** |
| Huella frente a evaluación exacta (puntos) | 24 000 000 | **0** |
| Huella invariante por forma canónica (expresiones) | 995 634 | **0** |

La huella da un valor donde el exacto ya se desborda en el 4,45 % de los puntos, y queda
*desconocida* en el 0,38 %. Rendimiento actual: ~52 000 huellas/s (24 puntos cada una,
reevaluando el árbol entero). El enumerador de la fase 0.3 compondrá las trazas de los hijos en
lugar de reevaluar, que es lo que permitirá llegar al objetivo de ≥ 10⁶ expresiones/s.

## Enumerador (fase 0.3)

Genera **todas** las expresiones por tamaño (número de nodos) con esta gramática:

| Tipo | Operaciones |
|---|---|
| Hojas (tamaño 1) | `n`, `1`, `2`, `3` |
| Unarias (+1) | `-x`, `x!`, `fib(x)`, `Σ_{k=0}^{n} x(k)`, `Σ_{k=1}^{n} x(k)` |
| Binarias (+1) | `+ − × ÷ ^ C(·,·)` (en `+` y `×` solo un orden) |

Las expresiones con la misma traza en n = 0…23 forman una **clase**. Solo se conserva la primera
que aparece, que es la más pequeña: así `n(n+1)/2` nunca es clase nueva, porque `Σ_{k=0}^{n} k`
llegó antes. Claves del diseño:

- **Trazas compuestas, no reevaluadas:** la traza de `a ∘ b` se calcula punto a punto a partir
  de las de `a` y `b`. Una sumatoria es la suma acumulada de la traza de su cuerpo.
- **Doble valor por punto:** el residuo módulo 2⁶¹ − 1 y el entero exacto en 32 bits (con
  centinelas «no entero» y «desconocido») para los argumentos estructurales.
- **Se descartan** las candidatas con algún punto desconocido y las indefinidas en todo punto.
- **Clave de 125 bits:** un hash polinómico universal (colisión ≤ 10⁻¹⁷ por par) más un
  mezclador de 64 bits. La tabla hash (direccionamiento abierto) también es propia.
- **Paralelo y determinista:** 12 hilos, 256 *shards* con inserción por lotes. Gana la clave de
  generación menor, así que el resultado es idéntico con cualquier número de hilos y con
  cualquier semilla del hash (lo comprueban las pruebas).
- **Memoria acotada:** el último tamaño no guarda trazas, y si un tamaño no cabe en el límite,
  la enumeración se detiene de forma limpia.
- **Inversión por lotes** (truco de Montgomery) en las divisiones: un solo inverso para los 24 puntos.

### Resultados de la fase 0.3 (2026-12-01)

| Tamaño | Candidatas | Clases nuevas | Clases acumuladas |
|---|---|---|---|
| 1 | 4 | 4 | 4 |
| 2 | 20 | 13 | 17 |
| 3 | 149 | 73 | 90 |
| 4 | 885 | 447 | 537 |
| 5 | 6 013 | 2 890 | 3 427 |
| 6 | 41 820 | 19 069 | 22 496 |
| 7 | 295 773 | 126 207 | 148 703 |
| 8 | 2 095 805 | 846 825 | 995 528 |
| 9 | 14 870 567 | 5 711 887 | **6 707 415** |

- **Tamaño ≤ 9 completo:** 17,3 millones de candidatas en 8,4–11,6 s, con ~740 MB.
- **Velocidad:** 1,5–2,05 millones de candidatas/s en total; el tamaño 9 llega a 2,27 millones/s.
  Varía con la memoria libre del equipo.
- **Validación cruzada:** 20 090 clases (482 160 puntos) reconstruidas y evaluadas con el evaluador
  independiente de la fase 0.2: **0 discrepancias**.
- El tamaño 10 necesitaría ~40 millones de clases, que no caben en la memoria libre actual.

## Minería de identidades (fase 0.4)

`bforthen minar 8` enumera hasta tamaño 8 registrando cada igualdad de huellas, la filtra (ver
[VERIFICACION.md](VERIFICACION.md)) y verifica las supervivientes con aritmética exacta.

### Resultados de la fase 0.4 (2026-12-01, tamaño ≤ 8, 38 s)

| Etapa | Identidades |
|---|---|
| Igualdades registradas | 713 505 |
| − débiles | 93 694 |
| − álgebra escolar | 36 229 |
| − constantes | 395 554 |
| − casos de una ley genérica | 181 679 |
| = supervivientes | 6 349 |
| → una por función | 3 063 |
| → verificadas (las 3 000 más pequeñas) | **1 660 DEMOSTRADAS · 1 100 CONJETURAS · 239 INDECIDIDAS · 1 DESCARTADA** |

Las 2 999 no descartadas están en `discoveries/identidades.log`. Algunas, encontradas sin ayuda:

| Identidad | Estado |
|---|---|
| `Σk³ = (Σk)²` (Nicómaco) | DEMOSTRADO |
| `C(−n, 2) = Σ_{k=0}^{n} k` | DEMOSTRADO |
| `C(n+2, 3) = Σ_k Σ_{j≤k} j` (números tetraédricos) | DEMOSTRADO |
| `1 + Σ fib(k) = fib(n+2)` | DEMOSTRADO |
| `Σ_{k=1}^{n} fib(k−2) = fib(n)` | DEMOSTRADO |
| `fib(−n)² = fib(n)²` | DEMOSTRADO |
| `Σ_{k=0}^{n} (1−k)/k! = 1/n!` (telescópica) | CONJETURA (40 valores exactos) |
| `C(n, n−3) = C(n, 3)` | CONJETURA |
| `n!/n = (n−1)!` | CONJETURA |

La única descartada, `fib(−C(n,20)) = fib(C(n,20))`, coincide en los 24 puntos de la huella y
falla en n = 24: la verificación exacta hizo su trabajo.

**Identidades de control:** Σk, Σk², Nicómaco y Σfib se **redescubren y demuestran**. Cassini se
demuestra con `verificar`, pero su forma mínima tiene tamaño 14 y no se alcanza enumerando.
`Σ C(n,k) = 2ⁿ` y `Σ C(n,k)² = C(2n, n)` se confirman como conjetura con 80 valores exactos, pero
requieren sumatorias de dos variables para minarlas y el algoritmo de Zeilberger para demostrarlas.

## Fórmulas para sucesiones de algoritmos (fase 0.5)

La biblioteca C (`kernels/c`) calcula 39 sucesiones con **algoritmos**: bucles, programación
dinámica, cribas, Euclides… `bforthen ajustar 9` enumera todas las fórmulas hasta tamaño 9 y
busca, para cada sucesión, la clase con su misma traza en n = 0…23. Como las clases se crean por
tamaño creciente, **la primera que coincide es la fórmula más pequeña**. Después:

1. se evalúa de forma exacta contra **120 términos** del algoritmo (5 veces los de la huella);
2. si el código C es una recurrencia lineal (lo declara el catálogo, ver
   [VERIFICACION.md](VERIFICACION.md)) y la fórmula es C-finita, el resultado es **DEMOSTRADO**;
   si no, **CONJETURA** con el número de términos comprobados.

`bforthen comparar <sucesión> "<fórmula>"` hace lo mismo con una fórmula escrita a mano.

### Resultados de la fase 0.5 (2026-12-01, tamaño ≤ 9, 4,5 s en total)

| Sucesión (algoritmo C) | Fórmula encontrada | Tamaño | Estado |
|---|---|---|---|
| Fibonacci iterativo | `fib(n)` | 2 | DEMOSTRADO |
| Lucas | `fib(Σ_{k=0}^{n} 1) + fib(n−1)` (= fib(n+1) + fib(n−1)) | 8 | DEMOSTRADO |
| Torres de Hanoi | `2ⁿ − 1` | 5 | DEMOSTRADO |
| Aristas del hipercubo | `n·2ⁿ/2` | 7 | DEMOSTRADO |
| Cadenas binarias sin `11` (DP) | `fib(n+2)` | 4 | DEMOSTRADO |
| Σk, Σk², Σk³ en bucle | `Σk`, `Σk·k`, `Σk³` | 2–4 | DEMOSTRADO |
| Suma de impares | `n·n` | 3 | DEMOSTRADO |
| Pentagonales | `Σ_{k=1}^{n} (3k − 2)` | 5 | DEMOSTRADO |
| Cocinero perezoso | `1 + Σk` | 4 | DEMOSTRADO |
| Números del pastel | `Σ_{k=0}^{n} (1 + C(k, 2))` | 6 | DEMOSTRADO |
| Σ fib(k)² | `Σ fib(k)²` | 5 | DEMOSTRADO |
| 3ⁿ por exponenciación rápida | `3ⁿ` | 3 | DEMOSTRADO |
| Árboles binarios (convolución) | `C(2n, n)/(n+1)` (Catalan) | 7 | CONJETURA (120) |
| Centro del triángulo de Pascal | `C(2n, n)` | 4 | CONJETURA (120) |
| Suma de una fila de Pascal | `2ⁿ` | 3 | CONJETURA (120) |
| Pares con dos bucles | `C(n, 2)` | 3 | CONJETURA (120) |
| Ternas con tres bucles | `Σ_k Σ_{j≤k} j` (= C(n+2, 3)) | 3 | CONJETURA (120) |
| Dominós 2×n (suma de binomiales) | `fib(n+1)` | 3 | CONJETURA (120) |
| n!, nⁿ, Σk! | `n!`, `nⁿ`, `Σk!` | 2–3 | CONJETURA (120) |
| Pasos de Euclides sobre Fibonacci consecutivos | `Σ_{k=0}^{n} C(1, C(2, k))` (= max(1, n)) | 6 | CONJETURA (92) |

**14 demostradas, 10 conjeturas, 0 descartadas.** Las 15 restantes no tienen fórmula de tamaño
≤ 9 en la gramática: Pell, Jacobsthal, Tribonacci, Perrin, desarreglos, involuciones, Bell, Motzkin,
particiones, φ, π(n), σ, τ, Collatz y popcount. Es lo esperado: casi todas carecen de forma
cerrada elemental conocida.
Jacobsthal sí la tiene, pero con tamaño 10: `comparar jacobsthal "(2^n - (-1)^n)/3"` la **demuestra**.

Observaciones:
- El motor prefiere `Σ_{k=0}^{n} 1` a `n + 1` porque ocupa un nodo menos. Para que esas formas se
  puedan demostrar, `prove::affine` reconoce `Σ_{k=lo}^{αn+β} c` como afín cuando el número de
  términos nunca es negativo.
- La fórmula de Euclides es una **creación** del motor: `C(1, C(2, k))` vale 1 salvo en k = 1,
  un indicador construido solo con binomiales.
- Validación cruzada: los enteros grandes de C (base 10⁹) y los de Rust (base 2³²) dan los mismos
  n!, Catalan, Fibonacci y nⁿ hasta n = 149 (`tests/fase05.rs`).

## Fracciones continuas para constantes (fase 0.6)

`bforthen fracciones 5` recorre tres familias de fracciones `x = a(0) + b(1)/(a(1) + b(2)/(a(2) + …))`.
Cada una se evalúa en Zig `f64` con aceleración de convergencia y su valor se busca entre
61 600 transformaciones `(p + q·c)/(r + s·c)`, con |p|, |q|, |r|, |s| ≤ 6 y c ∈ {e, π, ζ(2), ζ(3), ln 2}.
Las coincidencias se confirman en Zig `f128` y en el verificador Fortran `real(16)`, que corre
en otro proceso (ver [VERIFICACION.md](VERIFICACION.md)). Las colas desplazadas de otra
fracción encontrada no se cuentan aparte.

### Resultados de la fase 0.6 (2026-12-01, 1,9 s en total)

| Familia | Fracciones | Convergen | Identificadas |
|---|---|---|---|
| a lineal, b cuadrático, coeficientes en [−5, 5] | 71 474 | 50 168 | 49 |
| Apéry cúbica: a = (2n+1)(c₁n² + c₁n + c₂), b = c₃n⁶ | 12 000 | 11 804 | 3 |
| Apéry cuadrática: a = c₁n² + c₁n + c₂, b = c₃n⁴ | 12 000 | 11 501 | 5 |

**37 identidades primarias, las 37 CONJETURA**, con entre 23,9 y 31,8 cifras iguales en las dos
implementaciones: 8 para e, 12 para π, 5 para ζ(2), 3 para ζ(3) y 9 para ln 2.
Hay 0 descartadas y 0 indecididas.

| Fracción | Valor | Cifras | |
|---|---|---|---|
| a = n + 1, b = n | 1/(e − 2) | 31,3 | Euler |
| a = 2, b = (2n − 1)² | 1 + 4/π | 25,4 | Brouncker |
| a = 34n³ + 51n² + 27n + 5, b = −n⁶ | 6/ζ(3) | 30,9 | Apéry |
| a = 11n² + 11n + 3, b = n⁴ | 5/ζ(2) | 31,4 | Apéry |
| a = 2n + 1, b = n² | 4/π | 31,6 | clásica, no estaba en la lista de control |
| a = n³ + (n+1)³, b = −n⁶ | 1/ζ(3) | 24,5 | clásica, procede de la serie Σ1/k³ |
| a = 3n + 1, b = −2n² + n | 2/π | 31,4 | por revisar |
| a = 7n² + 7n + 2, b = 8n⁴ | 4/ζ(2) | 31,5 | por revisar |
| a = 1, b = n² | 1/ln 2 | 24,4 | clásica |

Las cuatro fracciones de control (Euler, Brouncker y las dos de Apéry) se **redescubren**. Brouncker
converge como 1/n y solo se identifica gracias a la aceleración: sin ella, miles de términos dan
solo 3 o 4 cifras. Todas las identidades están en `discoveries/fracciones.log`. Solo las cuatro de control
se marcan como `conocida`; las demás quedan *por revisar contra la literatura*. Muchas aparecen
en la literatura (Euler, Ramanujan Machine), y no se afirma que ninguna sea nueva.

## Referencia demostrada en Ada/SPARK (fase 0.7)

`verify/spark/` contiene el paquete `Bforthen.Arith` (aritmética módulo p = 2⁶¹ − 1 y enteros de
64 bits comprobados), con contratos que `gnatprove` demuestra para toda entrada (ver
[VERIFICACION.md](VERIFICACION.md)). `build.rs` compila con `gnatmake` el ejecutable
`bforthen-spark`, que sirve esa aritmética en un proceso aparte. `bforthen selftest-spark` lo usa
como **oráculo demostrado** para el kernel ASM.

### Resultados de la fase 0.7 (2026-12-01)

| Comprobación | Resultado |
|---|---|
| `gnatprove -P verify/spark/bforthen_spark.gpr` (nivel 2) | **93/93 demostradas**: 56 de ejecución, 14 asertos, 7 contratos funcionales, 7 de terminación y 9 de inicialización. 0 justificadas, 0 `pragma Assume`, 0 avisos. ~5 min |
| `Mulmod`: `Result = A·B mod p` para toda entrada | demostrado (26 comprobaciones) |
| `selftest-spark 10000000` | **10 000 289 casos, 0 discrepancias**, en 45 s con 12 procesos. Unos 7·10⁶ son `mulmod` ASM, incluidos los 361 pares de valores límite; unos 4,3·10⁵ por cada una de `addmod`, `submod`, `negmod`, `reduce`, `powmod` y suma y producto `i64` |
| `Bforthen.Factors` (2026-12-02) | **34 comprobaciones más demostradas** (127/127 en total, ~10 s); con la cancelación +1/−1 de `Combine` rota a propósito, `gnatprove` no lo demuestra. `selftest-spark 2000000`: 76 456 casos de factores contra el kernel Zig (1458 exhaustivos de 3 coeficientes), 0 discrepancias; con el mismo fallo metido en Zig, la comparación lo detecta |

Hay una limitación: la corrección funcional de `Powmod` no está demostrada, solo su ausencia
de errores. Se compara con `modp::pow` en la validación cruzada.

## Descubrimiento de algoritmos (fase 0.8)

### Multiplicación de matrices

`bforthen matrices n m p [objetivo]` busca algoritmos que multiplican una matriz n×m por otra m×p
con menos productos que el método escolar. Un algoritmo de R productos es una descomposición
del tensor de la multiplicación en R términos de rango uno. La búsqueda recorre el **grafo de
flips** (Kauers y Moosbauer, 2022): parte del algoritmo trivial, aplica transformaciones que
conservan la corrección y fusiona términos cuando se puede, de modo que el rango baja. El
resultado se comprueba con las **ecuaciones de Brent** en aritmética entera exacta; eso es una
demostración de que el algoritmo es correcto para cualquier par de matrices.

| Tamaño | Trivial | Encontrado | Mejor conocido | Ecuaciones de Brent | Tiempo |
|---|---|---|---|---|---|
| 2×2 · 2×2 | 8 | **7** | 7 (Strassen 1969; óptimo, Winograd 1971) | 64/64 | 0,03 s |
| 2×2 · 2×3 | 12 | **11** | 11 (óptimo) | 144/144 | 0,3 s |
| 2×3 · 3×3 | 18 | **15** | 15 | 324/324 | 36 s |
| 3×3 · 3×3 | 27 | **23** | 23 (Laderman 1976) | 729/729 | 316 s |

Todos usan coeficientes en {−1, 0, 1} y están en `discoveries/algoritmos.log`, con la lista completa
de productos M_r y combinaciones C_ij.

### Redes de ordenación

`bforthen ordenacion [n máx]` hace una búsqueda en haz sobre el conjunto de salidas 0/1 posibles. Un
bitset de 2ⁿ bits representa ese conjunto, y el kernel Zig aplica un comparador al conjunto entero con
un desplazamiento y una máscara. Después elimina los comparadores sobrantes y verifica la red con
las 2ⁿ entradas binarias. Por el **principio 0-1**, eso demuestra que ordena cualquier entrada.

| n | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|
| comparadores encontrados | 1 | 3 | 5 | 9 | 12 | 16 | **19** | **25** | 30 |
| óptimo conocido | 1 | 3 | 5 | 9 | 12 | 16 | 19 | 25 | 29 |
| profundidad encontrada / óptima | 1/1 | 3/3 | 3/3 | 6/5 | 6/5 | 8/6 | **6/6** | 11/7 | 10/7 |

Todas las redes hasta n = 9 alcanzan el **tamaño óptimo** (n ≤ 8 en 2 s; n = 9 en 1 s con ancho
4000). En n = 10 se queda a un comparador del óptimo: 30 frente a 29, en 103 s. La búsqueda minimiza
el número de comparadores, no la profundidad. Aun así, la red de 8 tiene profundidad óptima.

## Búsqueda evolutiva (fase 0.9)

`bforthen evolucionar [nombres|todas] [segundos] [semilla]` busca fórmulas para las sucesiones que la
enumeración de tamaño ≤ 9 dejó sin fórmula. La gramática añade **sumas de dos variables**
`Σ_{k=0|1}^{n} g(n, k)`, cuyo cuerpo usa n y k; el enumerador no podía generarlas. Hay dos especies
en 12 islas de 3000 individuos:

1. **hipergeométrica:** genomas `c · Σ_k Π factor^(±1)` con factores `C(αn+βk+γ, …)`,
   `(αn+βk+γ)!`, `(αn+βk+γ)` y `bᵅⁿ⁺ᵝᵏ⁺ᵞ`. Usa mutación, cruce y **búsqueda local** (algoritmo
   memético): los mejores de cada isla prueban todos sus vecinos, con cada coeficiente ±1 y
   añadiendo un factor de una biblioteca de factores frecuentes.
2. **árboles libres:** programación genética clásica sobre la gramática completa, con el resto del tiempo.

La aptitud cuenta los aciertos exactos en n = 0…23 y la cercanía logarítmica en el resto, y penaliza
el tamaño. Las islas estancadas se renuevan. Cada fórmula que acierta los 24 puntos se simplifica y se
verifica con los **120 términos** del algoritmo C, en aritmética exacta.

### Resultados de la fase 0.9 (2026-12-01)

| Sucesión (algoritmo C) | Fórmula encontrada | Tamaño | Tiempo | Estado |
|---|---|---|---|---|
| Motzkin | `Σ C(n,2k)·(2k)!/((k+1)!·k!)` (= Σ C(n,2k)·Catalan(k)) | **19** | 9–14 s | CONJETURA (120) |
| Desarreglos | `Σ C(−(k+1), n−k)·(n−k)!/(−1)ⁿ` (= n!·Σ(−1)ᵏ/k!) | **19** | 80–102 s | CONJETURA (120) |
| Involuciones | `Σ C(n,2k)·(2k)!/(2ᵏ·k!)` | **18** | 98–109 s ¹ | CONJETURA (120) |
| Pell | `Σ_{k≥1} 2^(k−1)·C(n, n+1−2k)` | **16** | 4,5 s | CONJETURA (120) |
| Jacobsthal | `Σ C(n, 2n−3k−2)` | 12 | 1,4 s | CONJETURA (120) |

¹ Con la semilla 12345. Con otras semillas no siempre aparece en 225 s: la búsqueda es estocástica.

**Criterio de salida cumplido:** cuatro fórmulas de tamaño > 15 (16, 18, 19, 19), fuera del
alcance de la enumeración, y verificadas con 120 términos. La de desarreglos es una forma
**inventada** por el motor: usa binomiales de argumento negativo, C(−(k+1), m) = (−1)ᵐ·C(k+m, m), y
es equivalente a la clásica. La de Jacobsthal, una suma de binomiales C(n, 2n−3k−2), tampoco es la
forma de los libros.

No hay fórmula para Tribonacci, Perrin, Bell, particiones, φ, π(n), σ, τ, Collatz ni popcount.
Es lo esperado, porque ninguna tiene una suma hipergeométrica simple conocida. Las «casi
fórmulas» que aparecen, como 21/24 puntos para π(n), son ajustes casuales que no llegan a
verificarse.

**Lo que no funcionó:** la programación genética pura, sobre árboles libres, no resolvió ningún
objetivo difícil. Se queda en óptimos locales que interpolan los primeros términos con binomiales
C(n, j). Hicieron falta el genoma estructurado y la búsqueda local. También hubo que tratar el
**desbordamiento**: los términos con (2k)! ≥ 34! desbordaban `i128` aunque estuvieran multiplicados
por C(n,2k) = 0. Ahora 0·(desbordado) = 0, y los puntos restantes se deciden con enteros exactos.

## Ejecución autónoma (fase 1.0)

`bforthen autonomo <horas> [segundos por tarea] [semilla]` encadena todos los motores por ciclos
hasta agotar el tiempo, sin intervención:

| Ciclo | Tareas |
|---|---|
| inicio | **integridad**: kernel ASM contra la referencia SPARK, 10⁶ casos; **sucesiones**: fórmulas para la biblioteca C, tamaño ≤ 9 |
| 0 | **minería** de identidades, tamaño 8 |
| 0…3 | **fracciones** continuas con coeficientes ≤ 5, 6, 7, 8 (de 95 000 a 677 000 fracciones) |
| cada ciclo | **matrices**: una forma de las 18 de la rotación (de 2×2·2×3 a 5×5·5×5, con las rectangulares 2×3·3×5 … 3×5·5×5), solo las que tienen margen, partiendo de la restricción en 2 de cada 3 visitas y del compuesto en la tercera; simetría Z₃ solo en 3×3·3×3 y 5×5·5×5; un algoritmo bajo el mejor conocido se anota en `posibles-records.log`; **redes**: un n de 9 a 12, con un haz que crece con los ciclos; **evolutiva**: una sucesión aún sin fórmula |
| final | **integridad** otra vez |

Todo queda en `discoveries/`:

- cada hallazgo, en su registro (`identidades`, `sucesiones`, `fracciones`, `algoritmos`, `evolutiva`.log),
  que solo crece y no admite duplicados (`registro.rs`);
- cada tarea, en **`autonomo.log`**: inicio, fin, parámetros, semilla, duración, número de hallazgos
  nuevos y resultado, con la **huella del ejecutable** (FNV-1a de 64 bits) al empezar;
- el estado, en `autonomo.estado`, con el **tiempo trabajado acumulado**: las horas pedidas se pueden completar
  en varias sesiones (`bforthen autonomo 24 3` y, otro día, `bforthen autonomo reanudar 3`), sin tener
  el equipo encendido toda la noche. Cada sesión termina con `PAUSA` (o `FIN` al completar el total), y
  puede alargarse como mucho la duración de una tarea, porque nunca se corta una a medias;
- el **informe** `informe-autonomo.md`, regenerado tras cada tarea, con integridad, tareas,
  hallazgos nuevos, tablas de récords y recuentos de cada registro.

Una tarea que falla queda como `ERROR` y la ejecución continúa. Una discrepancia en la
integridad se registra como error.

### Demostración (2026-12-01, 15 min, 60 s por tarea)

8 ciclos y 30 tareas sin errores; integridad 0 discrepancias al inicio y al final. Hallazgos nuevos:

- **redes de ordenación de tamaño óptimo para n = 11 (35) y n = 12 (39)**, en 2,5 s cada una;
- **2×2·2×4 con 14 productos** (el óptimo conocido), 2×3·3×4 con 22 (mejor conocido 20) y
  3×3·3×4 con 35 (mejor conocido 29);
- 9 fracciones continuas nuevas con las familias mayores, por ejemplo a = 7n+4, b = 8n² − 4n → 3/ln 2.

En esa demostración, dos líneas de matrices iguales al método escolar (32 y 48 productos) se
registraron por un criterio demasiado laxo. Se corrigió, ahora solo cuenta un algoritmo que mejore
el método escolar, y se retiraron del registro.

## Optimización (2026-12-02)

Medido en un i5-10400 (12 hilos), con los mismos resultados antes y después:

| Comando | Antes | Después | Cambio |
|---|---|---|---|
| `enumerar 9` (con validación cruzada) | 129 s | 10,9 s | validación en paralelo; aritmética de `Q` sin divisiones |
| `selftest-huellas` | 16 265 huellas/s | 92 367 huellas/s | atajos de enteros en `Q`; MCD ASM |
| `minar 8` | 42,7 s | 7,1 s | camino rápido `i128` en el evaluador exacto; potencias y Fibonacci de enteros grandes |

- **`Q`** (`rational.rs`): suma y producto de enteros sin MCD; el MCD, cuando hace falta, es binario
  (kernel ASM `bf_gcd_u64` si cabe en 64 bits) en lugar de `u128 % u128`.
- **Evaluador exacto** (`exact.rs`): prueba primero el evaluador `i128`, que da el valor exacto, el mismo
  error matemático o se rinde (`Overflow`). Solo entonces usa enteros grandes.
- **Enteros grandes** (`bigint.rs`): `(n/d)ᵉ = nᵉ/dᵉ` sin MCD (ya está reducido); producto de racionales
  con reducción cruzada; MCD con atajo cuando un operando cabe en 64 bits (antes, cuadrático); Fibonacci
  por duplicación rápida.
- **Validación cruzada** del enumerador en paralelo y determinista.
- `tests/fase11.rs` compara cada atajo con la definición directa que sustituye.

## Demostrador de Zeilberger (fase 1.1, 2026-12-02)

`zeil.rs` demuestra fórmulas con sumas hipergeométricas para todo `n` (método en
[VERIFICACION.md](VERIFICACION.md)). Las cinco CONJETURAS de la búsqueda evolutiva quedaron
DEMOSTRADAS, cada una en milisegundos:

| Sucesión | Fórmula | Certificado G(n,k) | n₀ |
|---|---|---|---|
| Motzkin | Σ C(n,2k)·(2k)!/((k+1)!·k!) | −4(n+1)·n!/(k!·(k−1)!·(n−2k+2)!) | 1 |
| Involuciones | Σ C(n,2k)·(2k)!/(2ᵏ·k!) | −2(n+1)·2⁻ᵏ·n!/((k−1)!·(n−2k+2)!) | 1 |
| Desarreglos | Σ C(−(k+1), n−k)·(n−k)!/(−1)ⁿ | 0 (la recurrencia vale término a término) | 0 |
| Pell | Σ_{k≥1} 2ᵏ⁻¹·C(n, n+1−2k) | −2ᵏ⁻¹·n!/((n−2k+3)!·(2k−3)!) | 2 |
| Jacobsthal | Σ C(n, 2n−3k−2) | −3(n−k+1)·n!/((2n−3k+2)!·(3k−n−1)!) | 0 |

Además, `evolucionar` encontró y demostró en el acto otra fórmula de Jacobsthal,
`Σ_{k=1}^{n} C(k−1, n−k)·2ⁿ⁻ᵏ`. La biblioteca C declara ahora recurrencias P-recursivas
(`ck_precursive`) para Motzkin, desarreglos, involuciones, factorial, Fibonacci, Lucas, Pell y
Jacobsthal. Toda fórmula evolutiva se intenta demostrar al encontrarla, también en `autonomo`.

## Reglas
- **Cero dependencias de terceros:** solo `std` (`Cargo.lock` contiene un único paquete, el propio).
- Todo el código `unsafe` se concentra en `arch/` (ASM), `ck.rs` (C), `zk.rs` y `sortnet.rs` (Zig).
- `cargo clippy --all-targets` sin avisos y `cargo fmt` antes de cada cambio.
