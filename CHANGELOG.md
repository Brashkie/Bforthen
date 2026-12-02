# Changelog

Cada versión lista lo añadido, cambiado y corregido.

## [Sin publicar]

### Añadido: catálogo de hallazgos para GitHub
- `core/src/latex.rs`: fórmulas del motor en LaTeX (recorriendo el árbol de la expresión), para
  Markdown con matemáticas de GitHub; también el texto de los registros (`ζ(3)`, `4n − 2`, `n⁶`).
- `core/src/catalogo.rs` y CLI `catalogo`: `discoveries/catalogo.md` con resumen, teoremas de
  Zeilberger con su demostración y certificado, fórmulas para sucesiones, identidades, fracciones
  continuas y algoritmos (con su detalle plegable). Sin PDF ni herramientas externas: texto, 0,05 s.
- `autonomo` regenera el catálogo al terminar cada sesión. Enlace desde el README.
- 3 pruebas nuevas (`tests/fase13.rs`).

### Añadido: fase 1.1 (demostrador de Zeilberger)
- `core/src/zeil.rs`: demuestra `Σ_k F(n,k) = a(n)` para todo `n` con sumas hipergeométricas:
  certificado `G = Q·C` (Q por álgebra lineal exacta, con filtro módulo 2⁶¹−1), identidades de
  polinomios demostradas en rejillas de (grado+1)², términos de frontera, dominio comprobado de
  forma simbólica (n₀) y valores iniciales. El lado derecho puede ser una sucesión del catálogo o
  un término cerrado (`2^n`, `C(2n, n)`…).
- Biblioteca C: `ck_precursive`, recurrencias con coeficientes polinómicos que los generadores
  implementan literalmente (Motzkin, desarreglos, involuciones, factorial, Fibonacci, Lucas, Pell,
  Jacobsthal), contrastadas con sus términos antes de usarlas.
- CLI `zeilberger <sucesión|"T(n)"> "<suma>"`, `zeilberger registro` y `selftest-zeilberger`.
  `evolucionar` y `autonomo` intentan demostrar cada fórmula al encontrarla.
- Resultado: las 5 CONJETURAS de la fase 0.9 (Motzkin, desarreglos, involuciones, Pell,
  Jacobsthal) pasan a DEMOSTRADO, y una fórmula nueva de Jacobsthal se encontró y demostró en el
  acto. Solidez: 3 000 afirmaciones aleatorias, 1 135 demostradas, 0 falsas.
- 5 pruebas nuevas (`tests/fase12.rs`).

### Añadido: licencia y ASM propio
- Licencia **GPL-3.0-or-later**: `LICENSE` (texto oficial de la FSF), `license` en `Cargo.toml` y
  cabecera `SPDX-License-Identifier` en los 59 archivos fuente (Rust, C, Zig, Fortran, Ada/SPARK, ASM).
- `kernels/asm/bf_x86_64.S`: ensamblador x86-64 en archivo propio, ensamblado por rustc con
  `global_asm!`. Primer kernel: `bf_gcd_u64`, MCD binario de Stein con `bsf` y `cmov`, un 11 % más
  rápido que Stein en Rust y 3,8 veces más que Euclides. CLI `selftest-asm` (2·10⁷ casos, 0 discrepancias).
- 7 pruebas nuevas (`tests/fase11.rs`).

### Cambiado: optimización (mismos resultados, 0 discrepancias)
- `Q`: suma y producto de enteros sin MCD; MCD binario (ASM) en lugar de `u128 %`.
- Evaluador exacto: camino rápido en `i128`; solo usa enteros grandes si este se desborda.
- Enteros grandes: potencias de racionales sin MCD, producto con reducción cruzada, MCD con atajo
  para operandos de 64 bits (antes cuadrático) y Fibonacci por duplicación rápida.
- Validación cruzada del enumerador en paralelo.
- Resultado: `enumerar 9` de 129 s a 10,9 s; `minar 8` de 42,7 s a 7,1 s; `selftest-huellas` de
  16 265 a 92 367 huellas/s.

### Corregido
- `ordenacion` y `matrices` (CLI) solo registran un algoritmo si mejora el récord registrado, como
  `autonomo`. Se retiraron 4 líneas repetidas de redes de ordenación de `algoritmos.log`.

### Añadido: fase 1.0 (ejecución autónoma)
- `core/src/autonomo.rs` y CLI `autonomo <horas> | reanudar`: ciclos de integridad, minería,
  sucesiones, fracciones con familias crecientes, récords de matrices y redes de ordenación, y
  búsqueda evolutiva, con límite de tiempo por tarea.
- `core/src/registro.rs`: registros que solo crecen y no admiten duplicados, recuentos por estado y
  huella del ejecutable. Registro de eventos `discoveries/autonomo.log`, estado reanudable
  `autonomo.estado` e informe `informe-autonomo.md`.
- `tensor::walk_until` (paseo con límite de tiempo; corrige un posible bucle sin fin cuando no
  hay flips posibles), `fit::evolve_sequence` y líneas de registro en la biblioteca.
- Horas **acumulables por sesiones**: `autonomo <h total> [h sesión]` y `autonomo reanudar [h sesión]`; el
  estado guarda el tiempo trabajado (`hecho_s`) y cada sesión termina en `PAUSA` o `FIN`.
- 5 pruebas nuevas (`tests/fase10.rs`). Demostración de 15 min: redes óptimas para n = 11 (35) y
  n = 12 (39), 2×2·2×4 con 14 productos y 9 fracciones continuas nuevas.

### Añadido: fase 0.9 (búsqueda evolutiva)
- `core/src/gp.rs`: búsqueda evolutiva con sumas de dos variables `Σ_k g(n, k)`, en islas paralelas.
  Tiene dos especies, «hipergeométrica» (genoma de factores binomiales, factoriales, lineales y
  potencias, con búsqueda local memética) y «árboles libres» (programación genética clásica), además
  de simplificación del resultado y reinicio de islas estancadas.
- Evaluador rápido en `i128` con tablas, con tratamiento exacto del desbordamiento (0·x = 0 y
  comprobación con enteros grandes), contrastado con el evaluador exacto en las pruebas.
- CLI `evolucionar`; registro `discoveries/evolutiva.log`; 6 pruebas nuevas (`tests/fase09.rs`).
- Resultado: Motzkin (tamaño 19), desarreglos (19), involuciones (18), Pell (16) y Jacobsthal (12),
  verificadas con 120 términos.

### Añadido: fase 0.8 (descubrimiento de algoritmos)
- `core/src/tensor.rs`: algoritmos de multiplicación de matrices como descomposiciones de tensores;
  búsqueda en el grafo de flips (Kauers–Moosbauer) con fusiones, coeficientes en {−1, 0, 1} y
  verificación exacta con las ecuaciones de Brent. CLI `matrices`.
- `core/src/sortnet.rs` y kernel Zig `zk_net_children`: redes de ordenación por búsqueda en haz
  sobre bitsets de salidas 0/1, con poda de comparadores sobrantes y verificación por el principio 0-1.
  CLI `ordenacion`.
- Registro `discoveries/algoritmos.log`; 7 pruebas nuevas (`tests/fase08.rs`).
- Resultados: 2×2 con 7 productos (Strassen), 2×2×3 con 11, 2×3×3 con 15 y 3×3 con 23 (Laderman),
  todos demostrados; redes de tamaño óptimo para n ≤ 9 (n = 10: 30 frente a 29).

### Añadido: fase 0.7 (Ada/SPARK, prueba formal)
- `verify/spark/`: paquete `Bforthen.Arith` con contratos demostrados por `gnatprove`: `Mulmod`
  (= A·B mod p para toda entrada), `Addmod`, `Submod`, `Negmod`, `Reduce`, `Powmod` y suma y
  producto `i64` con detección exacta de desbordamiento. 93/93 comprobaciones demostradas, 0 justificadas.
- Ejecutable de referencia `bforthen-spark` (proceso aparte, protocolo de texto), compilado por
  `core/build.rs` con `gnatmake` si hay GNAT (PATH, `BFORTHEN_GNAT_BIN` o caché de Alire).
- `core/src/spark.rs` y CLI `selftest-spark`: el kernel ASM y `modp` comparados con la referencia
  demostrada: 10⁷ casos, 0 discrepancias. 3 pruebas nuevas (`tests/fase07.rs`).

### Añadido: fase 0.6 (fracciones continuas para constantes)
- `kernels/zig/zk.zig`: evaluación de fracciones continuas polinómicas en `f64` y `f128` con
  aceleración de convergencia (promediado repetido + Richardson) y constantes de referencia en
  `f128`. Prefijo `zk_`; enlace Rust en `core/src/zk.rs`.
- `verify/fortran/cfverify.f90`: verificador independiente en `real(16)`, como proceso aparte, con
  constantes calculadas por otras fórmulas. Protocolo de texto `CF … → OK <cifras> <valor>`.
- `core/build.rs` compila también Zig (`zig build-lib -fcompiler-rt`) y Fortran (opcional, si hay gfortran).
- `core/src/cf.rs`: familias de búsqueda, tabla de transformaciones de Möbius, confirmación doble,
  eliminación de colas desplazadas y marcado de fracciones conocidas.
- CLI `fracciones` y `fraccion`; registro `discoveries/fracciones.log`; 7 pruebas nuevas (`tests/fase06.rs`).
- Resultado: 37 identidades CONJETURA (23,9–31,8 cifras en Zig y Fortran), entre ellas las de
  Euler (e), Brouncker (π) y Apéry (ζ(3), ζ(2)), redescubiertas en 1,9 s.

### Añadido: fase 0.5 (biblioteca C y fórmulas para sucesiones)
- `kernels/c/`: biblioteca C11 propia con 39 sucesiones generadas por algoritmos (recurrencias,
  sumas en bucle, programación dinámica, triángulos de Pascal y Aitken, criba, Euclides,
  Collatz…) y enteros grandes en base 10⁹ (`ck_big.c`). Interfaz `ck.h` con prefijo `ck_`.
- `core/build.rs`: compila la biblioteca con `zig cc` (`-Wall -Wextra -Wpedantic -Werror`) y la
  enlaza de forma estática, sin crates de terceros.
- `core/src/ck.rs` (enlace C) y `core/src/fit.rs`: busca la fórmula más pequeña con la misma traza,
  la verifica con 120 términos exactos y la demuestra si el algoritmo declara su recurrencia lineal.
- CLI `sucesiones`, `ajustar` y `comparar`; registro `discoveries/sucesiones.log`; 7 pruebas nuevas
  (`tests/fase05.rs`), entre ellas la validación cruzada de los enteros grandes de C contra los de Rust.
- `bigint`: lectura decimal (`Nat/Int::from_decimal`) y resto entre `u64` (`Nat::rem_u64`).
- Resultado (tamaño ≤ 9, 4,5 s): 24 de 39 sucesiones con fórmula, 14 DEMOSTRADAS y 10 CONJETURAS.

### Cambiado
- `prove::affine` reconoce `Σ_{k=lo}^{αn+β} c` como afín si el número de términos nunca es negativo:
  `fib(Σ_{k=0}^{n} 1)` ya es C-finita (Lucas pasa de CONJETURA a DEMOSTRADO).

### Añadido: fase 0.4 (minería de identidades)
- Enteros y racionales de precisión arbitraria propios (`bigint.rs`): suma, resta, producto,
  división larga, MCD binario, potencia y conversión decimal.
- Evaluador exacto sin límite de 128 bits (`exact.rs`).
- Demostrador por el método C-finito (`prove.rs`): cota de orden leída de la fórmula y comprobación
  exacta de los términos necesarios → DEMOSTRADO / CONJETURA / DESCARTADO / INDECIDIDO.
- Minería (`mine.rs`): el enumerador registra las igualdades y un embudo de filtros (débiles,
  álgebra, constantes, leyes genéricas por sustitución aleatoria, una por función) deja las relevantes.
- CLI `verificar` y `minar`; registro `discoveries/identidades.log`; 9 pruebas nuevas (`tests/fase04.rs`).
- Resultado (tamaño ≤ 8): 1 660 identidades demostradas, 1 100 conjeturas; Nicómaco, Σk, Σk² y Σfib
  redescubiertas y demostradas; un contraejemplo en n = 24 detectado tras coincidir en la huella.

### Añadido: fase 0.3 (enumerador)
- Enumerador paralelo por tamaño con equivalencia observacional (`enumerate.rs`): trazas compuestas
  punto a punto, tabla hash propia, 256 *shards* con inserción por lotes y resultado determinista.
- Validación cruzada del enumerador con el evaluador de la fase 0.2 (`selftest_enum.rs`).
- CLI `enumerar <tamaño> [memoria MB] [semilla]`; 7 pruebas nuevas (`tests/fase03.rs`).
- Criterio de salida superado: tamaño ≤ 9 completo (17,3·10⁶ candidatas, 6,7·10⁶ clases) a
  1,5–2,05·10⁶ candidatas/s; 0 discrepancias en la validación cruzada.

### Añadido: fase 0.2 (huellas)
- Kernel ASM x86-64 `mulmod61` (`arch/x86_64.rs`), un 15–20 % más rápido que la mejor versión en Rust puro.
- Cuerpo finito 𝔽ₚ, p = 2⁶¹ − 1 (`modp.rs`): inverso, potencia y Fibonacci por duplicación rápida.
- Huellas semánticas (`fingerprint.rs`): evaluación doble residuo + exacto en n = 0…23, con hash universal.
- Generador pseudoaleatorio propio (`rng.rs`).
- CLI: `huella`, `igual` y `selftest-huellas`; 9 pruebas nuevas (`tests/fase02.rs`).
- Criterio de salida superado: 10⁸ pares ASM y 2,4·10⁷ puntos de huella, 0 discrepancias.

### Cambiado
- Sin `README.md` por carpeta: la documentación vive en `docs/` y en el README raíz
  (el del núcleo pasó a `docs/NUCLEO.md`).
- Regla explícita: cero dependencias de terceros en todo el proyecto.

### Añadido: fase 0.1 (núcleo Rust)
- `core/`: crate `bforthen` sin dependencias externas.
- Racionales exactos sobre `i128` con aritmética comprobada (`rational.rs`).
- Árbol de expresiones en arena con *hash-consing* (`expr.rs`).
- Analizador de texto (`parse.rs`): `+ - * / ^ !`, `fib`, `C`, `fact`, `sum`.
- Evaluador exacto (`eval.rs`) con Fibonacci negativo y binomial generalizado.
- Forma canónica que conserva valor y errores (`canon.rs`), con detección de *fuera de rango*.
- CLI `bforthen eval | canon | selftest` y 9 pruebas de integración.
- Criterio de salida superado: 29·10⁶ expresiones aleatorias, 0 discrepancias.

### Añadido: fase 0.0
- Documentación inicial: arquitectura, lenguajes, verificación, investigación y roadmap (`docs/`).
- Logo oficial: Coral de Collatz (`media/logo/`).
- Estructura de carpetas: `core/`, `kernels/`, `verify/`, `discoveries/`, `media/`.
