--  SPDX-License-Identifier: GPL-3.0-or-later
--  Bforthen.Arith: núcleo aritmético con contratos demostrados por gnatprove (fase 0.7).
--
--  Es la REFERENCIA DEMOSTRADA del kernel ASM de las huellas (core/src/arch/x86_64.rs):
--  la multiplicación módulo p = 2^61 - 1 se especifica con enteros matemáticos de 128 bits
--  (sin aritmética modular de máquina en el contrato) y gnatprove demuestra que el cuerpo,
--  que usa el plegado de Mersenne igual que el ASM, cumple el contrato para TODA entrada.
--
--  Además se demuestra la ausencia de errores en tiempo de ejecución (desbordamientos,
--  rangos, divisiones entre cero) en todo el paquete.

package Bforthen.Arith with SPARK_Mode, Pure is

   --  Enteros de máquina sin signo de 64 bits (como u64 en Rust).
   type U64 is mod 2**64;

   --  Enteros matemáticos de 128 bits con signo: el lenguaje de los contratos.
   type Wide is range -(2**127) .. 2**127 - 1;

   --  El primo de Mersenne p = 2^61 - 1.
   P : constant := 2**61 - 1;

   --  Residuos canónicos módulo p.
   subtype Residue is U64 range 0 .. P - 1;

   function Mulmod (A, B : Residue) return Residue
   with Post => Wide (Mulmod'Result) = (Wide (A) * Wide (B)) mod P;

   function Addmod (A, B : Residue) return Residue
   with Post => Wide (Addmod'Result) = (Wide (A) + Wide (B)) mod P;

   function Submod (A, B : Residue) return Residue
   with Post => Wide (Submod'Result) = (Wide (A) - Wide (B)) mod P;

   function Negmod (A : Residue) return Residue
   with Post => Wide (Negmod'Result) = (-Wide (A)) mod P;

   --  Reducción de un entero de 64 bits cualquiera a su residuo.
   function Reduce (X : U64) return Residue
   with Post => Wide (Reduce'Result) = Wide (X) mod P;

   --  Potencia b^e mod p por cuadrados sucesivos. Contrato: ausencia de errores y
   --  resultado canónico (la corrección funcional se comprueba contra Rust, no se demuestra).
   function Powmod (B : Residue; E : U64) return Residue;

   --  Enteros con signo de 64 bits (como i64 en Rust).
   type I64 is range -(2**63) .. 2**63 - 1;

   --  Suma y producto con detección exacta de desbordamiento:
   --  Ok es verdadero si y solo si el resultado matemático cabe en I64, y entonces R lo es.
   procedure Checked_Add (A, B : I64; Ok : out Boolean; R : out I64)
   with Post =>
     Ok = (Wide (A) + Wide (B) in Wide (I64'First) .. Wide (I64'Last))
     and then (if Ok then Wide (R) = Wide (A) + Wide (B));

   procedure Checked_Mul (A, B : I64; Ok : out Boolean; R : out I64)
   with Post =>
     Ok = (Wide (A) * Wide (B) in Wide (I64'First) .. Wide (I64'Last))
     and then (if Ok then Wide (R) = Wide (A) * Wide (B));

end Bforthen.Arith;
