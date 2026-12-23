# Lenguajes

## Regla

Solo **Ada/SPARK, ASM, C, Rust, Zig y Fortran**.
Prohibidos Python, Java, JavaScript/TypeScript y cualquier otro lenguaje de alto nivel, también
para scripts auxiliares, generación de código, análisis o visualización.

**Cero dependencias de terceros.** Ni crates, ni bibliotecas externas, ni gestores de paquetes,
ni servicios. Se usa solo el compilador de cada lenguaje y su biblioteca estándar; todo lo demás
se escribe en el proyecto.

## Convenciones de integración

- Los kernels enlazados exponen funciones `extern "C"` con prefijo propio: `zk_` (Zig) y `ck_` (C).
  Su firma se documenta en este archivo y en el módulo Rust que los enlaza (`core/src/ck.rs` para C).
- Zig y C se compilan con el propio Zig (`zig build-lib`, `zig cc -std=c11 -O2 -target x86_64-windows-msvc`), invocado desde `core/build.rs`.
- Fortran y Ada/SPARK se ejecutan como procesos aparte, con el protocolo de texto descrito en
  [VERIFICACION.md](VERIFICACION.md).

## Responsabilidades

### Rust: núcleo
- AST, gramática, forma canónica.
- Enumerador paralelo con `std::thread` (sin dependencias externas en la fase 0.x).
- Tabla de huellas (hash map propio, abierto, con claves `u64`).
- Aritmética exacta de enteros grandes para la verificación de nivel (a).
- Orquestación: llama a Zig/C (enlazados) y a Fortran/SPARK (procesos).

### ASM x86-64: operaciones críticas
- **`kernels/asm/bf_x86_64.S`**: archivo de ensamblador propio (sintaxis Intel, convención System V).
  Lo ensambla rustc con `global_asm!(include_str!(…))`, así que no hace falta NASM ni otro ensamblador.
  - `bf_gcd_u64(a, b)`: MCD binario de Stein con `bsf` y `cmov`, sin divisiones. Lo usan los racionales
    exactos (`Q`) y los enteros grandes (`Nat::gcd`). Es un 11 % más rápido que el mismo algoritmo en Rust
    y 3,8 veces más que Euclides (`bforthen selftest-asm`).
- **`mulmod61(a, b)`** (`core/src/arch/x86_64.rs`): producto de 128 bits con `mul` y reducción módulo
  2⁶¹ − 1. Va incrustado con `asm!` porque está en los bucles más internos y una llamada costaría más
  que la propia operación. Se comprueba contra la referencia demostrada en SPARK.
- Probado y descartado (2026-12-06, i5-10400): dar primero un paso de Euclides con `div` cuando un
  operando del MCD es 2³² veces mayor que el otro. Ganó 1–9 % según la corrida, dentro del ruido,
  y el evaluador Q no cambió: en esta CPU la división de 64 bits (40–90 ciclos) cuesta casi lo
  mismo que las vueltas de Stein que ahorra. El MCD y `mulmod61` (1,1 ns) ya están cerca del
  límite del hardware; el ASM se queda como estaba.
- Más adelante: rutas AVX2 para evaluar 4 puntos de huella a la vez.

- `bf_addmul_1` (2026-12-23): r += a·v sobre n cifras de 64 bits, con BMI2 + ADX: `mulx` no toca las
  banderas y `adcx`/`adox` llevan dos cadenas de acarreo a la vez; desenrollado de 4 en 4, con el
  contador en `lea` + `jrcxz` para no romperlas. Es el bucle interior del producto escolar de
  `kernels/zig/bignum.zig` (base de Karatsuba), que lo llama si Rust ha detectado BMI2 y ADX.
  Producto: 1,10–1,25× frente al bucle de Zig; la primera versión, sin desenrollar, perdía. Se
  comprueba contra Zig y contra el escolar de Rust (`tests/fase22.rs`).

### Zig: precisión alta y kernels numéricos
- `kernels/zig/zk.zig` (prefijo `zk_`): evaluación de fracciones continuas polinómicas en `f64`
  (búsqueda masiva) y `f128` (confirmación, ~34 cifras), con aceleración de convergencia
  (promediado repetido + Richardson).
- Constantes de referencia en `f128` (e, π por Machin, ζ(2), ζ(3) por la serie de Apéry, ln 2).
- `core/build.rs` lo compila con `zig build-lib -static -O ReleaseFast -fcompiler-rt` (compiler-rt
  aporta la aritmética `f128` por software); enlace Rust en `core/src/zk.rs`.
- Kernel de redes de ordenación `zk_net_children` (fase 0.8): aplica cada comparador al conjunto
  de salidas 0/1 posibles, un bitset de 2ⁿ bits, con una máscara y un desplazamiento.
- Kernel del grafo de flips `zk_flip_walk` (`kernels/zig/flips.zig`): búsqueda de algoritmos de
  multiplicación de matrices. Cada factor en {−1, 0, 1} son dos máscaras de bits (+1 y −1), así
  que comparar, negar y sumar factores son pocas operaciones de bits; arrays fijos, sin memoria
  dinámica, y reducción incremental (tras un flip solo se revisan los términos modificados).
  Rust lanza un paseo por hilo con un indicador de parada atómico compartido y **demuestra**
  cada resultado con las ecuaciones de Brent, de forma independiente del kernel. Frente a la
  versión anterior en Rust, misma secuencia de flips y 53–86 veces más rápido por hilo.
- **Columnas y SIMD** (2026-12-06): el esquema se guarda por columnas (todas las máscaras de un
  factor seguidas) y las parejas de un término salen de comparar su factor con 16 términos a la
  vez (`@Vector(16, u32)`): una máscara de bits por factor. Elegir pareja para un flip es contar
  bits y tomar el k-ésimo; las candidatas a fusión son «coinciden en dos de tres factores»,
  `(A∧B)∨(A∧C)∨(B∧C)`. Mismo azar y mismo orden de parejas: las huellas de `medir` no cambian.
  Mejor de varias pasadas: 3×3×3 1,8× (Z) y 1,45× (mod 2) por flip; 5×5×5 3,1× (Z) y 2,4× (mod 2);
  búsqueda 5×5×5 completa (12 hilos, 36 millones de flips) de 31–35 s a 9,6–10,4 s.
  Compilar para la CPU del equipo (`-mcpu native`, AVX2) solo ganó un 10–15 % en Z, dentro del
  ruido en el resto, y el ejecutable dejaría de funcionar en otros procesadores: **descartado**.
- **Azar sin divisiones** (2026-12-06): cada flip pide 5 números en [0, n) y `x % n` es una
  división de 64 bits. Ahora es la parte alta de x·n (Lemire): una multiplicación. Por flip:
  mod 2 3×3×3 1,38×, mod 2 5×5×5 1,15×, Z 5×5×5 1,08×; búsqueda 5×5×5 completa ~13 % más
  rápida. Cambia qué números salen, así que cambian las huellas de flips 3×3×3
  (`1b8ae7197afbb239` y `dd72f0858d367735`); las pruebas de Strassen, Laderman y mod 2 pasan igual.
- Búsqueda **módulo 2** (`zk_flip_walk_gf2`): el esquema y el paseo de `flips.zig` son genéricos
  sobre el cuerpo con `comptime` (enteros: dos máscaras; GF(2): una, sumar es XOR), así que no hay
  una copia del kernel por cuerpo. 2,6× más rápido por flip; Rust levanta el resultado a los
  enteros (`core/src/lift.rs`, sistema lineal sobre GF(2) para los signos) y lo comprueba con
  Brent. Si los signos ±1 no bastan, `lift::hensel` (Rust) levanta a módulo 2⁴⁰ con el
  jacobiano de Brent sobre GF(2) y reconstruye coeficientes racionales; así 3×3×5 llegó a 36
  productos con coeficientes {−4, −2, −1, 0, 1, 2}.
- Búsqueda **módulo 3** (`zk_flip_walk_gf3`, 2026-12-20): otro cuerpo para el mismo kernel genérico,
  con las dos máscaras de los enteros y suma que da la vuelta (1 + 1 ≡ −1). Así caben coeficientes
  como ½ ≡ −1. Rust levanta el resultado con Hensel 3-ádico (`core/src/lift3.rs`), resolviendo cada
  paso sobre GF(3) con dos máscaras de bits.
- Búsqueda **simétrica Z₃** (`zk_flip_walk_sym`, Moosbauer y Poole): en el mismo `flips.zig`, solo
  módulo 2. Reutiliza el azar, los bloques SIMD (`eqBlock`) y las máscaras de términos. Guarda un
  representante por órbita (A, B, C = Wᵀ, así σ es un desplazamiento cíclico) y los términos fijos
  X⊗X⊗X aparte. La pareja de x es cualquier órbita con x en alguna columna: tres comparaciones
  SIMD por bloque, sin importar la posición. Rust recibe el esquema expandido y lo trata como uno
  más. 507 ns por flip de órbita (tres flips) frente a 407 ns por flip de `zk_flip_walk_gf2` en
  5×5×5; 5×5×5 llega a 93 productos en 87 s.
- Paseo **aleatorio** `zk_flip_wander` (mismo `flips.zig`): `k` flips sobre los enteros desde un
  algoritmo dado, sin objetivo ni reinicios, y devuelve donde termina (no el mejor visto). Da
  variantes de un récord con los mismos productos (8 del 93 de 5×5×5 en 2,3 s, cuando una búsqueda
  simétrica de 200 s no pasa de 96). La escritura del resultado se comparte con `walk`
  (`writeOut`); las huellas de `medir` no cambian. No necesita prueba SPARK nueva: usa las mismas
  operaciones de factores (`flip`, `reduce`) que ya comprueba `selftest-spark`, y Rust comprueba
  cada variante con Brent y Fortran antes de guardarla.
- Evaluador de la búsqueda evolutiva `zk_gp_values` (`kernels/zig/gpeval.zig`): racionales i128
  exactos por vectores (cada nodo, para los 24 puntos o los 300 pares (n, k) de una suma),
  tablas de factoriales, Fibonacci y binomiales calculadas con `comptime`. El MCD da un paso de
  Euclides cuando un operando cabe en 64 bits. Rust lo contrasta con `eval.rs` (independiente)
  en `tests/fase15.rs`.

- Enteros grandes `zk_nat_mul` / `zk_nat_divrem` (`kernels/zig/bignum.zig`, 2026-12-12). Son
  la base de `bola.rs`, que calcula exp, sin/cos y ln con 1024–16384 bits en A198683.
  - **Producto:** los limbs u32 de `Nat` se empaquetan en u64. Por debajo de 24 limbs u64 se
    multiplica por el método escolar con productos u128, y por encima con Karatsuba; los
    operandos desequilibrados van por bloques.
  - **División:** algoritmo D de Knuth con dígitos u32 y aritmética de 64 bits. Sustituye a la
    división larga bit a bit de Rust, que se borró (una sola copia).
  - Rust reserva la memoria de trabajo y la reutiliza entre llamadas con un búfer por hilo.
    Reservarla en cada llamada costaba ~300 ns y hacía perder al kernel por debajo de 16 limbs.
  - Umbral `MUL_ZIG` = 8 limbs u32, medido: empata en 8, y en 16 / 32 / 64 limbs gana 1,6× /
    2,3× / 2,5×. A 16384 bits, 4,0× (`medir`: 57 µs frente a 226 µs, misma huella).
  - Fin a fin, en `torres 14 256 contrastar` (A/B intercalado): 110 s → 55 s, misma memoria y
    mismos resultados.
  - Pruebas (`tests/fase22.rs`): el producto se compara con el escolar de Rust (17 × 17 tamaños,
    limbs extremos, (2^k − 1)² hasta k = 50000). La división se comprueba con q·d + r = u,
    r < d (3000 casos y los bordes de la corrección de q̂). Mutaciones comprobadas: sin la resta
    de z₂ en Karatsuba o sin la corrección de q̂, la prueba falla.
- Producto de números muy grandes (`kernels/zig/ntt.zig`, 2026-12-18): transformada numérica
  módulo p = 2⁶⁴ − 2³² + 1.
  - Un solo primo: dígitos de b ≤ 24 bits con min(dígitos)·(2^b − 1)² < p, así que no hay CRT.
    La reducción de 128 bits son sumas y desplazamientos.
  - Lo llama `zk_nat_mul` desde 2500 limbs u64 (1250 en cuadrados). Frente a Karatsuba: empata
    en el umbral, 1,0–1,5× a 3000–4096 limbs (según el relleno) y 1,9× a 8192 (`medir`).
  - Pruebas en `tests/fase22.rs`: contra Karatsuba forzado y contra (2^k − 1)².

#### Lo que se midió y se descartó (`bforthen medir`, mejor de 5 pasadas, misma huella)
| Cambio | Aptitud por fórmula | Decisión |
|---|---|---|
| Evaluador Rust anterior | 30,7 µs | sustituido |
| Zig por vectores (misma aritmética) | 30,0 µs (−2 %) | se queda solo porque reúne la evaluación en un sitio |
| + paso de Euclides en el MCD | **22,7 µs (−26 %)** | ✅ |
| + multiplicación de 64 bits antes de la de 128 | 25,3 µs (peor) | ❌ LLVM ya lo resuelve bien |
| + `u128 mod u64` con `div` en ASM | 33,8 µs frente a 33,3 µs | ❌ la rutina de LLVM ya usa `div` |

Conclusión: Rust, Zig y C compilan con LLVM; el mismo algoritmo da casi el mismo código máquina.
Un lenguaje aporta velocidad cuando da algo que los otros no (máscaras de bits y `comptime` en
Zig, instrucciones que el compilador no emite en ASM); la mayor parte de la ganancia sale del
algoritmo.

### C: biblioteca de algoritmos clásicos
- `kernels/c/`: 39 sucesiones generadas por **algoritmos** (Euclides, criba de Eratóstenes,
  exponenciación rápida, programación dinámica, triángulos de Pascal y de Aitken, Collatz…),
  con enteros grandes propios en base 10⁹ (`ck_big.c`, hasta ~1000 cifras).
- Produce las **sucesiones objetivo** para las que el motor busca fórmulas (fase 0.5).
- Interfaz en `kernels/c/include/ck.h`; enlace Rust en `core/src/ck.rs`.
- Optimización (2026-12-06), con la huella de los 35 228 términos (39 sucesiones × hasta 1000)
  idéntica antes y después:
  - `ck_big_mul` acumula los productos parciales en 64 bits y propaga los acarreos cada 16
    filas (16·(10⁹ − 1)² + 10⁹ < 2⁶⁴), en lugar de dividir en cada producto: `catalan_dp` 1,9×.
  - Suma y resta sin saltos por cifra (parte común y cola por separado): 6–12 % en las
    sucesiones que solo suman (Pascal, Bell, particiones).
  - `domino` sigue siendo la suma de binomiales, pero cada C(n−k, k) sale del anterior con dos
    productos y una división exacta: 1000 términos en 61 ms en lugar de 7,9 s (129×).
  - En Rust, `Nat::from_decimal` (lee los términos que escribe C) trabaja sobre un solo vector:
    las sucesiones sencillas pasan de ~7,5 a ~2,6 ms por 1000 términos.
  - Catálogo completo (`bforthen sucesiones`): 1000 términos de 12,3 s a 1,4 s (8,9×); 200
    términos de 65–108 ms a 38–45 ms.
- `core/build.rs` (propio, sin crates) la compila con `zig cc -std=c11 -O2 -Wall -Wextra
  -Wpedantic -Werror`, la empaqueta con `zig ar` y la enlaza de forma estática. El
  ejecutable de Zig se puede cambiar con la variable `BFORTHEN_ZIG`.

### Fortran: verificador independiente
- `verify/fortran/cfverify.f90` en `real(16)` (precisión cuádruple, ~34 cifras), compilado por
  `core/build.rs` si hay `gfortran` (variable `BFORTHEN_GFORTRAN` para otra ruta). Sirve el
  gfortran MinGW de 32 bits: se ejecuta como proceso aparte.
- Calcula las constantes con **fórmulas distintas** de las de Zig (`exp`, `atan` y `log` de la
  biblioteca de gfortran, y ζ(3) por suma directa con corrección de Euler-Maclaurin).
- Protocolo de texto en [VERIFICACION.md](VERIFICACION.md): responde `OK <cifras> <valor>` o `FAIL <motivo>`.
- **Algoritmos de matrices** (2026-12-06): con la petición `BR`, desarrolla el tensor del
  algoritmo, Σ u ⊗ v ⊗ w, con operaciones de arrays en enteros de 64 bits (una columna `u`
  por cada pareja de coeficientes de v y w no nulos) y lo compara con el tensor de la
  multiplicación. Cada récord de matrices tiene que pasar las ecuaciones de Brent en Rust **y**
  en Fortran; la línea del registro lo dice (`[ecuaciones de Brent …; Fortran: todas]`).
  El lado Rust (lanzar procesos y repartir peticiones) está en `core/src/fortran.rs`, compartido
  con las fracciones continuas.
- **OEIS A198683** (2026-12-12): con la petición `TI <n>`, calcula a(1..n) con exponentes
  `complex(16)`, sin bolas ni formas exactas. Agrupa con una tolerancia relativa de 10⁻²⁴ y
  responde con la separación mínima entre clases y los candidatos dudosos (fuera del rango de
  real(16), o con |E| demasiado grande para decidir Re E mód 4).
  - **Coincide con OEIS hasta n = 11**, con 0 dudosos y separación mínima de 1,6·10⁻¹⁶: menos que
    la precisión de f64, y por eso el prototipo en f64 daba 1151.
  - En n = 12 da 2922, no 2926: hay pares de valores que coinciden en más de 24 cifras (3 con
    10⁻²⁸ y 2 incluso con 10⁻³¹, ya en el ruido de real(16)). Las bolas de 256 bits los separan.
    Es probablemente el motivo de que a(12) se discutiera durante años entre 2919 y 2926.
  - `bforthen torres` lo muestra como «tercera vía», y `tests/fase22.rs` exige la coincidencia
    hasta n = 11.
- Al ser otro lenguaje, otro compilador y otro proceso, un error en el núcleo Rust/Zig no puede "confirmarse a sí mismo".

### Ada/SPARK: prueba formal
- `verify/spark/src/bforthen-arith.ad[sb]`: paquete `Bforthen.Arith` con contratos demostrados por
  `gnatprove` (169/169 comprobaciones en todo el proyecto, sin justificaciones ni `pragma Assume`). Incluye `Mulmod`, cuyo
  contrato dice `resultado = a·b mod (2⁶¹ − 1)` con enteros matemáticos de 128 bits, además de
  `Addmod`, `Submod`, `Negmod`, `Reduce`, `Powmod` y suma y producto `i64` con detección exacta de desbordamiento.
- `verify/spark/src/bforthen-factors.ad[sb]`: paquete `Bforthen.Factors`, **referencia demostrada del
  kernel Zig de matrices** (`kernels/zig/flips.zig`). Las mismas operaciones de bits sobre las
  máscaras +1/−1 (`Neg`, `Is_Zero`, `Sign`, `Combine`), con contratos que dicen, coeficiente a
  coeficiente, que equivalen a negar, comparar y sumar X + λ·Y en {−1, 0, 1}. La parte «existe un
  coeficiente que…» se demuestra con un lema fantasma (`Some_Bit`, invariante de bucle). Se
  comprobó que la prueba falla si se rompe la cancelación +1/−1 de `Combine`.
- Desde el kernel SIMD (2026-12-06) también demuestra lo que el kernel calcula por carril: la
  postcondición de `Sign` dice que σ es exactamente `Pos_Lane`/`Neg_Lane` (las comparaciones
  de máscaras de `Z.matches`); `Two_Of_Three` (candidatas a fusión) bit a bit; y módulo 2,
  `Add2` (XOR = suma de coeficientes mod 2) y `Same2` (máscaras iguales ⇔ coeficientes iguales).
  Con `Two_Of_Three` o `Neg_Lane` rotos a propósito, `gnatprove` no los demuestra.
- Para la búsqueda simétrica (2026-12-07): `Transpose` (el bit K es el bit (K mod N)·N + K / N del
  original) y `Lemma_Involution` (trasponer dos veces es la identidad, σ³ = id). Con la traspuesta
  rota a propósito, `gnatprove` falla; con la de Zig rota, `selftest-spark` da los fallos.
- Es la **referencia demostrada** del kernel ASM. El ejecutable `bforthen-spark` (proceso aparte,
  protocolo de texto) se compila desde `core/build.rs` con `gnatmake`, de forma opcional;
  `bforthen selftest-spark` le envía millones de casos y los compara con el ASM y con el kernel Zig
  de flips (`zk_factor_ops` y `zk_factor_ops_gf2`: la búsqueda SIMD de parejas de la búsqueda
  real, con Y en un carril y un número de términos que cambian en cada caso): 0 discrepancias, y con
  la cancelación rota en Zig a propósito, la comparación la detecta al instante.
- Demostración: `gnatprove -P verify/spark/bforthen_spark.gpr` (nivel 2, avisos como errores).
- `verify/ada/bforthen_torres.adb` (2026-12-18): contraste de los monstruos de OEIS A198683. No está
  demostrado con SPARK.
  - Usa los enteros grandes de la biblioteca estándar de Ada 2022, limitados a 6400 bits; de ahí la
    mantisa de 1024.
  - Un logaritmo se guarda en dos partes, la gigante y la constante. Sumarlas perdía factores como
    iπ/2 y daba 6 igualdades falsas en n = 16.
  - `build.rs` lo compila con `gnatmake`. Sin GNAT, `torres` lo avisa y sigue.

## Herramientas detectadas en este equipo (2026-11-30)

| Herramienta | Versión | Estado |
|---|---|---|
| rustc / cargo | 1.100.0, `x86_64-pc-windows-msvc` | ✅ |
| zig | 0.14.1 | ✅ (también sirve como compilador C) |
| gcc | MinGW.org 6.3.0 | ⚠️ 32 bits, no enlaza con Rust x64 |
| gfortran | MinGW.org 6.3.0 | ✅ 32 bits con `real(16)`; se usa como proceso aparte (fase 0.6) |
| GNAT / gnatprove | 16.1 / 16.1 | ✅ obtenidos con Alire (solo las herramientas, ningún crate) (fase 0.7) |
| NASM | — | no hace falta (`global_asm!`) |

Todas las herramientas necesarias están instaladas. `core/build.rs` encuentra GNAT en el PATH, en `BFORTHEN_GNAT_BIN` o en la caché de cadenas de Alire.
