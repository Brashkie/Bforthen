# Informe de ejecución autónoma de Bforthen

| | |
|---|---|
| Inicio | 2026-12-02T13:22:52Z |
| Última actualización | 2026-12-05T23:49:12Z |
| Duración pedida | 24 h |
| Transcurrido en esta sesión | 3 h 00 min |
| Trabajado en total (todas las sesiones) | 9.48 h de 24 h |
| Ciclos completados | 28 |
| Semilla | 1796217772543695676 |
| Hilos | 12 |
| Huella del ejecutable | `f0d4bcd9986c520a` |

## Integridad

Kernel ASM de las huellas comparado con la referencia Ada/SPARK demostrada:

- 2026-12-05T23:49:12Z: 1001747 casos, 0 discrepancias

## Tareas

| Tarea | Ejecuciones | Tiempo | Hallazgos nuevos | Errores |
|---|---|---|---|---|
| evolutiva | 10 | 5954 s | 0 | 0 |
| integridad | 1 | 3 s | 0 | 0 |
| matrices | 10 | 4226 s | 8 | 0 |
| redes | 10 | 610 s | 0 | 0 |

## Hallazgos nuevos en esta ejecución (8)

- `algoritmos.log`: 2026-12-05T22:55:43Z  DEMOSTRADO  matrices 5x5x5  106 productos (trivial 125)  [ecuaciones de Brent 15625/15625]  M1 = A22 · B24; M2 = A41 · B11; M3 = A42 · B21; M4 = (A13 − A23) · B34; M5 = A14 · (B45 + B55); M6 = (A14 − A15) · B55; M7 = A
- `algoritmos.log`: 2026-12-05T22:35:29Z  DEMOSTRADO  matrices 4x5x5  84 productos (trivial 100)  [ecuaciones de Brent 10000/10000]  M1 = A31 · B14; M2 = A32 · B24; M3 = (A11 + A12) · B13; M4 = A11 · (B12 + B22); M5 = (A11 − A12) · B22; M6 = A12 · (B13 − B23);
- `algoritmos.log`: 2026-12-05T22:13:35Z  DEMOSTRADO  matrices 4x4x5  63 productos (trivial 80)  [ecuaciones de Brent 6400/6400]  M1 = A11 · (B11 + B31); M2 = (A21 − A23) · B15; M3 = (A22 + A24) · B22; M4 = (A22 − A42) · B25; M5 = A23 · (B15 + B35); M6 = (A24 
- `algoritmos.log`: 2026-12-05T21:52:43Z  DEMOSTRADO  matrices 3x3x5  37 productos (trivial 45)  [ecuaciones de Brent 2025/2025]  M1 = A11 · B12; M2 = (A21 + A31) · B14; M3 = (A31 − A32) · (B25 + B35); M4 = (A12 − A13) · (B12 + B13 + B23); M5 = (A22 − A23 + A3
- `algoritmos.log`: 2026-12-05T21:32:15Z  DEMOSTRADO  matrices 4x4x4  49 productos (trivial 64)  [ecuaciones de Brent 4096/4096]  M1 = (A21 + A41) · B14; M2 = (A22 + A42) · B24; M3 = (A23 + A43) · B34; M4 = (A24 + A44) · B44; M5 = (A41 + A43) · B32; M6 = A41 ·
- `algoritmos.log`: 2026-12-05T21:22:05Z  DEMOSTRADO  matrices 3x4x4  39 productos (trivial 48)  [ecuaciones de Brent 2304/2304]  M1 = A24 · (B41 − B42); M2 = (A12 − A14) · (B41 − B44); M3 = (A21 − A31) · (B12 + B22); M4 = (A21 − A22) · (B21 − B22); M5 = (A31 
- `algoritmos.log`: 2026-12-05T21:00:22Z  DEMOSTRADO  matrices 3x3x4  29 productos (trivial 36)  [ecuaciones de Brent 1296/1296]  M1 = A33 · B32; M2 = (A11 − A12) · B22; M3 = (A11 − A12 + A13) · B21; M4 = (A12 + A22) · (B22 + B24); M5 = (A13 − A33) · (B11 − B3
- `algoritmos.log`: 2026-12-05T20:49:29Z  DEMOSTRADO  matrices 2x4x4  26 productos (trivial 32)  [ecuaciones de Brent 1024/1024]  M1 = A22 · (B22 + B42); M2 = A23 · (B13 − B33); M3 = (A11 − A12 + A13) · B13; M4 = (A21 + A22 − A24) · (B11 − B31); M5 = A12 · (B2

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
| 3×3·3×5 | 45 | 37 | 0 |
| 4×4·4×5 | 80 | 63 | 0 |
| 4×5·5×5 | 100 | 84 | 0 |
| 5×5·5×5 | 125 | 106 | 0 |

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
| `algoritmos.log` | DEMOSTRADO 36 |
| `evolutiva.log` | CONJETURA 5 · DEMOSTRADO 6 |

## Pendientes

Sucesiones de la biblioteca C aún sin fórmula: tribonacci, perrin, bell, particiones, phi, primos, sigma, divisores, collatz, popcount.

## Auditoría

Cada tarea está en `discoveries/autonomo.log` con su inicio, fin, parámetros, semilla,
duración y resultado. Los hallazgos se pueden reproducir con los comandos de
`docs/NUCLEO.md` y las semillas anotadas. Para reanudar una ejecución interrumpida:
`bforthen autonomo reanudar`.
