# Informe de ejecución autónoma de Bforthen

| | |
|---|---|
| Inicio | 2026-12-02T13:22:52Z |
| Última actualización | 2026-12-02T19:40:16Z |
| Duración pedida | 24 h |
| Transcurrido en esta sesión | 1 h 37 min |
| Trabajado en total (todas las sesiones) | 3.47 h de 24 h |
| Ciclos completados | 9 |
| Semilla | 1796217772543695676 |
| Hilos | 12 |
| Huella del ejecutable | `bd855c4d9b42a937` |

## Integridad

Kernel ASM de las huellas comparado con la referencia Ada/SPARK demostrada:


## Tareas

| Tarea | Ejecuciones | Tiempo | Hallazgos nuevos | Errores |
|---|---|---|---|---|
| evolutiva | 4 | 2448 s | 0 | 0 |
| matrices | 5 | 3061 s | 2 | 0 |
| redes | 5 | 292 s | 0 | 0 |

## Hallazgos nuevos en esta ejecución (2)

- `algoritmos.log`: 2026-12-02T19:20:10Z  DEMOSTRADO  matrices 4x4x4  63 productos (trivial 64)  [ecuaciones de Brent 4096/4096]  M1 = A21 · B12; M2 = A22 · B22; M3 = A23 · B32; M4 = A44 · B42; M5 = (A13 + A23) · B32; M6 = A13 · (B32 + B34); M7 = (A13 − A33) ·
- `algoritmos.log`: 2026-12-02T18:34:57Z  DEMOSTRADO  matrices 3x3x4  32 productos (trivial 36)  [ecuaciones de Brent 1296/1296]  M1 = (A11 + A21) · B14; M2 = A11 · (B12 + B22); M3 = A13 · (B23 − B33); M4 = (A13 − A33) · B32; M5 = A23 · (B24 − B34); M6 = (A13 

## Récords: multiplicación de matrices

| Forma | Método escolar | Mejor registrado | Mejor conocido |
|---|---|---|---|
| 2×2·2×2 | 8 | 7 | 7 |
| 2×2·2×3 | 12 | 11 | 11 |
| 2×3·3×3 | 18 | 15 | 15 |
| 2×2·2×4 | 16 | 14 | 14 |
| 3×3·3×3 | 27 | 23 | 23 |
| 2×3·3×4 | 24 | 20 | 20 |
| 2×4·4×4 | 32 | 31 | 26 |
| 3×3·3×4 | 36 | 32 | 29 |
| 3×4·4×4 | 48 | — | 38 |
| 4×4·4×4 | 64 | 63 | 49 |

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
| `algoritmos.log` | DEMOSTRADO 24 |
| `evolutiva.log` | CONJETURA 5 · DEMOSTRADO 6 |

## Pendientes

Sucesiones de la biblioteca C aún sin fórmula: tribonacci, perrin, bell, particiones, phi, primos, sigma, divisores, collatz, popcount.

## Auditoría

Cada tarea está en `discoveries/autonomo.log` con su inicio, fin, parámetros, semilla,
duración y resultado. Los hallazgos se pueden reproducir con los comandos de
`docs/NUCLEO.md` y las semillas anotadas. Para reanudar una ejecución interrumpida:
`bforthen autonomo reanudar`.
