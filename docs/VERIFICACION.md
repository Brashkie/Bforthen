| `verify/ada/` | Ada 2022 | Contraste de los monstruos de OEIS A198683 con aritmética y reglas propias; heurístico, sin prueba formal | 1.x |
# Verificación

> Probar millones de fórmulas es fácil. Lo difícil es **no engañarse**.

## Niveles de evidencia

| Nivel | Estado | Criterio |
|---|---|---|
| 0 | *candidato* | Coincidencia de huellas mod p. **Nunca se publica.** |
| 1 | `CONJETURA` (exacta) | Coincide en N valores con aritmética **exacta** (enteros/racionales grandes). Se guarda N. |
| 2 | `CONJETURA` (numérica) | Para constantes: coincide en P dígitos en **dos implementaciones independientes** (Zig `f128` y Fortran `real(16)`). Se guarda P. |
| 3 | `DEMOSTRADO` | Existe una prueba (ver abajo). |
| — | `DESCARTADO` | Hay un contraejemplo exacto; se guarda el valor que falla. |
| — | `INDECIDIDO` | Los recursos (bits, iteraciones) no alcanzaron para evaluar suficientes valores. |

Implementado en `core/src/prove.rs` (fase 0.4), con enteros de precisión arbitraria propios
(`core/src/bigint.rs`) y el evaluador exacto `core/src/exact.rs`.

## Cuándo una comprobación finita SÍ es una demostración: el método C-finito

Una sucesión es **C-finita de orden ≤ r** si cumple una recurrencia lineal con coeficientes
constantes de orden r. Si `L` y `R` lo son, con órdenes `r_L` y `r_R`, su diferencia cumple una
recurrencia de orden ≤ `r_L + r_R`. Por tanto, **si coinciden en `r_L + r_R` valores consecutivos
(desde el punto en que valen las recurrencias), son iguales para todo n**: la recurrencia
determina cada término a partir de los anteriores. Es un teorema, no una heurística.

El motor **no adivina** la recurrencia: calcula una cota de su orden leyendo la fórmula.

| Expresión | Cota de orden |
|---|---|
| constante | 1 |
| `n` (polinomio de grado d: d + 1) | 2 |
| `c^(αn+β)`, `A / c^(αn+β)` | 1, r_A |
| `fib(αn+β)` | 2 |
| `C(αn+β, k)` / `C(A, k)` con A entera | k + 1 / Σᵢ C(r_A+i−1, i) |
| `A ± B`, `A · B`, `A^k` | r_A + r_B, r_A · r_B, C(r_A+k−1, k) |
| `Σ_{k=lo}^{n+c} f(k)` | r_f + 1 |

Las reglas son **conservadoras**: si una expresión no encaja (`n!`, `C(2n, n)`, división entre una
expresión con `n`, `C(n/2, 2)` porque n/2 no siempre es entero…), no se intenta demostrar.

Ejemplos demostrados: `Σk = n(n+1)/2`, Nicómaco `Σk³ = (Σk)²`, `Σfib(k) = fib(n+2) − 1`, Cassini
`fib(n+1)fib(n−1) − fib(n)² = (−1)ⁿ`, `C(C(n,2), 2) = Σ 3·C(k,3)`.

### Sucesiones generadas por algoritmos (fase 0.5)

Para comparar una fórmula con una sucesión calculada por un algoritmo C, el motor necesita
saber el orden de la sucesión, y no puede leerlo de una fórmula porque no la hay. Por eso el
catálogo C **declara** el orden r cuando el código *es literalmente* una recurrencia lineal de
coeficientes constantes:

| Código | Orden declarado |
|---|---|
| `(a, b) ← (b, a + b)` y otras recurrencias lineales | r (el número de valores anteriores) |
| `h ← 2h + 1` | 2 (`h(n+2) = 3h(n+1) − 2h(n)`) |
| `s += p(n)` con p polinomio de grado d | d + 2 |
| programación dinámica con k estados que se combinan linealmente | k |

Entonces, si la fórmula tiene orden ≤ o, coincidir en r + o (+ margen) términos **demuestra** la
fórmula. Es la **única afirmación humana** que el motor acepta sin comprobarla. Está en una
línea de `kernels/c/src/ck_catalogo.c` y se revisa leyendo un generador de pocas líneas.
Las sucesiones que no declaran nada (conteos con bucles anidados, convoluciones, cribas…) se
quedan, como mucho, en **CONJETURA (N términos exactos)**.

## Cuándo NO lo es

- Identidades holonómicas como `Σ C(n,k) = 2ⁿ` o `Σ C(n,k)² = C(2n, n)`: son ciertas, pero no son
  C-finitas, así que contar valores no basta. Se demuestran con el **método de Zeilberger** (abajo).
- Fórmulas con `n!`, exponenciales o funciones aritméticas (φ, μ, primos): ninguna cantidad de valores es una prueba. Se quedan en **CONJETURA (N)**.
- **La huella tampoco es prueba.** Ejemplo real encontrado por el motor: `fib(−C(n,20)) = fib(C(n,20))`
  coincide en los 24 puntos de la huella (n = 0…23) y falla en **n = 24**. La verificación exacta lo descartó.
- Constantes: 30 dígitos iguales no prueban nada (ejemplo clásico: e^(π√163) se parece a un entero hasta 12 decimales). Se quedan en **CONJETURA (P)**.

## Defensa contra falsos positivos

1. **Huellas** en n = 0…23 módulo 2⁶¹−1 con hash universal de base aleatoria.
2. **Verificación exacta** independiente de la huella, con enteros de precisión arbitraria.
3. **Doble implementación** (Zig + Fortran) para todo resultado numérico.
4. **Kernel ASM contra la referencia SPARK** (fase 0.7): el `mulmod` en ASM se comprueba contra la versión SPARK demostrada, con millones de entradas aleatorias y todos los pares de valores límite (0, 1, p−1, p/2, 2ᵏ, 2ᵏ−1…).
5. **Filtro de trivialidad** (minería, `core/src/mine.rs`), en embudo:
   - *débiles*: definidas en menos de 20 puntos, con menos de 3 valores distintos o finalmente constantes;
   - *álgebra escolar*: ambos lados solo con `+ − × ÷ ^`;
   - *constantes*: subfórmulas constantes pequeñas (`fib(3)`, `3!−5`) o sumas de una constante (`Σc = c(n+1)`);
   - *leyes genéricas*: se sustituye una subfórmula (o el cuerpo de una sumatoria) por **valores
     aleatorios**; si la identidad sigue valiendo, es un caso de una ley más simple
     (`C(fib(n),1) = fib(n)`, `Σ(−g) = −Σg`, `Σ_{k=1} g = Σ_{k=0} g` con g(0) = 0);
   - *una por función*: de todas las formas de escribir la misma función se guarda la más pequeña.

## Verificadores independientes (`verify/`)

Se ejecutan como **procesos aparte** del núcleo, de modo que un error en Rust/Zig no pueda
"confirmarse a sí mismo".

| Carpeta | Lenguaje | Papel | Fase |
|---|---|---|---|
| `verify/fortran/` | Fortran 2008 | Recalcula los candidatos numéricos en `real(16)`; comprueba los algoritmos de matrices (ecuaciones de Brent) | 0.6, 1.x |
| `verify/spark/` | Ada/SPARK | Kernels aritméticos con prueba formal (`gnatprove`); referencia del ASM | 0.7 |

Protocolo de `verify/ada/bforthen_torres.adb` (texto plano por stdin/stdout): una torre por línea en
notación prefija (`i` es la letra; `^zw` es z^w) y, por cada una, `<tipo> <clase>`. Dos torres con la
misma clase tienen el mismo valor según Ada. La línea `= <torre> <torre>` compara dos torres evaluables («iguales», «casi», «distintos» o «incierto»),
y `e <torre>` da el tamaño de Re E e Im E. La línea `? <torre> <torre>`
pregunta si son iguales como identidad, con números al azar en lugar de lo que no se puede evaluar. Los números de clase solo valen dentro de un proceso.
Rust (`core/src/ada.rs`) compara esa partición con la suya y lista los pares que difieren.

Protocolo de `verify/fortran/cfverify.f90` (texto plano por stdin/stdout, una petición por línea):

```
entrada:  CF <na> <a_0 … a_na−1> <nb> <b_0 … b_nb−1> <constante> <p> <q> <r> <s>
salida:   OK <cifras> <valor>   |   FAIL <motivo>

entrada:  BR <n> <m> <p> <r> <coeficientes: por término, u (n·m), v (m·p), w (n·p)>
salida:   OK   |   FAIL <motivo>   |   FAIL <a> <b> <c> <valor>

entrada:  TI <n>
salida:   OK <a(1)> … <a(n)> <separación mínima> <dudosos>   |   FAIL <motivo>
```

`TI` calcula OEIS A198683 (valores distintos de i^i^…^i) en `complex(16)`, sin bolas ni formas
exactas, con una tolerancia relativa de 10⁻²⁴. Es concluyente si hay 0 dudosos y la separación
mínima queda muy por encima de la tolerancia, cosa que se cumple hasta n = 11. En n = 12 hay
pares que coinciden en más de 24 cifras y real(16) ya no basta.

`BR` afirma que los r productos multiplican una matriz n×m por una m×p (ecuaciones de Brent);
si no, da la primera ecuación incumplida (índices desde 0) y el valor que da el algoritmo.
`BQ <n> <m> <p> <r> <D> <coeficientes>` es lo mismo para un algoritmo con coeficientes
racionales escalado a enteros: cada término se multiplica por enteros y se exige
Σ u′⊗v′⊗w′ = D·T.

que afirma `a(0) + b(1)/(a(1) + b(2)/(a(2) + …)) = (p + q·c)/(r + s·c)`, con los coeficientes de
a(n) y b(n) en orden ascendente y `c ∈ {e, pi, zeta2, zeta3, ln2}`. Ejemplo (Apéry):
`CF 4 5 27 51 34 7 0 0 0 0 0 0 -1 zeta3 6 0 0 1` → `OK 30.90 4.9914442354842448…E+00`.

### Fracciones continuas (fase 0.6)

| Paso | Dónde | Qué comprueba |
|---|---|---|
| Búsqueda | Zig `f64` | La fracción converge (error estimado ≤ 10⁻¹⁰) y su valor está en la tabla de transformaciones |
| Confirmación | Zig `f128` | Cifras de coincidencia con las constantes calculadas en Zig (Machin, serie de Apéry…) |
| Verificación | Fortran `real(16)`, otro proceso | Cifras de coincidencia con las constantes calculadas en Fortran por otras fórmulas |

Estado: **CONJETURA (P cifras)** si ambas implementaciones dan P ≥ 20; **DESCARTADO** si Zig `f128`
da menos de 12 (la coincidencia en `f64` era casual); **INDECIDIDO** en otro caso. Las fracciones
lentas (como Brouncker, con error ~1/n) se aceleran promediando convergentes consecutivos, lo que
elimina la parte alternante, y extrapolando con Richardson, lo que elimina la parte suave c₁/n + c₂/n² + …
Por eso alcanzan ~25 cifras en lugar de ~31.

Hay una limitación honesta: Zig y Fortran usan el **mismo método** de aceleración. La
independencia está en el lenguaje, el compilador, la biblioteca de `f128`/`real(16)` y el
cálculo de las constantes, no en el algoritmo.

### Referencia demostrada en Ada/SPARK (fase 0.7)

`gnatprove` demuestra, **para toda entrada**, los contratos de `verify/spark/src/bforthen-arith.ads`:

| Subprograma | Contrato demostrado |
|---|---|
| `Mulmod (A, B)` | `Result = (A · B) mod (2⁶¹ − 1)`, con enteros matemáticos de 128 bits |
| `Addmod`, `Submod`, `Negmod` | `Result = (A ± B) mod p`, `Result = (−A) mod p` |
| `Reduce (X)` | `Result = X mod p` para todo `X < 2⁶⁴` |
| `Checked_Add`, `Checked_Mul` | `Ok` ⇔ el resultado matemático cabe en `i64`, y entonces `R` es ese resultado |
| `Powmod (B, E)` | solo ausencia de errores y resultado canónico (< p) |
| todo el paquete | ausencia de errores en tiempo de ejecución: desbordamientos, rangos, divisiones |
| `Bforthen.Factors.Neg (X)` | coeficiente a coeficiente, `Coef (Result, I) = −Coef (X, I)`, y el resultado es válido |
| `Bforthen.Factors.Is_Zero (X)` | `Result` ⇔ todos los coeficientes son 0 |
| `Bforthen.Factors.Sign (X, Y)` | `Result = 1` ⇔ X = Y; `−1` ⇒ X = −Y; `0` ⇒ ni X = Y ni X = −Y; y `Result` es exactamente lo que dan los carriles SIMD del kernel (`Pos_Lane`, `Neg_Lane`) |
| `Bforthen.Factors.Combine (X, Y, λ)` | `Ok` ⇔ todos los coeficientes de X + λ·Y están en {−1, 0, 1}, y entonces `R` es válido y es X + λ·Y |
| `Bforthen.Factors.Two_Of_Three (A, B, C)` | bit a bit: puesto ⇔ al menos dos de A, B, C lo tienen (candidatas a fusión) |
| `Bforthen.Factors.Add2 (X, Y)` | módulo 2: cada coeficiente es la suma mod 2 |
| `Bforthen.Factors.Same2 (X, Y)` | módulo 2: `Result` ⇔ X = Y ⇔ todos los coeficientes coinciden |
| `Bforthen.Factors.Transpose (M, N)` | matriz N×N (N ≤ 5) por filas: el bit K del resultado es el bit `Src (K)` = (K mod N)·N + K / N del original, y no hay bits a partir de N² (la traspuesta de la búsqueda simétrica) |
| `Bforthen.Factors.Lemma_Involution (M, N)` | trasponer dos veces deja la matriz igual (σ³ = identidad en la búsqueda simétrica) |

Resultado: **169/169 comprobaciones demostradas** (CVC5, Z3 y Alt-Ergo; 93 de `Bforthen.Arith` y 76
de `Bforthen.Factors`, el modelo del kernel Zig de matrices), con 0 justificadas,
0 sin demostrar y 0 `pragma Assume`. `Mulmod` usa el mismo plegado de Mersenne que el ASM; las
cotas no lineales del producto se dan al demostrador con `pragma Assert` intermedios, que
también se demuestran.

La **corrección funcional de `Powmod`** no está demostrada: requiere lemas inductivos sobre la
potencia. Se comprueba contra `modp::pow` en la validación cruzada.

Protocolo de `bforthen-spark` (una petición por línea):

```
M a b → a·b mod p    A a b → a+b mod p    S a b → a−b mod p    N a → −a mod p
R x   → x mod p      P b e → bᵉ mod p     X a b / D a b → «1 r» | «0»  (i64 comprobado)
F xp xn yp yn l → s 1 rp rn | s 0  (factores ±1)   G x y → s r  (módulo 2)   T x n → r  (traspuesta n×n)
entrada no válida → ERR
```

`bforthen selftest-spark [casos]` envía millones de casos, el 70 % `mulmod` y además todos los pares
de valores límite, a varios procesos de referencia, y los compara con el kernel ASM y con
`modp`. Como la referencia está demostrada, una discrepancia apuntaría a un error en Rust o en el ASM.

### Algoritmos (fase 0.8): comprobaciones finitas que SÍ son demostraciones

| Hallazgo | Comprobación | Por qué demuestra |
|---|---|---|
| Algoritmo de multiplicación de matrices con R productos | Las n·m · m·p · n·p **ecuaciones de Brent**, con enteros exactos | El algoritmo es la identidad polinómica `C_ij = Σ_r w_r[ij] (u_r·A)(v_r·B)`. Las ecuaciones de Brent son la igualdad de **todos** sus coeficientes, así que la identidad vale para cualquier anillo conmutativo |
| Red de ordenación de n entradas | Las 2ⁿ entradas de ceros y unos salen ordenadas | **Principio 0-1** (Knuth, TAOCP 5.3.4): una red de comparadores que ordena todas las entradas binarias ordena cualquier entrada |

Por eso estos hallazgos se registran como **DEMOSTRADO**. Lo que no se demuestra es la
*optimalidad*: que no exista un algoritmo con menos productos o comparadores. Ese es otro
problema, mucho más difícil. Los óptimos citados proceden de la literatura.

### Búsqueda evolutiva (fase 0.9)

La evolución solo *propone*. Su aptitud usa los 24 primeros términos, con un evaluador rápido en
`i128` y tablas, contrastado en las pruebas con el evaluador exacto sobre árboles aleatorios. Cada
fórmula que acierta los 24 se verifica después con `fit::verify_formula`, contra **los 120
términos** del algoritmo C y con enteros grandes. Las fórmulas encontradas son sumas
hipergeométricas, que no son C-finitas: se demuestran con el método de Zeilberger (abajo). Los puntos que desbordan `i128` durante la búsqueda se deciden
con el evaluador exacto, nunca se dan por buenos.

### Sumas hipergeométricas: método de Zeilberger (`core/src/zeil.rs`)

Demuestra `S(n) = Σ_{k=lo}^{αn+β} F(n,k) = a(n)` para **todo** `n ≥ 0`, con `F` un producto de
binomiales, factoriales, potencias y factores lineales. Todos los pasos son exactos:

1. **Recurrencia de `a`.** Para una sucesión del catálogo, la que el algoritmo C implementa
   literalmente y declara en `ck_precursive` (por ejemplo, Motzkin: `(n+4)M(n+2) = (2n+5)M(n+1) +
   3(n+1)M(n)`), igual que el orden C-finito de la fase 0.5. Antes de usarla se contrasta con los
   términos del generador. Si el lado derecho es un término cerrado (`2^n`, `C(2n, n)`…), la
   recurrencia se deduce de él.
2. **Certificado.** Un término `G(n,k) = Q(n,k)·C(n,k)` con
   `Σ_j p_j(n)·F(n+j,k) = G(n,k+1) − G(n,k)`. `Q` se calcula resolviendo un sistema lineal exacto.
   Después, la igualdad se **demuestra**: dividida entre un término base común, es una identidad
   de polinomios en `(n, k)`, y un polinomio de grados `≤ (Dn, Dk)` que se anula en una rejilla de
   `(Dn+1)×(Dk+1)` puntos es nulo.
3. **Frontera.** Al sumar en `k` quedan los términos `G(n, αn+β+1)`, `G(n, lo)` y los sumandos
   que `S(n+j)` tiene de más. Son términos en `n` solo, y su suma se demuestra nula de la misma forma.
4. **Dominio.** Con el convenio `1/m! = 0` para `m < 0` (el mismo del binomial), cada paso vale
   donde los factoriales del numerador tienen argumento ≥ 0. Eso se exige de forma simbólica
   (una forma afín es ≥ 0 en la región si lo es en sus dos bordes) y de ahí sale un `n₀`.
5. **Cierre.** Para `n ≥ n₀`, `S` y `a` cumplen la misma recurrencia y su coeficiente principal no
   se anula (se buscan sus raíces enteras). Se comprueban exactamente los valores iniciales
   `n = 0 … n₀ + r − 1`, y por inducción la igualdad vale para todo `n`.

**Confianza.** Como en la fase 0.5, la única afirmación que se acepta sin demostrar es que el
generador C implementa la recurrencia que declara: basta leer su bucle. Si el lado derecho es un
término cerrado, no hay ninguna.

**Solidez medida.** `bforthen selftest-zeilberger` genera afirmaciones verdaderas, alteradas y
aleatorias. Cada una que sale DEMOSTRADA se contrasta después con 60 valores exactos, sin usar la
demostración. Resultado: 3 000 afirmaciones, 1 135 demostradas, **0 falsas**. Un ejemplo de por
qué importan los valores iniciales: `Σ k·C(n,k) = n·2ⁿ` cumple la misma recurrencia que la
verdadera, `n·2ⁿ⁻¹`; el certificado existe y solo `n = 1` (1 ≠ 2) la descarta.

**Límites.** Si no se encuentra certificado (Q de grado ≤ 6, denominador limitado a los factores
de `F`), la fórmula sigue en CONJETURA: no demostrar nunca significa «falso».

## Novedad

Una identidad correcta puede no ser nueva. Cada hallazgo se marca como:
- `conocida`: aparece en la biblioteca local de identidades conocidas;
- `posiblemente-nueva`: no aparece. Hay que revisarla a mano contra la literatura (OEIS, DLMF) antes de afirmar que es nueva.
