--  SPDX-License-Identifier: GPL-3.0-or-later
package body Bforthen.Arith with SPARK_Mode is

   Two61 : constant := 2**61;

   ------------
   -- Mulmod --
   ------------

   --  Plegado de Mersenne: x = hi·2^61 + lo = hi·p + (hi + lo), así que
   --  x ≡ hi + lo (mod p), y hi + lo ≤ 2p: bastan dos restas condicionales.
   function Mulmod (A, B : Residue) return Residue is
      WA : constant Wide := Wide (A);
      WB : constant Wide := Wide (B);
      X  : Wide;
      Hi : Wide;
      Lo : Wide;
      S  : Wide;
   begin
      --  cotas del producto (no lineales): se dan al demostrador paso a paso
      pragma Assert (WA * WB <= WA * (P - 1));
      pragma Assert (WA * (P - 1) <= (P - 1) * (P - 1));
      X := WA * WB;
      pragma Assert (X in 0 .. (P - 1) * (P - 1));

      Hi := X / Two61;
      Lo := X mod Two61;
      pragma Assert (X = Hi * Two61 + Lo);
      pragma Assert (Hi <= P - 1);
      S := Hi + Lo;
      pragma Assert (X = Hi * P + S);
      pragma Assert (S <= 2 * P);

      if S >= P then
         S := S - P;
      end if;
      if S >= P then
         S := S - P;
      end if;
      pragma Assert (S in 0 .. P - 1);
      pragma Assert (X mod P = S);
      return Residue (S);
   end Mulmod;

   ------------
   -- Addmod --
   ------------

   function Addmod (A, B : Residue) return Residue is
      S : Wide := Wide (A) + Wide (B);
   begin
      if S >= P then
         S := S - P;
      end if;
      return Residue (S);
   end Addmod;

   ------------
   -- Submod --
   ------------

   function Submod (A, B : Residue) return Residue is
   begin
      if A >= B then
         return A - B;
      else
         return Residue (Wide (A) + P - Wide (B));
      end if;
   end Submod;

   ------------
   -- Negmod --
   ------------

   function Negmod (A : Residue) return Residue is
   begin
      if A = 0 then
         return 0;
      else
         return P - A;
      end if;
   end Negmod;

   ------------
   -- Reduce --
   ------------

   function Reduce (X : U64) return Residue is
      W  : constant Wide := Wide (X);
      Hi : constant Wide := W / Two61;
      Lo : constant Wide := W mod Two61;
      S  : Wide := Hi + Lo;
   begin
      pragma Assert (W = Hi * P + S);
      if S >= P then
         S := S - P;
      end if;
      return Residue (S);
   end Reduce;

   ------------
   -- Powmod --
   ------------

   function Powmod (B : Residue; E : U64) return Residue is
      Acc  : Residue := 1;
      Base : Residue := B;
      K    : U64 := E;
   begin
      while K /= 0 loop
         pragma Loop_Variant (Decreases => K);
         if K mod 2 = 1 then
            Acc := Mulmod (Acc, Base);
         end if;
         Base := Mulmod (Base, Base);
         K := K / 2;
      end loop;
      return Acc;
   end Powmod;

   -----------------
   -- Checked_Add --
   -----------------

   procedure Checked_Add (A, B : I64; Ok : out Boolean; R : out I64) is
      W : constant Wide := Wide (A) + Wide (B);
   begin
      Ok := W in Wide (I64'First) .. Wide (I64'Last);
      R := (if Ok then I64 (W) else 0);
   end Checked_Add;

   -----------------
   -- Checked_Mul --
   -----------------

   procedure Checked_Mul (A, B : I64; Ok : out Boolean; R : out I64) is
      WA : constant Wide := Wide (A);
      WB : constant Wide := Wide (B);
      W  : Wide;
   begin
      pragma Assert (abs WA <= 2**63 and abs WB <= 2**63);
      pragma Assert (abs (WA * WB) = abs WA * abs WB);
      pragma Assert (abs WA * abs WB <= abs WA * 2**63);
      pragma Assert (abs WA * 2**63 <= 2**126);
      W := WA * WB;
      Ok := W in Wide (I64'First) .. Wide (I64'Last);
      R := (if Ok then I64 (W) else 0);
   end Checked_Mul;

end Bforthen.Arith;
