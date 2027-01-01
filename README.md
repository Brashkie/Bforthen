<p align="center"><img src="media/logo/logo.png" width="220" alt="Bforthen: coral de Collatz"></p>

<h1 align="center">Bforthen</h1>
<p align="center"><b>B ∀ ⇒</b> · <i>For all · Then · Discover</i></p>
<p align="center">Motor autónomo de descubrimiento de fórmulas y algoritmos matemáticos</p>

---

## Qué es

Bforthen no es una calculadora ni un resolvedor. Es un **motor que crea matemática nueva**:
genera millones de fórmulas y algoritmos candidatos, los evalúa a gran velocidad, descarta los
equivalentes, y conserva solo lo que resiste la verificación.

> El objetivo es **crear, no limitar lo que existe**: partir del conocimiento matemático
> disponible y encontrar identidades, fórmulas cerradas, fracciones continuas y algoritmos que
> todavía no están en ninguna biblioteca.

El nombre se lee en lógica: **B · ∀ (para todo) · ⇒ (entonces)**. *Para todo n, entonces…* es la forma de
cualquier teorema, y eso es lo que el motor busca.

## Hallazgos

Todo lo que el motor ha encontrado y demostrado, con las fórmulas en notación matemática:
**[discoveries/catalogo.md](discoveries/catalogo.md)** (teoremas con su demostración, fórmulas para
sucesiones, identidades, fracciones continuas y algoritmos). Se regenera con `bforthen catalogo` y al
final de cada sesión de `bforthen autonomo`.

## Principio central

**La búsqueda propone; la verificación decide.**

Cada resultado se guarda con uno de estos estados, sin excepciones:

| Estado | Significado |
|---|---|
| `DEMOSTRADO` | Hay una prueba: por ejemplo, una identidad polinómica de grado ≤ d comprobada en d+1 puntos, o una prueba en SPARK. |
| `CONJETURA` | Coincide en N valores exactos o en P dígitos de precisión, pero no hay prueba. Se indica N/P. |
| `DESCARTADO` | Hay un contraejemplo. Se guarda también, para no volver a explorarlo. |

## Líneas de investigación

1. **Minería de identidades**: dos fórmulas sintácticamente distintas que siempre valen lo mismo.
2. **Fórmulas cerradas para sucesiones**: dada una sucesión generada por un algoritmo, encontrar su fórmula más simple.
3. **Fórmulas para constantes**: fracciones continuas polinómicas que convergen a π, e, ζ(3), ln 2, φ, Catalan… (estilo Ramanujan Machine).
4. **Algoritmos nuevos**: composición y transformación de algoritmos conocidos (Euclides, cribas, exponenciación rápida, multiplicación de matrices) buscando **mejoras demostrables** de complejidad.

## Lenguajes

Solo lenguajes de sistemas, **sin Python, Java, JS/TS ni otros de alto nivel**, y
**sin ninguna dependencia de terceros**: solo el compilador de cada lenguaje y su biblioteca estándar.
Todo lo demás (enteros grandes, hashing, generadores aleatorios, analizadores…) es código propio.

| Lenguaje | Papel |
|---|---|
| **Rust** | Núcleo: AST, enumeración paralela, deduplicación, demostradores, orquestación |
| **ASM x86-64** | Multiplicación módulo 2⁶¹ − 1 (huellas) y MCD binario (`kernels/asm/`) |
| **Zig** | Kernels calientes: búsqueda de algoritmos de matrices (SIMD, enteros, módulo 2, módulo 3 y simétrica Z₃), evaluador de la búsqueda evolutiva, fracciones continuas en `f64` (de cuatro en cuatro, con AVX2 si la CPU lo tiene) y `f128`, redes de ordenación, producto (Karatsuba y NTT) y división (Knuth) de enteros grandes |
| **C** | Biblioteca de 39 algoritmos clásicos con enteros grandes propios (generadores de sucesiones) |
| **Fortran** | Verificador independiente: fracciones continuas en `real(16)`, algoritmos de matrices (ecuaciones de Brent) y tercera vía de OEIS A198683 en `complex(16)` |
| **Ada/SPARK** | Referencia demostrada formalmente (SPARK) de la aritmética del ASM y de los factores del kernel de matrices; contraste independiente (Ada 2022, sin prueba formal) de los monstruos de OEIS A198683 |

Cada pieza va en el lenguaje que mejor la resuelve, sin copias del mismo código en dos
lenguajes, y cada cambio se mide antes de quedarse (`bforthen medir`, con huella de resultados).
Detalle, mediciones y lo que se probó y se descartó en [docs/LENGUAJES.md](docs/LENGUAJES.md).

## Documentación

| Documento | Contenido |
|---|---|
| [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md) | Motores, flujo de datos y estructura de carpetas |
| [docs/NUCLEO.md](docs/NUCLEO.md) | Núcleo Rust: uso, módulos, garantías y resultados |
| [docs/LENGUAJES.md](docs/LENGUAJES.md) | Responsabilidad de cada lenguaje y cómo se integran |
| [docs/VERIFICACION.md](docs/VERIFICACION.md) | Qué significa "demostrado" y "conjetura" en Bforthen |
| [docs/INVESTIGACION.md](docs/INVESTIGACION.md) | Líneas de investigación, métodos y trabajos de referencia |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Fases 0.1 → 1.1 |
| [docs/OEIS-A198683.md](docs/OEIS-A198683.md) | Borrador de la propuesta a OEIS de a(13), a(14) y a(15), con sus horquillas demostradas |

## Estructura del proyecto

```
Bforthen/
├── core/            Rust + ASM: núcleo del motor
├── kernels/
│   ├── asm/         ASM x86-64: kernels en ensamblador propio (bf_x86_64.S)
│   ├── zig/         Zig: matrices (flips.zig), evaluador evolutivo (gpeval.zig), f128 (zk.zig), fracciones de cuatro en cuatro (cf4.zig, y zk_v3.zig para AVX2), enteros grandes (bignum.zig, ntt.zig)
│   └── c/           C: biblioteca de algoritmos clásicos
├── verify/
│   ├── fortran/     Fortran: verificador independiente (real(16), ecuaciones de Brent, A198683)
│   ├── ada/         Ada 2022: contraste independiente de los monstruos de A198683
│   └── spark/       Ada/SPARK: referencias con prueba formal
├── discoveries/     Hallazgos del motor (registros que solo crecen y catalogo.md)
├── docs/            Documentación técnica
├── media/           Imágenes (logo, banners, diagramas)
├── CHANGELOG.md
├── LICENSE          GPL-3.0-or-later
└── README.md
```

## Estado

- **Fase 0.1 ✅:** núcleo Rust con evaluador exacto y forma canónica, comprobado con 29 millones
  de expresiones aleatorias sin una sola discrepancia.
- **Fase 0.2 ✅:** huellas semánticas módulo 2⁶¹−1 con multiplicación en ASM x86-64. Reconocen
  identidades como `Σk³ = (n(n+1)/2)²` o la de Cassini; comprobadas con 10⁸ multiplicaciones y
  24 millones de puntos sin discrepancias.

- **Fase 0.3 ✅:** enumerador paralelo. Genera todas las fórmulas hasta tamaño 9
  (17,3 millones de candidatas) y las reduce a 6,7 millones de funciones distintas, a unos
  2 millones de candidatas por segundo.

- **Fase 0.4 ✅:** minería de identidades. El motor encuentra, filtra y **demuestra** identidades
  por sí solo: 1 660 demostradas en tamaño ≤ 8, entre ellas Nicómaco (`Σk³ = (Σk)²`), los números
  tetraédricos y `1 + Σfib(k) = fib(n+2)`. Registro en `discoveries/identidades.log`.

- **Fase 0.5 ✅:** biblioteca C de 39 algoritmos clásicos (DP, cribas, Euclides, Pascal…). El motor
  encuentra la fórmula cerrada más pequeña de 24 de ellos y **demuestra** 14. Por ejemplo, las
  cadenas binarias sin `11` son `fib(n+2)` y las aristas del hipercubo, `n·2ⁿ/2`.
  Registro en `discoveries/sucesiones.log`.

- **Fase 0.6 ✅:** fracciones continuas para constantes. Kernels en Zig (`f64`/`f128`) y
  verificador independiente en Fortran (`real(16)`). En 1,9 s, la búsqueda redescubre las
  fracciones de Euler (e), Brouncker (π) y Apéry (ζ(3) y ζ(2)), junto con otras 33 identidades,
  confirmadas con 24–31 cifras. Registro en `discoveries/fracciones.log`.
  **Más rápida (2026-12-29):** el kernel evalúa cuatro fracciones a la vez (`kernels/zig/cf4.zig`), en
  SSE2 o, si la CPU lo admite, en AVX2 (compilado aparte para x86-64-v3 y elegido en marcha). Mismo
  resultado bit a bit: de 33,5 a 13,5 µs por fracción sin AVX2 y a 9,9 µs con AVX2 (3,4 veces), y la
  búsqueda `bforthen fracciones 7` pasa de 2,14 s a 0,65 s con la misma salida.
  **Más amplia (2027-01-01):** constante de Catalan G (Zig: fórmula de Ramanujan; Fortran: serie
  alternada acelerada, otra vía) y dos familias nuevas, cuadrática-cuártica y cúbica-séxtica:
  1 065 148 fracciones en 2,2 s (`bforthen fracciones 7`). Salen 13 identidades más (56 en total,
  todas confirmadas con 24–32 cifras por Zig f128 y Fortran real(16)), entre ellas 3 para G. **No
  son nuevas:** las tres de G son de la familia publicada de Naccache y Yifrach-Stav
  ([arXiv:2210.15669](https://arxiv.org/abs/2210.15669)) y la de 8/π² (a(n) = 3n² + 3n + 1,
  b(n) = −2n⁴ + n³) es una conjetura de la Ramanujan Machine demostrada en
  [arXiv:2602.03027](https://arxiv.org/abs/2602.03027). El motor las reconoce ahora solo (catálogo
  de conocidas con familias de parámetros). Las otras 9 (para π, ζ(2) y ln 2) quedan «por revisar
  contra la literatura» en `discoveries/fracciones.log`.
  **Más constantes y grado mayor (2027-01-01):** ln 3 y ζ(5) (otra vez, Zig y Fortran por caminos
  distintos) y una familia simétrica de grado 5 y 10 pensada para ζ(5), generada al vuelo: 4,5
  millones de fracciones en 12,5 s. La única de ζ(5) es la fracción de Euler de la serie
  Σ 1/k⁵ (a(n) = n⁵ + (n+1)⁵, b(n) = −n¹⁰), conocida. El motor detecta ahora también las fracciones
  equivalentes a otra más sencilla (multiplicadas por c(n) = n + r): 4 de las 13 «nuevas» de la
  pasada anterior lo eran. Revisadas contra la literatura: 9 de 20 son conocidas o equivalentes;
  quedan 5 sin localizar (3 para ζ(2) y 2 para ln 2, con b(n) = −k·n³(n + c)) y 6 lineales para
  ln 3, probablemente de la familia clásica de Euler y Gauss para logaritmos.

- **Fase 0.7 ✅:** prueba formal en Ada/SPARK. `gnatprove` demuestra, para toda entrada, que la
  multiplicación módulo 2⁶¹ − 1 es correcta y, desde 2026-12, también las operaciones de factores
  del kernel de matrices (comparar, sumar, carriles SIMD, módulo 2 y la traspuesta de la búsqueda
  simétrica): 169/169 comprobaciones, sin justificaciones. Los kernels ASM y Zig, comparados con
  esa referencia en millones de casos, dan 0 discrepancias.

- **Matrices: en pausa (2026-12-22).** Bforthen iguala el mejor conocido en muchas formas y se queda a
  un producto en seis, pero no ha batido ningún récord. La última idea, buscar módulo 3 para alcanzar
  coeficientes como ½, bajó 2×5·5×5 a 40, aunque esos esquemas no se levantan a algoritmos reales.
  El motor sigue entero y funcionando (`matrices`, `simetrica`, `restringir`, modo autónomo). Se
  retomará con una idea nueva que se pueda medir en minutos, como coeficientes ±2 o formas poco
  estudiadas. Mientras tanto, el esfuerzo va a OEIS A198683, donde cada término es nuevo.

- **Fase 0.8 ✅:** descubrimiento de algoritmos. Partiendo del método escolar, el motor redescubre
  la multiplicación de matrices 2×2 con 7 productos (Strassen) y la de 3×3 con 23 (Laderman, el
  mejor resultado conocido), y las redes de ordenación de tamaño óptimo hasta n = 9. Todo queda
  **demostrado** (ecuaciones de Brent, principio 0-1). Registro en `discoveries/algoritmos.log`.
  Después, con búsqueda módulo 2 y levantamiento a los enteros, alcanzó **los mejores
  algoritmos conocidos** para 2×4·4×4 (26 productos), 3×3·3×4 (29), 3×4·4×4 (38) y 3×3·3×5 (36); en 4×4·4×4, 49
  (Strassen por Strassen; el mejor conocido es 48, ver abajo), y las redes óptimas para 11 y 12 entradas.
  - **Simetría cíclica (Z₃)**: para matrices cuadradas de 3 y 5, el motor busca solo algoritmos invariantes
    bajo la rotación A⊗B⊗C ↦ B⊗C⊗A (grafo de flips de Moosbauer y Poole, 2025). Cada término forma
    una órbita de tres, y un flip mueve las tres a la vez; se empieza desde una partición de la
    diagonal. Con ella, **5×5·5×5 bajó de 105 a 93 productos en 87 s** (el mejor conocido;
    coeficientes ±1, Brent 15 625/15 625 y Fortran), después de que 24 h de búsqueda sin simetría
    se quedaran en 105. `bforthen simetrica 5 300`.
  - **Restricción de récords mayores** (Kauers y Wood): quitar filas o columnas de un récord de
    una forma mayor (el 93 de 5×5·5×5, o el 76 de 4×5·5×5) da el punto de partida de las
    rectangulares. Con él, 4×5·5×5 bajó de 84 a 78 y 4×4·4×5 de 63 a **62** en pocos minutos; después,
    en la primera sesión autónoma que ya partía de la restricción, 4×5·5×5 llegó a **76**, el mejor
    conocido (374 s, coeficientes ±1, Brent 10 000/10 000 y Fortran). Restringir ese 76 a 4×4·4×5
    da 65 y la búsqueda vuelve a 62.
    Medido en 4×5·5×5 con las mismas semillas y 60 s: desde la restricción, 79; desde el algoritmo
    compuesto (Kronecker o bloques), 84, igual que en las 24 h. Partir de varias restricciones a
    la vez no mejoró nada y se descartó. `bforthen restringir 4 5 5 120`.
  - **Levantamiento**: primero signos ±1; si no bastan, **Hensel completo** (de módulo 2 a
    módulo 2⁴⁰ y reconstrucción racional), que da coeficientes como 2, −4 o ⅓. Así salieron el
    38 de 3×4·4×4 (entero, con 2 y 3) y el 36 de 3×3·3×5 (al principio, racional).
  - **Simplificación**: un récord con coeficientes racionales se vuelve a levantar buscando
    coeficientes más simples (o enteros). El 36 de 3×3·3×5 pasó de fracciones como 159/41 a
    {−4…5, ±⅓, ±4/3} en 30 s y, en la sesión 6, a un algoritmo **entero** con coeficientes
    {±1…±5} (altura 6501 → 1620): ya no hace falta dividir.
  - **Doble comprobación**: cada algoritmo de matrices cumple las ecuaciones de Brent en Rust y,
    aparte, en Fortran (los racionales, escalados a enteros).

  | Matrices | 2×4·4×4 | 3×3·3×4 | 4×4·4×4 | 3×4·4×4 | 3×3·3×5 | 4×4·4×5 | 4×5·5×5 | 5×5·5×5 |
  |---|---|---|---|---|---|---|---|---|
  | Método escolar | 32 | 36 | 64 | 48 | 45 | 80 | 100 | 125 |
  | **Bforthen** | **26** | **29** | 49 | **38** | **36** | 62 | **76** | **93** |
  | Mejor conocido | 26 | 29 | 48 | 38 | 36 | 61 | 76 | 93 |

  La fila «mejor conocido» está contrastada (2026-12-08) con el catálogo público de Sedoglavic
  (fmm.univ-lille.fr). Corrección: 4×4·4×4 es **48** desde 2025 (AlphaEvolve, con complejos;
  Dumas, Pernet y Sedoglavic, sin complejos), no 49 como decía esta tabla. Las demás cifras
  coinciden. Ninguno de estos algoritmos de Bforthen es nuevo: todos igualan o se quedan por
  encima de un récord ya publicado.

  - **Formas rectangulares nuevas** (2026-12-08): cinco formas que Bforthen no había buscado
    nunca, ahora en la rotación del modo autónomo, porque es donde un récord nuevo es más
    probable. Primeros resultados, 2 × 120 s por forma:

    | Matrices | 2×3·3×5 | 2×4·4×5 | 2×5·5×5 | 3×4·4×5 | 3×5·5×5 |
    |---|---|---|---|---|---|
    | Método escolar | 30 | 40 | 50 | 60 | 75 |
    | **Bforthen** | **25** | 33 | 41 | 48 | 59 |
    | Mejor conocido | 25 | 32 | 40 | 47 | 58 |

  - **Punto de partida**: el que tiene menos productos no es el mejor. Con 2 semillas y 120 s,
    la restricción de un récord mayor gana en 2×4·4×5 (33 frente a 34), 3×4·4×5 (48 frente a 50)
    y 3×5·5×5 (59 frente a 61 y 63), aunque empieza con más productos (38, 51 y 67 frente a 34,
    50 y 64); el algoritmo compuesto gana en 2×5·5×5 (41 frente a 42). Con 600 s, en la ejecución
    autónoma, la restricción iguala o gana en todas: 3×4·4×5 48 frente a 50, 3×5·5×5 59 frente a
    63, 4×4·4×5 62 frente a 63 y 2×5·5×5 41 frente a 42. Por eso el modo autónomo parte de la
    restricción en 2 de cada 3 visitas a la forma y del compuesto en la tercera.
  - **Búsqueda módulo 3 y levantamiento 3-ádico** (2026-12-20). Módulo 2 no existe ½, y algunos
    récords racionales lo usan (por ejemplo, el 48 de 4×4·4×4 sin complejos). Módulo 3, ½ ≡ −1 es un
    coeficiente más. Dos piezas nuevas:
    - paseo de flips módulo 3 (`zk_flip_walk_gf3`, el mismo kernel con otro cuerpo);
    - levantamiento de Hensel 3-ádico (`lift3.rs`): de módulo 3 a 3^38, con un sistema lineal sobre
      GF(3) en cada paso y reconstrucción de fracciones.

    Resultado, honesto: partiendo de los récords, en 30 s por forma, **2×5·5×5 baja a 40 módulo 3**
    (el mejor conocido; módulo 2 nunca pasó de 41). Pero ninguno de 70 esquemas distintos de 40 se
    levanta con la elección de variables libres probada: todos pasan a módulo 9 y fallan al pasar a
    módulo 27. (Corrección del 2026-12-22: aquí ponía que fallaban en módulo 9 sin depender de las
    libres, y no es así. El fallo en módulo 27 sí depende de ellas, así que no está demostrado que
    no haya algoritmo racional detrás.) Buscando la elección de las libres (240 esquemas, 3 s cada uno) ninguno
    pasa a 27: fallan unas 440 condiciones con solo 141 libres. Indicio fuerte de que no hay
    algoritmo racional detrás. Las otras cinco formas no bajaron módulo 3 en
    30 s. El levantamiento sí funciona: reconstruye Strassen, Laderman y el 41 de 2×5·5×5 desde
    módulo 3.
  - **Variantes de un récord** (`bforthen variantes 5 5 5`): un paseo aleatorio de flips sobre los
    enteros, en Zig (`zk_flip_wander`), da otros algoritmos con los mismos productos. Por ejemplo,
    8 variantes del 93 de 5×5·5×5 en 2,3 s, cuando 6 búsquedas simétricas de 200 s se quedaron
    en 96 y 99. Se guardan en `discoveries/variantes.log` y la restricción las usa: 4×4·4×5 ya
    parte de 64 en lugar de 65 y 3×5·5×5, de 65 en lugar de 67. Medido: el resultado final no
    cambia (60 s, 4 partidas distintas frente a 4 semillas: los mismos 62, 48 y 59), así que se
    descartó rotar entre partidas. El atasco no viene del punto de partida.
  - **Transiciones «plus» en la búsqueda general** (subir un producto para salir de la meseta,
    como en la búsqueda simétrica): probadas y descartadas. Mismos resultados en 2×4·4×5,
    3×4·4×5, 3×5·5×5 y 4×4·4×5 con 3 configuraciones, a 60 s y a 600 s.
  - **Hopcroft y Kerr para 2×n·n×n** (análisis, 2026-12-08): el 40 de 2×5·5×5 sale de una
    construcción de 1971 con (3n² + n)/2 productos: 2 por cada índice y 3 por cada pareja de
    índices. Cada índice tiene un «tipo» (dos rectas del plano) y una pareja se resuelve por
    separado solo si sus tipos comparten exactamente una recta. Con coeficientes enteros solo hay
    3 rectas que sirvan, así que la versión por parejas sueltas llega hasta n = 3 (2×3·3×3 = 15,
    que Bforthen ya tenía); para n = 5 hace falta 1/(t_k − t_j) o cancelaciones entre parejas
    distintas, que es lo que hace el algoritmo publicado. 2×5·5×5 se queda en 41 con algoritmos
    propios; no se importa el del catálogo.

  **Terreno nuevo: OEIS A198683** (2026-12-09, `bforthen torres 13`): cuántos valores distintos
  da i^i^…^i con n letras i según dónde se pongan los paréntesis. Se conocían 12 términos (a(12) =
  2926, confirmado en noviembre de 2026, tras años de duda entre 2919 y 2926). Bforthen calcula
  con **aritmética de bolas propia** (`bola.rs`: reales y complejos de precisión arbitraria con
  cota de error demostrada) y guarda cada valor por su exponente E (valor = exp(iπ/2·E)), de modo
  que los números con módulo e^(10³⁴) no desbordan:

  | n | 1–10 | 11 | 12 | **13** | **14** | **15** | **16** | **17** | **18** |
  |---|---|---|---|---|---|---|---|---|---|
  | OEIS | 1 … 462 | 1152 | 2926 | desconocido | desconocido | desconocido | desconocido | desconocido | desconocido |
  | Prototipo con f64 | iguales | 1151 ✗ | 2914 ✗ | — | — | — | — | — | — |
  | **Bforthen** | iguales | 1152 | 2926 | **7541** | **19619** | **51491** | **136447** | **364041** | **977801** |
  | Horquilla demostrada | — | — | — | 7540 – 7541 | 19607 – 19619 | 51431 – 51491 | 136008 – 136447 | 362045 – 364041 | 969949 – 977801 |

  - **a(18) = 977801 (2026-12-28, `bforthen torres 18 256 guardar=…`, 2 h 35 min, 2,7 GB):** con las
    subtorres rehechas, **las pasadas de 256 y 512 bits dan lo mismo**, 977 801 clases de 1 702 461
    candidatos (antes 977 852, 977 847 y 977 841 según la precisión). Horquilla demostrada:
    **969 949 ≤ a(18) ≤ 977 801**. En las dos pasadas se rehicieron 506 subtorres con más bits.
    Ada confirma 443 fusiones de monstruos por sustitución y no llega a confirmar 35 (y 7 en n = 17,
    1 en n = 16), todas de la familia (i^A)^W = (i^W)^A con rama 0, que pide más de 1024 bits; no
    contradice ninguna. Pruebas en Ada en n = 18: 1000 fusiones iguales, 996 vecinas distintas (4 sin
    evaluar), 0 contradicciones. Sin contraste independiente todavía.

  - **Subtorres rehechas con los bits que pidan (2026-12-28): a(16) = 136447 y a(17) = 364041.** Si
    z^w sale «libre» porque un operando es tan grande que la fase no se decide con los bits de la
    pasada (p. ej. ln E ≈ 2^1735: con 512 o 1024 bits el error es mayor que el número), se rehace
    toda su subtorre desde la letra i con los bits que pide (log₂ del tamaño + 128, hasta 16384) y se
    queda lo que salga; las bolas siguen siendo rigurosas. En n = 17 se deciden así 126 candidatos y
    las dos pasadas, 256 y 512 bits, **vuelven a coincidir**. Baja a(16), que no había cambiado en
    ninguna pasada: el par nuevo es (i^i)^W = (i^W)^i con ln E_W ≈ 2^1735; con 2048, 4096 y 8192
    bits i^W sale siempre «casi 1», así que W es diminuto, la rama es 0 y la igualdad es exacta.
    Ni la pasada de 1024 bits ni Ada (que sube hasta 1024) llegaban. El contraste independiente, con
    el mismo arreglo, da también 136447. Con esta versión a(18) = 977801 (ver arriba). Las cotas
    inferiores de la tabla son las mejores demostradas en cualquier pasada.
  - **Pasada de 1024 bits (2026-12-28, `bforthen torres 18 512 guardar=…`, 1 h 54 min): a(17) también
    baja, de 364 049 a 364 048, y a(18) a 977 841.** Horquillas: **362 045 ≤ a(17) ≤ 364 048** y
    **969 949 ≤ a(18) ≤ 977 841**; las cotas inferiores de n = 14..16 también suben (19 607, 51 431,
    136 008). Todas las fusiones nuevas son de la misma familia: (i^i)^W = (i^W)^i, (i^(i^i))^W =
    (i^W)^(i^i) y ((i^i)^i)^W = ((i^i)^W)^i, que se cumplen exactamente cuando la rama del logaritmo de
    la base es 0. Con más bits Rust decide esa rama en más casos. Ada no confirma estas (1 en n = 17 y
    6 en n = 18; trabaja hasta 1024 bits) pero tampoco las contradice; sus pruebas por muestreo siguen
    sin contradicciones. **Conclusión: a(17) y a(18) aún no son estables con la precisión**; el
    siguiente paso es decidir esas ramas con los bits que pidan, en vez de subir la precisión de todo.
  - **a(18) (2026-12-28, `bforthen torres 18 256 guardar=…`): horquilla demostrada 969 848 – 977 847.**
    1 702 479 candidatos; 977 852 clases a 256 bits y 977 847 a 512 bits, así que el valor aún no es
    estable con la precisión y queda como horquilla, no como conjetura. Las dos cuentas son cotas
    superiores (solo se funde lo demostrado) y vale la menor. Las 5 clases de diferencia son pares
    (i^i)^W = (i^W)^i, que solo son iguales si la rama del logaritmo de i^W es 0: a 256 bits esa rama
    no se decide y a 512 sí. **Ada los confirma**: a 256 bits marca justo esos 5 pares como «iguales
    solo para Ada» y a 512 desaparecen. Queda 1 par de la misma familia que Rust funde y Ada no puede
    confirmar con sus reglas; no lo contradice. Pruebas en Ada: 1000 fusiones iguales, 996 vecinas distintas (4 sin
    evaluar), 0 contradicciones. Sin contraste independiente (se hará otro día). Hizo falta guardar el
    avance para sobrevivir a los apagones (el adaptador de corriente, ya cambiado), una barra con pausa,
    y dos arreglos de velocidad: el último normal de n = 18 pasó de más de 4 h a menos de 1 min y cada
    monstruo opaco de 1,7 s a 0 ms.
  - **a(17) = 364049 y nueva corrección (2026-12-19, `bforthen torres 17`):** 635 338 candidatos y
    271 289 igualdades demostradas, en 40 minutos con contraste (4 GB). Al llegar a n = 17 el
    contraste en Ada y la comparación entre precisiones destaparon más repetidos: a(14), a(15) y
    a(16) bajan de 19620, 51500 y 136497 a los valores de la tabla. Las horquillas anteriores siguen
    siendo ciertas. Qué cambió:
    - **Enteros de rama simbólicos:** si el entero k del logaritmo no se puede calcular, entra en la
      forma exacta como un símbolo que solo depende de Re E. Así se demuestra, para todo B,
      ((i^i)^B)^i = ((i^B)^i)^i.
    - **Precisión a medida:** un exponente mayor que 2^256 se reevalúa con los bits que pide. Antes
      alguno se tomaba por astronómico.
    - **Ceros exactos:** si la forma demuestra que E es real, Im E es 0 sin error.
    - **Prueba por sustitución en Ada:** las fusiones que Ada no puede evaluar las comprueba poniendo
      números al azar en la parte desconocida (109 en n = 17).
    - **Enteros de rama y trascendencia** (2026-12-19): si dos monstruos difieren en
      d + c·K·e^(−πb/2), con K ≠ 0 entero de rama y b ≠ 0, son distintos, porque e^(−π/2) = i^i es
      trascendente (Gelfond–Schneider). Separa 228 pares en n = 17 y sube las cotas. Quedan 2, 31
      pares que los números no distinguen en n = 16 y 17, y ninguno en n = 15.
    - Solo 2 normales de n = 17 no se pueden separar. Uno es un real de tamaño e^(10^16): decidir si
      coincide con otro pediría ~10^16 bits.
  - **Corrección del 2026-12-18:** aquí figuraron a(14) = 19621, a(15) = 51512 (luego 51505) y
    a(16) = 136581 (luego 136530). Eran demasiado altos: contaban repetidos. Las horquillas de
    entonces siguen siendo ciertas. Qué cambió en `torres.rs`:
    - **Valores «mini»:** parte de los «astronómicos» tenían el exponente diminuto, no enorme:
      valen 1 + e^(−10³⁴).
    - **Igualdades entre monstruos:** las que revisé son (y^W)^a = (y^a)^W, que vale cuando
      y^W es casi 1. Los monstruos llevan ahora forma exacta y, si no la tienen, un símbolo propio.
    - **Detector de sospechosas:** avisa de cada par de monstruos que los números no distinguen y
      que no está demostrado igual. Quedan 0 en n = 14, 1 en n = 15 y 4 en n = 16. Analizados a
      mano: cuatro de los cinco son distintos (E₁ − E₂ = 4k·e^(−π/2), con k ≠ 0) y uno de n = 16
      sigue indeciso.
    - **Miles de pruebas por término** (2026-12-22): en cada cálculo, 1000 fusiones, 1000 vecinos y
      hasta 1000 casi-iguales por nivel, sorteados, se vuelven a evaluar en Ada. De n = 12 a 15 no
      hay ningún conflicto. Para que otros lo comprueben, `bforthen torres 17 256 exportar=clases.txt`
      escribe cada clase con su torre (instrucciones en [docs/OEIS-A198683.md](docs/OEIS-A198683.md)).
    - **Contraste independiente en Ada** (`verify/ada/`): evalúa las torres desde cero, con otra
      aritmética (coma flotante de 1024 bits) y otras reglas (huella numérica en vez de forma
      exacta). Da la **misma partición** de los monstruos, clase a clase: 30 clases en n = 14,
      135 en n = 15, 577 en n = 16 y 2344 en n = 17. Por sí solo reproduce OEIS hasta n = 9.
    - **Cota inferior mejor:** a(n) es al menos el tamaño de cualquier conjunto de valores
      demostrados distintos dos a dos. Antes se restaba todo valor con alguna duda.

    Los detalles por término de más abajo son los de cada fecha.
  - **Igualdades demostradas** (`formas.rs`): cada exponente se escribe de forma exacta como
    c₀ + Σ cⱼ·X(Fⱼ), con X(F) = exp(iπ/2·F) y coeficientes enteros gaussianos. Dos valores son
    iguales si sus formas difieren en un múltiplo de 4. Así se demuestran **todas** las fusiones
    hasta n = 13 (5683 en n = 13, ninguna solo numérica).
  - **Casi-igualdades**: en n = 13 hay 5 pares que ni 256 ni 512 bits separan, por ejemplo
    X(i·X(i·X(−i·X(−i)))) ≈ 1 − 10⁻¹²⁹⁹. Al reevaluarlos desde la forma exacta con más bits (hasta
    16384) resultan distintos. Por eso el 7537 que dio la primera versión estaba mal: repetir con el
    doble de bits **no basta** para dar dos valores por iguales.
  - a(12) = 2926 sin supuestos: el único valor astronómico (módulo e^(±e^(10³⁴))) se demuestra
    distinto de todos los demás.
  - **a(13) = 7541** con un solo supuesto: un valor (el astronómico de n = 12 elevado a i) tiene
    el módulo acotado pero una fase que depende de un número de ~10³⁵ cifras, imposible de
    calcular. Las bolas lo separan de los valores fuera de su franja de módulo, y se supone
    distinto de los 7032 que quedan dentro. Si coincidiera con alguno, sería 7540.
  - **Contraste independiente** (`bforthen torres 13 256 contrastar`): agrupa primero por forma
    exacta (7536 claves de valores normales + 5 astronómicos) y evalúa cada clase desde su forma
    con 1024 bits, en lugar de con las bolas incrementales. Da también **7541** en n = 13 (y los
    mismos valores en n = 2..12); 406 pares vecinos se separan subiendo bits y ninguno queda sin
    separar. El contraste encontró además que en n = 13 hay exponentes de 10⁶⁰, que no cabían en
    i128: las formas usan ahora los enteros grandes propios.
  - **a(14) = 19619** (19621 hasta la corrección; 2026-12-12, `bforthen torres 14`): 19588 clases de valores normales, todas
    las fusiones demostradas por forma exacta, más 33 monstruos (19 astronómicos, 8 opacos,
    3 dobles, 2 «casi 1» y 1 «casi normal»: valores a distancia 10^(−10^(10^34)) de uno conocido).
    Todos tienen alguna comparación indecidible, porque su fase depende de números de miles de
    cifras o más. Cada uno puede coincidir, como mucho, con una clase, así que la **horquilla
    19588 ≤ a(14) ≤ 19621 está demostrada**; 19621 si no hay coincidencias accidentales. El
    contraste independiente da también 19621 (514 vecinas separadas subiendo bits, ninguna sin
    separar).
  - Para llegar a n = 14 hubo que tratar bases «normales» con |E| > 2¹¹⁰⁰ (Re E mod 4 incalculable:
    el resultado es un opaco con la franja desplazada), los cortes de rama exactos (Re Λ = 2, con
    la forma) y blindar `bola.rs` contra reducciones de argumentos astronómicos, que pedían
    cientos de GB.
  - **a(15) = 51491** (51512 hasta la corrección; 2026-12-12, `bforthen torres 15`): 51351 clases de valores normales, todas
    las fusiones demostradas por forma exacta, más 161 monstruos (74 astronómicos, 43 opacos,
    10 «casi 1», 5 «casi normal», 9 dobles y 20 **libres**). Horquilla demostrada **51351 ≤ a(15)
    ≤ 51512**. El contraste independiente da también 51512 (4780 vecinas separadas, ninguna sin
    separar). Dos novedades:
    - **Casi-igualdades de 10^(−150000)**: 8 pares que ni 16384 bits separan, por ejemplo
      i·X(X(X(X(−i − X(X(i)))))) = i − (π/2)·δ con δ ≈ e^(−349000). Separarlos a lo bruto pediría
      unos 500 000 bits. En su lugar, cada forma se **parte en E₀ + δ**: los términos X(F) con
      |X(F)| < 2^(−16384) son la perturbación δ = exp(L), con L calculable con 1024 bits, y
      X(F₀ + δ) = X(F₀)·(1 + iπ/2·δ + …) la propaga hacia fuera. Si E₀ tiene la misma forma
      exacta, los valores difieren justo en δ₁ − δ₂, y basta con que los L se separen. Los 8 quedan
      demostrados distintos.
    - **Valores libres**: 20 candidatos caen fuera del método (por ejemplo, i elevado a un
      astronómico de fase desconocida, que puede ser doblemente pequeño, doblemente grande o
      cualquier cosa). No se afirma nada de ellos: cuentan como indecisos y la horquilla sigue
      siendo rigurosa.
  - **a(16) = 136448** (136581 hasta la corrección; 2026-12-13, `bforthen torres 16`): 238 619 candidatos, 102 038 igualdades
    demostradas por forma exacta, 4221 casi-igualdades separadas y 737 monstruos (282
    astronómicos, 213 opacos, 146 libres, 38 dobles, 32 «casi 1» y 26 «casi normal»). Además,
    2 valores normales con |E| > 10³⁰⁸ que ni 16384 bits separan de otro. **Nunca se fusiona
    sin demostración**, y en los dos pares la diferencia resulta ser un número real (formas
    conjugadas), así que todo depende de Re(E₁ − E₂) mod 4:
    - Con |E| ≈ 2^504 581, una evaluación dirigida a 2^19 = 524 288 bits los **separa** (2026-12-14).
    - Con |E| ≈ 2^402 000 000 harían falta 400 millones de bits: queda indeciso y cuenta como
      distinto.

    Horquilla demostrada **135843 ≤ a(16) ≤ 136581**, igual con 256 y con 512 bits. El contraste
    independiente da también **136581** (135 844 claves = las 135 843 clases más el indeciso;
    3254 vecinas separadas subiendo bits; el único par sin separar es ese mismo).
  - **Tercera vía en Fortran** (`complex(16)`, sin bolas ni formas): coincide con OEIS hasta
    n = 11 con 0 dudosos. En n = 12 hay pares que coinciden en más de 31 cifras, así que real(16)
    ya no basta.
  - Tiempo con 256 bits: 10,6 s hasta n = 13, 8 s hasta n = 14, 27 s hasta n = 15 y 4,7 minutos
    hasta n = 16. `torres 16 256 contrastar` completo: 11 minutos. Seis optimizaciones medidas:
    - Las dos precisiones y el contraste corren en paralelo: n = 15 con contraste baja de unos 140 s a
      80 s, y a 61 s con las mejoras de precisión.
      Desde n = 18 (o con `secuencial`) van una tras otra para ahorrar memoria: en n = 16 el pico baja
      de 1319 MB a 581 MB, a cambio de tardar 2,2 veces más (593 s).
      Con `guardar=carpeta`, cada pasada guarda su avance cada 10 minutos (`BF_GUARDAR_CADA`, en
      segundos) y al acabar cada nivel, y al relanzar retoma desde ahí con el mismo resultado: probado
      matando el proceso tres veces en n = 15, y con cortes tras cada candidato hasta n = 10. En n = 15
      no cuesta tiempo (66 s frente a 68 s); el pico sube 37 MB y el estado ocupa 28 MB.
      Con `guardar=`, la ventana muestra una **barra de avance** (pasada, nivel, fase, porcentaje,
      tiempo en la fase y lo que queda, aproximado) y la escribe en `avance.txt` de esa carpeta cada
      10 s. **Ctrl+C o cerrar la ventana pausa**: guarda el avance y sale (en 16–109 ms en las pruebas);
      un segundo Ctrl+C corta sin guardar. Si la pausa cae mientras se generan los candidatos de un
      nivel, esa generación se repite al seguir.
      El estado se escribe por partes (n = 16: pico de 539 MB → 415 MB) y en orden fijo.
      Un valor de bola muy ancha se afina una vez desde su forma antes de compararlo con los
      anteriores: en n = 18, el último normal pasó de más de 4 horas a menos de un minuto.
      Los monstruos opacos (solo se sabe Im E ∈ [lo, hi]) cuentan sin compararlos los normales que
      caen claramente dentro: en n = 18, de 1,7 s a 0 ms por opaco, con el mismo resultado.
    - **Perfil y optimización de n = 17** (2026-12-23): los monstruos se comparan solo con los
      normales de su franja de Im E (834 s → 265 s), y la evaluación lejana reutiliza la caché
      compartida (2249 s → 1139 s). El bucle del producto escolar está ahora en ASM (`mulx`, `adcx`,
      `adox`): 1,10–1,25× en el producto y 1,08–1,12× en exp y sen/cos a alta precisión. En n = 15 no
      se nota.
      Medido con el equipo libre: `torres 17 256 contrastar` pasa de 42 minutos a **19 minutos**
      (2503 s → 1151 s), con 4,2 GB de pico y los mismos resultados.
    - La caché compartida de evaluaciones de formas lo hizo 2,4 veces más rápido en n = 14 (262 s
      → 108 s con contraste).
    - El producto y la división de enteros grandes en **Zig** (Karatsuba y Knuth) lo hicieron
      2,0 veces más rápido otra vez (110 s → 55 s), con la misma memoria y los mismos resultados.
    - Las clases con |Im E| fuera del rango de f64 rompían la ventana de vecinas (∞ − ∞ no es
      mayor que nada), así que cada una se comparaba con todas: 3,3 millones de pares y 56 056
      escaladas en n = 15. Ahora van aparte. El contraste de n = 15 bajó de 608 s a **101 s
      (6,0×)** con los mismos resultados, y el de n = 16, que no terminaba en 3 horas, tarda 4
      minutos.
    - **Bolas a gran precisión** (`bola.rs`):
      - π y ln 2 por ***binary splitting***: la serie se suma de forma exacta como un único
        cociente de enteros, combinando mitades con el producto de Karatsuba de Zig. π a
        131 072 bits pasa de 5,1 s a **0,23 s (22×)**; a 524 288 bits, 3,2 s.
      - `exp` y `sen/cos` usan una reducción s ≈ √wp por encima de 4096 bits (Brent).
      - La división ya no duplica el dividendo.
      - Las constantes se guardan con margen proporcional.

      Resultado: `torres 15 256 contrastar` baja de 178 s a **139 s (1,29×)** con los mismos
      resultados, y `torres 16 256 contrastar` de 1038 s a 942 s.
    - **Producto por NTT en Zig** (`ntt.zig`, módulo 2⁶⁴ − 2³² + 1) para números de más de 160 000
      bits (80 000 en los cuadrados). A 524 288 bits multiplica **1,9×** más rápido que Karatsuba.
      Además, los términos de las series de `exp` y `sen/cos` llevan solo los bits que influyen,
      y π y ln 2 redondean antes de la división final. `torres 16 256 contrastar`, viejo y nuevo
      a la vez: 893 s → **670 s (1,33×)**, mismos resultados.

  **Familia a^a^…^a** (2026-12-12, `bforthen potencias 3 18`): la misma pregunta con base entera
  en lugar de i. Con base real positiva vale (xʸ)ᶻ = x^(yz), así que la igualdad se decide **sin
  números**: cada valor tiene una forma canónica en base a (los acarreos son a·a^S = a^(S+1)), y la
  igualdad de formas es una demostración. Reproduce **todos** los términos conocidos de las ocho
  sucesiones de OEIS de la familia (A002845, A003018, A003019, A145545, A145546, A145547, A145548,
  A145549; bases 2 a 9), sin una sola discrepancia: n ≤ 16 en las ocho en menos de 1 s, y base 3
  hasta a(21) = 23 327 249 en 72 s. **No da ningún término nuevo**: el primer desconocido más
  barato (base 3, a(24)) son 4,4·10⁸ clases, unos 62 GB (medido: 157–182 bytes por forma); los
  demás van de 95 GB a 3,5 TB. Aquí el límite es la memoria, no la precisión, así que no es el
  terreno de Bforthen.
  - **Posibles récords**: si un algoritmo demostrado baja del mejor conocido, se anota en
    `discoveries/posibles-records.log` como **posible** récord. Hay que contrastarlo con el
    catálogo público antes de anunciarlo, porque la tabla de mejores conocidos puede quedarse
    desfasada (como pasó con 4×4·4×4).

- **Fase 0.9 ✅:** búsqueda evolutiva. El motor encuentra fórmulas de tamaño 16–19 que la
  enumeración no alcanza: Motzkin, desarreglos, involuciones y Pell, como sumas de dos variables,
  verificadas con 120 términos de sus algoritmos C. Registro en `discoveries/evolutiva.log`.
  En la ejecución autónoma encontró una fórmula para **popcount** (bits a 1 de n),
  `Σₖ C(C(1, (−1)^(1 − C(−k, k))), (−1)^(fib(k) + C(n, k)))`, que coincide en 1000 términos y es
  cierta para todo n por el teorema de Lucas (cuenta los k = 2ʲ con C(n, 2ʲ) impar); el motor la
  deja en CONJETURA porque su demostrador no razona con paridades.

- **Fase 1.0 ✅:** ejecución autónoma. `bforthen autonomo 24` encadena todos los motores sin
  intervención, con registro auditable, huella del ejecutable, estado reanudable e informe en
  `discoveries/informe-autonomo.md`. Las 24 h se acumulan en sesiones (`bforthen autonomo 24 3`,
  y después `bforthen autonomo reanudar 3`). **Corrida de 24 h completa** (2 al 7 de diciembre
  de 2026, en 9 sesiones): 73 ciclos, 280 tareas, 56 hallazgos registrados (entre ellos los
  récords de matrices de arriba, salvo el 93, que llegó después con la simetría, y la fórmula
  de popcount), **0 errores** y 0 discrepancias en las
  15 comprobaciones de integridad contra SPARK (1 002 003 casos cada una).

- **Fase 1.1 ✅:** demostrador de Zeilberger. Las fórmulas de Motzkin, desarreglos, involuciones,
  Pell y Jacobsthal pasan de CONJETURA a **DEMOSTRADO para todo n**, con certificado comprobable;
  también Σ C(n,k) = 2ⁿ y Vandermonde. En 3 000 afirmaciones aleatorias no demostró ninguna falsa.

- **Optimización** (cada cambio medido, con los mismos resultados antes y después):
  - Kernel ASM propio (`kernels/asm/bf_x86_64.S`, MCD binario) y caminos rápidos en la aritmética
    exacta: la minería es 6 veces más rápida y la enumeración con validación, 12 veces.
  - Búsqueda de matrices en Zig: 53–86 veces más rápida que la versión en Rust; después, por
    columnas con SIMD y azar sin divisiones, la búsqueda 5×5×5 es unas 3,7 veces más rápida.
    El paseo simétrico (`zk_flip_walk_sym`) hace un flip de órbita (tres flips) en ~510 ns, frente
    a ~410 ns por flip del paseo módulo 2: unas 2,4 veces más trabajo útil por segundo.
  - Evaluador de la búsqueda evolutiva en Zig: 30,7 → 22,7 µs por fórmula.
  - Biblioteca C: el catálogo completo con 1000 términos pasa de 12,3 s a 1,4 s.
  - Lo que no mejora se descarta (por ejemplo, compilar para la CPU concreta o un MCD con
    división en ASM); queda anotado en [docs/LENGUAJES.md](docs/LENGUAJES.md).

Detalle en [docs/NUCLEO.md](docs/NUCLEO.md).

## Identidad visual

Logo oficial: **Coral de Collatz** ([media/logo/logo.png](media/logo/logo.png)).

Son 4 500 trayectorias reales de la regla *3n + 1* (si n es par, n/2; si es impar, 3n + 1), dibujadas
desde el 1 hacia fuera: cada paso par gira un poco a un lado y cada impar, al otro.
De una regla de una línea sale una estructura viva y compleja, y la **conjetura de Collatz** sigue
sin demostrarse. Ese es el espíritu de Bforthen: reglas simples, búsqueda masiva y verdades
que todavía nadie ha probado.

Las 62 propuestas están en `../Bforthen-logos/LOGOS.md`.

## Licencia

Bforthen es software libre: puedes redistribuirlo y modificarlo bajo los términos de la
**GNU General Public License**, versión 3 o (a tu elección) cualquier versión posterior,
publicada por la Free Software Foundation. Se distribuye **sin ninguna garantía**. Texto completo
en [LICENSE](LICENSE). Cada archivo fuente lo indica con `SPDX-License-Identifier: GPL-3.0-or-later`.
