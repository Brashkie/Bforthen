# Líneas de investigación

## 1. Minería de identidades

**Pregunta:** ¿qué pares de expresiones distintas valen siempre lo mismo?

**Método:** enumerar todas las expresiones hasta el tamaño s; agruparlas por huella; cada grupo con
más de un miembro **no trivial** es una identidad candidata. Después, verificación.

**Escala esperada:** con equivalencia observacional, tamaño 9–11 → decenas de millones de expresiones
evaluadas y unos pocos millones de clases distintas.

**Ejemplos de lo que debe redescubrir (control):**
- `Σ k = n(n+1)/2`, `Σ k³ = (Σ k)²`
- `F(n+1)·F(n−1) − F(n)² = (−1)ⁿ` (Cassini)
- `Σ C(n,k) = 2ⁿ`, `C(2n,n)/(n+1) = Catalan(n)`

Si no redescubre lo conocido, no se puede confiar en lo que diga que es nuevo.

## 2. Fórmulas cerradas para sucesiones (regresión simbólica exacta)

**Pregunta:** dada una sucesión producida por un algoritmo (C), ¿cuál es la fórmula más corta que la genera?

**Método:** la huella de la sucesión objetivo se calcula en los mismos puntos; se busca en la tabla
durante la enumeración. Para sucesiones sin forma polinómica: búsqueda de recurrencias lineales (Berlekamp–Massey mod p) y fórmulas con `n!`, `C(n,k)`, `2ⁿ`.

## 3. Fórmulas para constantes

**Pregunta:** ¿qué fracciones continuas polinómicas

```
           b(1)
a(0) + ─────────────────
              b(2)
       a(1) + ──────────
              a(2) + ⋱
```

con a(n), b(n) polinomios de coeficientes enteros pequeños, convergen a π, e, ζ(3), ln 2, G (Catalan)…?

**Método:**
1. Enumerar (a, b) con coeficientes en [−c, c] y grado ≤ 2–3.
2. Evaluar en `f64` (filtro rápido, ~12 dígitos) contra un hash de combinaciones racionales `(p·K + q)/(r·K + s)` de cada constante K.
3. Candidatos → Zig `f128` + Fortran `real(16)` con muchos más términos.
4. Medir la **velocidad de convergencia** (dígitos por término), un indicador de estructura real.

Referencia: *The Ramanujan Machine* (Raayoni et al., Nature 2021).

## 4. Descubrimiento de algoritmos

**Pregunta:** ¿existen composiciones o transformaciones de algoritmos conocidos con **mejor complejidad demostrable**?

**Subproblemas concretos y medibles:**
- **Multiplicación de matrices pequeñas:** buscar descomposiciones de rango bajo del tensor de multiplicación (2×2 → 7 productos, Strassen; 3×3 → mejor conocido 23) en ℤ₂ y ℤ. Referencia: AlphaTensor (Nature 2022).
- **Cadenas de adición** más cortas para exponenciación (mejoran la exponenciación rápida para exponentes fijos).
- **Redes de ordenación** con menos comparadores para n pequeño.

Estos problemas tienen una ventaja: **la corrección se verifica de forma exacta y finita**. Así, un hallazgo nuevo queda demostrado desde el primer momento.

## 5. Más adelante

- Desigualdades (comprobación por intervalos + SOS).
- Integrales definidas con forma cerrada.
- Conjeturas sobre funciones aritméticas (φ, σ, μ) con verificación masiva.

## Referencias

| Trabajo | Relevancia |
|---|---|
| Raayoni et al., *Generating conjectures on fundamental constants with the Ramanujan Machine*, Nature 2021 | Línea 3 |
| Fawzi et al., *Discovering faster matrix multiplication algorithms with reinforcement learning* (AlphaTensor), Nature 2022 | Línea 4 |
| Romera-Paredes et al., *Mathematical discoveries from program search with LLMs* (FunSearch), Nature 2024 | Búsqueda de programas guiada |
| Udrescu & Tegmark, *AI Feynman*, Science Advances 2020 | Regresión simbólica |
| Schwartz (1980), Zippel (1979) | Prueba probabilística de identidades polinómicas |
| Petkovšek, Wilf, Zeilberger, *A = B* | Demostración automática de identidades con sumas |
| OEIS (oeis.org) | Comprobación de novedad de sucesiones |
