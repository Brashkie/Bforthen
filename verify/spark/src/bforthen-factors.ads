--  SPDX-License-Identifier: GPL-3.0-or-later
--  Bforthen.Factors: REFERENCIA DEMOSTRADA de los factores del grafo de flips
--  (kernels/zig/flips.zig, búsqueda de algoritmos de multiplicación de matrices).
--
--  Un factor tiene hasta 32 coeficientes en {-1, 0, 1} y se guarda como dos máscaras de
--  bits: P (coeficientes +1) y N (coeficientes -1). El kernel Zig compara, niega y suma
--  factores con operaciones de bits; aquí se escriben las MISMAS operaciones y gnatprove
--  demuestra, para toda entrada, que equivalen a operar coeficiente a coeficiente
--  (el modelo Coef). Rust compara después el kernel Zig con esta referencia en millones de
--  casos (core/src/spark.rs).

with Interfaces; use Interfaces;

package Bforthen.Factors with SPARK_Mode, Pure is

   type Factor is record
      P : Unsigned_32;  --  bits de los coeficientes +1
      N : Unsigned_32;  --  bits de los coeficientes -1
   end record;

   subtype Bit is Natural range 0 .. 31;
   subtype Trit is Integer range -1 .. 1;

   --  Un factor bien formado: ningún coeficiente es +1 y -1 a la vez.
   function Valid (X : Factor) return Boolean is ((X.P and X.N) = 0);

   function Has (M : Unsigned_32; I : Bit) return Boolean is
     ((Shift_Right (M, I) and 1) = 1);

   --  El modelo: coeficiente I del factor.
   function Coef (X : Factor; I : Bit) return Trit is
     (if Has (X.P, I) then 1 elsif Has (X.N, I) then -1 else 0);

   --  -X: intercambiar las máscaras.
   function Neg (X : Factor) return Factor is ((P => X.N, N => X.P))
   with Post =>
     (if Valid (X) then
        Valid (Neg'Result)
        and then (for all I in Bit => Coef (Neg'Result, I) = -Coef (X, I)));

   --  ¿Todos los coeficientes son 0?
   function Is_Zero (X : Factor) return Boolean
   with Pre  => Valid (X),
        Post => Is_Zero'Result = (for all I in Bit => Coef (X, I) = 0);

   --  Lo que calcula el kernel SIMD en cada carril (Z.matches en flips.zig): la pareja es +1
   --  si coinciden las dos máscaras, y -1 si se cruzan y no es +1.
   function Pos_Lane (X, Y : Factor) return Boolean is (X.P = Y.P and X.N = Y.N);
   function Neg_Lane (X, Y : Factor) return Boolean is
     (X.P = Y.N and X.N = Y.P and not Pos_Lane (X, Y));

   --  σ con X = σ·Y (1 o -1), o 0 si no son iguales salvo signo. La primera línea de la
   --  postcondición dice que los carriles del kernel dan exactamente σ; las demás, qué
   --  significa σ coeficiente a coeficiente.
   function Sign (X, Y : Factor) return Trit
   with Pre  => Valid (X) and Valid (Y),
        Post =>
          Sign'Result
            = (if Pos_Lane (X, Y) then 1 elsif Neg_Lane (X, Y) then -1 else 0)
          and then
          (Sign'Result = 1) = (for all I in Bit => Coef (X, I) = Coef (Y, I))
          and then
          (if Sign'Result = -1 then (for all I in Bit => Coef (X, I) = -Coef (Y, I)))
          and then
          (if Sign'Result = 0 then
             not (for all I in Bit => Coef (X, I) = -Coef (Y, I)));

   --  R = X + Lambda·Y (Lambda = ±1). Ok si y solo si todos los coeficientes quedan en
   --  {-1, 0, 1}; entonces R es un factor válido con esos coeficientes.
   procedure Combine
     (X, Y : Factor; Lambda : Trit; Ok : out Boolean; R : out Factor)
   with Pre  => Valid (X) and Valid (Y) and Lambda /= 0,
        Post =>
          Ok = (for all I in Bit => Coef (X, I) + Lambda * Coef (Y, I) in Trit)
          and then
          (if Ok then
             Valid (R)
             and then
             (for all I in Bit =>
                Coef (R, I) = Coef (X, I) + Lambda * Coef (Y, I)));

   --  Candidatas a fusión en `reduce`: los términos que coinciden (salvo signo) con el
   --  término sucio en al menos dos de sus tres factores. Con una máscara por factor, el
   --  kernel calcula (A and B) or (A and C) or (B and C).
   function Two_Of_Three (A, B, C : Unsigned_32) return Unsigned_32 is
     ((A and B) or (A and C) or (B and C))
   with Post =>
     (for all I in Bit =>
        Has (Two_Of_Three'Result, I)
          = ((Has (A, I) and Has (B, I))
             or (Has (A, I) and Has (C, I))
             or (Has (B, I) and Has (C, I))));

   --  Módulo 2 (GF2 en flips.zig): un factor es una sola máscara y el coeficiente I es su bit.
   function Coef2 (M : Unsigned_32; I : Bit) return Natural is (if Has (M, I) then 1 else 0);

   --  Suma de factores módulo 2: XOR.
   function Add2 (X, Y : Unsigned_32) return Unsigned_32 is (X xor Y)
   with Post =>
     (for all I in Bit => Coef2 (Add2'Result, I) = (Coef2 (X, I) + Coef2 (Y, I)) mod 2);

   --  Pareja módulo 2 (el carril del kernel compara las máscaras): iguales si y solo si
   --  coinciden todos los coeficientes.
   function Same2 (X, Y : Unsigned_32) return Boolean
   with Post => Same2'Result = (X = Y)
                and then Same2'Result = (for all I in Bit => Coef2 (X, I) = Coef2 (Y, I));

   --  Simetría cíclica (zk_flip_walk_sym en flips.zig): la búsqueda simétrica guarda la tercera
   --  matriz traspuesta y la vuelve a trasponer al escribir el algoritmo. Una matriz N×N
   --  (N ≤ 5) va por filas en una máscara: la entrada (I, J) es el bit I·N + J.
   subtype Dim is Positive range 1 .. 5;

   --  Posición en el original del bit K de la traspuesta: K = J·N + I ↦ I·N + J (con N
   --  constante en cada caso, para que la aritmética sea lineal).
   function Src (K : Bit; N : Dim) return Bit is
     (case N is
         when 1 => K,
         when 2 => (K - (K / 2) * 2) * 2 + K / 2,
         when 3 => (K mod 3) * 3 + K / 3,
         when 4 => (K mod 4) * 4 + K / 4,
         when 5 => (K mod 5) * 5 + K / 5)
   with Pre => K < N * N;

   --  Matriz N×N bien formada: ningún bit a partir de N².
   function Fits (M : Unsigned_32; N : Dim) return Boolean is
     (for all K in Bit => (if K >= N * N then not Has (M, K)));

   --  La traspuesta: el bit K es el bit Src (K) del original; nada a partir de N².
   function Transpose (M : Unsigned_32; N : Dim) return Unsigned_32
   with Post =>
     Fits (Transpose'Result, N)
     and then (for all K in Bit =>
                 (if K < N * N then Has (Transpose'Result, K) = Has (M, Src (K, N))));

   --  Trasponer dos veces deja la matriz como estaba (σ³ = identidad en la búsqueda simétrica:
   --  σ(U, V, W) = (V, Wᵀ, Uᵀ) aplicada tres veces traspone cada factor dos veces).
   procedure Lemma_Involution (M : Unsigned_32; N : Dim)
   with Ghost, Pre => Fits (M, N), Post => Transpose (Transpose (M, N), N) = M;

end Bforthen.Factors;
