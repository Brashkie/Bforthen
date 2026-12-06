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
- Más adelante: rutas AVX2 para evaluar 4 puntos de huella a la vez.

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
- Búsqueda **módulo 2** (`zk_flip_walk_gf2`): el esquema y el paseo de `flips.zig` son genéricos
  sobre el cuerpo con `comptime` (enteros: dos máscaras; GF(2): una, sumar es XOR), así que no hay
  una copia del kernel por cuerpo. 2,6× más rápido por flip; Rust levanta el resultado a los
  enteros (`core/src/lift.rs`, sistema lineal sobre GF(2) para los signos) y lo comprueba con
  Brent.
- Evaluador de la búsqueda evolutiva `zk_gp_values` (`kernels/zig/gpeval.zig`): racionales i128
  exactos por vectores (cada nodo, para los 24 puntos o los 300 pares (n, k) de una suma),
  tablas de factoriales, Fibonacci y binomiales calculadas con `comptime`. El MCD da un paso de
  Euclides cuando un operando cabe en 64 bits. Rust lo contrasta con `eval.rs` (independiente)
  en `tests/fase15.rs`.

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
- Al ser otro lenguaje, otro compilador y otro proceso, un error en el núcleo Rust/Zig no puede "confirmarse a sí mismo".

### Ada/SPARK: prueba formal
- `verify/spark/src/bforthen-arith.ad[sb]`: paquete `Bforthen.Arith` con contratos demostrados por
  `gnatprove` (127/127 comprobaciones en todo el proyecto, sin justificaciones ni `pragma Assume`). Incluye `Mulmod`, cuyo
  contrato dice `resultado = a·b mod (2⁶¹ − 1)` con enteros matemáticos de 128 bits, además de
  `Addmod`, `Submod`, `Negmod`, `Reduce`, `Powmod` y suma y producto `i64` con detección exacta de desbordamiento.
- `verify/spark/src/bforthen-factors.ad[sb]`: paquete `Bforthen.Factors`, **referencia demostrada del
  kernel Zig de matrices** (`kernels/zig/flips.zig`). Las mismas operaciones de bits sobre las
  máscaras +1/−1 (`Neg`, `Is_Zero`, `Sign`, `Combine`), con contratos que dicen, coeficiente a
  coeficiente, que equivalen a negar, comparar y sumar X + λ·Y en {−1, 0, 1}. La parte «existe un
  coeficiente que…» se demuestra con un lema fantasma (`Some_Bit`, invariante de bucle). Se
  comprobó que la prueba falla si se rompe la cancelación +1/−1 de `Combine`.
- Es la **referencia demostrada** del kernel ASM. El ejecutable `bforthen-spark` (proceso aparte,
  protocolo de texto) se compila desde `core/build.rs` con `gnatmake`, de forma opcional;
  `bforthen selftest-spark` le envía millones de casos y los compara con el ASM y con el kernel Zig
  de flips (`zk_factor_ops`, las mismas funciones que usa la búsqueda): 0 discrepancias, y con
  la cancelación rota en Zig a propósito, la comparación la detecta al instante.
- Demostración: `gnatprove -P verify/spark/bforthen_spark.gpr` (nivel 2, avisos como errores).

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
