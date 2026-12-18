# Arquitectura

## Visión general

```
┌─────────────────────────────────────────────────────────────────┐
│                   BIBLIOTECA MATEMÁTICA  (C)                    │
│  algoritmos clásicos → sucesiones objetivo, constantes, datos   │
└───────────────────────────────┬─────────────────────────────────┘
                                ▼
┌─────────────────────────────────────────────────────────────────┐
│                     NÚCLEO  (Rust + ASM)                        │
│                                                                 │
│  1. Gramática / AST ──► 2. Enumerador paralelo (12 hilos)        │
│                              │                                  │
│                              ▼                                  │
│  3. Huella semántica (eval. mod p en puntos aleatorios, ASM)    │
│                              │                                  │
│              ┌───────────────┼────────────────┐                 │
│              ▼               ▼                ▼                 │
│     huella nueva     huella repetida   huella = objetivo        │
│     → se guarda      → ¡identidad      → ¡fórmula               │
│       como base        candidata!         candidata!            │
└──────────────────────────────┬──────────────────────────────────┘
                               ▼
┌─────────────────────────────────────────────────────────────────┐
│                    VERIFICACIÓN  (3 niveles)                    │
│  a) Rust: aritmética exacta (enteros/racionales grandes)        │
│  b) Zig f128 + Fortran real(16): precisión alta, independiente  │
│  c) Ada/SPARK: kernels con prueba formal                        │
└──────────────────────────────┬──────────────────────────────────┘
                               ▼
┌─────────────────────────────────────────────────────────────────┐
│          DESCUBRIMIENTOS  (discoveries/*.log, texto plano)      │
│   DEMOSTRADO | CONJETURA (N valores / P dígitos) | DESCARTADO   │
└─────────────────────────────────────────────────────────────────┘
```

## Los cuatro motores

### 1. Motor simbólico
- Representa fórmulas como **AST** compacto: un arena de nodos `u32`, sin punteros.
- Operadores iniciales: `+ − × ÷ ^`, `n!`, `C(n,k)`, `F(n)` (Fibonacci), `Σ`, `Π`, constantes enteras pequeñas, variable `n`.
- Forma canónica: ordena operandos conmutativos y pliega constantes. Así, `n+1` y `1+n` no se cuentan dos veces.

### 2. Motor de enumeración (evolución de algoritmos)
- **Enumeración ascendente por tamaño** con *equivalencia observacional*: una expresión solo se conserva si su huella es nueva. Esto reduce el espacio de búsqueda en órdenes de magnitud, y es lo que permite probar **millones** de fórmulas por segundo.
- Después: búsqueda evolutiva (mutación/cruce de AST) para tamaños donde la enumeración exhaustiva explota.

### 3. Huella semántica (núcleo de rendimiento)
- Cada expresión se evalúa en los **naturales n = 0…23**, el dominio en que se enuncian las
  identidades combinatorias. Con enteros negativos, `Σk³ = (n(n+1)/2)²` ya no vale.
- **Evaluación doble** en cada punto:
  - el **residuo módulo p = 2⁶¹ − 1**, que nunca se desborda;
  - el **valor exacto** mientras cabe en `i128`, necesario para exponentes, factoriales,
    Fibonacci, binomiales y límites de `sum`.
- Resultado por punto: valor, **indefinido** (división entre cero, dominio) o **desconocido**
  (haría falta un valor exacto que se desbordó).
- La traza se resume con un **hash polinómico universal** de base aleatoria: dos trazas distintas
  colisionan con probabilidad ≤ 2·24/p ≈ 2·10⁻¹⁷.
- Para polinomios de grado < 24, coincidir en los 24 puntos implica igualdad (salvo múltiplos de p).
  Para lo demás, una huella igual es solo una **candidata** que hay que verificar.
- La multiplicación modular va en **ASM x86-64** (`mul` + `shrd` + `cmov`), un 15–20 % más rápida
  que la mejor versión en Rust puro.

### 4. Motor de verificación
Ver [VERIFICACION.md](VERIFICACION.md). Una coincidencia de huellas **nunca** es un resultado: es un candidato.

## Estructura de carpetas

```
Bforthen/
├── core/                 Rust: AST, enumerador, huellas, orquestación
│   └── src/arch/         enlace ASM y mulmod61 incrustado (asm!)
├── kernels/
│   ├── asm/              ASM x86-64: bf_x86_64.S (global_asm!)
│   ├── zig/              evaluación f128, fracciones continuas
│   └── c/                biblioteca de algoritmos clásicos
├── verify/
│   ├── fortran/          verificador independiente real(16)
│   ├── ada/              contraste independiente de A198683 (Ada 2022)
│   └── spark/            kernels Ada/SPARK con contratos
├── discoveries/          resultados (texto plano, una línea por hallazgo)
├── docs/                 documentación técnica
└── media/                imágenes: logo/, banners/, diagramas/…
```

La documentación vive solo en `docs/` y en el `README.md` raíz; las carpetas de código no llevan archivos `.md`.
Las carpetas vacías se llenan en su fase (ver [ROADMAP.md](ROADMAP.md)).

## Integración entre lenguajes

| Componente | Mecanismo | Motivo |
|---|---|---|
| Zig → Rust | biblioteca estática `x86_64-windows-msvc`, ABI C | Llamada directa, sin coste por proceso |
| C → Rust | compilado con `zig cc`, ABI C | Mismo enlazador que Zig, sin depender de MSVC |
| ASM → Rust | `global_asm!(include_str!("kernels/asm/….S"))` y `asm!` | Sin ensamblador externo (no hay NASM) |
| Fortran | **proceso aparte**, protocolo de texto por stdin/stdout | gfortran local es MinGW 32 bits; además, un proceso separado da una verificación realmente independiente |
| Ada/SPARK | **proceso aparte** (`bforthen-spark`), protocolo de texto por stdin/stdout | La referencia demostrada queda aislada del código que verifica |

## Formato de descubrimientos

Texto plano, una línea por hallazgo, legible y comparable con `diff`:

```
2026-11-30T12:00:00Z  DEMOSTRADO  identidad  Σ_{k=1..n} k³ = (n(n+1)/2)²  método=polinomio-grado4-5pts
2026-11-30T12:00:01Z  CONJETURA   const      ζ(3) ≟ CF(a=…, b=…)          digitos=30  verif=zig,fortran
```
