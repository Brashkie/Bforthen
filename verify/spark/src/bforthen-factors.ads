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

   --  σ con X = σ·Y (1 o -1), o 0 si no son iguales salvo signo.
   function Sign (X, Y : Factor) return Trit
   with Pre  => Valid (X) and Valid (Y),
        Post =>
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

end Bforthen.Factors;
