# Informe de ejecución autónoma de Bforthen

| | |
|---|---|
| Inicio | 2026-12-07T22:07:09Z |
| Última actualización | 2026-12-08T01:07:11Z |
| Duración pedida | 6 h |
| Transcurrido en esta sesión | 3 h 00 min |
| Trabajado en total (todas las sesiones) | 3.00 h de 6 h |
| Ciclos completados | 10 |
| Semilla | 1796681229497821380 |
| Hilos | 12 |
| Huella del ejecutable | `426716ee15256f01` |

## Integridad

Kernel ASM de las huellas comparado con la referencia Ada/SPARK demostrada:

- 2026-12-07T22:07:24Z: 1068069 casos, 0 discrepancias
- 2026-12-08T01:07:11Z: 1068069 casos, 0 discrepancias

## Tareas

| Tarea | Ejecuciones | Tiempo | Hallazgos nuevos | Errores |
|---|---|---|---|---|
| evolutiva | 9 | 5281 s | 0 | 0 |
| fracciones | 4 | 16 s | 0 | 0 |
| integridad | 2 | 12 s | 0 | 0 |
| matrices | 10 | 5426 s | 1 | 0 |
| mineria | 1 | 14 s | 0 | 0 |
| redes | 9 | 24 s | 0 | 0 |
| sucesiones | 1 | 14 s | 0 | 0 |

## Hallazgos nuevos en esta ejecución (1)

- `algoritmos.log`: 2026-12-07T23:14:37Z  DEMOSTRADO  matrices 4x5x5  76 productos (trivial 100)  [ecuaciones de Brent 10000/10000; Fortran: todas]  M1 = (A13 − A33) · B35; M2 = (A22 − A24) · B44; M3 = (A42 − A44) · B22; M4 = A44 · (B22 + B42); M5 = (A11 + A35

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
| 3×4·4×4 | 48 | 38 | 38 |
| 4×4·4×4 | 64 | 49 | 49 |
| 3×3·3×5 | 45 | 36 | 36 |
| 4×4·4×5 | 80 | 62 | 61 |
| 4×5·5×5 | 100 | 76 | 76 |
| 5×5·5×5 | 125 | 93 | 93 |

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
| `algoritmos.log` | DEMOSTRADO 46 |
| `evolutiva.log` | CONJETURA 6 · DEMOSTRADO 6 |

## Pendientes

Sucesiones de la biblioteca C aún sin fórmula: tribonacci, perrin, bell, particiones, phi, primos, sigma, divisores, collatz.

## Auditoría

Cada tarea está en `discoveries/autonomo.log` con su inicio, fin, parámetros, semilla,
duración y resultado. Los hallazgos se pueden reproducir con los comandos de
`docs/NUCLEO.md` y las semillas anotadas. Para reanudar una ejecución interrumpida:
`bforthen autonomo reanudar`.
