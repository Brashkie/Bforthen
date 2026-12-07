# Informe de ejecución autónoma de Bforthen

| | |
|---|---|
| Inicio | 2026-12-02T13:22:52Z |
| Última actualización | 2026-12-06T23:55:55Z |
| Duración pedida | 24 h |
| Transcurrido en esta sesión | 3 h 00 min |
| Trabajado en total (todas las sesiones) | 15.82 h de 24 h |
| Ciclos completados | 47 |
| Semilla | 1796217772543695676 |
| Hilos | 12 |
| Huella del ejecutable | `4dd8184876bcf0e0` |

## Integridad

Kernel ASM de las huellas comparado con la referencia Ada/SPARK demostrada:

- 2026-12-06T23:55:55Z: 1002003 casos, 0 discrepancias

## Tareas

| Tarea | Ejecuciones | Tiempo | Hallazgos nuevos | Errores |
|---|---|---|---|---|
| evolutiva | 9 | 5102 s | 1 | 0 |
| integridad | 1 | 2 s | 0 | 0 |
| matrices | 9 | 5406 s | 1 | 0 |
| redes | 9 | 284 s | 0 | 0 |

## Hallazgos nuevos en esta ejecución (2)

- `evolutiva.log`: 2026-12-06T21:36:24Z  CONJETURA   evolutiva  popcount  a(n) = sum(k, 0, n, C(C(1, (-1)^(1 - C(-k, k))), (-1)^(fib(k) + C(n, k))))  [tamaño 22; CONJETURA: coincide exactamente en n = 0..119]
- `algoritmos.log`: 2026-12-06T21:26:47Z  DEMOSTRADO  matrices 5x5x5  105 productos (trivial 125)  [ecuaciones de Brent 15625/15625; Fortran: todas]  M1 = A45 · B54; M2 = A55 · B55; M3 = (A13 − A23) · B31; M4 = A24 · (B45 − B55); M5 = (A43 − A44) · B43; M6 = (

## Récords: multiplicación de matrices

| Forma | Método escolar | Mejor registrado | Mejor conocido |
|---|---|---|---|
| 2×2·2×2 | 8 | 7 | 7 |
| 2×2·2×3 | 12 | 11 | 11 |
| 2×3·3×3 | 18 | 15 | 15 |
| 2×2·2×4 | 16 | 14 | 14 |
| 3×3·3×3 | 27 | 23 | 23 |
| 2×3·3×4 | 24 | 20 | 20 |
| 2×4·4×4 | 32 | 26 | 26 |
| 3×3·3×4 | 36 | 29 | 29 |
| 3×4·4×4 | 48 | 39 | 38 |
| 4×4·4×4 | 64 | 49 | 49 |
| 3×3·3×5 | 45 | 37 | 36 |
| 4×4·4×5 | 80 | 63 | 61 |
| 4×5·5×5 | 100 | 84 | 76 |
| 5×5·5×5 | 125 | 105 | 93 |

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
| `algoritmos.log` | DEMOSTRADO 37 |
| `evolutiva.log` | CONJETURA 6 · DEMOSTRADO 6 |

## Pendientes

Sucesiones de la biblioteca C aún sin fórmula: tribonacci, perrin, bell, particiones, phi, primos, sigma, divisores, collatz.

## Auditoría

Cada tarea está en `discoveries/autonomo.log` con su inicio, fin, parámetros, semilla,
duración y resultado. Los hallazgos se pueden reproducir con los comandos de
`docs/NUCLEO.md` y las semillas anotadas. Para reanudar una ejecución interrumpida:
`bforthen autonomo reanudar`.
