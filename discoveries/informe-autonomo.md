# Informe de ejecución autónoma de Bforthen

| | |
|---|---|
| Inicio | 2026-12-02T13:22:52Z |
| Última actualización | 2026-12-04T23:05:22Z |
| Duración pedida | 24 h |
| Transcurrido en esta sesión | 3 h 00 min |
| Trabajado en total (todas las sesiones) | 6.48 h de 24 h |
| Ciclos completados | 18 |
| Semilla | 1796217772543695676 |
| Hilos | 12 |
| Huella del ejecutable | `6e406499879c39a8` |

## Integridad

Kernel ASM de las huellas comparado con la referencia Ada/SPARK demostrada:

- 2026-12-04T23:05:22Z: 1001747 casos, 0 discrepancias

## Tareas

| Tarea | Ejecuciones | Tiempo | Hallazgos nuevos | Errores |
|---|---|---|---|---|
| evolutiva | 9 | 5296 s | 1 | 0 |
| integridad | 1 | 2 s | 0 | 0 |
| matrices | 9 | 5400 s | 4 | 0 |
| redes | 9 | 101 s | 0 | 0 |

## Hallazgos nuevos en esta ejecución (5)

- `algoritmos.log`: 2026-12-04T22:55:19Z  DEMOSTRADO  matrices 4x4x4  59 productos (trivial 64)  [ecuaciones de Brent 4096/4096]  M1 = A24 · B43; M2 = A41 · B13; M3 = (A11 − A41) · B11; M4 = A12 · (B23 + B43); M5 = (A21 + A41) · B13; M6 = (A22 − A23) · B33; M7
- `algoritmos.log`: 2026-12-04T22:35:11Z  DEMOSTRADO  matrices 3x4x4  43 productos (trivial 48)  [ecuaciones de Brent 2304/2304]  M1 = (A21 − A23) · B11; M2 = A22 · (B21 + B41); M3 = (A11 − A12 + A14) · B23; M4 = (A12 − A22) · (B12 + B22); M5 = (A22 + A23 − A2
- `evolutiva.log`: 2026-12-04T22:25:11Z  INDECIDIDO  evolutiva  primos  a(n) = 1 - C(((-(-1)^n!)^n)^sum(k, 0, n, fib(k)), fib(n)) + (C((-1)^fib(sum(k, 0, n, 2)), -(-1)^fib(n)) + n)/3  [tamaño 35; INDECIDIDO: solo se pudo evaluar n = 0..24]
- `algoritmos.log`: 2026-12-04T22:16:29Z  DEMOSTRADO  matrices 3x3x4  30 productos (trivial 36)  [ecuaciones de Brent 1296/1296]  M1 = A11 · (B12 − B13); M2 = (A23 − A33) · B32; M3 = A11 · (B11 + B12 − B13); M4 = (A12 + A21 − A22) · B21; M5 = (A12 − A13) · (B2
- `algoritmos.log`: 2026-12-04T21:56:09Z  DEMOSTRADO  matrices 2x4x4  28 productos (trivial 32)  [ecuaciones de Brent 1024/1024]  M1 = A22 · B21; M2 = (A11 + A12) · B12; M3 = (A13 + A23) · B34; M4 = (A21 − A23) · B31; M5 = A12 · (B13 − B23 + B44); M6 = A21 · (

## Récords: multiplicación de matrices

| Forma | Método escolar | Mejor registrado | Mejor conocido |
|---|---|---|---|
| 2×2·2×2 | 8 | 7 | 7 |
| 2×2·2×3 | 12 | 11 | 11 |
| 2×3·3×3 | 18 | 15 | 15 |
| 2×2·2×4 | 16 | 14 | 14 |
| 3×3·3×3 | 27 | 23 | 23 |
| 2×3·3×4 | 24 | 20 | 20 |
| 2×4·4×4 | 32 | 28 | 26 |
| 3×3·3×4 | 36 | 30 | 29 |
| 3×4·4×4 | 48 | 43 | 38 |
| 4×4·4×4 | 64 | 59 | 49 |

## Récords: redes de ordenación

| n | Mejor registrado | Óptimo conocido |
|---|---|---|
| 2 | 1 | 1 |
| 3 | 3 | 3 |
| 4 | 5 | 5 |
| 5 | 9 | 9 |
| 6 | 12 | 12 |
| 7 | 16 | 16 |
| 8 | 19 | 19 |
| 9 | 25 | 25 |
| 10 | 30 | 29 |
| 11 | 35 | 35 |
| 12 | 39 | 39 |

## Registros (`discoveries/`)

| Registro | Líneas por estado |
|---|---|
| `identidades.log` | CONJETURA 1100 · DEMOSTRADO 1660 · INDECIDIDO 239 |
| `sucesiones.log` | CONJETURA 10 · DEMOSTRADO 14 |
| `fracciones.log` | CONJETURA 46 |
| `algoritmos.log` | DEMOSTRADO 28 |
| `evolutiva.log` | CONJETURA 5 · DEMOSTRADO 6 · INDECIDIDO 1 |

## Pendientes

Sucesiones de la biblioteca C aún sin fórmula: tribonacci, perrin, bell, particiones, phi, sigma, divisores, collatz, popcount.

## Auditoría

Cada tarea está en `discoveries/autonomo.log` con su inicio, fin, parámetros, semilla,
duración y resultado. Los hallazgos se pueden reproducir con los comandos de
`docs/NUCLEO.md` y las semillas anotadas. Para reanudar una ejecución interrumpida:
`bforthen autonomo reanudar`.
