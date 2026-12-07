--  SPDX-License-Identifier: GPL-3.0-or-later
--  bforthen_spark: proceso de referencia con la aritmética demostrada de Bforthen.Arith.
--
--  La entrada/salida queda fuera de SPARK (SPARK_Mode Off); los cálculos son los del
--  paquete demostrado. Protocolo de texto, una petición por línea:
--
--    M a b   →  a·b mod p          A a b  →  a + b mod p       S a b  →  a − b mod p
--    N a     →  −a mod p           R x    →  x mod p (x < 2^64) P b e  →  b^e mod p
--    X a b   →  1 r | 0  (producto i64 con detección de desbordamiento)
--    D a b   →  1 r | 0  (suma i64 con detección de desbordamiento)
--    F xp xn yp yn l  →  s 1 rp rn | s 0  (factores del grafo de flips: s = Sign (X, Y) y
--                        X + l·Y con Combine; máscaras de 32 bits, l = ±1)
--    G x y            →  s r  (factores módulo 2: s = 1 si Same2 (X, Y), si no 0;
--                        r = Add2 (X, Y))
--    T x n            →  r    (traspuesta demostrada de una matriz n×n, n ≤ 5, guardada por
--                        filas en la máscara x: la de la búsqueda simétrica)
--
--  Responde una línea por petición; ERR si la petición no es válida.
with Ada.Text_IO;     use Ada.Text_IO;
with Bforthen.Arith;  use Bforthen.Arith;
with Bforthen.Factors;
with Interfaces;

procedure Bforthen_Spark with SPARK_Mode => Off is

   Line : String (1 .. 256);
   Last : Natural;
   Pos  : Natural;
   Bad  : Boolean;

   procedure Skip_Spaces is
   begin
      while Pos <= Last and then Line (Pos) = ' ' loop
         Pos := Pos + 1;
      end loop;
   end Skip_Spaces;

   --  Entero decimal con signo opcional; marca Bad si no hay cifras o no cabe.
   function Next return Wide is
      Neg : Boolean := False;
      V   : Wide := 0;
      Any : Boolean := False;
   begin
      Skip_Spaces;
      if Pos <= Last and then Line (Pos) = '-' then
         Neg := True;
         Pos := Pos + 1;
      end if;
      while Pos <= Last and then Line (Pos) in '0' .. '9' loop
         if V > (Wide'Last - 9) / 10 then
            Bad := True;
            return 0;
         end if;
         V := V * 10 + Wide (Character'Pos (Line (Pos)) - Character'Pos ('0'));
         Any := True;
         Pos := Pos + 1;
      end loop;
      if not Any then
         Bad := True;
      end if;
      return (if Neg then -V else V);
   end Next;

   function Img (V : Wide) return String is
      S : constant String := Wide'Image (V);
   begin
      return (if S (S'First) = ' ' then S (S'First + 1 .. S'Last) else S);
   end Img;

   function Res (V : Wide) return Residue is
   begin
      if V not in 0 .. P - 1 then
         Bad := True;
         return 0;
      end if;
      return Residue (V);
   end Res;

   function Int (V : Wide) return I64 is
   begin
      if V not in Wide (I64'First) .. Wide (I64'Last) then
         Bad := True;
         return 0;
      end if;
      return I64 (V);
   end Int;

   function U (V : Wide) return U64 is
   begin
      if V not in 0 .. 2**64 - 1 then
         Bad := True;
         return 0;
      end if;
      return U64 (V);
   end U;

   --  F xp xn yp yn l: operaciones demostradas de Bforthen.Factors.
   procedure Factor_Request is
      use Bforthen.Factors;
      function Mask (V : Wide) return Interfaces.Unsigned_32 is
      begin
         if V not in 0 .. 2**32 - 1 then
            Bad := True;
            return 0;
         end if;
         return Interfaces.Unsigned_32 (V);
      end Mask;
      XP : constant Wide := Next;
      XN : constant Wide := Next;
      YP : constant Wide := Next;
      YN : constant Wide := Next;
      L  : constant Wide := Next;
      X  : constant Factor := (P => Mask (XP), N => Mask (XN));
      Y  : constant Factor := (P => Mask (YP), N => Mask (YN));
      Ok : Boolean;
      R  : Factor;
   begin
      if Bad or else not Valid (X) or else not Valid (Y) or else L not in -1 | 1 then
         Put_Line ("ERR");
         return;
      end if;
      Combine (X, Y, Integer (L), Ok, R);
      Put_Line
        (Img (Wide (Sign (X, Y))) & " "
         & (if Ok then "1 " & Img (Wide (R.P)) & " " & Img (Wide (R.N)) else "0"));
   end Factor_Request;

   --  G x y: operaciones demostradas módulo 2 de Bforthen.Factors.
   procedure Gf2_Request is
      use Bforthen.Factors;
      XV : constant Wide := Next;
      YV : constant Wide := Next;
   begin
      if Bad or else XV not in 0 .. 2**32 - 1 or else YV not in 0 .. 2**32 - 1 then
         Put_Line ("ERR");
         return;
      end if;
      declare
         X : constant Interfaces.Unsigned_32 := Interfaces.Unsigned_32 (XV);
         Y : constant Interfaces.Unsigned_32 := Interfaces.Unsigned_32 (YV);
      begin
         Put_Line ((if Same2 (X, Y) then "1 " else "0 ") & Img (Wide (Add2 (X, Y))));
      end;
   end Gf2_Request;

   --  T x n: traspuesta demostrada de Bforthen.Factors.
   procedure Transpose_Request is
      use Bforthen.Factors;
      XV : constant Wide := Next;
      NV : constant Wide := Next;
   begin
      if Bad or else XV not in 0 .. 2**32 - 1 or else NV not in 1 .. 5 then
         Put_Line ("ERR");
         return;
      end if;
      Put_Line
        (Img (Wide (Transpose (Interfaces.Unsigned_32 (XV), Dim (NV)))));
   end Transpose_Request;

   Op   : Character;
   X, Y : Wide;
   Ok   : Boolean;
   R    : I64;
   Out_Line : Wide;

begin
   while not End_Of_File loop
      Get_Line (Line, Last);
      Pos := 1;
      Bad := False;
      Skip_Spaces;
      if Pos > Last then
         goto Continue;
      end if;
      Op := Line (Pos);
      Pos := Pos + 1;
      if Op = 'F' then
         Factor_Request;
         goto Continue;
      elsif Op = 'G' then
         Gf2_Request;
         goto Continue;
      elsif Op = 'T' then
         Transpose_Request;
         goto Continue;
      end if;
      X := Next;
      Y := (if Op in 'N' | 'R' then 0 else Next);
      Out_Line := 0;
      if not Bad then
         case Op is
            when 'M' => Out_Line := Wide (Mulmod (Res (X), Res (Y)));
            when 'A' => Out_Line := Wide (Addmod (Res (X), Res (Y)));
            when 'S' => Out_Line := Wide (Submod (Res (X), Res (Y)));
            when 'N' => Out_Line := Wide (Negmod (Res (X)));
            when 'R' => Out_Line := Wide (Reduce (U (X)));
            when 'P' => Out_Line := Wide (Powmod (Res (X), U (Y)));
            when 'X' | 'D' =>
               if Op = 'X' then
                  Checked_Mul (Int (X), Int (Y), Ok, R);
               else
                  Checked_Add (Int (X), Int (Y), Ok, R);
               end if;
               if not Bad then
                  Put_Line (if Ok then "1 " & Img (Wide (R)) else "0");
                  goto Continue;
               end if;
            when others => Bad := True;
         end case;
      end if;
      if Bad then
         Put_Line ("ERR");
      else
         Put_Line (Img (Out_Line));
      end if;
      <<Continue>>
   end loop;
end Bforthen_Spark;
