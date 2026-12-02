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
| **Rust** | Núcleo: AST, enumeración paralela, deduplicación, orquestación |
| **ASM x86-64** | Aritmética modular (huellas), MCD binario y operaciones críticas (`kernels/asm/`) |
| **Zig** | Evaluación en `f128` y kernels numéricos |
| **C** | Biblioteca de algoritmos clásicos (generadores de sucesiones) |
| **Fortran** | Verificador independiente en `real(16)` |
| **Ada/SPARK** | Núcleo aritmético con contratos demostrados formalmente |

Detalle en [docs/LENGUAJES.md](docs/LENGUAJES.md).

## Documentación

| Documento | Contenido |
|---|---|
| [docs/ARQUITECTURA.md](docs/ARQUITECTURA.md) | Motores, flujo de datos y estructura de carpetas |
| [docs/NUCLEO.md](docs/NUCLEO.md) | Núcleo Rust: uso, módulos, garantías y resultados |
| [docs/LENGUAJES.md](docs/LENGUAJES.md) | Responsabilidad de cada lenguaje y cómo se integran |
| [docs/VERIFICACION.md](docs/VERIFICACION.md) | Qué significa "demostrado" y "conjetura" en Bforthen |
| [docs/INVESTIGACION.md](docs/INVESTIGACION.md) | Líneas de investigación, métodos y trabajos de referencia |
| [docs/ROADMAP.md](docs/ROADMAP.md) | Fases 0.1 → 1.1 |

## Estructura del proyecto

```
Bforthen/
├── core/            Rust + ASM: núcleo del motor
├── kernels/
│   ├── asm/         ASM x86-64: kernels en ensamblador propio (bf_x86_64.S)
│   ├── zig/         Zig: aritmética f128, fracciones continuas
│   └── c/           C: biblioteca de algoritmos clásicos
├── verify/
│   ├── fortran/     Fortran: verificador independiente real(16)
│   └── spark/       Ada/SPARK: kernels con prueba formal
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

- **Fase 0.7 ✅:** prueba formal en Ada/SPARK. `gnatprove` demuestra, para toda entrada, que la
  multiplicación módulo 2⁶¹ − 1 es correcta (93/93 comprobaciones). El kernel ASM, comparado con
  esa referencia demostrada en 10 millones de casos, da 0 discrepancias.

- **Fase 0.8 ✅:** descubrimiento de algoritmos. Partiendo del método escolar, el motor redescubre
  la multiplicación de matrices 2×2 con 7 productos (Strassen) y la de 3×3 con 23 (Laderman, el
  mejor resultado conocido), y las redes de ordenación de tamaño óptimo hasta n = 9. Todo queda
  **demostrado** (ecuaciones de Brent, principio 0-1). Registro en `discoveries/algoritmos.log`.

- **Fase 0.9 ✅:** búsqueda evolutiva. El motor encuentra fórmulas de tamaño 16–19 que la
  enumeración no alcanza: Motzkin, desarreglos, involuciones y Pell, como sumas de dos variables,
  verificadas con 120 términos de sus algoritmos C. Registro en `discoveries/evolutiva.log`.

- **Fase 1.0 🔶:** ejecución autónoma. `bforthen autonomo 24` encadena todos los motores sin
  intervención, con registro auditable, huella del ejecutable, estado reanudable e informe en
  `discoveries/informe-autonomo.md`. Una demostración de 15 minutos ya encontró las redes de
  ordenación óptimas para 11 y 12 entradas. Faltan las 24 h, que se pueden acumular en sesiones
  (`bforthen autonomo 24 3`, y después `bforthen autonomo reanudar 3`).

- **Fase 1.1 ✅:** demostrador de Zeilberger. Las fórmulas de Motzkin, desarreglos, involuciones,
  Pell y Jacobsthal pasan de CONJETURA a **DEMOSTRADO para todo n**, con certificado comprobable;
  también Σ C(n,k) = 2ⁿ y Vandermonde. En 3 000 afirmaciones aleatorias no demostró ninguna falsa.

- **Optimización:** kernel ASM propio (`kernels/asm/bf_x86_64.S`, MCD binario) y caminos rápidos en la
  aritmética exacta: la minería es 6 veces más rápida y la enumeración con validación, 12 veces.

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
