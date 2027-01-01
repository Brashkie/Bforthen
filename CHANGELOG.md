# Changelog

Each version lists what was added, changed and fixed.

## [Unreleased]

### Changed: the project moves to English (names first)

The whole project is being translated from Spanish to English: documentation, source code
(comments, messages and identifiers), commands and file names. This first step renames everything
the user types or links to; the text inside many files is still in Spanish and is translated
module by module. Older entries below are still in Spanish and keep the old names.

- Rust modules: `autonomo` → `autonomous`, `azul` → `bluenoise`, `barra` → `progress`,
  `bola` → `ball`, `catalogo` → `catalog`, `formas` → `forms`, `guardado` → `checkpoint`,
  `medir` → `bench`, `potencias` → `powers`, `registro` → `registry`, `sistema` → `system`,
  `torres` → `towers`. Tests `faseNN.rs` → `phaseNN.rs`.
- C and Ada files: `ck_catalogo.c` → `ck_catalog.c`, `ck_combinatoria.c` → `ck_combinatorics.c`,
  `ck_numeros.c` → `ck_numbers.c`, `ck_recurrencias.c` → `ck_recurrences.c`,
  `bforthen_torres.adb` → `bforthen_towers.adb` (build variable `BFORTHEN_ADA_TOWERS`).
- Commands: `huella` → `fingerprint`, `igual` → `equal`, `selftest-huellas` →
  `selftest-fingerprints`, `medir` → `bench`, `catalogo` → `catalog`, `enumerar` → `enumerate`,
  `verificar` → `verify`, `minar` → `mine`, `sucesiones` → `sequences`, `ajustar` → `fit`,
  `comparar` → `compare`, `fracciones` → `fractions`, `fraccion` → `fraction`, `simetrica` →
  `symmetric`, `restringir` → `restrict`, `variantes` → `variants`, `torres` → `towers`, `torre` →
  `tower`, `azul` → `bluenoise`, `potencias` → `powers`, `ordenacion` → `sorting`, `evolucionar` →
  `evolve`, `autonomo` → `autonomous`.
- Options: `guardar=` → `save=`, `exportar=` → `export=`, `contrastar` → `crosscheck`,
  `secuencial` → `sequential`, `reanudar` → `resume`, `compuesto` → `composed`, `todas` → `all`,
  `zeilberger registro` → `zeilberger log`.
- Environment variables: `BF_HILOS` → `BF_THREADS`, `BF_PRIORIDAD` → `BF_PRIORITY`, `BF_PERFIL` →
  `BF_PROFILE`, `BF_GUARDAR_CADA` → `BF_SAVE_EVERY`, `BF_TRAZA_MONSTRUOS` → `BF_TRACE_MONSTERS`,
  `BF_COMPROBAR_FRANJA` → `BF_CHECK_BAND`, `BF_SIN_ASM` → `BF_NO_ASM`, `BF_SIN_AVX2` → `BF_NO_AVX2`.
- Files in `discoveries/`: `identidades.log` → `identities.log`, `sucesiones.log` →
  `sequences.log`, `evolutiva.log` → `evolutionary.log`, `fracciones.log` → `fractions.log`,
  `algoritmos.log` → `algorithms.log`, `variantes.log` → `variants.log`, `terminos.log` →
  `terms.log`, `azul.log` → `bluenoise.log`, `catalogo.md` → `catalog.md`, `informe-autonomo.md` →
  `autonomous-report.md`, `autonomo.log` → `autonomous.log`, `autonomo.estado` →
  `autonomous.state`, `posibles-records.log` → `possible-records.log`.
- Saved progress: `*.estado` → `*.state`, `avance.txt` → `progress.txt`; long runs go to `results/`
  (`resultados/` stays ignored by git). Progress saved before this change is not found under the
  new names.
- Documentation: `docs/ARQUITECTURA.md` → `docs/ARCHITECTURE.md`, `NUCLEO.md` → `CORE.md`,
  `LENGUAJES.md` → `LANGUAGES.md`, `VERIFICACION.md` → `VERIFICATION.md`, `INVESTIGACION.md` →
  `RESEARCH.md`. `README.md` and `.gitignore` are now in English.
- Fix found while checking the renames: a continued fraction that is a simpler one multiplied by
  c(n) = n + r no longer counts as a new identity even when the simpler one falls outside the
  search (`bforthen fractions 5` had logged (5n+3)(n+1), −6n³(n+1) → 2/ln 3, equivalent to 5n + 3,
  −6n²).
- 162 tests, 0 failures, 2 ignored; clippy with no warnings; `bforthen fractions 7` gives the same
  59 identities.

### Probado y descartado: ruido azul para Edilpir

- `bforthen azul [pasadas] [semilla]` (`azul.rs`): copia bit a bit el muestreo de Edilpir
  (`trace.zig`: Sobol revuelto a la manera de Owen y un XOR por píxel sacado de una semilla) y busca,
  por recocido simulado, cómo colocar las 4096 semillas de un mosaico de 64×64 para que el error de
  píxeles vecinos se compense (energía Σ eᵀ·K·e, K gaussiano de σ = 1,5 px). El cambio de energía de
  cada intercambio se calcula en O(d) con C = K·e. Solo cambia semillas de sitio: el error por píxel
  es exactamente el mismo.
- Pruebas nuevas (`fase30`): la copia cumple la misma propiedad que la prueba de Edilpir (una muestra
  en cada rectángulo de área 2^−k), ΔE coincide con recalcular la energía, y la búsqueda es una
  permutación que baja la energía.
- En Bforthen, con 158 integrales nuevas: el error tras difuminar (σ = 1 / σ = 2) baja un 15,8 / 24,9 %
  con 1 muestra, 7,6 / 10,9 % con 4, 4,8 / 7,2 % con 16 y 1,9 / 3,5 % con 64 (400 pasadas, 1,7 s;
  con 4000 pasadas, 18,0 / 26,5 % con 1 muestra).
- **En Edilpir no mejora.** Medido en una copia aparte (sin tocar el proyecto), escena de ejemplo a
  640×360 frente a una referencia de 32 768 muestras, rms en niveles de 255 con 1 / 16 / 64 muestras:
  quitando ruido, hoy 4,47 / 1,75 / 1,18 y con la tabla 4,51 / 1,72 / 1,15; el control (las mismas
  semillas barajadas al azar) da 4,66 / 1,72 / 1,16. La tabla queda dentro de lo que varía el control,
  y repetir el mosaico cada 64 píxeles empeora un 2–3 % frente al hash. Descartada: la tabla se
  escribe en `resultados/` y no en `discoveries/`; el veredicto, en `discoveries/azul.log`.
- 162 pruebas, 0 fallos, 2 ignoradas; clippy sin avisos. Por lenguaje: solo Rust (`azul.rs`,
  `main.rs`). Zig, ASM, C, Fortran y Ada sin cambios.

### Añadido: ln 3, ζ(5), familia de grado 5 y fracciones equivalentes

- Constantes ln 3 (Zig: 2·atanh(1/2); Fortran: `log`) y ζ(5) (Zig: suma directa con la cola de
  Euler-Maclaurin; Fortran: 16/15·η(5) acelerada por Cohen–Villegas–Zagier).
- Familia simétrica-quíntica: a(n) = (2n+1)(c₁m² + c₂m + c₃) con m = n(n+1), b(n) = d·n¹⁰, como la de
  Apéry para ζ(3). 3 454 464 fracciones válidas, generadas al vuelo: las familias ya no tienen que
  caber en memoria (`Members::Gen`), y la búsqueda solo guarda cuentas y aciertos.
  `bforthen fracciones 7`: 4,5 millones de fracciones, búsqueda 12,5 s.
- Resultado: la única de ζ(5) es la fracción de Euler de la serie Σ 1/k⁵ (conocida). El catálogo
  reconoce ahora esa familia para todo ζ(s), s = 2..8. ln 3: 6 identidades lineales, sin localizar
  en la literatura pero probablemente clásicas (Euler y Gauss para logaritmos).
- Novedad: `Cf::reductions` detecta las fracciones que son otra más sencilla multiplicada por
  c(n) = n + r (misma fórmula, valor por c(0)); no cuentan como primarias. 4 de las 13 nuevas de
  la pasada anterior lo eran (4/π, 1/ζ(2), 1/ln 2 y 1/(2ln 2 − 1)), y la de 8/π² es la de
  arXiv:2602.03027. Anotadas en `discoveries/fracciones.log`. Quedan sin localizar 5 (3 para ζ(2),
  2 para ln 2).
- Exponentes de dos cifras en superíndice (n¹⁰, antes «n^?»).
- 158 pruebas, 0 fallos, 2 ignoradas; clippy sin avisos. Por lenguaje: Zig (`zk.zig`), Fortran
  (`cfverify.f90`), Rust (`cf.rs`, `main.rs`). ASM, C y Ada sin cambios.

### Añadido: búsqueda de fracciones más amplia, constante de Catalan y novedad

- Constante de Catalan G en la búsqueda: Zig f128 con la fórmula de Ramanujan
  (π/8·ln(2 + √3) + 3/8·Σ 1/((2k+1)²·C(2k, k))) y Fortran real(16) con la serie alternada
  Σ (−1)^k/(2k+1)² acelerada (Cohen–Villegas–Zagier): dos vías distintas.
- Familias nuevas: cuadrática-cuártica (a(n) = a₂n² + a₁n + a₀, b(n) = b₄n⁴ + b₃n³, coeficientes
  hasta 8; 530 888 fracciones) y cúbica-séxtica (a cúbica, b(n) = b₆n⁶ + b₅n⁵, hasta 4; 162 288), sin
  repetir las de Apéry. `bforthen fracciones 7`: 1 065 148 fracciones, búsqueda 2,2 s (con el kernel
  anterior, de una en una, unos 6 s), 56 identidades (antes 43), todas CONJETURA con 24–32 cifras.
- Novedad: el catálogo de conocidas reconoce familias publicadas por su forma, no solo fracciones
  sueltas. Primera: Naccache y Yifrach-Stav (arXiv:2210.15669), donde caen las 3 identidades de G.
  Se añade a las de control la de 8/π² (Ramanujan Machine, demostrada en arXiv:2602.03027). Las
  otras 9 nuevas en el registro (π, ζ(2), ln 2) quedan por revisar contra la literatura.
- Notación: un denominador como «2G» o «3ζ(2)» va entre paréntesis (1/(2G), no 1/2G). Corregidas las
  dos líneas de hoy en `discoveries/fracciones.log`.
- Pruebas nuevas (`fase29`): G en f64 y f128, confirmada por Fortran, la familia publicada y la
  notación. 156 pruebas, 0 fallos, 2 ignoradas; clippy sin avisos.
- Por lenguaje: Zig (`zk.zig`: G), Fortran (`cfverify.f90`: G por otra vía), Rust (`cf.rs`,
  `main.rs`). ASM, C y Ada sin cambios.

### Más rápido: fracciones continuas de cuatro en cuatro, con AVX2 si hay

- Kernel nuevo `zk_cf_f64_x4` (`kernels/zig/cf4.zig`): cuatro fracciones en los cuatro carriles de
  un vector, así sus recurrencias (cadenas de ~8 ciclos por vuelta) avanzan a la vez. Mismas
  operaciones y en el mismo orden que `zk_cf_f64`, sin FMA: resultado idéntico bit a bit (prueba
  nueva `fase28`, 1203 fracciones con grados distintos, divergentes y lentas, base y AVX2).
- El reescalado de p y q solo se hace si algún carril lo necesita (13,9 → 13,3 µs).
- Biblioteca aparte `libzk_v3` (`kernels/zig/zk_v3.zig`, mismo código compilado con
  `-mcpu=x86_64_v3`); Rust la elige si la CPU tiene todo lo de x86-64-v3, y `BF_SIN_AVX2` la apaga.
- Medido (`bforthen medir`, i5-10400, 1 hilo, misma huella): 33,5 µs por fracción una a una, 13,5
  de cuatro en cuatro, **9,9 con AVX2 (3,4 veces)**. `bforthen fracciones 5`: búsqueda 0,63 → 0,17 s;
  `fracciones 7`: 2,14 → 0,65 s; salida idéntica en los dos. Ahora pesa más la confirmación en f128 y
  Fortran (~1,2 s).
- Por lenguaje: Zig (`cf4.zig`, `zk_v3.zig`, `zk.zig`), Rust (`zk.rs`, `cf.rs`, `medir.rs`,
  `build.rs`). ASM, C, Fortran y Ada sin cambios. 152 pruebas, 0 fallos, 2 ignoradas; clippy sin
  avisos.

### Resultado: a(18) = 977 801, igual a 256 y 512 bits

- `bforthen torres 18 256 guardar=…` con las subtorres rehechas: 2 h 35 min (256 bits 91 min,
  512 bits 64 min), 2,7 GB. **977 801 clases a 256 y a 512 bits**, de 1 702 461 candidatos; antes
  977 852 / 977 847 / 977 841 según la precisión. 506 subtorres rehechas con más bits.
- Horquilla demostrada: **969 949 ≤ a(18) ≤ 977 801** (la cota inferior es la de la pasada de 1024
  bits; en esta, 969 876).
- Ada: 443 fusiones de monstruos confirmadas por sustitución; 35 sin confirmar (7 en n = 17, 1 en
  n = 16), todas (i^A)^W = (i^W)^A con rama 0, más allá de sus 1024 bits; ninguna contradicha.
  Pruebas por muestreo en n = 18: 1000 fusiones iguales, 996 vecinas distintas (4 sin evaluar).
- Pendiente: contraste independiente de n = 18.

### Probado y descartado: MCD en ASM con BMI2

- Variante de `bf_gcd_u64` con `tzcnt` + `shrx` (cadena de 5 ciclos por vuelta en vez de 6, en
  teoría): 65–69 ns frente a 65–70 ns por llamada en un i5-10400, dentro del ruido. Se quitó; el
  kernel queda como estaba.

### Arreglado: las subtorres con la fase perdida se rehacen con los bits que pidan

- Si z^w sale «libre» porque un operando es tan grande que con los bits de la pasada su fase no se
  decide (p. ej. ln E ≈ 2^1735), se rehace toda la subtorre desde la letra i con log₂ del tamaño + 128
  bits (hasta 16384) y se queda lo que salga (`recalcular` en `torres.rs`; también en el contraste).
- **a(16) baja de 136 448 a 136 447 y a(17) de 364 049 a 364 041**, y las pasadas de 256 y 512 bits
  vuelven a coincidir en n ≤ 17. El par nuevo de n = 16, (i^i)^W = (i^W)^i, se comprobó a mano con
  `bforthen torre` a 2048, 4096 y 8192 bits: i^W sale siempre «casi 1», la rama es 0 y la igualdad
  es exacta. El contraste independiente también da 136 447. n = 15: mismas cuentas, cota inferior
  51 429 → 51 430.
- Tiempo: n = 15 48 s (antes 58 s); n = 17 completo 1863 s (antes 1890 s): rehacer las subtorres
  apenas cuesta (126 en n = 17).
- El veredicto de Ada dice «Ada no llega a confirmar N fusiones de Rust (no las contradice)» cuando
  solo es eso: Ada sube hasta 1024 bits.
- Probado y descartado: decidir la rama de una base monstruo evaluando su forma (sin efecto en
  n = 15 ni n = 17).
- Con `BF_PERFIL`: «perfil libres decididos con más bits».
- Contrapartida: la cota inferior de n = 16 en la pasada de 256 bits sola baja de 136 001 a 135 994
  (la cota es un reparto voraz de los indecisos y cambia con ellos). Sigue siendo una cota
  demostrada, y la mejor conocida, 136 008, es la de la pasada de 1024 bits.

### Resultado: a(18) entre 969 949 y 977 841; a(17) baja a 364 048 como mucho

- **Pasada de 1024 bits** (`bforthen torres 18 512 guardar=…`, 1 h 54 min; la de 512 se cargó del
  avance guardado): **a(17) pasa de 364 049 a 364 048 y a(18) de 977 847 a 977 841**. Horquillas:
  362 045 ≤ a(17) ≤ 364 048 y 969 949 ≤ a(18) ≤ 977 841; suben también las cotas inferiores de
  n = 14..16 (19 607, 51 431, 136 008). Se retira 364 049 como valor de a(17).
- Las fusiones nuevas son todas de la familia (i^i)^W = (i^W)^i, (i^(i^i))^W = (i^W)^(i^i) y
  ((i^i)^i)^W = ((i^i)^W)^i: exactas cuando la rama del logaritmo de la base es 0, que con más bits
  se decide en más casos. Ada (hasta 1024 bits) no confirma estas 7 (1 en n = 17, 6 en n = 18) ni
  las contradice; sus pruebas por muestreo siguen sin contradicciones.
- Primera vuelta (256 y 512 bits):
- `bforthen torres 18 256 guardar=…`: 1 702 479 candidatos; **977 852 clases a 256 bits y 977 847 a
  512 bits**. Como la cuenta cambia con la precisión, a(18) queda como horquilla demostrada
  **[969 848, 977 847]**: las dos cuentas son cotas superiores y vale la menor.
- Las 5 clases de diferencia son pares (i^i)^W = (i^W)^i, iguales solo si la rama del logaritmo de
  i^W es 0; esa rama se decide a 512 bits y no a 256. **Ada ya los había fundido por sustitución**: a
  256 bits salen como «iguales solo para Ada» y a 512 desaparecen. Queda 1 par de la misma familia
  que Rust funde y Ada no confirma (no lo contradice).
- Pruebas en Ada en n = 18: 1000 fusiones iguales, 996 vecinas distintas y 4 sin evaluar, sin
  contradicciones. Sin contraste independiente todavía.
- La tabla dice ahora la horquilla también en los términos inestables («INESTABLE: entre … y …»), y si
  la cuenta cambia entre las dos pasadas, el contraste de monstruos en Ada se hace con las dos.

### Arreglado: un valor de bola ancha ya no compara a mano con todo lo anterior

- **n = 18 se atascó más de 4 horas en el último valor de la fase de normales** (el 1 691 940): su
  bola era tan ancha que chocaba con casi todos los valores anteriores, y cada par se separaba
  reevaluando las dos formas (unos 16 pares por segundo; quedaban del orden de 10 horas). Ahora ese
  valor se afina una sola vez desde su forma y se compara con esa bola estrecha: **el mismo valor pasó
  en menos de un minuto, sin ninguna comparación a mano**. Los pares que separa son los mismos que
  separaba la subida de precisión y se cuentan igual; n = 15 y n = 16 dan resultados idénticos.
- Diagnosticado sin parar el cálculo, con un muestreador de pila y un lector de contadores en C
  (`dbghelp` de Windows), fuera del proyecto.
- La barra usa el ancho de la ventana y pone «quedan» antes que «lleva» (antes se cortaba a 119
  caracteres y no se veía lo que quedaba).
- **Monstruos opacos:** de un opaco solo se sabe que Im E está en [lo, hi], así que con cada normal
  de dentro la comparación sale siempre «sin decidir». En n = 18 cada opaco miraba unos 960 000
  normales (1,7 s con franja; 0,8–0,9 s sin franja, cuando lo/hi no caben en un f64). Ahora los
  normales claramente dentro se cuentan sin compararlos: **1,7 s → 0 ms por opaco**; la fase de
  monstruos de n = 18 iba al 60 % del tiempo en ellos. Mismo resultado: n = 15 y n = 16 idénticos, y
  con `BF_COMPROBAR_FRANJA` se compara igualmente cada normal «de dentro» para vigilarlo.
- `BF_TRAZA_MONSTRUOS=archivo`: una línea por monstruo (tipo, valores revisados, tiempo).

### Cambiado: el guardado escribe por partes y en orden fijo

- El estado se escribe en bloques de 8 MB en vez de montarlo entero en memoria antes (en n = 18
  ocupa 567 MB). **n = 16 con `guardar=`: pico de 539 MB → 415 MB (−23 %)**, mismos resultados. Mismo
  formato: la versión nueva retoma archivos de la anterior.
- Las tablas y los conjuntos se escriben ordenados: dos ejecuciones dan el mismo archivo salvo los
  segundos de cada fase (antes cambiaba el orden de recorrido de un proceso a otro).
- Los apagones del 2026-12-24 al 27 eran de un adaptador de corriente flojo, ya cambiado.

### Añadido: barra de avance y pausa con Ctrl+C en `torres … guardar=`

- **Barra:** pasada, nivel, fase (generar, separar normales, comparar monstruos), porcentaje de
  candidatos, tiempo en la fase y lo que queda, aproximado. Va en la ventana y en `avance.txt` de la
  carpeta del guardado (cada 10 s; al salir dice «en pausa» o «terminado»).
- **El trabajo no va parejo.** En n = 16, un único par de normales gigantes (|E| ≈ 2^500 000, hay que
  evaluarlo a 524 288 bits) se lleva 99 de los 110 s de separar normales. Por eso lo que queda se
  estima con lo que tardó cada fase en el nivel anterior (por 6) y solo con el ritmo actual pasada la
  mitad, y la barra avisa cuando está en uno de esos pares («par gigante a … bits»).
- **Ctrl+C o cerrar la ventana pausa:** guarda el avance y sale. Probado con un Ctrl+Pausa real de
  Windows (un programa en C de prueba, `GenerateConsoleCtrlEvent`), dos veces en n = 16: sale en
  16–109 ms, y al seguir da lo mismo que sin cortes (valores, cotas, pruebas en Ada). Un segundo
  Ctrl+C corta sin guardar. La pausa durante la generación de un nivel no guarda esa generación.
- Motivo: el 25 a las 17:51 y el 27 a las 12:17, la ventana negra sin información se cerró (`^C`) y
  a(18) se paró.
- **Pruebas:** `fase27.rs` (pausas cada vez más tardías hasta n = 12, mismo resultado que sin
  cortes). 151 pruebas en verde, más 2 lentas aparte, y clippy sin avisos.

### Añadido: guardar el avance de A198683 y retomarlo tras un corte

- `torres n bits guardar=carpeta` guarda el estado completo de cada pasada (formas, valores, clases,
  muestras y el nivel a medias) cada 10 minutos (`BF_GUARDAR_CADA`) y al acabar cada nivel, con
  escritura atómica (archivo temporal y renombrado). Al relanzar, retoma desde ahí. Motivo: el equipo
  se apagó de golpe 12 veces el 2026-12-24 (Kernel-Power 41, sin pantalla azul), y a(18) no llegaba al
  final de la primera pasada.
- Formato binario propio (`guardado.rs`), sin dependencias. El estado lleva una marca de versión y la
  precisión: uno de otra precisión o estropeado se rechaza.
- `calcular_hasta` reorganizado en fases (generar, separar normales, comparar monstruos, cerrar nivel)
  que se pueden cortar y retomar; la lógica de comparación es la misma.
- **Pruebas** (`fase26.rs`): cortes tras cada 1, 7 y 97 guardados hasta n = 10, y por tiempo hasta
  n = 12; todas exigen el mismo resultado que sin cortes. Detectan dos mutaciones (no guardar las
  claves de forma, o perder el sorteo de las muestras). Además, a mano: n = 15 matando el proceso
  tres veces da los mismos valores, cotas y pruebas en Ada.
- **Medido en n = 15:** 66 s guardando frente a 68 s sin guardar; pico 213 MB frente a 176 MB; estado
  de 28 MB (256 bits) y 37 MB (512 bits).

### Cambiado: cada pasada de `torres` se escribe al terminar

- Con las pasadas una tras otra (n ≥ 18), el resultado de cada una (a(n), cota demostrada, candidatos
  y monstruos) sale en cuanto termina, en vez de esperar a la siguiente. El primer intento de a(18)
  se cortó a los 225 minutos, en la segunda pasada, sin escribir nada, aunque la primera había
  acabado en el minuto 78.
- Las ejecuciones largas van a `resultados/`, ignorada por git, como proceso independiente de la
  sesión.

### Cambiado: A198683 más rápido en n = 17 (franja de monstruos, evaluación lejana, ASM)

- **Total, con el equipo libre:** `torres 17 256 contrastar` 2503 s → **1151 s (2,2×)**, 4,2 GB de pico,
  mismos valores y cotas. Pruebas en Ada de n = 17: 998 fusiones iguales, 998 vecinas distintas,
  0 conflictos.
- **Perfil por fases** (`Termino::segundos`, línea «tiempo en n = …» de `torres`) y contadores de las
  herramientas de separación (`BF_PERFIL`). En n = 17 (pasada de 256 bits): generar 91 s, separar
  normales 1333 s y comparar monstruos 834 s.
- **Franja de monstruos** (`franja_normales`): cada monstruo se compara solo con los normales cuyo
  Im E podría chocar con él (las colas para un astronómico, Im E ≈ 0 para un mini, la ventana de E₀
  para un casi, la franja de un opaco), buscados por bisección. Más todos los de Im E imprecisa.
  - n = 17: monstruos **834 s → 265 s**; n = 16: 76 s → 23 s. Mismos resultados.
  - `BF_COMPROBAR_FRANJA` comprueba normal a normal que todo lo que queda fuera es distinto. Así
    apareció un error de la primera versión (margen relativo sin mínimo absoluto, cota 136002 en vez
    de 136001), corregido antes de dar ningún resultado.
  - Pruebas `tests/fase25.rs`: n ≤ 15, y n = 16 con `--ignored` (la que detecta ese error).
- **Evaluación lejana** (`escalate_far`): primero se calcula lo barato, los bits que hacen falta.
  Hasta 2^16 bits usa la caché de evaluaciones compartida, en vez de rehacer cada forma desde cero.
  En n = 17, **2249 s → 1139 s**, con 18 712 llamadas.
- **ASM** (`bf_addmul_1`, kernels/asm/bf_x86_64.S): el bucle interior del producto escolar con
  `mulx`, `adcx` y `adox` (dos cadenas de acarreo), desenrollado de 4 en 4. Zig lo usa en la base
  de Karatsuba si Rust detecta BMI2 y ADX; `BF_SIN_ASM` lo desactiva.
  - Producto de 48 a 8192 limbs: 1,10–1,25× (la primera versión, sin desenrollar, era más lenta:
    0,77–1,04×).
  - exp + sen/cos a 8192–65 536 bits: 1,08–1,12×.
  - `torres 15 256 contrastar`: sin diferencia medible (101–105 s en los dos casos, dos rondas
    intercaladas). A esa escala el producto pesa poco.
  - Umbral de Karatsuba: 32 limbs frente a 24 sin diferencia clara, así que se queda en 24.
  - Prueba `producto_asm_igual_al_zig` (fase22): ASM, Zig y escolar de Rust coinciden, incluidos todo
    unos y longitudes que no son múltiplo de 4.
- **C**: no está en el camino de A198683 (solo el catálogo de sucesiones), así que no se tocó.
- 147 pruebas en verde.

### Cambiado: matrices en pausa

- La búsqueda de algoritmos de matrices queda **en pausa**: iguala muchos récords pero no bate ninguno,
  y la línea módulo 3 no dio algoritmos reales. El código sigue entero y con sus pruebas. Motivo y
  cómo retomarla, en el README y en `docs/ROADMAP.md`.

### Añadido: pasadas una tras otra para n ≥ 18 (o con `secuencial`)

- `torres` ejecuta las dos precisiones y el contraste en paralelo hasta n = 17. Desde n = 18, o con
  el argumento `secuencial`, va una tras otra para no triplicar la memoria. El límite de n sube a 18.
- Medido en `torres 16 256 contrastar`, con los mismos resultados:
  - pico de memoria 1319 MB → **581 MB (−56 %)**;
  - tiempo 273 s → 593 s (2,2×).

### Añadido: miles de pruebas por término y exportación para que otros comprueben A198683

- **Pruebas de muestreo en Ada** (`ada::pruebas`):
  - En cada cálculo se sortean por nivel 1000 fusiones por forma exacta, 1000 pares de vecinos
    separados por las bolas y hasta 1000 casi-iguales separadas con más bits (`torres::Muestras`,
    reservorio con semilla fija).
  - Ada los vuelve a evaluar con su aritmética de 1024 bits (petición `= <torre> <torre>`).
  - Hay conflicto si Ada ve distinta una fusión, o igual en todos sus bits un par de vecinos.
  - n = 12..15: **0 conflictos**. Todas las fusiones salen iguales y 997–1000 vecinos por nivel salen
    distintos; el resto no es evaluable (|E| > 2^500). De las casi-iguales de n = 15, 113 las ve
    distintas Ada y 77 van más allá de sus 1024 bits.
- **Exportación** (`bforthen torres <n> <bits> exportar=<archivo>`): una línea por clase y nivel, con
  el tipo, la torre en notación prefija y E aproximado. Así cualquiera puede comprobar los términos
  con otro programa. Las instrucciones están en `docs/OEIS-A198683.md`. n = 13 ocupa 949 KB.
- **Corregido en Ada**, encontrado por estas pruebas:
  - Componentes diminutas reales se borraban como «ruido»: ahora solo se anula lo que sale de una
    cancelación en el producto.
  - Seno y coseno de un argumento diminuto daban 0 en coma fija: ahora la serie va en coma flotante.
  - La comparación usaba una escala mínima de 1 en vez de la de cada componente.
  - Un argumento exactamente 0 dejaba la serie en un bucle sin fin.
  - Ninguno afectaba a los resultados de Rust; sí al contraste.
- Diagnóstico nuevo en Ada: `e <torre>` da el tamaño de Re E e Im E.

### Añadido: búsqueda de las variables libres en el levantamiento 3-ádico (resultado negativo)

- `lift3::Levantador`: elimina el jacobiano una vez y prueba cada elección de las variables libres
  en milisegundos, diciendo hasta qué paso llega y cuántas condiciones fallan en el siguiente.
- `lift3::hensel3_escalada`: subida de colina sobre las libres, con reinicios.
- `tensor::muestrear_gf3`: al llegar al objetivo, el paseo sigue en el mismo nivel
  (`zk_flip_wander_gf3`; el paseo aleatorio de `flips.zig` ahora es genérico sobre el cuerpo) y
  entrega esquemas distintos para levantar.
- **Medido en 2×5·5×5:**
  - 240 esquemas distintos de 40 en 90 s, con 3 s de búsqueda local cada uno: todos pasan a módulo 9
    y ninguno a módulo 27.
  - En uno típico fallan 442 condiciones con 141 variables libres; tras 8 s de búsqueda, 427.
  - El sistema está muy sobredeterminado: indicio fuerte, no demostración, de que no hay algoritmo
    racional detrás.
- **Corregido:** la entrada anterior decía que fallaban en módulo 9 sin depender de las libres. Era un
  error mío al leer el diagnóstico.

### Añadido: búsqueda de algoritmos de matrices módulo 3 y levantamiento 3-ádico

- **Zig** (`flips.zig`): cuerpo `GF3` con las dos máscaras de los enteros, pero la suma da la vuelta
  (1 + 1 ≡ −1). Nuevo `zk_flip_walk_gf3`; el paseo es el mismo código genérico.
- **Rust**:
  - `zk::Cuerpo` (Z, GF(2), GF(3)) y `zk::flip_walk_en`.
  - `tensor::gf3_walks`: un récord entero vale también mod 3, así que puede servir de partida.
  - `Scheme::is_correct_mod(q)`.
  - `lift3::hensel3`: Hensel 3-ádico hasta 3^38, con eliminación sobre GF(3) en dos máscaras de
    bits, operaciones de fila guardadas para no repetir la eliminación en cada paso,
    reconstrucción de fracciones (Wang) y Brent exacto al final.
- **Medido**, partiendo de los récords con 30 s por forma:
  - 2×5·5×5 baja a **40 módulo 3**, el mejor conocido; módulo 2 nunca pasó de 41.
  - Las otras cinco formas a un producto del récord no bajan módulo 3.
  - Ninguno de 70 esquemas distintos de 40 se levanta con la elección de variables libres probada.
    Todos pasan a módulo 9 y fallan en módulo 27, y ese fallo depende de las libres (corregido el
    2026-12-22: aquí ponía que fallaban en módulo 9 sin depender de ellas).
- **Controles:** Strassen, Laderman y el 41 de 2×5·5×5, reducidos mod 3, se levantan a algoritmos
  correctos (0,2 s el de 2×5·5×5).
- Pruebas `tests/fase24.rs`: los paseos mod 3 dan esquemas correctos mod 3 y el levantamiento
  funciona y rechaza uno roto. Una mutación en la suma mod 3 del kernel la detectan. Las huellas
  de `medir` de los paseos enteros y mod 2 no cambian. 144 pruebas en verde.

### Añadido: pares separados por un entero de rama (i^i trascendente)

- `Formas::distintos_por_rama`: E₁ − E₂ es un polinomio en r = e^(−π/2) cuyos coeficientes son enteros
  gaussianos y enteros de rama K. Si algún coeficiente de r^b, con b ≠ 0, seguro que no se anula
  (una constante, o c·K con K ≠ 0), la diferencia no es múltiplo de 4, porque r = i^i es trascendente
  (Gelfond–Schneider). También vale para dos «casi» que difieren en X(H₁) − X(H₂) con H₁ − H₂ de ese
  tipo.
- K ≠ 0 consta cuando |Re E| > 2 está demostrado: un normal grande, o un astronómico con la fase
  conocida.
- **Cotas inferiores nuevas:** a(14) ≥ 19606, a(15) ≥ 51429, a(16) ≥ 136001 y a(17) ≥ 362017. Los
  valores no cambian.
- Pares separados así: 1, 7, 44 y 228 en n = 14..17. Pares que los números no distinguen: 0, 2 y 31
  en n = 15, 16 y 17 (antes 1, 4 y 43).
- **Corregido antes de publicar:** las etiquetas de los símbolos K, 2^20000 + 4^n, se diferenciaban
  en menos de 2^64 con n pequeño, y la regla podía confundir un K con otro. Ahora son
  2^20000 + (n + 1)·2^10000 y se decodifican sin ambigüedad.
- Prueba `distintos_por_entero_de_rama`: cuatro casos (K ≠ 0, K desconocido, b = 0 y dos K que
  podrían cancelarse). Detecta las tres mutaciones probadas. 142 pruebas en verde.

### Añadido: a(17) = 364049; corregidos a(14), a(15) y a(16)

| n | valor antes | valor ahora | horquilla demostrada ahora | normales + monstruos |
|---|---|---|---|---|
| 14 | 19620 | **19619** | 19605 – 19619 | 19589 + 30 |
| 15 | 51500 | **51491** | 51425 – 51491 | 51356 + 135 |
| 16 | 136497 | **136448** | 135993 – 136448 | 135871 + 577 |
| 17 | — | **364049** | 361988 – 364049 | 361705 + 2344 |

Las horquillas anteriores eran correctas. Con 256 y 512 bits sale lo mismo, el contraste da los
mismos valores en n = 2..17 y Ada, la misma partición de monstruos en n = 12..17.

- **Cómo se detectó:** el primer n = 17 salió INESTABLE (cambiaba con la precisión), con 454
  normales sin separar y 6 clases menos en Ada que en Rust.
- **Enteros de rama simbólicos** (`Formas::lambda_simbolico`): Λ = E − 4K con K símbolo entero cuando
  k no se puede calcular. Dos exponentes con la misma parte real formal, (E + conj E)/2, comparten K.
  Demuestra ((i^i)^B)^i = ((i^B)^i)^i para todo B. Sustituye a los símbolos por monstruo.
- **Precisión a medida** (`afinar`, `bits_abs`): los normales con |E| > 2^256 se reevalúan desde la
  forma. En n = 14 uno pasaba por monstruo.
- **Ceros exactos** (`Formas::es_real`, `es_imaginario`): Im E = 0 sin radio si conj E = E.
- **Opacos con tamaño:** si toda la franja de Im E es gigante se sabe que i^Y es casi 1 o doble; antes
  quedaba libre.
- **Cota inferior:** se aparta el mínimo de normales dudosos (`apartar`), no todos sus vecinos. Un
  solo valor chocaba con 4706.
- **Rigor:** un normal con Im E imprecisa se compara con todos, no solo con la ventana de vecinos.
- **Ada:**
  - Petición `? <torre> <torre>`: comprueba una igualdad como identidad, con números al azar en la
    parte que no se puede evaluar. Confirma 1, 6, 24 y 109 fusiones en n = 14..17.
  - Avisa si Rust trata como monstruo algo que Ada sabe evaluar.
- **Velocidad:** las dos precisiones y el contraste van en paralelo y comparten la evaluación a
  524 288 bits; `compare` ya no copia valores (7 %). n = 15 con contraste: de unos 140 s a 80 s, y a
  61 s con la precisión a medida. n = 17 con contraste: 40 minutos y 4 GB.
- Comando nuevo `bforthen torre <prefija> [bits]`: clasifica una torre y sus subtorres.
- Quedan pares de monstruos que los números no distinguen: 1, 4 y 43 en n = 15, 16 y 17.
- Pruebas: 141 en verde (nuevas: enteros simbólicos, torre suelta, `apartar`, sustitución en Ada).

### Añadido: contraste independiente de los monstruos en Ada

- **`verify/ada/bforthen_torres.adb`** (Ada 2022, solo biblioteca estándar): recibe las torres escritas
  y las evalúa desde cero. No comparte código, bolas ni formas exactas con `torres.rs`.
  - Coma flotante propia de 1024 bits; agrupa los valores por huella numérica.
  - Cubre también opacos, dobles y libres, que el detector de sospechosas no ve.
  - Es heurístico (tolerancias): busca errores, no demuestra igualdades.
- **`core/src/ada.rs`**: compara las dos particiones y lista los pares que difieren. `torres` lo
  ejecuta siempre y lo tiene en cuenta en su resultado.
- **Resultado: misma partición, clase a clase.**

  | n | candidatos | clases en Rust | clases en Ada |
  |---|---|---|---|
  | 12 | 1 | 1 | 1 |
  | 13 | 5 | 5 | 5 |
  | 14 | 33 | 32 | 32 |
  | 15 | 159 | 149 | 149 |
  | 16 | 712 | 653 | 653 |

- Hubo dos discrepancias por el camino, y las dos eran fallos del programa Ada: comparar dos ceros
  exactos, y perder el factor iπ/2 al sumarlo a un logaritmo gigante (6 igualdades falsas en n = 16,
  refutadas a mano). Los valores a(14) = 19620, a(15) = 51500 y a(16) = 136497 no cambian.
- Pruebas (`tests/fase23.rs`): Ada reproduce OEIS hasta n = 9 con todas las torres, coincide hasta
  n = 14 y señala tanto un repetido sin fusionar como una fusión falsa. La de a(15) incluye el
  contraste. 139 en verde.

### Corregido: a(14) = 19620, a(15) = 51500 y a(16) = 136497 (más repetidos entre monstruos)

| n | valor antes | valor ahora | horquilla demostrada | ancho |
|---|---|---|---|---|
| 14 | 19621 | **19620** | 19604 – 19620 | 17 → 16 |
| 15 | 51505 | **51500** | 51420 – 51500 | 85 → 80 |
| 16 | 136530 | **136497** | 135967 – 136497 | 577 → 530 |

Las horquillas anteriores eran correctas. El contraste da los mismos valores nuevos, pero comparte
con el cálculo las reglas de los monstruos: por sí solo no detecta estos repetidos.

- **Causa:** (y^W)^a = (y^a)^W cuando y^W es casi 1, porque entonces su logaritmo es el principal. Las
  potencias con base «casi» no llevaban forma exacta y la igualdad se escapaba. En n = 14:
  (i^W)^i = (i^i)^W.
- **Símbolos** (`Formas::simbolo`): cada monstruo sin forma exacta recibe una letra propia. Solo se
  cancela consigo misma, así que demuestra igualdades como (i^Y)^i = (i^i)^Y sin conocer Y.
- **Detector de sospechosas** (`Termino::sospechosas`): pares de monstruos que los números no
  distinguen y cuya igualdad no está demostrada. `torres` los escribe como AVISO.
  - Comprobado quitando la regla nueva: avisa de 1 par en n = 14 y de 7 en n = 15.
  - No cubre opacos, dobles ni libres: de ellos no hay números que comparar.
  - Quedan 0 (n = 14), 1 (n = 15) y 4 (n = 16). A mano, cuatro de los cinco son distintos:
    E₁ − E₂ = 4k·e^(−π/2) con k ≠ 0, y e^(−π/2) es trascendente. El quinto (n = 16, formas
    conjugadas) sigue indeciso.
- `torres 16 256 contrastar`: 679 s, con n = 15 a la vez.
- 137 pruebas en verde (nueva: `simbolos_para_exponentes_desconocidos`).

### Corregido: a(15) = 51505 y a(16) = 136530 (no 51512 ni 136581), con horquillas más estrechas

| n | valor antes | valor ahora | horquilla antes | horquilla ahora | ancho |
|---|---|---|---|---|---|
| 14 | 19621 | 19621 | 19588 – 19621 | **19604 – 19621** | 33 → 17 |
| 15 | 51512 | **51505** | 51351 – 51512 | **51420 – 51505** | 161 → 85 |
| 16 | 136581 | **136530** | 135843 – 136581 | **135953 – 136530** | 738 → 577 |

Las horquillas anteriores eran correctas; los valores contaban repetidos. El contraste
independiente da los valores nuevos en n = 2..16.

- **Categoría «mini»** (`Val::Mini`): E = exp(l) con Re l ≤ −2⁵⁹. No es un valor enorme, sino
  1 + e^(−10³⁴). Antes se tomaba por astronómico de fase desconocida.
  - Reglas exactas para mini^normal y normal^mini, y comparación con las demás categorías.
  - En n = 14 eran 7 de los 19 «astronómicos». Los libres bajan de 20 a 16 (n = 15) y de 146 a
    98 (n = 16).
- **Igualdades nuevas demostradas:** los minis y los libres llevan ahora forma exacta. Los 7 pares
  de n = 15 son (i^W)^i = (i^i)^W = e^(−πW/2), con W diminuto: el logaritmo principal de i^W es
  W·iπ/2.
- **Cota inferior nueva** (`cota_inferior`): tamaño de un conjunto de valores demostrados distintos
  dos a dos, elegido de forma voraz. Sustituye a «valor − indecisos».
- **Rigor:**
  - Opaco frente a astronómico daba siempre «distinto». Ahora exige que |Im E| del astronómico
    quede fuera de la franja.
  - Si la base es exactamente 1 lo decide la forma, no que la bola contenga el 0.
  - Al ignorar la parte real desconocida de una base astronómica se exige ln|Im E| > p + 16
    (antes 64, menos que la precisión declarada).
  - La comparación de un casi con E₀ incluye el tamaño máximo de la perturbación.
- Lo que sigue limitado: los 50 libres de «nivel 3» de n = 16 salen todos de un doble o de otro
  libre. Combinar dos monstruos exige n ≥ 24.
- Tiempo de `torres 16 256 contrastar`: 778 s, con la ejecución de n = 15 a la vez.
- Pruebas: a(14) y a(15) con las cotas nuevas, y `cota_inferior` contra fuerza bruta en 2000
  grafos. 136 en verde.

### Añadido: producto por NTT en Zig para números muy grandes

- **Zig** (`kernels/zig/ntt.zig`, nuevo): producto por transformada numérica módulo
  p = 2⁶⁴ − 2³² + 1.
  - Un solo primo con dígitos de hasta 24 bits, en lugar de los tres primos previstos: cada
    coeficiente es exacto y no hace falta CRT.
  - Mariposas de base 4 (la raíz cuarta de la unidad es ±2⁴⁸, un desplazamiento) y longitudes
    2^k y 3·2^k. Sin tablas ni memoria propia.
  - a·a ahorra una de las tres transformadas.
  - Umbrales medidos: 2500 limbs u64 (160 000 bits) para el producto y 1250 (80 000) para el
    cuadrado. Por debajo sigue Karatsuba.
- **Rust** (`bigint.rs`): `Nat::mul_zig` permite forzar el algoritmo (`Alg`) en pruebas y medidas.
- **Bolas** (`bola.rs`), solo por encima de 4096 bits, salvo el último punto:
  - Los términos de Taylor de `exp` y `sin_cos` llevan solo los bits que influyen en la suma.
  - π y ln 2 redondean T y B·Q antes de dividir: B·Q tenía varias veces más bits de los
    necesarios.
- Medido a 524 288 bits, mismo radio. «Sin NTT» lleva ya los cambios de `bola.rs`:

  | | Antes (con NTT) | Sin NTT | Todo |
  |---|---|---|---|
  | π | 4,1 s | 1,4 s | **1,2 s** |
  | ln 2 | 6,6 s | 2,1 s | **1,2 s** |
  | `exp` | 9,7–11,3 s | 9,4 s | **5,4 s** |
  | `sin_cos` | 11,0–13,8 s | 12,9 s | **7,5 s** |

  «Antes (con NTT)»: la NTT ya activa, sin los cambios de `bola.rs`.
- `medir`, producto de 524 288 bits: 9,7 ms (Karatsuba) → 5,2 ms (NTT), misma huella (dos filas
  nuevas). Las huellas anteriores no cambian.
- `torres 16 256 contrastar`, versión vieja y nueva a la vez: 893 s → **670 s (1,33×)**; la pasada
  de 256 bits, 491 s → 282 s. Mismos resultados.
- `torres 15 256 contrastar`: 168 s → 161 s. Una sola ronda, cerca del ruido.
- Prueba `producto_ntt_igual_a_karatsuba` (fase22): 120 pares de tamaños, cuadrados y
  (2^k − 1)² hasta k = 6 500 000. Se detectan los cinco mutantes probados; uno, el acarreo de la
  reducción, ya lo rechaza la comprobación en compilación.

### Cambiado: π y ln 2 por *binary splitting*

- `bola.rs`, `atan_inv`: atan(1/m) y atanh(1/m) se suman de forma exacta como T/(B·Q).
  - Hojas (qⱼ, 2j + 1, 1), con q₀ = m y qⱼ = ∓m²; las mitades se combinan con el producto de
    Karatsuba de Zig.
  - Cota del resto: 2/m^(2N+1).
  - Sustituye a la serie con divisiones entre m², que era cuadrática; sigue habiendo una sola
    copia.
- Medido (A/B, mismo radio):

  | Precisión | π antes | π ahora | ln 2 antes | ln 2 ahora |
  |---|---|---|---|---|
  | 131 072 bits | 5,1 s | **0,23 s** | 5,7 s | 0,38 s |
  | 262 144 bits | 19,6 s | **0,84 s** | 22,4 s | 1,4 s |
  | 524 288 bits | — | 3,2 s | — | 5,6 s |

- `torres 16 256 contrastar`: 1038 s → 942 s (pasada de 256 bits: 628 s → 505 s), mismos
  resultados.
- `torres 15 256 contrastar`: sin cambio medible (153–157 s frente a 153–154 s, A/B
  intercalado). A esas precisiones π apenas pesa.
- La prueba de bolas mata tres mutantes del *splitting*: unión sin Q_d, la mitad de términos y
  el signo de qⱼ cambiado.
- Lo que queda de la evaluación a 524 288 bits (~345 s) son los ~1800 productos completos de
  cada exp y sen/cos.

### Añadido: a(16) con horquilla [135843, 136581] y bolas rápidas a gran precisión

- **Escalada dirigida** (`torres.rs`, `escalate_far`):
  - Se aplica a dos normales gigantes que ni 16384 bits ni la partición E₀ + δ separan.
  - Evalúa ambas formas una sola vez con log₂|E| + 256 bits, redondeado a potencia de 2, hasta
    2^20.
  - El veredicto se guarda por par de formas escritas, así la pasada con 2p bits y el contraste
    lo reutilizan.
- **a(16):** de los 2 normales sin separar, el de |E| ≈ 2^504 581 queda **demostrado distinto**
  a 524 288 bits (468 s). El otro, con |E| ≈ 2^402 000 000, sigue indeciso.
  - En los dos, las formas son conjugadas y E₁ − E₂ es real.
  - Horquilla **135843 ≤ a(16) ≤ 136581**.
  - Contraste igual: 1 par sin separar, el mismo indeciso.
  - `torres 16 256 contrastar`: 17 minutos.
- **Bolas** (`bola.rs`):
  - π (Machin) y ln 2 (atanh 1/3) con `atan_inv`: cada potencia se obtiene dividiendo entre m²,
    que ocupa un limb. Antes era un producto completo: más de 100 000 productos de 524 288 bits.
  - `exp` y `sin_cos` con reducción s ≈ √wp por encima de 4096 bits (Brent). Por debajo, el s de
    siempre.
  - `Real::div` desplaza el dividendo solo lo necesario para p + 2 bits de cociente.
  - Las constantes en caché se guardan con un margen de p/16: las peticiones crecientes ya no
    las recalculan.
  - Medido:
    - π a 131 072 bits: 8,0 s → 4,3 s.
    - `exp` a 131 072 bits: 6 s → 1 s.
    - `torres 15 256 contrastar`, A/B intercalado: 178 s → **139 s (1,29×)**, mismos resultados.
    - Prueba de a(15): 40 s → 27 s.
  - Huellas de `medir` sin cambios.
- Prueba nueva `bolas_a_gran_precision_contienen_las_de_siempre` (fase22):
  - Compara π con 4·atan(1) y ln 2 con ln(3/2) + ln(4/3), por caminos independientes.
  - Comprueba exp y sen/cos con argumento 349 750, y la división.
  - Mata tres mutantes: signos de la serie, atanh/atan cambiados y división corta.

### Añadido: A198683 a(16) = 136581, enteros grandes en Zig, tercera vía Fortran y regla «nunca fusionar sin demostración»

- **a(16) = 136581**, horquilla demostrada **[135842, 136581]** (`torres 16 256`, 187 s con
  256 bits, 386 MB; igual con 512 bits):
  - 238 619 candidatos, 102 038 igualdades demostradas y 4221 casi-igualdades separadas.
  - 737 monstruos: 282 astronómicos, 213 opacos, 146 libres, 38 dobles, 32 «casi 1» y
    26 «casi normal».
  - 2 normales sin separar, contados como distintos (regla de rigor de abajo).
  - Libres por motivo: 64 de nivel 3, 35 de fase indecidible, 14 con cota demasiado grande,
    11 con franja de opaco demasiado ancha, 11 con perturbación insuficiente, 6 con fase de
    base astronómica indecidible y 5 con parte imaginaria demasiado pequeña.
  - Contraste independiente: también **136581** (135 844 claves = 135 842 clases + los 2
    indecisos; 3253 vecinas separadas; los 2 pares sin separar son esos mismos 2). Tarda 245 s
    y usa 566 MB de pico.
- **Contraste 6,0× más rápido**:
  - Causa: las clases con |Im E| fuera del rango de f64 daban ±∞ y rompían la ventana de
    vecinas (∞ − ∞ no es mayor que nada), así que cada una se comparaba con todas las demás.
  - Arreglo: ahora se comparan aparte, entre sí y con las finitas de |Im E| > 10³⁰⁰.
  - Medido en `torres 15 256 contrastar`: 608 s → 101 s, mismos valores. Las escaladas pasan
    de 56 056 a 4780 en n = 15, y de 514 a 16 en n = 14 (las demás eran pares gigante–normal
    inútiles).
  - El de n = 16 no terminaba en 3 horas (parado con 1,8 GB) y ahora tarda 4 minutos.
  - «¿Igual?» exige ahora que los pares sin separar del contraste coincidan con los indecisos
    del cálculo principal, en lugar de exigir 0.

- **Zig** (`kernels/zig/bignum.zig`, nuevo):
  - `zk_nat_mul`: limbs u64 con productos u128, y Karatsuba desde 24 limbs u64; los operandos
    desequilibrados van por bloques.
  - `zk_nat_divrem`: algoritmo D de Knuth. Sustituye a la división larga bit a bit de Rust, que
    se borró (una sola copia).
  - Rust (`bigint.rs`) llama al kernel desde 8 limbs u32 (umbral medido) y reutiliza la memoria
    de trabajo con un búfer por hilo. Reservarla en cada llamada costaba ~300 ns y anulaba la
    ganancia en números pequeños.
  - Medido:
    - `medir`, producto de 16384 bits: 57 µs frente a 226 µs del escolar de Rust (4,0×), misma
      huella.
    - `torres 14 256 contrastar`, A/B intercalado: 110 s → 55 s (2,0×), misma memoria (85 MB) y
      mismos resultados.
    - Pruebas de A198683 (fase21): 15,6 s → 8,5 s; la de a(15) (ignorada por defecto),
      63 s → 40 s.
  - Las huellas de todos los kernels anteriores de `medir` no cambian. Las filas nuevas usan su
    propio generador para no alterar las entradas de las demás.
- **Fortran** (`cfverify.f90`, petición `TI <n>`): tercera vía de A198683 en `complex(16)`, sin
  bolas ni formas.
  - Coincide con OEIS hasta n = 11, con 0 dudosos y separación mínima de 1,6·10⁻¹⁶.
  - En n = 12 da 2922: hay pares que coinciden en más de 24 cifras (y 2 incluso en más de 31),
    que real(16) no puede separar. Probablemente explica la vieja duda 2919/2926 de OEIS.
  - Rust: `fortran::torres`, la línea «tercera vía» de `bforthen torres` y una prueba.
- **Rigor** (`torres.rs`):
  - Un valor normal que nada separa de otro (formas distintas, sin escalada ni partición
    E₀ + δ que valgan) ya no se fusiona: cuenta como distinto e indeciso.
  - Lo mismo para un `Igual` solo numérico entre monstruos, en el cálculo y en el contraste.
  - Apareció en n = 16: normales con |E| > 10³⁰⁸ y radio mayor que el periodo 4 se habían
    fusionado sin demostración (3 en la primera pasada; con la regla quedan 2 sin separar). En n ≤ 15 no cambia nada, porque no había ninguno.
  - La columna «sin demostrar» de `torres` pasa a llamarse «sin separar».
- Pruebas: `tests/fase22.rs` (producto Zig contra escolar, división de Knuth, tercera vía
  Fortran), con mutaciones comprobadas en los dos kernels.

### Añadido: A198683 hasta a(15) = 51512, con horquilla demostrada [51351, 51512]

- Rust (`torres.rs`):
  - **Partición E₀ + δ** (`split`, `casi_cmp`) para las casi-igualdades que ni 16384 bits
    separan.
    - Los términos c·X(F) con |X(F₀)| < 2^(−16384) son la perturbación δ = exp(L), con L
      calculado a 1024 bits.
    - X(F₀ + δ) = X(F₀)·(1 + iπ/2·δ + O(δ²)) la propaga hacia fuera. Si hay varias, se queda la
      dominante por más de e^64 y el resto va al radio de L.
    - Con la misma forma exacta de E₀, los valores difieren justo en δ₁ − δ₂, y son distintos si
      los L se separan (en módulo o en fase).
    - Separa 8 pares de n = 15 con δ ≈ 10^(−150000).
  - **Valor libre**: un candidato que cae fuera del método ya no detiene el cálculo. Se guarda
    sin afirmar nada (solo cómo se construyó), toda comparación con él es indecidible y cuenta
    como indeciso, así que la horquilla sigue siendo rigurosa. Se anota el motivo.
  - `band_abs` devuelve `Option`: una franja de opaco demasiado ancha provocaba un pánico; ahora da
    un valor libre.
  - **Caché compartida** de evaluaciones de formas por precisión (por hilo; se vacía al empezar
    cada cálculo), en `escalate`, `decide_k` y el contraste.
    - Medido en `torres 14 256 contrastar`: 262 s → 108 s (2,4×), con 84–85 MB de memoria pico y
      resultados idénticos.
    - n = 15 a 256 bits: 368 s → 84 s.
- CLI: `torres` agrupa los tipos de monstruo con su recuento, lista los motivos de los libres y
  limita los supuestos a 12 líneas por nivel.
- Resultado:

  | n | a(n) | Horquilla demostrada | Clases normales | Monstruos | Igualdades sin demostrar |
  |---|---|---|---|---|---|
  | 15 | **51512** | **51351 – 51512** | 51351 | 161 | 0 |

  - 90 254 candidatos.
  - 38 742 igualdades demostradas por forma exacta.
  - 443 casi-iguales separadas.
  - Monstruos: 74 astronómicos, 43 opacos, 10 «casi 1», 5 «casi normal», 9 dobles y 20 libres.
  - Contraste independiente: también 51512 (56 056 vecinas separadas, 0 sin separar, 0 sin
    evaluar; 23 min, 371 MB).
- Pruebas:
  - Nueva `a198683_a15_con_horquilla_rigurosa`, marcada `#[ignore]` (1 min en release).
  - 130 pruebas en verde y clippy sin avisos.

### Añadido: A198683 hasta a(14) = 19621, con horquilla demostrada [19588, 19621]

- Rust (`torres.rs`): categorías de valores generalizadas para el nivel 3.
  - **Opaco** con franja [lo, hi] para Im E (antes, solo simétrica). Se propaga por cualquier
    potencia con un valor normal: opaco^w, z^opaco, y base astronómica elevada a ±i.
  - **«Casi E₀»**: E = E₀ + δ con E₀ conocido (bola y forma exacta) y δ = c·δ_base ≠ 0
    doblemente pequeño. Se propaga en (casi)^w y z^(casi); se compara por E₀, por c (misma base)
    o por κ (bases distintas).
  - Base «normal» con |E| > 2¹¹⁰⁰: Re E mod 4 no se puede calcular. El resultado es un opaco con la
    franja desplazada, Im E ∈ Re(c)·Im E_z ± 2|Im c|.
  - Cortes de rama exactos (`decide_k`): si las bolas no deciden k, se usa la forma (constante:
    k exacto, y Re Λ = 2 vale porque arg = π) o se reevalúa con más bits, solo si cabe en 16384.
  - **Horquilla**: cada monstruo con comparaciones indecidibles puede coincidir, como mucho, con una
    clase. `Termino::indecisos` da la cota inferior demostrada, a(n) ≥ valor − indecisos.
  - Rigor: dos astronómicos solo se dan por iguales con bolas estrechas (con la fase desconocida,
    que se solapen no prueba nada).
  - Velocidad: caché de ln|Im E| por valor astronómico, y salida inmediata cuando la incertidumbre
    de la fase ya es ≥ π. n = 14 pasó de no terminar en 30 min a 29 s.
- Rust (`bola.rs`): `sin_cos` devuelve `None` si la incertidumbre es ≥ π o el argumento pasa de 2²⁰
  bits; `round_mid_to_int` devuelve `Option` (`None` para centros de más de 2²⁴ bits, y 0 directo si
  |x| < ½). Antes, reducciones de argumentos astronómicos pedían de 192 GB a 7,8 TB de memoria.
- Resultado:

  | n | a(n) | Horquilla demostrada | Clases normales | Monstruos | Igualdades sin demostrar |
  |---|---|---|---|---|---|
  | 13 | 7541 | 7540 – 7541 | 7536 | 5 | 0 |
  | 14 | **19621** | **19588 – 19621** | 19588 | 33 | 0 |

  En n = 14: 34 398 candidatos, 14 777 igualdades demostradas por forma exacta y 18 casi-iguales
  separadas con más bits. Los monstruos son 19 astronómicos, 8 opacos, 3 dobles, 2 «casi 1» y
  1 «casi normal». El contraste independiente también da 19621 (514 vecinas separadas, 0 sin
  separar, 0 sin evaluar).
- CLI: `torres` muestra la horquilla y los tipos de monstruo; el contraste, las clases sin evaluar.
- Pruebas: a(14) = 19621 con horquilla [19588, 19621] y 0 igualdades sin demostrar. 130 pruebas,
  clippy limpio. Tiempo: 29 s hasta n = 14 (256 bits) y 230 s el contraste.
- Lenguajes: todo en Rust. Zig, C, Fortran, ASM y SPARK sin cambios.

### Añadido: a^a^…^a con formas exactas (8 sucesiones de OEIS reproducidas); sin término nuevo

- Rust: `potencias.rs` y `bforthen potencias <base> [n]`. Para base real positiva vale (xʸ)ᶻ = x^(yz),
  así que no hay cortes de rama y la igualdad se decide **sin aritmética numérica**: si v = a^E y
  E = a^S, entonces S(a) = 0 y S(z^w) = S(z) + a^(S(w)). Cada S es una suma de potencias a^(Sⱼ), es
  decir un número en base a cuyas posiciones son a su vez S. La forma canónica se obtiene llevando
  los acarreos (a copias de a^S dan una de a^(S+1)); dos valores son iguales si y solo si las formas
  coinciden, y eso es una demostración. Las formas se internan: comparar es comparar enteros.
- Comprobado contra OEIS, sin una sola discrepancia: A002845 (a = 2), A003018 (3), A003019 (4),
  A145545 (5), A145546 (6), A145547 (7), A145548 (8) y A145549 (9). Todos los términos hasta
  n = 16 de las 8 sucesiones en menos de 1 s; base 3 comprobada hasta a(21) = 23 327 249 en 72 s.
- **Sin término nuevo, por memoria** (medido: 157–182 bytes por forma; 607 MB en n = 19, 3,6 GB en
  n = 21, factor 2,66 por nivel):

  | Sucesión | Conocidos | Primer desconocido | Clases | Memoria |
  |---|---|---|---|---|
  | A003018 (a = 3) | a(23) | a(24) | 4,4·10⁸ | ~62 GB |
  | A145545 (a = 5) | a(23) | a(24) | 6,8·10⁸ | ~95 GB |
  | A145547 (a = 7) | a(24) | a(25) | 2,0·10⁹ | ~275 GB |
  | A002845 (a = 2) | a(31) | a(32) | 2,5·10¹⁰ | ~3,5 TB |

  Aquí el límite es la memoria, no la precisión ni el tiempo: no es el terreno de Bforthen. Lo que
  queda es una comprobación independiente y rápida de 8 sucesiones, con demostración.
- Pruebas: las 8 bases contra los términos de OEIS, y el acarreo de base 2 (a(3) = 1, frente a 2 en
  base 5). 129 pruebas, clippy limpio.
- Lenguajes: todo en Rust. Zig, C, Fortran, ASM y SPARK sin cambios.

### Añadido: contraste independiente de A198683 (a(13) = 7541 se sostiene)

- Rust: `torres::contrastar` y `bforthen torres <n> <bits> contrastar`. Otro camino de cálculo:
  primero agrupa todos los candidatos por clave exacta (forma salvo múltiplo de 4, sin mirar las
  bolas); después evalúa cada clase desde su forma con 1024 bits (no con las bolas
  incrementales); por último exige que toda pareja de clases vecinas quede separada, subiendo
  hasta 16384 bits.
- Resultado: los mismos valores en n = 2..13. En n = 13 hay 7536 claves de valores normales y 5
  astronómicos, en total **7541**; 406 pares vecinos se separan subiendo bits y ninguno queda sin
  separar. 91,6 s.
- Corregido gracias al contraste: en n = 13 hay exponentes de hasta 10⁶⁰, que desbordaban i128,
  y esos valores se quedaban sin forma exacta. Las formas usan ahora los enteros grandes propios
  (`Int`); el resultado principal no cambia (7541), pero ahora todo valor normal tiene forma.
- `bola.rs`: `to_f64` devolvía NaN para 0·2¹¹⁰⁰; las ordenaciones usan `total_cmp`.
- Pruebas: contraste hasta n = 11. 128 pruebas, clippy limpio.
- Lenguajes: todo en Rust. Zig, C, Fortran, ASM y SPARK sin cambios.

### Añadido: igualdades demostradas en A198683; corregido a(13) = 7537 → 7541

- Rust: `formas.rs`. Cada exponente E se guarda también como forma exacta c₀ + Σ cⱼ·X(Fⱼ)
  (X(F) = exp(iπ/2·F), coeficientes enteros gaussianos, formas internadas). Reglas exactas:
  X(a + F) = iᵃ·X(F) para a entero (y X(0) = 1), X(F)·X(G) = X(F + G) y
  E(z^w) = X(E_w)·(E_z − 4k), con k decidido por las bolas. Dos valores con la misma forma salvo un
  múltiplo de 4 son iguales: **demostrado**.
- Resultado: todas las fusiones hasta n = 13 quedan demostradas (5683 en n = 13). Ninguna se queda
  en «iguales según las bolas».
- **Corrección**: 5 pares de n = 13 que 256 y 512 bits daban por iguales son casi-igualdades, por
  ejemplo X(i·X(i·X(−i·X(−i)))) ≈ 1 − 10⁻¹²⁹⁹. Reevaluados desde la forma exacta con precisión
  creciente (1024 … 16384 bits), las bolas se separan. a(13) pasa de 7537 a **7541**. Lección:
  repetir con el doble de bits no basta para dar dos valores por iguales; ahora solo se fusiona
  con forma exacta, y lo que las bolas no separan se reevalúa con más bits.
- También se demuestran con formas el «c = i exacto» del valor opaco (antes era un supuesto) y que
  el valor «casi 1» difiere del normal que a 256 bits parecía 1. Queda **un solo supuesto**: el
  valor opaco M^i, de fase indecidible, distinto de los 7032 valores de su franja de módulo (si
  coincidiera con uno, a(13) = 7540).
- CLI: `torres` muestra igualdades demostradas, sin demostrar y casi-iguales separadas.
- Pruebas: reglas de las formas, y a(13) = 7541 con 0 igualdades sin demostrar, 5 casi-iguales y
  1 supuesto. 127 pruebas, clippy limpio. Tiempo: 10,6 s hasta n = 13 (antes 10,8 s).
- Lenguajes: todo en Rust. Zig, C, Fortran, ASM y SPARK sin cambios.

### Añadido: aritmética de bolas y OEIS A198683 hasta a(13)

- Rust: `bola.rs`, reales y complejos de precisión arbitraria con cota de error demostrada, sobre
  los `Nat`/`Int` propios (sin dependencias). Suma, producto, división, raíz, exp, ln, seno y
  coseno (con reducción de argumentos de 113 bits), atan, atan2 y las constantes π (Machin) y ln 2.
  Si algo no se puede decidir (signo de una bola que contiene el 0, corte de rama), devuelve
  `None` en lugar de un valor dudoso. `bigint.rs`: `Nat::shr`.
- Rust: `torres.rs` y el comando `bforthen torres [n] [bits]`, que calcula OEIS A198683 (valores
  distintos de i^i^…^i con todos los paréntesis). Cada valor se guarda por su exponente E (valor =
  exp(iπ/2·E)); E(z^w) = exp(iπ/2·E_w)·(E_z − 4k). Los valores con |E| astronómico se guardan por
  ln E, y lo que no se puede decidir se anota como supuesto. El cálculo se repite con el doble de
  bits y se exige el mismo resultado.
- Medido (hasta n = 13, 256 bits, 10,8 s):

  | n | 11 | 12 | 13 |
  |---|---|---|---|
  | OEIS | 1152 | 2926 | desconocido |
  | Prototipo con f64 | 1151 | 2914 | — |
  | Bforthen | 1152 | 2926 (sin supuestos) | 7537 (corregido después a 7541, ver arriba) |

  a(1..10) coinciden también. El supuesto de a(13): el valor M^i (M, el astronómico de n = 12)
  tiene la fase indecidible (depende de ~10³⁵ cifras); se supone distinto de los 7028 valores de su
  franja de módulo. Si coincidiera con uno, a(13) = 7536. Registro: `discoveries/terminos.log`.
- Pruebas: `tests/fase21.rs` (π, e y ln 2 con 100 decimales; identidades que deben contener el 0;
  cuadrantes y corte de rama; precisión creciente; a(1..12) de A198683). 125 pruebas, clippy limpio.
- Lenguajes: todo en Rust. Zig, C, Fortran, ASM y SPARK sin cambios. Revisado: Fortran real(16)
  no llega a los módulos astronómicos, pero puede servir de comprobación independiente para los
  valores normales (pendiente en el ROADMAP).

### Analizado: la construcción de Hopcroft y Kerr (2×n·n×n)

- Objetivo: construir directamente 2×5·5×5 = 40 (Hopcroft y Kerr, 1971) en lugar de buscarlo.
- El artículo no se pudo leer (el PDF de Cornell rechaza la descarga y la otra copia es un
  escaneo). Se dedujo la estructura: (3n² + n)/2 productos, 2 por índice y 3 por pareja de
  índices. Cada índice tiene un tipo (un par de rectas del plano, span{P, I − P}); una pareja se
  resuelve con 3 productos propios si y solo si los dos tipos comparten exactamente una recta.
  Con enteros solo hay 3 rectas compatibles ({e₁, e₂, e₁ + e₂}), así que la versión por parejas
  llega a n = 3; con más índices hacen falta coeficientes 1/(t_k − t_j) o cancelaciones entre
  parejas, como en el algoritmo publicado.
- Medido: la búsqueda en la orientación 5×2·2×5 (mismo rango) no llega a 40; 3×2·2×3 da 15 (el
  mejor conocido) y quedó en `discoveries/algoritmos.log`.
- Resultado: 2×5·5×5 sigue en 41. No se importa el algoritmo del catálogo (cero terceros).
- Lenguajes: ningún cambio de código (Zig, Rust, C, Fortran, ASM y SPARK sin tocar).
- Siguiente terreno elegido: OEIS A198683 (i^i^…^i), con a(13) desconocido. Ver ROADMAP.

### Probado y descartado: transiciones «plus» en la búsqueda general

- Prueba: la misma transición «plus» de la búsqueda simétrica
  (A⊗B⊗C + A′⊗B′⊗C′ = (A − A′)⊗B⊗C + A′⊗B⊗(C + C′) + A′⊗(B′ − B)⊗C′, que sube el rango en 1)
  en el paseo general de `flips.zig`, módulo 2. Para salir de las mesetas de las formas
  rectangulares, como hacen Kauers y Wood.
- Funciona: los esquemas siguen siendo correctos módulo 2 (prueba con «plus» cada 50 flips) y el
  paseo cambia (otro número de flips). Si es demasiado frecuente (cada 100 flips), 2×4×5 empeora
  de 33 a 34.
- Medido con `restringir`, semilla 7:

  | Forma | Sin «plus» | Meseta 2·10⁵, «plus» cada 2·10⁴ | Meseta 2·10⁷, cada 5·10⁴ | Meseta 2·10⁶, cada 2·10⁴ |
  |---|---|---|---|---|
  | 4×4×5, 60 s | 62 | 62 | 62 | 62 |
  | 3×4×5, 60 s | 48 | 48 | 48 | 48 |
  | 3×5×5, 60 s | 59 | 59 | 59 | 59 |
  | 2×4×5, 60 s | 33 | 33 | 33 | 33 |
  | 4×4×5, 600 s | 62 | — | 62 | — |
  | 3×4×5, 600 s | 48 | — | 48 | — |

  Sin ganancia, ni con 600 s (la duración de una tarea del modo autónomo). Se retiró todo el
  código (kernel, enlace y prueba); las huellas de `medir` son las de antes y quedan 119 pruebas.
- Conclusión: en estas formas, ni el punto de partida, ni las semillas, ni las «plus» cambian el
  resultado. Los récords que faltan (2×4×5 = 32, 4×4×5 = 61, 3×4×5 = 47) son de AlphaTensor y
  AlphaEvolve, con mucho más cálculo; 2×5×5 = 40 es la construcción de Hopcroft y Kerr (1971).
- Lenguajes: Zig, Rust y la prueba vuelven a su estado anterior. SPARK, Fortran, ASM y C no se
  tocaron.

### Añadido: variantes de un récord (paseo aleatorio de flips)

- Zig: `zk_flip_wander` en `kernels/zig/flips.zig`. Da `k` flips sobre los enteros desde un
  algoritmo y devuelve donde termina (con los mismos productos o menos). La escritura del
  resultado se comparte con `walk` (`writeOut`). Huellas de `medir` sin cambios.
- Rust: `zk::flip_wander`, `tensor::wander`. En `autonomo`: `VARIANTS`
  (`discoveries/variantes.log`), `integer_schemes`, `save_variant` y `restricted_seeds` (la
  restricción mira récords y variantes de las formas mayores).
- Comandos:
  - `bforthen variantes <n m p> [cuántas] [flips] [sem]`: guarda las variantes distintas,
    comprobadas con Brent y Fortran.
  - `restringir … k`: parte de la k-ésima restricción.
  - `simetrica`: guarda como variante un algoritmo con los mismos productos que el récord.
- Generadas: 8 variantes del 93 de 5×5×5 (2,3 s), 8 del 76 de 4×5×5 y 8 del 62 de 4×4×5.
  Antes, 6 búsquedas simétricas de 200 s (semillas 1 a 6) no pasaron de 96.
- Medido y descartado: rotar el punto de partida entre todas las restricciones. Se comparó, a
  60 s, contra partir siempre de la restricción de los récords con 4 semillas:

  | Forma | 4 semillas, una partida | 4 partidas, una semilla |
  |---|---|---|
  | 4×4×5 | 62, 62, 62, 62 (partida 65) | 62, 62, 62, 62 (partidas 64–65) |
  | 3×4×5 | 48, 48, 48, 48 (51) | 48, 48, 48, 48 (51) |
  | 3×5×5 | 59, 59, 59, 59 (67) | 59, 59, 59, 59 (65–66) |

  El modo autónomo parte de la restricción con menos productos, que ahora puede venir de una
  variante.
- Pruebas nuevas en `fase20.rs`: restricciones ordenadas y sin repetidos; paseos correctos,
  distintos según la semilla, y `None` si no caben. 119 pruebas, clippy limpio.
- Lenguajes:
  - Zig: función nueva.
  - SPARK: sin cambios. El paseo usa las mismas operaciones de factores que `selftest-spark` ya
    compara (0 discrepancias).
  - Fortran: comprueba cada variante con Brent.
  - ASM y C: no intervienen.

### Cambiado: la restricción, en 2 de cada 3 visitas

- Ejecución autónoma de 6 h completa (`autonomo 6 3` y `autonomo reanudar 3`): 19 ciclos, 0
  hallazgos nuevos, 0 errores, integridad 3 veces con 0 discrepancias. La segunda mitad ya corrió
  con los dos arreglos: 4×4×4 se queda en 49 (no en 50), y la alternancia por visitas reparte
  los puntos de partida.
- Comparación con 600 s en esa sesión (restricción frente a compuesto): 3×4×5 48 frente a 50 y
  50; 3×5×5 59 y 59 frente a 63; 4×4×5 62 frente a 63 y 63; 2×5×5 41 y 41 frente a 42; 2×4×5 33
  frente a 34 y 33. La restricción iguala o gana en todas (también en 2×5×5, donde con 120 s
  perdía por 1). Ahora parte de ella en 2 de cada 3 visitas, y del compuesto en la tercera.
- 117 pruebas, clippy limpio. Lenguajes: solo cambia Rust; Zig, ASM, C, Fortran y SPARK sin
  cambios.

### Corregido: alternancia del punto de partida y 4×4×4 sin simetría

- Sesión autónoma de 3 h (`autonomo 6 3`, primera mitad): 0 hallazgos. 2×5×5 = 41 y
  3×5×5 = 59 se repiten; integridad 2 veces, 0 discrepancias.
- La alternancia era al azar y salió 6 a 2 a favor del compuesto; con él, 3×4×5 se quedó en 50
  (48 con la restricción) y 4×4×5 en 63 (62). Ahora alterna por visitas a cada forma, sin azar.
- 4×4×4 usaba la búsqueda simétrica Z₃ y se quedaba en 50 (dos tareas de 600 s), peor que el 49
  compuesto. La simetría queda solo para 3×3×3 y 5×5×5; sin ella, 4×4×4 llega a 49 en 120 s
  desde los dos puntos de partida (restricción 53 y compuesto 49).
- 117 pruebas, clippy limpio. Lenguajes: solo cambia Rust; Zig, ASM, C, Fortran y SPARK sin
  cambios.

### Añadido: formas rectangulares nuevas y aviso de posible récord

- Cinco formas en la rotación del modo autónomo (`autonomo::SHAPES`, ahora 18): 2×3×5, 2×4×5,
  2×5×5, 3×4×5 y 3×5×5. Primeros resultados (`bforthen restringir`, 120 s, todos con Brent y
  Fortran): **2×3×5 = 25** (el mejor conocido), 2×4×5 = 33 (32), 2×5×5 = 41 (40), 3×4×5 = 48 (47)
  y 3×5×5 = 59 (58).
- Cambiado: el modo autónomo ya no parte del algoritmo con menos productos, sino que alterna
  entre la restricción y el compuesto. Medido con 2 semillas (7 y 11) y 120 s:

  | Forma | Restricción (partida) | Compuesto (partida) |
  |---|---|---|
  | 2×3×5 | 25 (28) | 25 (26) |
  | 2×4×5 | 33 y 33 (38) | 34 y 34 (34) |
  | 2×5×5 | 42 y 42 (49) | 41 y 41 (44) |
  | 3×4×5 | 48 y 48 (51) | 50 y 50 (50) |
  | 3×5×5 | 59 y 59 (67) | 61 y 63 (64) |

  Con la regla anterior (la de menos productos), siempre partía del compuesto, que pierde en 3
  de las 5 formas.
- `discoveries/posibles-records.log`: cuando un algoritmo demostrado baja del mejor conocido,
  el modo autónomo y los comandos `matrices`, `simetrica` y `restringir` lo anotan como
  **posible** récord, que hay que contrastar con el catálogo antes de anunciarlo. El resumen dice
  «POSIBLE RÉCORD» en lugar de «¡MEJORA EL MEJOR CONOCIDO!».
- Prueba nueva en `fase20.rs` (todas las formas de la rotación tienen un mejor conocido; el aviso
  sale solo por debajo de él): 117 pruebas, clippy limpio.
- Lenguajes: cambia Rust (orquestación). Fortran comprueba con Brent cada forma nueva sin
  cambios (arreglos dinámicos), y el kernel Zig ya admite dimensiones hasta 5. SPARK, ASM y C no
  intervienen.

### Corregido: «mejor conocido» contrastado con el catálogo público

- La tabla `tensor::best_known` estaba escrita de memoria. Contrastada con el catálogo de
  Sedoglavic (fmm.univ-lille.fr, 2026-12-08): **4×4·4×4 es 48, no 49** (AlphaEvolve 2025 con
  complejos; Dumas, Pernet y Sedoglavic 2025 sin complejos). Las otras 13 cifras coinciden.
  Bforthen sigue en 49 en esa forma, así que ya no cuenta como «igual al mejor conocido».
- Añadidas formas rectangulares del catálogo: 2×3×5 = 25, 2×4×5 = 32, 2×5×5 = 40, 3×4×5 = 47 y
  3×5×5 = 58 (todavía fuera de la rotación del modo autónomo).
- Efecto en el modo autónomo: 4×4×4 vuelve a la rotación de matrices, junto a 4×4×5.
- Prueba nueva en `fase10.rs`. 116 pruebas, clippy limpio. Lenguajes: solo cambia Rust (una
  tabla de datos); Zig, ASM, C, Fortran y SPARK no intervienen en ella.

### Ejecución autónoma de 6 h completa

- `bforthen autonomo 6 3` y `autonomo reanudar 3`: 20 ciclos, 1 hallazgo (**4×5×5 = 76**),
  0 errores, integridad ASM contra SPARK 3 veces con 0 discrepancias. 4×4×5 se queda en 62 en sus
  12 tareas de matrices (unos 112 minutos).

### Récord: 4×5×5 con 76 productos (el mejor conocido)

- Sesión autónoma de 3 h (`bforthen autonomo 6 3`), la primera que parte de la restricción de
  récords mayores: en el ciclo 3, **4×5×5 bajó de 78 a 76** en 374 s (8 003 940 531 flips mod 2,
  partida 84, 8 de 8 levantados con signos ±1). DEMOSTRADO: Brent 10 000/10 000 y Fortran.
  Iguala el mejor conocido.
- 4×4×5 sigue en 62 (mejor conocido 61): 7 tareas de 600 s en la sesión, y 300 s más partiendo
  del 76 restringido (65 productos), todas en 62.
- Resto de la sesión: 0 hallazgos nuevos en sucesiones, minería, fracciones, redes y evolutiva;
  integridad ASM contra SPARK 2 veces, 1 068 069 casos, 0 discrepancias.
- Lenguajes: sin cambios de código. Fortran comprobó el 76 (Brent) al registrarlo; SPARK, Zig,
  ASM y C no cambian, y la comprobación cruzada sigue en 0 discrepancias.

### Añadido: la traspuesta de la búsqueda simétrica, demostrada en SPARK y comparada con Zig

- `Bforthen.Factors.Transpose` (Ada/SPARK): referencia demostrada de `transpose` de
  `kernels/zig/flips.zig`. La búsqueda simétrica guarda la tercera matriz traspuesta y la vuelve a
  trasponer al escribir cada algoritmo. Contrato: el bit K del resultado es el bit
  (K mod N)·N + K / N del original, sin bits a partir de N². `Lemma_Involution`: trasponer dos veces
  deja la matriz igual, que es lo que hace σ³ = identidad. `Lemma_Set_Bit` es el lema fantasma
  que necesita el invariante del bucle.
- `gnatprove`: **169/169** comprobaciones (antes 141), sin justificaciones. Mutación: si la
  traspuesta copia el bit en lugar de trasponerlo, la prueba falla.
- Protocolo de `bforthen-spark`: petición `T x n`. `zk_transpose` (Zig) la expone y
  `selftest-spark` compara las dos: todas las matrices 1×1 a 4×4 (66 066 máscaras) y aleatorias
  5×5, como operación «traspuesta simétrica (Zig)». 1 068 069 casos, 0 discrepancias. Mutación: con
  la traspuesta de Zig estropeada aparecen los fallos (`T 2 2: SPARK = 4, kernel = 2`).
- Resto de lenguajes revisados: Fortran ya comprueba con Brent cada récord nuevo (también el 78);
  C y ASM no intervienen en la búsqueda de matrices.

### Probado y descartado: varios puntos de partida a la vez

- Prueba: cada hilo parte de una restricción distinta, usando las seis variantes de cada récord
  mayor (traspuesta y rotaciones cíclicas). Medido con las mismas semillas, 60 s y ejecuciones
  alternadas: 4×5×5 dio 79/78 con varios y 79/78 con uno; 4×4×5 dio 62/62 en los dos casos. Sin
  ganancia, así que se retiró y queda un único punto de partida (la mejor restricción).
- Resultado de esas pruebas: **4×5×5 con 78 productos** (antes 79; mejor conocido 76), con Brent
  y Fortran. Sale también con un solo punto de partida (semilla 22).

### Añadido: restricción de récords mayores como punto de partida (Kauers y Wood) — 4×5×5 = 79, 4×4×5 = 62

- `Scheme::restrict(ii, kk, jj)`: el algoritmo para una submatriz (quitar filas de A y C, columnas
  de A y filas de B, columnas de B y C). Es correcto siempre que el original lo sea; los términos
  con un factor nulo desaparecen. `tensor::restrict_best` prueba qué índices se quitan y se queda
  con el de menos productos, comprobado con Brent.
- `autonomo::integer_record` lee del registro el mejor récord entero de una forma.
  `autonomo::restricted_seed` restringe todos los récords de formas mayores y devuelve el mejor.
  En la ejecución autónoma, las formas rectangulares parten de esa restricción o del algoritmo
  compuesto; a igual rango gana la restricción.
- Comando `bforthen restringir <n m p> [s] [sem] [compuesto]` (con `compuesto` parte del
  algoritmo compuesto, para comparar).
- **Medido** en 4×5×5, mismas semillas (11 y 12) y 60 s, ejecuciones alternadas:

  | Punto de partida | Rango del inicio | Resultado |
  |---|---|---|
  | Restricción | 84 | 79 y 79 |
  | Compuesto | 84 | 84 y 84 |
  | Récord propio | 79 | 79 y 79 (sin ganancia; descartado) |

- **Resultados** (Brent y Fortran): 4×5×5 con **79** productos (antes 84; mejor conocido 76) y
  4×4×5 con **62** (antes 63; mejor conocido 61), en 2 minutos cada uno.
- `tests/fase20.rs`: el algoritmo escolar restringido es el escolar menor; Laderman simétrico
  restringido a cinco formas menores siempre es correcto. 116 pruebas.

### Añadido: grafo de flips con simetría cíclica Z₃ (Moosbauer y Poole) — 5×5×5 con 93 productos

- `kernels/zig/flips.zig`, `zk_flip_walk_sym`: búsqueda módulo 2 de algoritmos n×n invariantes
  bajo σ: A⊗B⊗C ↦ B⊗C⊗A (con la tercera matriz traspuesta). El esquema son órbitas de tres
  términos, guardadas por un representante en las mismas columnas SIMD, y términos fijos X⊗X⊗X.
  Un flip entre dos órbitas hace los tres flips a la vez. La pareja de x en una posición es
  cualquier órbita que tenga x en alguno de sus factores (girada después). Incluye la reducción
  entre órbitas con cualquier rotación, el paso de un representante X⊗X⊗X a término fijo, la
  transición «plus» cada 5·10⁴ flips sin mejora y el punto de partida por partición de la
  diagonal (definición 6 del artículo; para n = 5, {1,5}, {2,4}, {3}). Devuelve el esquema
  expandido, que Rust comprueba y levanta como siempre.
- `tensor::search_sym` y `tensor::sym_partition`. `search_gf2` y la simétrica comparten el bucle de
  rondas y levantamiento (`lifting_rounds`) y el reparto en hilos (`run_parallel`), sin código
  duplicado. La simétrica no usa escalera: cada paseo apunta al objetivo final sin
  interrupciones. Con escalera se quedaba en 99, porque cada escalón reiniciaba todos los paseos.
- Comando `bforthen simetrica <n> [s] [objetivo] [sem]`. En la ejecución autónoma, las formas
  cuadradas usan la búsqueda simétrica.
- **Resultado**: 5×5×5 con **93 productos** (el mejor conocido) en 87 s con 12 hilos, coeficientes
  ±1, Brent 15 625/15 625 y Fortran. Las 24 h sin simetría se habían quedado en 105. Con 2 minutos
  y la escalera, 99. 3×3 llega a 23 en 0,1 s; 4×4 se queda en 50 (el 49 del artículo necesita la
  simetría mayor C₃×Z₂).
- Medido (`bforthen medir`): 507 ns por flip de órbita (tres flips) frente a 407 ns por flip del
  paseo módulo 2 en 5×5×5. Las huellas de los paseos existentes no cambian (3×3×3:
  `1b8ae7197afbb239` y `dd72f0858d367735`).
- `tests/fase20.rs`: punto de partida correcto e invariante, Laderman simétrico con 5 semillas,
  paseos 4×4 y 5×5 correctos mod 2 e invariantes en cualquier rango, levantamiento a los enteros
  y rechazo de dimensiones que no caben. 115 pruebas.

### Fase 1.0 completa: corrida autónoma de 24 h

- Terminada el 2026-12-07 tras 9 sesiones (desde el 2026-12-02): 73 ciclos, 280 tareas,
  56 hallazgos registrados y 0 errores. Las 15 comprobaciones de integridad (kernel ASM contra la
  referencia Ada/SPARK, 1 002 003 casos cada una) dieron 0 discrepancias.
- Las dos últimas sesiones (21,82 → 24 h) no dieron récords nuevos; las formas grandes siguen en
  63 / 84 / 105 productos.

### Resultado: 3×3×5 con 36 productos, ahora con coeficientes enteros (sesión autónoma 6)

- En el ciclo 60, la simplificación y la búsqueda registraron una versión **entera** del 36
  de 3×3×5: coeficientes {±1, ±2, ±3, ±4, ±5}, altura 6501 → 1620. Cumple las ecuaciones de
  Brent (2025/2025) en Rust y Fortran. El catálogo la muestra en lugar de la racional.
- Sesión de 3 h: 21,82 h de 24 en total. Sin otros récords: 4×4×5 sigue en 63, 4×5×5 en 84 y
  5×5×5 en 105. Integridad ASM contra SPARK: 1 002 003 casos, 0 discrepancias.

### Añadido: simplificación de los récords con coeficientes racionales

- `lift::parse_show` lee un algoritmo desde su texto del registro (enteros o racionales) y
  `QScheme::mod2` lo reduce módulo 2 (denominadores impares).
- `lift::hensel_simplest`: el mejor de varios levantamientos al azar y subida de colina
  (cambiar el signo de una variable libre si baja la altura), hasta un tiempo límite o hasta
  dar coeficientes enteros.
- En la sesión autónoma, una forma cuyo récord solo existe en racionales sigue teniendo turno:
  primero se simplifica el récord (hasta 60 s) y se registra si sale entero o más simple;
  luego la búsqueda también acepta una versión entera del mismo rango. El catálogo muestra la
  entera, o la racional más reciente (la más simple).
- Medido con el 36 de 3×3×5 registrado: de más de 80 fracciones distintas (159/41, 263/41…,
  altura 6501) a {−4, −3, −2, −1, 0, 1, 2, 3, 5, ±1/3, ±4/3} (altura 1708) en 30 s. Ese
  esquema mod 2 no dio versión entera; otro esquema 3×3×5 de 36 sí la da (`tests/fase19.rs`).

### Añadido: levantamiento de Hensel completo (coeficientes más allá de ±1)

- `lift::hensel`: levanta la solución módulo 2 a módulo 2⁴⁰ resolviendo en cada paso
  J·y ≡ F(x)/2ᵏ (mod 2), con el jacobiano de Brent escalonado una sola vez (cada fila guarda
  qué combinación de ecuaciones la forma). Reconstrucción racional y comprobación exacta.
  De 16 elecciones de las variables libres se queda la de coeficientes más simples.
- Se usa cuando los signos ±1 no bastan y el esquema cabe (variables × ecuaciones ≤ 2,5·10⁷:
  hasta 4×4×5; 5×5×5 queda fuera).
- Si el resultado es entero (por ejemplo con coeficientes 2 o −4) es un algoritmo normal; si
  no, `QScheme` (racional) con su línea de registro, y Fortran lo comprueba escalado a
  enteros (petición `BQ`: Σ u′⊗v′⊗w′ = D·T).
- `Scheme::show` escribe los coeficientes distintos de ±1 (`2·A21`, `−4·M3`).
- Medido con la búsqueda real (12 hilos, rondas de 60 s): **3×3×5 llega a 36 productos (el
  mejor conocido) en 41 s**, con coeficientes {−4, −2, −1, 0, 1, 2}, comprobado en Rust y en
  Fortran; antes, 10 minutos se quedaban en 37. En 3×4×4 levantó un 39 que con signos daba 40.
- `tests/fase19.rs`: un esquema mod 2 de 3×3×5 con 36 productos que los signos no levantan y
  Hensel sí; coeficiente roto detectado por Rust y Fortran; escala entera; Strassen; límite.

### Mejorado: biblioteca C de sucesiones y azar del kernel de flips

- C (`kernels/c`): producto de enteros grandes con acarreos diferidos (cada 16 filas), suma y
  resta sin saltos, y `domino` con binomiales encadenados. Rust lee los términos sobre un solo
  vector (`Nat::from_decimal`). Mismos 35 228 términos (huella idéntica). Catálogo completo
  con 1000 términos: de 12,3 s a 1,4 s; con 200, de 65–108 ms a 38–45 ms; `domino` 129×.
- Zig: el azar de los flips usa multiplicación en lugar de `%` (5 divisiones de 64 bits menos
  por flip). Búsqueda 5×5×5 ~13 % más rápida; cambian las huellas de flips 3×3×3.
- ASM: se probó un paso de Euclides con `div` en el MCD para operandos muy desiguales; ganó
  1–9 %, dentro del ruido, y se descartó.

### Mejorado: kernel de matrices por columnas con SIMD (Zig)

- `kernels/zig/flips.zig` guarda el esquema por columnas y busca parejas comparando un factor
  con 16 términos a la vez. Elegir pareja y encontrar fusiones son operaciones con máscaras de
  bits. Mismo azar y mismo orden: las huellas de `bforthen medir` no cambian.
- Medido (mejor de varias pasadas, `medir`): por flip, 3×3×3 1,8× (enteros) y 1,45× (mod 2);
  5×5×5 3,1× y 2,4×. Búsqueda 5×5×5 completa (12 hilos, 36 millones de flips): de 31–35 s a
  9,6–10,4 s.
- Probado y descartado: compilar para la CPU del equipo (AVX2), +10–15 % solo en enteros y un
  ejecutable que no funcionaría en otros procesadores.
- `medir` mide los flips en el mejor de 3 paseos y añade filas 5×5×5.

### Añadido: SPARK demuestra la búsqueda SIMD y el cuerpo módulo 2

- `Bforthen.Factors`: `Sign` demuestra que su resultado es exactamente la comparación por carril
  del kernel (`Pos_Lane`, `Neg_Lane`); además `Two_Of_Three` (candidatas a fusión), `Add2` y
  `Same2` (módulo 2). 141/141 comprobaciones demostradas (antes 127); con `Two_Of_Three` o
  `Neg_Lane` rotos a propósito, la prueba falla.
- `zk_factor_ops` da σ con la búsqueda SIMD real, con Y en un carril distinto en cada caso, y
  hay `zk_factor_ops_gf2` y la petición SPARK `G`. `selftest-spark 2000000`: 68 174 casos de
  factores en enteros y 66 793 módulo 2, 0 discrepancias.

### Añadido: Fortran comprueba los algoritmos de matrices

- `cfverify.f90` acepta la petición `BR`: desarrolla el tensor Σ u ⊗ v ⊗ w con operaciones de
  arrays y lo compara con el de la multiplicación. Lee líneas de cualquier longitud.
- Un récord de matrices tiene que cumplir las ecuaciones de Brent en Rust y en Fortran. Si
  Fortran lo refuta, no se registra. La línea del registro lo indica (`; Fortran: todas`).
- `core/src/fortran.rs` reúne el lanzamiento de procesos que antes estaba solo en `cf.rs`.
- `tests/fase18.rs`: Fortran acepta Strassen, Strassen², 5×5×5 por bloques y otros, y coincide
  con Rust en 300 algoritmos rotos a propósito.

### Corregido: elección de forma y mejores conocidos de las matrices grandes

- 3×3×5, 4×4×5, 4×5×5 y 5×5×5 no tenían mejor conocido y la sesión mostraba «mejor conocido 1».
  Ahora tienen los valores de la literatura: 36, 61, 76 y 93.
- La sesión autónoma elegía siempre la primera forma con margen, así que 3×4×4 (atascada en 39,
  porque el 38 módulo 2 no se puede levantar con signos ±1) acaparaba ciclos seguidos. Ahora las
  formas con margen se turnan.

### Añadido: búsqueda de matrices módulo 2 con levantamiento a los enteros
- `kernels/zig/flips.zig`: el esquema y el paseo son genéricos sobre el cuerpo (`comptime`):
  enteros (dos máscaras, −1/0/1) y **GF(2)** (una máscara; sumar es XOR). Mismo código para los
  dos, sin copias; el de los enteros da la misma huella que antes y la misma velocidad (mínimo de 6
  pasadas: 1248 frente a 1276 ns/flip, dentro del ruido). Módulo 2: ~420 ns/flip, 2,6× más rápido.
- `core/src/lift.rs`: levantamiento de un esquema correcto mod 2 a los enteros con coeficientes
  ±1. Exigir las ecuaciones de Brent módulo 4 da un sistema **lineal sobre GF(2)** en los signos
  (eliminación de Gauss con filas de bits); después, descenso por el espacio de soluciones mod 4
  hasta error 0 en los enteros. Todo resultado se comprueba con las ecuaciones de Brent.
- `tensor::search_gf2`: rondas de paseos mod 2 en paralelo, desde la composición (Kronecker o
  bloques), con **escalera** (cada ronda apunta a uno menos que el mejor levantado). Lo usa la
  tarea de matrices de la sesión autónoma.
- A/B, 60 s y 12 hilos, rango en los enteros: búsqueda en enteros desde la composición frente a
  módulo 2 con levantamiento: 2×4×4 28 → **26** y 3×3×4 30 → **29** (los mejores conocidos),
  4×4×5 64 → **63**, 5×5×5 107 → **106**; igual en 3×4×4 (40), 3×3×5 (38), 4×5×5 (84) y 4×4×4
  (49). Mod 2 llega a 38 en 3×4×4 y a 36 en 3×3×5, pero esos esquemas no tienen signos ±1.
- Medido y corregido por el camino: probar soluciones mod 4 al azar no levantaba ni Strassen²
  (4×4×4 = 49); el descenso sí.
- `medir`: fila del grafo de flips mod 2. 3 pruebas nuevas (`tests/fase17.rs`).

### Añadido: algoritmos compuestos como punto de partida de la búsqueda de matrices
- `Scheme::kron` (producto de Kronecker: multiplicar por bloques con un algoritmo y cada bloque
  con otro) y `block_seed` (partir cada dimensión en dos, p. ej. 5 = 2 + 3, y sumar los mejores
  algoritmos de cada bloque). `seed_scheme` elige la mejor composición; siempre se comprueba con
  las ecuaciones de Brent. Partidas: 4×4×4 = 49 (Strassen ⊗ Strassen), 3×4×4 = 40, 3×3×5 = 38,
  4×4×5 = 65, 4×5×5 = 84, 5×5×5 = 108.
- El kernel Zig parte de un esquema dado (`start`) y reinicia en él; con varios hilos, la mitad
  parte de la composición y la otra mitad del trivial.
- A/B, 60 s y 12 hilos, rango alcanzado desde el trivial frente a desde la composición: 4×4×4
  60 → **49**, 3×4×4 43 → **40**, 3×3×4 31 → **30**, 3×3×5 40 → **38**, 4×4×5 78 → **64**,
  4×5×5 99 → **84**, 5×5×5 124 → **107** (la búsqueda mejora la composición en 4×4×5 y 5×5×5).
- Sesión autónoma: nuevas formas 3×3×5, 4×4×5, 4×5×5 y 5×5×5, y se saltan las que ya están en el
  mejor rango conocido (antes gastaban 10 minutos por ciclo sin margen posible).

### Corregido: paseos atascados en el grafo de flips
- Un esquema sin flips posibles (ningún par de términos comparte un factor) no se reiniciaba,
  porque la meseta solo contaba flips logrados. Ahora, tras 16 384 intentos fallidos seguidos,
  vuelve a empezar. 2×3×3, 2·10⁶ flips en un hilo: antes 86 766 flips y 0 reinicios en 6,7 s;
  ahora los 2·10⁶ en 2,4 s. En las demás formas, los mismos flips y reinicios que antes (la huella
  de `medir` no cambia).
- 3 pruebas nuevas en `tests/fase15.rs`.

### Corregido: el verificador ya refuta fórmulas que antes dejaba «INDECIDIDO»
- Evaluadores exactos (`exact.rs`, `eval.rs`, `gpeval.zig`): C(−m, k) con k grande se calcula
  con el producto corto, (−1)^k C(m + k − 1, m − 1), y (±1)^e o 0^e con un exponente que no cabe
  en 128 bits (p. ej. 40!) por su paridad o su signo.
- La «fórmula» de π(n) de la sesión autónoma 2 (acertaba n = 0…24) queda refutada en n = 25
  (π(25) = 9, la fórmula da 10). Se quitó de `evolutiva.log` y del catálogo. 3 pruebas nuevas
  (`tests/fase16.rs`).

### Añadido: referencia demostrada en SPARK del kernel Zig de matrices
- `verify/spark/src/bforthen-factors.ad[sb]` (`Bforthen.Factors`): las operaciones de bits de
  `kernels/zig/flips.zig` sobre las máscaras +1/−1 (`Neg`, `Is_Zero`, `Sign`, `Combine`), con
  contratos coeficiente a coeficiente que `gnatprove` demuestra para toda entrada: 34
  comprobaciones nuevas, 127/127 en el proyecto, 0 justificadas, 0 `pragma Assume`.
- Se comprobó que la prueba sirve: con la cancelación +1/−1 de `Combine` rota a propósito,
  `gnatprove` no la demuestra («cannot prove Valid (R)»).
- `zk_factor_ops` (Zig) expone las mismas funciones que usa la búsqueda, y `selftest-spark` (y
  la tarea de integridad de cada sesión autónoma) las compara con la referencia: 76 456 casos
  (1458 exhaustivos), 0 discrepancias. Con el mismo fallo metido en Zig, la comparación lo
  detecta al instante.
- Petición `F` en el protocolo de `bforthen-spark`; 1 prueba nueva (`tests/fase15.rs`).

### Añadido: `bforthen medir` y evaluador evolutivo en Zig
- CLI `medir [escala]`: banco de los kernels calientes de cada lenguaje (ASM, Rust, Zig) en un
  hilo, con entradas fijas y huella de los resultados, para comparar versiones: si el tiempo baja
  y la huella no cambia, la mejora es real y no altera nada.
- `kernels/zig/gpeval.zig` (`zk_gp_values`): el evaluador de la búsqueda evolutiva pasa de Rust
  a Zig (vectorial, tablas con `comptime`). Eliminado el evaluador Rust duplicado (~250 líneas).
  Aptitud por fórmula, mejor de 5 pasadas: 30,7 → 22,7 µs (−26 %), huella idéntica; 300 000
  árboles comparados uno a uno con la versión anterior sin ninguna diferencia.
- MCD de 128 bits (Zig y `rational::gcd` de Rust): un paso de Euclides cuando un operando cabe en
  64 bits, en lugar de ~128 vueltas del algoritmo binario. Racionales `Q` de todo el motor: 116,6 →
  107,6 µs por fórmula (−8 %), huella idéntica.
- Medido y descartado: multiplicación de 64 bits antes de la de 128 (más lenta) y `u128 mod u64`
  con `div` en ASM (igual que lo que ya genera LLVM). Detalle en `docs/LANGUAGES.md`.
- `build.rs` vigila todos los `.zig` de `kernels/zig` (antes un cambio en un archivo importado no
  recompilaba la biblioteca).
- 4 pruebas nuevas (`tests/fase15.rs`): el evaluador Zig contra `eval.rs` en 40 000 fórmulas,
  `i128::MIN / −1`, árbol mal formado y flips en paralelo.

### Cambiado: búsqueda de matrices en Zig y en paralelo
- `kernels/zig/flips.zig` (`zk_flip_walk`): el grafo de flips pasa de Rust a Zig, con factores
  como máscaras de bits y reducción incremental. Misma secuencia de flips que antes y, en un hilo,
  53× más rápido en 2×2×3 y 86× en 3×3×3 (10⁶ flips: 37,7 s → 0,71 s y 161,7 s → 1,87 s).
- `tensor::walk_until` lanza un paseo por hilo (antes usaba 1 de los 12): el primero que llega al
  objetivo para a los demás. 2×3×4 con 20 productos (el mejor conocido) en 1,1 s; la sesión
  autónoma 1 se quedó en 21 tras 600 s.
- Eliminado el código duplicado en Rust (`flip`, `reduce_once`, `combine`…): el kernel vive en un
  solo sitio y Rust solo orquesta y demuestra (ecuaciones de Brent).

### Añadido: barra de progreso en `autonomo`
- `core/src/barra.rs`: última línea de la terminal, redibujada cada segundo: porcentaje de la
  sesión, tiempo restante, horas acumuladas del total y tarea en curso con su tiempo. Cabe en 80
  columnas; los mensajes se escriben por encima. Si la salida va a un archivo, no se dibuja.
  Cada redibujo es una sola escritura en la terminal y se omite si el texto no cambió.
- `core/src/sistema.rs`: `autonomo` baja la prioridad del proceso (Windows: por debajo de lo
  normal, con `SetPriorityClass` de kernel32; Unix: `nice +10`). Usa toda la CPU libre pero cede
  al instante a los demás programas. `BF_PRIORIDAD=normal` lo desactiva.
- `BF_HILOS=n` limita los hilos de trabajo de todos los comandos (por defecto, todos los lógicos).
- 1 prueba nueva (`tests/fase14.rs`).

### Corregido: caída de la sesión autónoma 1
- `gp.rs`: `i128::MIN % −1` desbordaba en la división de la búsqueda evolutiva (con `primos`) y
  tiraba la sesión entera; ahora la división y las potencias usan operaciones comprobadas con
  `i128::MIN`. Prueba de regresión en `gp.rs`.
- `autonomo`: un pánico dentro de una tarea se registra como `ERROR … PÁNICO: …` y la sesión sigue
  con la siguiente tarea, en vez de perder la sesión.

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
  (el del núcleo pasó a `docs/CORE.md`).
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
