--  SPDX-License-Identifier: GPL-3.0-or-later
package body Bforthen.Factors with SPARK_Mode is

   --  Lema (código fantasma, no genera instrucciones): una máscara no nula tiene un bit
   --  puesto, y aquí se dice cuál. Es la parte «existe un coeficiente que...» de los
   --  contratos, que los demostradores no encuentran solos.
   procedure Some_Bit (M : Unsigned_32; I : out Bit)
   with Ghost, Pre => M /= 0, Post => Has (M, I)
   is
   begin
      for J in Bit loop
         if Has (M, J) then
            I := J;
            return;
         end if;
         --  los bits 0 .. J están a cero
         pragma Loop_Invariant (Shift_Left (M, 31 - J) = 0);
      end loop;
      --  inalcanzable: con los 32 bits a cero, M = 0
      pragma Assert (M = 0);
      I := 0;
   end Some_Bit;

   --  Lema: dos factores válidos distintos difieren en algún coeficiente.
   procedure Differ (A, B : Factor; I : out Bit)
   with Ghost,
        Pre  => Valid (A) and Valid (B) and A /= B,
        Post => Coef (A, I) /= Coef (B, I)
   is
   begin
      if A.P /= B.P then
         Some_Bit (A.P xor B.P, I);
      else
         Some_Bit (A.N xor B.N, I);
      end if;
   end Differ;

   -------------
   -- Is_Zero --
   -------------

   function Is_Zero (X : Factor) return Boolean is
      I : Bit with Ghost;
   begin
      if (X.P or X.N) = 0 then
         return True;
      end if;
      Some_Bit (X.P or X.N, I);
      pragma Assert (Coef (X, I) /= 0);
      return False;
   end Is_Zero;

   ----------
   -- Sign --
   ----------

   function Sign (X, Y : Factor) return Trit is
      I : Bit with Ghost;
   begin
      if X = Y then
         return 1;
      end if;
      Differ (X, Y, I);
      pragma Assert (Coef (X, I) /= Coef (Y, I));
      if X.P = Y.N and X.N = Y.P then
         return -1;
      end if;
      Differ (X, Neg (Y), I);
      pragma Assert (Coef (X, I) /= -Coef (Y, I));
      return 0;
   end Sign;

   -------------
   -- Combine --
   -------------

   --  Igual que `combine` en kernels/zig/flips.zig: con Z = ±Y, un coeficiente se sale de
   --  {-1, 0, 1} si los dos son +1 o los dos -1 (máscara Clash); si no, las parejas +1/-1 se
   --  anulan (máscara Cancel) y el resto se une.
   procedure Combine
     (X, Y : Factor; Lambda : Trit; Ok : out Boolean; R : out Factor)
   is
      Z      : constant Factor := (if Lambda > 0 then Y else Neg (Y));
      Clash  : constant Unsigned_32 := (X.P and Z.P) or (X.N and Z.N);
      Cancel : Unsigned_32;
      I      : Bit with Ghost;
   begin
      pragma Assert (for all J in Bit => Coef (Z, J) = Lambda * Coef (Y, J));
      if Clash /= 0 then
         Ok := False;
         R := (P => 0, N => 0);
         Some_Bit (Clash, I);
         pragma Assert (Coef (X, I) + Coef (Z, I) not in Trit);
         return;
      end if;
      Cancel := (X.P and Z.N) or (X.N and Z.P);
      R := (P => (X.P or Z.P) and not Cancel, N => (X.N or Z.N) and not Cancel);
      Ok := True;
   end Combine;

   -----------
   -- Same2 --
   -----------

   function Same2 (X, Y : Unsigned_32) return Boolean is
      I : Bit with Ghost;
   begin
      if X = Y then
         return True;
      end if;
      Some_Bit (X xor Y, I);
      pragma Assert (Coef2 (X, I) /= Coef2 (Y, I));
      return False;
   end Same2;

   --  Lema: poner el bit K solo cambia el bit K.
   procedure Lemma_Set_Bit (R : Unsigned_32; K : Bit)
   with Ghost,
        Post => (for all L in Bit => Has (R or Shift_Left (1, K), L) = (Has (R, L) or L = K))
   is
   begin
      null;
   end Lemma_Set_Bit;

   ---------------
   -- Transpose --
   ---------------

   --  Igual que `transpose` en kernels/zig/flips.zig, recorriendo los bits del resultado.
   function Transpose (M : Unsigned_32; N : Dim) return Unsigned_32 is
      R : Unsigned_32 := 0;
   begin
      for K in Bit loop
         if K < N * N and then Has (M, Src (K, N)) then
            Lemma_Set_Bit (R, K);
            R := R or Shift_Left (1, K);
         end if;
         pragma Loop_Invariant
           (for all L in Bit =>
              Has (R, L) = (L <= K and then L < N * N and then Has (M, Src (L, N))));
      end loop;
      return R;
   end Transpose;

   ----------------------
   -- Lemma_Involution --
   ----------------------

   procedure Lemma_Involution (M : Unsigned_32; N : Dim) is
      T  : constant Unsigned_32 := Transpose (M, N);
      TT : constant Unsigned_32 := Transpose (T, N);
      I  : Bit;
   begin
      --  Src es su propia inversa en 0 .. N² − 1
      pragma Assert
        (for all K in Bit =>
           (if K < N * N then Src (K, N) < N * N and then Src (Src (K, N), N) = K));
      pragma Assert (for all K in Bit => Has (TT, K) = Has (M, K));
      if TT /= M then
         Some_Bit (TT xor M, I);
         pragma Assert (Has (TT, I) /= Has (M, I));
      end if;
   end Lemma_Involution;

end Bforthen.Factors;
