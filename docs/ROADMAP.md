# Roadmap

Cada fase termina con un **criterio de salida medible**. Ninguna fase se da por cerrada sin él.

| Fase | Contenido | Lenguajes | Criterio de salida |
|---|---|---|---|
| **0.0** | Diseño, documentación, identidad visual | — | ✅ Este documento |
| **0.1** | AST, evaluador exacto, forma canónica | Rust | ✅ Evalúa y canoniza 10⁶ expresiones aleatorias sin discrepancias contra la evaluación directa. **Superado (2026-11-30):** 29·10⁶ expresiones y 87·10⁶ evaluaciones, 0 fallos ([detalle](NUCLEO.md)) |
| **0.2** | Huellas mod 2⁶¹−1 | Rust + ASM | ✅ `mulmod` ASM = referencia en 10⁸ entradas aleatorias + casos límite. **Superado (2026-12-01):** 10⁸ pares + 400 límite, 0 fallos; además, 2,4·10⁷ puntos de huella comparados con la evaluación exacta, 0 fallos ([detalle](NUCLEO.md)) |
| **0.3** | Enumerador paralelo con equivalencia observacional | Rust | ✅ ≥ 10⁶ expresiones/s en 12 hilos; enumera tamaño ≤ 9 completo. **Superado (2026-12-01):** 17,3·10⁶ candidatas y 6,7·10⁶ clases a 1,5–2,05·10⁶/s; validación cruzada 0 fallos ([detalle](NUCLEO.md)) |
| **0.4** | Minería de identidades + verificación exacta | Rust | ✅ Redescubre las identidades de control (Σk, Σk³, Cassini, Σ C(n,k)) y las marca `DEMOSTRADO` cuando corresponde. **Superado con matices (2026-12-01):** la minería redescubre y **demuestra** Σk, Σk², Σk³ y Σfib; Cassini se demuestra con `verificar`, pero su forma mínima (tamaño 14) no se alcanza enumerando; Σ C(n,k) = 2ⁿ queda como CONJETURA (80 valores exactos) porque no es C-finita y necesita sumatorias de dos variables. 1 660 identidades demostradas, 1 contraejemplo detectado ([detalle](NUCLEO.md)) |
| **0.5** | Biblioteca de algoritmos clásicos | C | ✅ ≥ 20 sucesiones objetivo; el motor encuentra la fórmula de las que la tienen. **Superado (2026-12-01):** 39 sucesiones generadas por algoritmos C; con tamaño ≤ 9 el motor encuentra fórmula para 24 (14 DEMOSTRADAS, 10 CONJETURAS, 0 descartadas) en 4,5 s. De las 15 restantes, solo Jacobsthal tiene una fórmula conocida en la gramática, de tamaño 10, que `comparar` demuestra ([detalle](NUCLEO.md)) |
| **0.6** | Fracciones continuas para constantes | Zig + Fortran | ✅ Redescubre las fracciones continuas conocidas de e, π (Brouncker) y ζ(3) (Apéry). **Superado (2026-12-01):** la búsqueda (95 474 fracciones, 1,9 s) redescubre las de e, Brouncker y Apéry para ζ(3) y ζ(2), confirmadas con 25–31 cifras en Zig `f128` y en el verificador Fortran `real(16)` (otro proceso); 37 identidades en total, 0 descartadas ([detalle](NUCLEO.md)) |
| **0.7** | Kernels con prueba formal | Ada/SPARK | ✅ `gnatprove` sin advertencias en `Bforthen.Arith`. **Superado (2026-12-01):** 93/93 comprobaciones demostradas, 0 justificadas. Incluye la especificación funcional completa de `Mulmod` (`= A·B mod p` para toda entrada). El kernel ASM, comparado con esta referencia demostrada en 10⁷ casos, da 0 discrepancias ([detalle](NUCLEO.md)) |
| **0.8** | Descubrimiento de algoritmos: matrices, cadenas de adición, redes de ordenación | Rust + Zig | ✅ Reproduce Strassen (2×2, rango 7) y las redes óptimas conocidas para n ≤ 8. **Superado (2026-12-01):** 2×2 con 7 productos (0,03 s), 2×2×3 con 11, 2×3×3 con 15 y **3×3 con 23 (Laderman)**, todos DEMOSTRADOS con las ecuaciones de Brent. Redes de tamaño óptimo para n ≤ 9 (n = 8: 19 comparadores y profundidad 6), DEMOSTRADAS por el principio 0-1 ([detalle](NUCLEO.md)) |
| **0.9** | Búsqueda evolutiva para tamaños grandes | Rust | ✅ Encuentra fórmulas de tamaño > 15 que la enumeración no alcanza. **Superado (2026-12-01):** Motzkin (tamaño 19), desarreglos (19), involuciones (18) y Pell (16), además de Jacobsthal (12), con sumas de dos variables. Todas verificadas con los 120 términos de sus algoritmos C ([detalle](NUCLEO.md)) |
| **1.0** | Ejecución autónoma continua + informe de hallazgos | Todos | ✅ Corre 24 h sin intervención y produce un registro auditable. **Implementado (2026-12-01):** `bforthen autonomo` con registro de eventos, huella del ejecutable, estado reanudable e informe. **Corrida de 24 h completa (2026-12-07)**, acumulada en 9 sesiones: 73 ciclos, 280 tareas, 56 hallazgos, 0 errores, integridad ASM contra SPARK 15 veces sin discrepancias; récords de matrices iguales a los mejores conocidos en 2×4·4×4 (26), 3×3·3×4 (29), 3×4·4×4 (38) y 3×3·3×5 (36, entero); 4×4·4×4 en 49 (el mejor conocido es 48, contrastado el 2026-12-08) ([detalle](NUCLEO.md)) |
| **1.1** | Demostrador de Zeilberger para sumas hipergeométricas | Rust + C | ✅ Las CONJETURAS de la fase 0.9 pasan a DEMOSTRADO. **Superado (2026-12-02):** Motzkin, desarreglos, involuciones, Pell y Jacobsthal DEMOSTRADAS para todo n, con certificado; también Σ C(n,k) = 2ⁿ, Vandermonde (Σ C(n,k)² = C(2n,n)) y otras. Solidez: 3 000 afirmaciones aleatorias, 0 falsas demostradas ([detalle](VERIFICACION.md)) |

## Pendientes detectados en la fase 0.1

- **Constantes grandes.** Un 0,44 % de las expresiones aleatorias tiene constantes que no caben
  en `i64` y queda marcado como *fuera de rango* (su valor es correcto, pero su canonicidad no
  está garantizada). Los enteros de precisión arbitraria ya existen desde la fase 0.4
  (`bigint.rs`); falta usarlos también en las constantes de la forma canónica.
- ~~**Igualdad semántica.**~~ Resuelto en la fase 0.2: `(n+1)^2` y `n^2 + 2n + 1` tienen la misma huella.

## Pendientes detectados en la fase 0.2

- ~~**Velocidad de las huellas.**~~ Resuelto en la fase 0.3 componiendo trazas: de 52 000 a ~2·10⁶ por segundo.

## Pendientes detectados en la fase 0.3

- **Memoria.** Con ~1–2 GB libres, el límite práctico es el tamaño 9 (6,7·10⁶ clases). El tamaño 10
  (~4·10⁷ clases) necesitaría guardar en disco las clases del último tamaño, o la búsqueda
  evolutiva de la fase 0.9.
- ~~**Igualdades triviales.**~~ Resuelto en la fase 0.4 con el embudo de filtros (de 713 505 a 3 063).
- **Una sola variable.** Las sumatorias solo pueden usar el índice `k` en el cuerpo; las de dos
  variables (`Σ_k f(n, k)`) requieren trazas bidimensionales.

## Pendientes detectados en la fase 0.4

- **Demostración holonómica.** `Σ C(n,k) = 2ⁿ`, `Σ C(n,k)² = C(2n,n)` o `n!/n = (n−1)!` son ciertas
  pero no C-finitas. Demostrarlas requiere el algoritmo de Zeilberger / Gosper (recurrencias con
  coeficientes polinómicos). Hoy se quedan en CONJETURA.
- **Sumatorias de dos variables** (ver arriba): necesarias para minar `Σ C(n,k) = 2ⁿ`.
- **Curación.** Entre las demostradas siguen apareciendo variantes de la misma ley (signos, índices
  desplazados). Una poda por derivabilidad (reescritura con las identidades ya aceptadas) las reduciría.
- **239 INDECIDIDAS** por límite de recursos en la verificación (factoriales anidados, sumas dobles
  grandes); pueden reintentarse con más presupuesto.

## Pendientes detectados en la fase 0.5

- **Tamaño 10.** Jacobsthal `(2ⁿ − (−1)ⁿ)/3` tiene tamaño 10, uno más de lo que cabe en memoria
  (ver fase 0.3). La búsqueda evolutiva (fase 0.9) o guardar clases en disco lo resolverían.
- **Recurrencias con coeficientes polinómicos.** Catalan, desarreglos, involuciones y Motzkin
  cumplen recurrencias *holonómicas*. Con ellas, las conjeturas de combinatoria (Catalan, C(2n, n))
  pasarían a demostradas, igual que en la fase 0.4 (Zeilberger).
- **Fórmulas con raíces.** Pell y Tribonacci tienen forma cerrada con √2 o raíces cúbicas: queda
  fuera de la gramática actual (enteros, racionales, `fib`, `C`, `!`, `Σ`).
- **Búsqueda por transformaciones.** Probar también a(n+1), a(n)/n!, diferencias, etc., para
  sucesiones que solo tienen fórmula tras un desplazamiento o una normalización.

## Pendientes detectados en la fase 0.6

- **Más cifras.** `f128` limita la confirmación a ~31 cifras (~25 en las fracciones lentas). Una
  tercera verificación con racionales exactos (`bigint.rs`) y constantes a cientos de cifras daría
  CONJETURA (P ≫ 30).
- **Independencia del método.** Zig y Fortran aceleran la convergencia con el mismo algoritmo;
  conviene que Fortran use otro (por ejemplo, evaluación hacia atrás con estimación de la cola).
- **Familias más amplias.** En parte (2027-01-01): Catalan G y las familias cuadrática-cuártica y
  cúbica-séxtica (1 065 148 fracciones en 2,2 s); después ln 3, ζ(5) y la familia simétrica de grado
  5 y 10, generada al vuelo (3,5 millones). Faltan grados mayores sin estructura impuesta y búsqueda
  *meet-in-the-middle* para no recorrer todo el espacio.
- **Novedad.** En parte (2027-01-01): el catálogo reconoce familias publicadas por su forma
  (Naccache y Yifrach-Stav para G; Euler para ζ(s)), 5 fracciones de control y las equivalentes a
  otra más sencilla (c(n) = n + r). Revisadas: 9 de 20 conocidas o equivalentes. Quedan sin
  localizar 5 (3 para ζ(2), 2 para ln 2, con b(n) = −k·n³(n + c)) y 6 lineales para ln 3.
- **Fracciones que convergen despacio sin alternar** (error monótono ~1/n con términos
  logarítmicos): hoy se quedan como «lentas» (21 295 de la familia lineal-cuadrática).

## Pendientes detectados en la fase 0.7

- **`Powmod` funcional.** Demostrar `Powmod (B, E) = B^E mod p` requiere un lema inductivo sobre la
  exponenciación por cuadrados (ghost procedures). Hoy solo se demuestra la ausencia de errores.
- **MCD demostrado.** El MCD con contrato completo (divide a ambos y es el mayor) necesita
  invariantes con cuantificadores sobre divisores; quedó fuera para no rebajar el criterio de
  «todo demostrado sin justificaciones».
- **Enlace directo.** Hoy la referencia es un proceso aparte. Compilarla como biblioteca sin
  runtime (`pragma No_Run_Time`/`Restrictions`) permitiría usar el código demostrado dentro del núcleo.

## Pendientes detectados en la fase 0.8

- **Cadenas de adición.** Figuraban en el título de la fase y no se abordaron (el criterio de salida
  no las exigía). Encajan bien con la búsqueda en haz.
- **n = 10.** La búsqueda en haz da 30 comparadores frente al óptimo de 29. Haría falta un mejor
  heurístico (por ejemplo, un prefijo de dos capas fijado o una búsqueda guiada por subsunción).
- **Profundidad.** La búsqueda solo minimiza el tamaño; buscar redes de profundidad óptima
  (n = 5…7) requiere otra función objetivo.
- **Matrices mayores.** El grafo de flips trabaja con coeficientes en {−1, 0, 1} y una búsqueda
  de parejas en O(R²). Para 4×4 (Strassen recursivo: 49) hace falta
  trabajar sobre 𝔽₂ con *Hensel lifting* y un paseo mucho más rápido (kernel Zig). Los récords
  dependen del cuerpo: 47 sobre 𝔽₂ (AlphaTensor, 2022) y 48 sobre ℂ (AlphaEvolve, 2025).
- **Optimalidad.** Demostrar cotas inferiores (que no haya red de 18 para n = 8, o algoritmo
  de 6 productos para 2×2) es otro tipo de problema (SAT, argumentos algebraicos).

## Pendientes detectados en la fase 0.9

- ~~**Zeilberger.**~~ Hecho en la fase 1.1: las cinco fórmulas están DEMOSTRADAS.
- **Robustez.** Involuciones depende de la semilla. Faltan más islas especializadas, migración entre
  islas y búsqueda local más profunda (dos cambios a la vez).
- **Sumas dobles.** Tribonacci y Bell necesitan dos índices de suma (o los números de Stirling).
- **Árboles libres.** La programación genética clásica no aportó nada en los objetivos difíciles:
  conviene revisar su aptitud (penalizar las interpolaciones con C(n, j)) o retirarla.

## Pendientes detectados en la fase 1.0

- ~~**Las 24 h de ejecución** (criterio de salida)~~: hecho el 2026-12-07, acumuladas en 9 sesiones
  (`bforthen autonomo 24 3` y después `bforthen autonomo reanudar 3`, desde la raíz del proyecto).
- ~~**5×5·5×5 estancado en 105**~~: resuelto con el grafo de flips simétrico Z₃
  (`bforthen simetrica 5`): **93**, el mejor conocido, en 87 s.
- ~~**Rectangulares estancadas en 63 y 84**~~: partiendo de la restricción de récords mayores
  (`bforthen restringir`), 4×4·4×5 = 62 (mejor conocido 61) y 4×5·5×5 = **76** (el mejor
  conocido, en la primera sesión autónoma con restricción). Probado: varias restricciones a la
  vez, sin ganancia; restringir el 76 da 65 y vuelve a 62. Falta 1 producto en 4×4·4×5:
  restringir otros esquemas 5×5 de 93 distintos (cada paseo simétrico da uno) o más horas.
- **4×4·4×4 por debajo de 49**: el mejor conocido es **48** (AlphaEvolve 2025 con complejos;
  Dumas, Pernet y Sedoglavic 2025 sin complejos), no 49 como se creía. En 𝔽₂ se conoce 47. Probar
  la simetría C₃×Z₂, y ver si el 48 sin complejos usa coeficientes ½: con denominador par no sale
  del levantamiento desde módulo 2.
- **Comprobar la novedad**: antes de anunciar un récord, contrastarlo con el catálogo de
  Sedoglavic (fmm.univ-lille.fr); el aviso automático va a `discoveries/posibles-records.log`.
- **Formas rectangulares** (en la rotación desde el 2026-12-08): 2×3·3×5 = 25 (igual al mejor
  conocido); a 1 producto del mejor conocido: 2×4·4×5 = 33 (32), 2×5·5×5 = 41 (40),
  3×4·4×5 = 48 (47) y 3×5·5×5 = 59 (58). Probado sin ganancia: alternar restricción y compuesto
  (se queda la restricción en 2 de 3 visitas) y rotar entre variantes de los récords (mismos
  resultados con 60 s). El atasco no es el punto de partida. Transiciones «plus» en el paseo general: probadas y
  descartadas (iguales resultados con 60 s y 600 s). Hopcroft y Kerr analizado: con enteros,
  la construcción por parejas solo llega a n = 3; el 40 de 2×5·5×5 necesita cancelaciones entre
  parejas (o coeficientes 1/(t_k − t_j)), así que queda en 41. Pendiente: formas con 6
  (hace falta ampliar las máscaras del kernel Zig más allá de 5×5).
- **Siguiente terreno: sucesiones con pocos términos conocidos**, donde calcular términos nuevos
  sí está al alcance de un PC. Primer objetivo: **OEIS A198683** (valores distintos de
  i^i^…^i según los paréntesis; se conocen 12 términos, a(12) = 2926 confirmado en 2026-11;
  a(13) desconocido). Hecho (2026-12-09): `bola.rs` (bolas reales y complejas propias) y
  `torres.rs` (exponentes E con valor = exp(iπ/2·E), valores astronómicos por el logaritmo de E):
  a(1..12) coinciden con OEIS y **a(13) = 7541** (CONJETURA, 1 supuesto: el valor M^i, de fase
  indecidible, distinto de 7032 valores de su franja de módulo). Igualdades demostradas por formas
  exactas (`formas.rs`, 2026-12-11), con reevaluación a más bits de las casi-igualdades. Pendiente:
  - ~~Contrastar a(13) por otra vía~~: hecho (2026-12-11), clases por clave exacta evaluadas desde
    la forma: 7541. Siguiente: proponerlo a OEIS como término condicionado (borrador en
    `docs/OEIS-A198683.md`).
  - Fortran real(16) como tercera vía para los valores normales con |E| moderado.
  - ~~a(14)~~: hecho (2026-12-12): **19619** (corregido 2026-12-19), horquilla demostrada [19606, 19619], contraste igual.
  - ~~a(15)~~: hecho (2026-12-12; corregido 2026-12-19): **51491**, horquilla demostrada [51429, 51491], contraste
    igual. Hizo falta la partición E₀ + δ (casi-igualdades de 10^(−150000)) y los valores libres.
  - ~~a(16)~~: hecho (2026-12-13): **136448** (corregido 2026-12-19), horquilla demostrada [136001, 136448];
    contraste igual en 4 minutos (antes no terminaba: la ventana de vecinas con ±∞). Siguiente:
    - ~~Separar los 2 normales con |E| > 10³⁰⁸~~: uno separado a 524 288 bits (2026-12-14),
      cota inferior 135843. El otro (|E| ≈ 2^(4·10⁸)) pediría multiplicación por FFT y 400
      millones de bits.
    - ~~π y ln 2 por *binary splitting*~~: hecho (2026-12-14), 22× a 131 072 bits.
    - ~~Producto por NTT en Zig~~: hecho (2026-12-18), 1,9× a 524 288 bits y 1,33× en
      `torres 16 256 contrastar`.
    - ~~Reducir los libres de n = 16~~: de 146 a 98 (2026-12-18) con la categoría «mini». Los que
      quedan salen de fases desconocidas o de dobles.
    - ~~Igualdades entre monstruos~~: hecho (2026-12-18) con símbolos y el detector de sospechosas.
    - ~~Pares sospechosos con E₁ − E₂ = d + c·K·e^(−πb/2)~~: hecho (2026-12-19), 228 separados en n = 17; quedan 31.
    - ~~Contraste de los monstruos con reglas independientes~~: hecho (2026-12-18) en Ada; misma
      partición en n = 12..16.
    - ~~a(17)~~: hecho (2026-12-19): **364049**, horquilla demostrada [362017, 364049], contraste y
      Ada iguales; 40 minutos y 4 GB.
    - ~~a(18)~~: hecho (2026-12-28): **977801**, igual a 256 y 512 bits con las subtorres rehechas con
      los bits que pidan; horquilla demostrada [969949, 977801]; 2 h 35 min y 2,7 GB. Ada no
      contradice nada (35 fusiones fuera de su alcance). Siguiente: contraste independiente de n = 18.
      Historia: las subtorres rehechas bajan a(16) a 136447 y a(17) a 364041. Antes, con 1024 bits: **969949 ≤ a(18) ≤ 977841**, y a(17)
      baja a **362045 ≤ a(17) ≤ 364048** (antes 364049). Siguiente: decidir las ramas de (i^i)^W = (i^W)^i
      con los bits que pidan. Primera pasada: **969848 ≤ a(18) ≤ 977847** (977852 clases a 256
      bits, 977847 a 512: aún cambia con la precisión). Las 5 de diferencia son pares (i^i)^W = (i^W)^i
      cuya rama solo se decide a 512 bits; Ada los confirma. Siguiente: una pasada de 1024 bits para ver
      si la cuenta se estabiliza, y el contraste independiente. Historia: cerca de 1 700 000 candidatos. Con las pasadas una tras otra (2026-12-22, −56 % de
      memoria en n = 16) cabría en unos 5 GB, pero el tiempo crece mucho por nivel (n = 16 → 17: unas
      9 veces). Antes de lanzarlo: perfilar n = 17 y ver qué parte crece así. Hecho (2026-12-23): separar normales
      (sobre todo la evaluación lejana) y comparar monstruos; los dos, optimizados. n = 17 completo: 19 minutos. Estimación para a(18), una pasada tras otra:
      unos 5 GB y 3–4 horas (2,5 sin el contraste). Dos intentos perdidos por apagones (2026-12-24); con `guardar=` (2026-12-25) el cálculo retoma desde el último guardado. Pendiente (2026-12-27): en n = 16, un solo par de normales gigantes cuesta 99 s (evaluación a 524 288 bits), y la pasada de 512 bits y cada retomada lo repiten. Guardar esos veredictos en el estado (no dependen de la pasada) ahorraría ese tiempo. Arreglado (2026-12-27): en n = 18 el último normal tenía una bola tan ancha que se comparaba a mano con casi todos los anteriores (más de 4 h, unas 10 más por delante); ahora se afina una vez desde su forma y pasa en menos de un minuto.
  - ~~Otras sucesiones de la misma familia: A003018/A003019~~: hecho (2026-12-12, `potencias.rs`).
    Las ocho sucesiones de bases 2 a 9 se reproducen exactas, pero ningún término nuevo está al
    alcance: el más barato pide 62 GB. Descartado como terreno: el límite es la memoria.
- ~~**Zeilberger** como tarea del ciclo~~: hecho; cada fórmula evolutiva se intenta demostrar al encontrarla.
- **Reintentos con más presupuesto** de las 239 identidades INDECIDIDAS de la fase 0.4.
- **Matrices: EN PAUSA (2026-12-22).** Sin récord nuevo tras varias líneas (módulo 2 con
  levantamiento, simetría Z₃, restricción, módulo 3). Para retomarla: una idea nueva que se pueda medir
  en minutos (coeficientes ±2 en el paseo, formas poco estudiadas). Todo el código sigue en uso y
  probado.
- **Matrices módulo 3** (2026-12-20): el paseo y el levantamiento 3-ádico funcionan, pero en 2×5·5×5
  ninguno de los 40 módulo 3 (70) se levanta con las variables libres probadas: pasan a módulo 9 y
  fallan en 27. Buscar la elección de las libres (2026-12-22) tampoco: ~440 condiciones con 141
  libres, muy sobredeterminado. Línea cerrada por ahora.
- **Matrices grandes**: los minutos por forma no bastan para 2×4·4×4 en adelante. Hace falta el paseo
  en 𝔽₂ más *Hensel lifting* (ver fase 0.8).

## Pendientes detectados en la fase 1.1

- **Identidades de la minería** (fase 0.4) que son sumas hipergeométricas con lado derecho cerrado:
  pasarlas por `zeil::prove_closed` (hoy solo se usa para las sucesiones del catálogo).
- **Certificados más generales**: denominador libre (algoritmo de Gosper completo) y búsqueda de la
  recurrencia cuando el algoritmo no declara ninguna (Zeilberger completo, no solo verificación).
- **Sumas dobles** (Tribonacci, Bell): WZ multivariable.

## Prerrequisitos de entorno

- [x] gfortran con `real(16)`: el MinGW de 32 bits sirve como proceso aparte (fase 0.6)
- [x] GNAT 16.1 y gnatprove 16.1 (obtenidos con Alire, solo como herramientas) (fase 0.7)
- [x] Rust 1.100 (msvc)
- [x] Zig 0.14.1
