# Informe de ejecución autónoma de Bforthen

| | |
|---|---|
| Inicio | 2026-12-08T14:13:23Z |
| Última actualización | 2026-12-08T14:13:37Z |
| Duración pedida | 6 h |
| Transcurrido en esta sesión | 0 h 00 min |
| Trabajado en total (todas las sesiones) | 0.00 h de 6 h |
| Ciclos completados | 0 |
| Semilla | 1796739203201454772 |
| Hilos | 12 |
| Huella del ejecutable | `5745afaccba18627` |

## Integridad

Kernel ASM de las huellas comparado con la referencia Ada/SPARK demostrada:

- 2026-12-08T14:13:24Z: 1068069 casos, 0 discrepancias

## Tareas

| Tarea | Ejecuciones | Tiempo | Hallazgos nuevos | Errores |
|---|---|---|---|---|
| fracciones | 1 | 2 s | 0 | 0 |
| integridad | 1 | 2 s | 0 | 0 |
| mineria | 1 | 3 s | 0 | 0 |
| sucesiones | 1 | 4 s | 0 | 0 |

## Hallazgos nuevos en esta ejecución (0)

Ninguno todavía.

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
| 4×4·4×4 | 64 | 49 | 48 |
| 3×3·3×5 | 45 | 36 | 36 |
| 4×4·4×5 | 80 | 62 | 61 |
| 4×5·5×5 | 100 | 76 | 76 |
| 5×5·5×5 | 125 | 93 | 93 |
| 2×3·3×5 | 30 | 25 | 25 |
| 2×4·4×5 | 40 | 33 | 32 |
| 2×5·5×5 | 50 | 41 | 40 |
| 3×4·4×5 | 60 | 48 | 47 |
| 3×5·5×5 | 75 | 59 | 58 |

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
| `algoritmos.log` | DEMOSTRADO 52 |
| `evolutiva.log` | CONJETURA 6 · DEMOSTRADO 6 |

## Pendientes

Sucesiones de la biblioteca C aún sin fórmula: tribonacci, perrin, bell, particiones, phi, primos, sigma, divisores, collatz.

## Auditoría

Cada tarea está en `discoveries/autonomo.log` con su inicio, fin, parámetros, semilla,
duración y resultado. Los hallazgos se pueden reproducir con los comandos de
`docs/NUCLEO.md` y las semillas anotadas. Para reanudar una ejecución interrumpida:
`bforthen autonomo reanudar`.
