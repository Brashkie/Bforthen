--  SPDX-License-Identifier: GPL-3.0-or-later
--  Contraste independiente de los «monstruos» de OEIS A198683 (torres de i con un exponente
--  astronómico, diminuto o de fase desconocida).
--
--  Entrada: una torre por línea en notación prefija («i» es la letra; «^zw» es z^w).
--  Salida:  una línea por torre, «<tipo> <clase>». Dos torres con la misma clase tienen el mismo
--  valor según este programa.
--  La línea «= <torre> <torre>» compara los valores de dos torres evaluables: «iguales 0»,
--  «casi 0» (coinciden en más de 300 bits pero no en 900), «distintos 0» o «incierto 0».
--  La línea «? <torre> <torre>» pregunta si son iguales como identidad, sustituyendo lo que no se
--  puede evaluar por números al azar: responde «iguales 0», «distintos 0» o «incierto 0».
--
--  No comparte nada con core/src/torres.rs: ni código, ni bolas, ni formas exactas. Cada torre se
--  evalúa desde cero en coma flotante de P bits y las clases salen de comparar números:
--    valor = exp(iπ/2·E);  E(z^w) = X(E_w)·Λ_z;  X(F) = exp(iπ/2·F);  Λ = E − 4k, Re Λ en (−2, 2].
--  Un exponente E es de una de estas clases:
--    Conocido  E es un número.
--    Expo      E = exp (L), con |Re L| enorme (gigante o diminuto).
--    Cerca     E = E0 + perturbación diminuta.
--    Mono      E = C · X(w) · Λ(z), con w o z valores que no se pueden evaluar (átomos).
--  Es un contraste heurístico (tolerancias, no demostraciones): sirve para encontrar errores en las
--  reglas del cálculo principal, no para demostrar igualdades.

with Ada.Text_IO;            use Ada.Text_IO;
with Ada.Containers.Vectors;
with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Fixed;
with Ada.Strings.Hash;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Numerics.Big_Numbers.Big_Integers;
use Ada.Numerics.Big_Numbers.Big_Integers;

procedure Bforthen_Torres is

   subtype Entero is Long_Long_Integer;
   package Conv is new Signed_Conversions (Entero);

   P      : constant := 1024;   --  bits de mantisa
   F      : constant := P + 64; --  bits de la coma fija de las series
   Limite : constant := 500;    --  hasta 2^Limite se conoce un argumento módulo 4 o 2π
   Cero_B : constant := -400;   --  por debajo de 2^Cero_B, un resto es ruido
   Tol    : constant := 300;    --  bits que deben coincidir para dar dos números por iguales
   Grande : constant := 59;     --  |ln| ≥ 2^59: fuera del rango normal

   Cero : constant Big_Integer := To_Big_Integer (0);

   Pot2 : array (0 .. 4 * P + 64) of Big_Integer;

   function Bits (X : Big_Integer) return Natural is
      Lo : Natural := 0;
      Hi : Natural := Pot2'Last;
      M  : Natural;
   begin
      while Lo < Hi loop
         M := (Lo + Hi) / 2;
         if X < Pot2 (M) then
            Hi := M;
         else
            Lo := M + 1;
         end if;
      end loop;
      return Lo;
   end Bits;

   ---------------------------------------------------------------------------
   --  Reales: M·2^E con |M| de P bits (o 0)
   ---------------------------------------------------------------------------

   type Num is record
      M : Big_Integer := To_Big_Integer (0);
      E : Entero := 0;
   end record;

   function Es_Cero (X : Num) return Boolean is (X.M = Cero);

   --  |x| < 2^Cima (x)
   function Cima (X : Num) return Entero is
     (if Es_Cero (X) then -(2 ** 61) else X.E + P);

   function Hacer (M : Big_Integer; E : Entero) return Num is
      B : constant Natural := Bits (abs M);
   begin
      if M = Cero then
         return (Cero, 0);
      elsif B > P then
         return (M / Pot2 (B - P), E + Entero (B - P));
      else
         return (M * Pot2 (P - B), E - Entero (P - B));
      end if;
   end Hacer;

   function N (K : Integer) return Num is (Hacer (To_Big_Integer (K), 0));

   function "-" (A : Num) return Num is ((-A.M, A.E));

   function "+" (A, B : Num) return Num is
   begin
      if Es_Cero (A) then
         return B;
      elsif Es_Cero (B) then
         return A;
      elsif A.E < B.E then
         return B + A;
      elsif A.E - B.E > P + 2 then
         return A;
      else
         return Hacer (A.M * Pot2 (Natural (A.E - B.E)) + B.M, B.E);
      end if;
   end "+";

   function "-" (A, B : Num) return Num is (A + (-B));

   function "*" (A, B : Num) return Num is
     (if Es_Cero (A) or else Es_Cero (B) then (Cero, 0)
      else Hacer (A.M * B.M, A.E + B.E));

   function "/" (A, B : Num) return Num is
     (if Es_Cero (A) then A
      else Hacer (A.M * Pot2 (P + 1) / B.M, A.E - B.E - (P + 1)));

   function Escala (A : Num; K : Entero) return Num is
     (if Es_Cero (A) then A else (A.M, A.E + K));

   function Signo (A : Num) return Integer is
     (if A.M > Cero then 1 elsif A.M < Cero then -1 else 0);

   --  Entero más cercano (|x| < 2^(2P))
   function Redondeo (A : Num) return Big_Integer is
      D : Natural;
      R : Big_Integer;
   begin
      if A.E >= 0 then
         return A.M * Pot2 (Natural (A.E));
      elsif -A.E > P + 1 then
         return Cero;
      end if;
      D := Natural (-A.E);
      R := (abs A.M + Pot2 (D - 1)) / Pot2 (D);
      return (if A.M < Cero then -R else R);
   end Redondeo;

   function Fijo (A : Num) return Big_Integer is
      S : constant Entero := A.E + F;
   begin
      if S >= 0 then
         return A.M * Pot2 (Natural (S));
      elsif -S > P + 1 then
         return Cero;
      else
         return A.M / Pot2 (Natural (-S));
      end if;
   end Fijo;

   --  atan (1/K) o atanh (1/K) en coma fija
   function Arco (K : Integer; Hiperbolico : Boolean) return Big_Integer is
      T : Big_Integer := Pot2 (F) / To_Big_Integer (K);
      S : Big_Integer := Cero;
      J : Integer := 0;
   begin
      while T /= Cero loop
         if Hiperbolico or else J mod 2 = 0 then
            S := S + T / To_Big_Integer (2 * J + 1);
         else
            S := S - T / To_Big_Integer (2 * J + 1);
         end if;
         T := T / To_Big_Integer (K * K);
         J := J + 1;
      end loop;
      return S;
   end Arco;

   Pi, Pi_2, Ln2 : Num;

   function Exp_R (X : Num) return Num is
      K    : constant Big_Integer := Redondeo (X / Ln2);
      R    : constant Big_Integer := Fijo (Escala (X - Hacer (K, 0) * Ln2, -16));
      T, S : Big_Integer := Pot2 (F);
      J    : Integer := 1;
   begin
      loop
         T := T * R / Pot2 (F) / To_Big_Integer (J);
         exit when T = Cero;
         S := S + T;
         J := J + 1;
      end loop;
      for I in 1 .. 16 loop
         S := S * S / Pot2 (F);
      end loop;
      return Hacer (S, Conv.From_Big_Integer (K) - F);
   end Exp_R;

   --  Requiere Cima (X) ≤ Limite
   procedure Sen_Cos (X : Num; S, C : out Num) is
      K      : constant Big_Integer := Redondeo (X / Pi_2);
      R      : Num := X - Hacer (K, 0) * Pi_2;
      Y, T   : Big_Integer;
      Sn, Cs : Big_Integer;
      J      : Integer := 1;
      Q      : constant Entero :=
        Conv.From_Big_Integer (K mod To_Big_Integer (4));
   begin
      --  argumento diminuto sin reducir (K = 0): la serie en coma flotante, que conserva la
      --  precisión relativa (en coma fija, sen(2^-5000) saldría 0)
      if K = Cero and then Cima (R) < -64 then
         declare
            R2 : constant Num := R * R;
            Ts : Num := R;
            Tc : Num := N (1);
            Jf : Integer := 1;
         begin
            S := R;
            C := N (1);
            loop
               Ts := -(Ts * R2) / N ((2 * Jf) * (2 * Jf + 1));
               Tc := -(Tc * R2) / N ((2 * Jf - 1) * (2 * Jf));
               exit when Es_Cero (Ts) or else Cima (Ts) < Cima (S) - (P + 8);
               S := S + Ts;
               C := C + Tc;
               Jf := Jf + 1;
            end loop;
            return;
         end;
      end if;
      --  tras reducir por un múltiplo de π/2, un resto diminuto es ruido de la cancelación
      if Cima (R) < Cero_B then
         R := (Cero, 0);
      end if;
      Y  := Fijo (R);
      Sn := Cero;
      Cs := Pot2 (F);
      T  := Pot2 (F);
      loop
         T := T * Y / Pot2 (F) / To_Big_Integer (J);
         exit when T = Cero;
         case J mod 4 is
            when 1      => Sn := Sn + T;
            when 2      => Cs := Cs - T;
            when 3      => Sn := Sn - T;
            when others => Cs := Cs + T;
         end case;
         J := J + 1;
      end loop;
      case Q is
         when 0      => S := Hacer (Sn, -F);  C := Hacer (Cs, -F);
         when 1      => S := Hacer (Cs, -F);  C := Hacer (-Sn, -F);
         when 2      => S := Hacer (-Sn, -F); C := Hacer (-Cs, -F);
         when others => S := Hacer (-Cs, -F); C := Hacer (Sn, -F);
      end case;
   end Sen_Cos;

   function Ln_R (X : Num) return Num is
      M       : Num := (X.M, -P);  --  en [1/2, 1)
      K       : Entero := X.E + P;
      Y, Y2   : Big_Integer;
      T, S    : Big_Integer;
      J       : Integer := 1;
   begin
      if Signo (M * M - Escala (N (1), -1)) < 0 then
         M := Escala (M, 1);
         K := K - 1;
      end if;
      Y  := Fijo ((M - N (1)) / (M + N (1)));
      Y2 := Y * Y / Pot2 (F);
      T  := Y;
      S  := Cero;
      while T /= Cero loop
         S := S + T / To_Big_Integer (J);
         T := T * Y2 / Pot2 (F);
         J := J + 2;
      end loop;
      return Hacer (S, 1 - F) + Hacer (Conv.To_Big_Integer (K), 0) * Ln2;
   end Ln_R;

   ---------------------------------------------------------------------------
   --  Complejos
   ---------------------------------------------------------------------------

   type Comp is record
      Re, Im : Num;
   end record;

   function Es_Cero (Z : Comp) return Boolean is
     (Es_Cero (Z.Re) and then Es_Cero (Z.Im));

   function Cima (Z : Comp) return Entero is
     (Entero'Max (Cima (Z.Re), Cima (Z.Im)));

   function "+" (A, B : Comp) return Comp is ((A.Re + B.Re, A.Im + B.Im));
   function "-" (A, B : Comp) return Comp is ((A.Re - B.Re, A.Im - B.Im));
   --  x ± y que se cancela casi del todo (queda por debajo del error de redondeo de los sumandos)
   --  es ruido: 0. Una componente diminuta que no viene de una cancelación se conserva.
   function Suma_Limpia (X, Y : Num) return Num is
      S : constant Num := X + Y;
   begin
      if Cima (S) < Entero'Max (Cima (X), Cima (Y)) - (P - 40) then
         return (Cero, 0);
      end if;
      return S;
   end Suma_Limpia;

   function "*" (A, B : Comp) return Comp is
     ((Suma_Limpia (A.Re * B.Re, -(A.Im * B.Im)), Suma_Limpia (A.Re * B.Im, A.Im * B.Re)));

   --  iπ/2·z
   function Por_Ipi2 (Z : Comp) return Comp is ((-(Z.Im * Pi_2), Z.Re * Pi_2));

   function Flotante (A : Num; Ref : Entero) return Long_Float is
     (if Es_Cero (A) or else Cima (A) < Ref - 900 then 0.0
      else Long_Float (Conv.From_Big_Integer (A.M / Pot2 (P - 60)))
           * 2.0 ** Integer (Cima (A) - Ref - 60));

   function Ln_C (Z : Comp) return Comp is
      use Ada.Numerics.Long_Elementary_Functions;
      Ref  : constant Entero := Cima (Z);
      A    : Num;
      S, C : Num;
      T    : Num;
      G    : constant Long_Float :=
        Arctan (Y => Flotante (Z.Im, Ref), X => Flotante (Z.Re, Ref));
   begin
      A := Hacer (Conv.To_Big_Integer (Entero (G * 2.0 ** 50)), -50);
      for I in 1 .. 4 loop
         Sen_Cos (A, S, C);
         T := (Z.Im * C - Z.Re * S) / (Z.Re * C + Z.Im * S);
         A := A + (T - T * T * T / N (3));
      end loop;
      return (Escala (Ln_R (Z.Re * Z.Re + Z.Im * Z.Im), -1), A);
   end Ln_C;

   function Exp_C (Z : Comp) return Comp is
      S, C : Num;
      R    : constant Num := Exp_R (Z.Re);
   begin
      Sen_Cos (Z.Im, S, C);
      return (R * C, R * S);
   end Exp_C;

   --  Cociente redondeado: x − m·round (x/m)
   function Resto (X, M : Num) return Num is
     (if Cima (X) > Limite then X else X - Hacer (Redondeo (X / M), 0) * M);

   function Iguales (A, B : Comp; Modulo_4 : Boolean) return Boolean is
      D : Comp := A - B;
   begin
      if Modulo_4 then
         D.Re := Resto (D.Re, N (4));
      end if;
      return Es_Cero (D)
        or else Cima (D) < Entero'Max (Cima (A), Cima (B)) - Tol;
   end Iguales;

   --  exp (a) = exp (b)
   --  Un logaritmo en dos partes: A puede ser tan grande que sumarle B (una constante como
   --  ln (iπ/2)) no se notase en P bits
   type Logar is record
      A, B : Comp;
   end record;

   function Total (L : Logar) return Comp is (L.A + L.B);
   function "+" (L : Logar; C : Comp) return Logar is ((L.A, L.B + C));

   --  exp (x) = exp (y)
   function Iguales_Exp (X, Y : Logar) return Boolean is
      DA : constant Comp := X.A - Y.A;
      DB : constant Comp := X.B - Y.B;

      function Nulo (D : Comp) return Boolean is
        (Cima (D.Re) < -Tol and then Cima (Resto (D.Im, Escala (Pi, 1))) < -Tol);
   begin
      if Cima (X.A) > Limite then
         --  sin precisión absoluta: las partes grandes deben coincidir en todos sus bits útiles
         return (Es_Cero (DA) or else Cima (DA) < Cima (X.A) - Tol) and then Nulo (DB);
      else
         return Nulo (DA + DB);
      end if;
   end Iguales_Exp;

   ---------------------------------------------------------------------------
   --  Valores
   ---------------------------------------------------------------------------

   type Tipo is (Conocido, Expo, Cerca, Mono);

   --  C · X(W) · Λ(Z) con W y Z clases (0: ausente), o exp (L) si Numerico
   type Monomio is record
      Numerico : Boolean := False;
      L        : Logar;
      C        : Comp;
      W, Z     : Natural := 0;
   end record;

   type Valor is record
      T     : Tipo := Conocido;
      E     : Comp;            --  Conocido: E;  Cerca: E0
      L     : Logar;           --  Expo: ln E;  Mono con Talla: ln E salvo error despreciable
      Talla : Boolean := False;
      M     : Monomio;         --  Cerca: perturbación;  Mono: el propio E
   end record;

   package Valores is new Ada.Containers.Vectors (Positive, Valor);
   package Numeros is new Ada.Containers.Vectors (Positive, Natural);
   package Mapas is new Ada.Containers.Indefinite_Hashed_Maps
     (String, Positive, Ada.Strings.Hash, "=");

   V     : Valores.Vector;
   Clase : Numeros.Vector;   --  clase de cada valor (0: sin calcular)
   Reps  : Numeros.Vector;   --  representante de cada clase
   Mapa  : Mapas.Map;

   function Mismo (A, B : Monomio) return Boolean is
     (A.Numerico = B.Numerico
      and then
        (if A.Numerico then Iguales_Exp (A.L, B.L)
         else A.W = B.W and then A.Z = B.Z and then Iguales (A.C, B.C, False)));

   function Mismo (A, B : Valor) return Boolean is
     (A.T = B.T
      and then
        (case A.T is
            when Conocido => Iguales (A.E, B.E, True),
            when Expo     => Iguales_Exp (A.L, B.L),
            when Cerca    => Iguales (A.E, B.E, True) and then Mismo (A.M, B.M),
            when Mono     => Mismo (A.M, B.M)));

   function Clase_De (I : Positive) return Positive is
   begin
      if Clase (I) = 0 then
         for K in 1 .. Natural (Reps.Length) loop
            if Mismo (V (Reps (K)), V (I)) then
               Clase (I) := K;
               return K;
            end if;
         end loop;
         Reps.Append (I);
         Clase (I) := Natural (Reps.Length);
      end if;
      return Clase (I);
   end Clase_De;

   Uno  : Comp;
   Nada : constant Comp := ((Cero, 0), (Cero, 0));

   --  Perturbación por una constante
   function Por (M : Monomio; C : Comp) return Monomio is
      R : Monomio := M;
   begin
      if M.Numerico then
         R.L := M.L + Ln_C (C);
      else
         R.C := M.C * C;
      end if;
      return R;
   end Por;

   --  Un factor del producto: A + perturbación, exp (L), o un átomo
   type Forma is (Numero, Con_Resto, Exponencial, Atomo);
   type Magnitud is (Diminuto, Enorme, Incierto);
   type Factor is record
      G     : Forma := Numero;
      A     : Comp;
      M     : Monomio;
      L     : Logar;                --  Exponencial; o talla de un átomo Λ
      Talla : Boolean := False;
      S     : Magnitud := Incierto; --  de un átomo X
   end record;

   --  Λ_z
   function Lambda (I : Positive) return Factor is
      Z : constant Valor := V (I);

      function Reduce (E : Comp) return Comp is
         T : constant Num := Escala (E.Re - N (2), -2);
         K : Big_Integer := Redondeo (T);
         D : constant Num := T - Hacer (K, 0);
         R : Num;
      begin
         if Cima (D) >= Cero_B and then Signo (D) > 0 then
            K := K + To_Big_Integer (1);
         end if;
         R := E.Re - Escala (Hacer (K, 0), 2);
         if K /= Cero and then Cima (R) < Cero_B then
            R := (Cero, 0);
         end if;
         return (R, E.Im);
      end Reduce;

      R    : Factor;
      S, C : Num;
   begin
      case Z.T is
         when Conocido =>
            if Cima (Z.E.Re) <= Limite then
               R.A := Reduce (Z.E);
               return R;
            end if;
            R.G := Atomo;
            R.M := (False, (Nada, Nada), Uno, 0, Clase_De (I));
            if Cima (Z.E.Im) > 100 then
               R.Talla := True;
               R.L := (Nada, Ln_C (((Cero, 0), Z.E.Im)));
            end if;
         when Cerca =>
            R.G := Con_Resto;
            R.A := Reduce (Z.E);
            R.M := Z.M;
         when Expo | Mono =>
            if Z.T = Expo and then Signo (Total (Z.L).Re) < 0 then
               R.G := Exponencial;
               R.L := Z.L;
               return R;
            end if;
            R.G := Atomo;
            R.M := (False, (Nada, Nada), Uno, 0, Clase_De (I));
            if (Z.T = Expo or else Z.Talla) and then Cima (Total (Z.L).Im) <= Limite then
               --  |Im E| gigante: Λ ≈ i·Im E
               Sen_Cos (Total (Z.L).Im, S, C);
               if Cima (S) > -100 then
                  R.Talla := True;
                  R.L :=
                    ((Z.L.A.Re, (Cero, 0)),
                     (Z.L.B.Re + Ln_R ((abs S.M, S.E)),
                      (if Signo (S) > 0 then Pi_2 else -Pi_2)));
               end if;
            end if;
      end case;
      return R;
   end Lambda;

   --  X(E_w)
   function Equis (I : Positive) return Factor is
      W    : constant Valor := V (I);
      R    : Factor;
      S, C : Num;
      K    : Num;
      A    : Comp;
   begin
      case W.T is
         when Conocido =>
            A := Por_Ipi2 (W.E);
            if Cima (A.Re) > Grande then
               R.G := Exponencial;
               R.L := (A, Nada);
            elsif Cima (A.Im) <= Limite then
               R.A := Exp_C (A);
            else
               R.G := Atomo;
               R.M := (False, (Nada, Nada), Uno, Clase_De (I), 0);
            end if;
         when Cerca =>
            R.G := Con_Resto;
            R.A := Exp_C (Por_Ipi2 (W.E));
            R.M := Por (W.M, Por_Ipi2 (R.A));
         when Expo | Mono =>
            if W.T = Expo and then Signo (Total (W.L).Re) < 0 then
               --  X(δ) = 1 + iπ/2·δ
               R.G := Con_Resto;
               R.A := Uno;
               R.M := (True, W.L + Ln_C (Por_Ipi2 (Uno)), Uno, 0, 0);
               return R;
            end if;
            R.G := Atomo;
            R.M := (False, (Nada, Nada), Uno, Clase_De (I), 0);
            if (W.T = Expo or else W.Talla) and then Cima (Total (W.L).Im) <= Limite then
               --  ln X = iπ/2·exp (L): manda el signo de cos (Im L + π/2) = −sen (Im L)
               Sen_Cos (Total (W.L).Im, S, C);
               if Cima (S) > -100 then
                  K := Total (W.L).Re + Ln_R ((abs S.M, S.E));
                  if Signo (K - N (42)) > 0 then
                     R.S := (if Signo (S) > 0 then Diminuto else Enorme);
                  end if;
               end if;
            end if;
      end case;
      return R;
   end Equis;

   function Potencia (Z, W : Positive) return Valor is
      X : constant Factor := Equis (W);
      L : constant Factor := Lambda (Z);
      R : Valor;

      procedure Sin_Reglas is
      begin
         R.T := Mono;
         R.M := (False, (Nada, Nada), Uno, Clase_De (W), Clase_De (Z));
      end Sin_Reglas;
   begin
      if L.G = Numero and then Es_Cero (L.A) then
         return R;   --  1^w = 1
      end if;
      case X.G is
         when Numero =>
            case L.G is
               when Numero      =>
                  R.E := X.A * L.A;
               when Con_Resto   =>
                  R.T := Cerca;
                  R.E := X.A * L.A;
                  R.M := Por (L.M, X.A);
               when Exponencial =>
                  R.T := Expo;
                  R.L := L.L + Ln_C (X.A);
               when Atomo       =>
                  R.T := Mono;
                  R.M := Por (L.M, X.A);
                  if L.Talla then
                     R.Talla := True;
                     R.L := L.L + Ln_C (X.A);
                  end if;
            end case;
         when Con_Resto =>
            if L.G = Numero then
               R.T := Cerca;
               R.E := X.A * L.A;
               R.M := Por (X.M, L.A);
            else
               Sin_Reglas;
            end if;
         when Exponencial =>
            if L.G = Numero then
               R.T := Expo;
               R.L := X.L + Ln_C (L.A);
            elsif L.G = Exponencial then
               R.T := Expo;
               R.L := (X.L.A + L.L.A, X.L.B + L.L.B);
            else
               Sin_Reglas;
            end if;
         when Atomo =>
            if L.G = Numero then
               R.T := (if X.S = Diminuto then Cerca else Mono);
               R.M := Por (X.M, L.A);
            elsif L.G = Atomo then
               Sin_Reglas;
               if X.S = Diminuto then
                  R.T := Cerca;
               end if;
            else
               Sin_Reglas;
            end if;
      end case;
      return R;
   end Potencia;

   function Evalua (T : String) return Positive is
      Pend : Natural := 1;
      J    : Positive := T'First + 1;
      R    : Valor;
   begin
      if Mapa.Contains (T) then
         return Mapa (T);
      end if;
      if T = "i" then
         R.E := Uno;
      else
         while Pend > 0 loop   --  fin de la base
            Pend := (if T (J) = '^' then Pend + 1 else Pend - 1);
            J := J + 1;
         end loop;
         declare
            Z : constant Positive := Evalua (T (T'First + 1 .. J - 1));
            W : constant Positive := Evalua (T (J .. T'Last));
         begin
            R := Potencia (Z, W);
         end;
      end if;
      V.Append (R);
      Clase.Append (0);
      Mapa.Insert (T, Positive (V.Length));
      return Positive (V.Length);
   end Evalua;

   --  ¿Vale A = B como identidad? Los mayores subárboles comunes que no se pueden evaluar (o con |E| > 2^7) se
   --  sustituyen por exponentes al azar (complejos moderados, los mismos en A y en B) y se evalúan
   --  los dos lados con sus logaritmos principales. «iguales» si coinciden en todos los ensayos;
   --  «incierto» si alguno se sale de rango.
   --  ¿Tienen dos torres el mismo valor? Solo para exponentes que Ada evalúa («conocido», |E| ≤
   --  2^Limite: hace falta Re E módulo 4). Con d = E₁ − E₂ reducido módulo 4 y M el mayor |E|:
   --  «iguales» si |d| < 2^(M − 900) (todo lo que distinguen 1024 bits), «casi» si |d| < 2^(M − Tol)
   --  y «distintos» si no; «incierto» si alguna no se evalúa.
   function Compara (A, B : String) return String is
      X : constant Valor := V (Evalua (A));
      Y : constant Valor := V (Evalua (B));
      D : Comp;
   begin
      if X.T /= Conocido or else Y.T /= Conocido
        or else Cima (X.E) > Limite or else Cima (Y.E) > Limite
      then
         return "incierto";
      end if;
      D := X.E - Y.E;
      D.Re := Resto (D.Re, N (4));
      --  cada componente con su escala: la coma flotante guarda con toda su precisión relativa una
      --  parte imaginaria diminuta junto a una real de tamaño 1
      declare
         function Nivel (Dc, A, B : Num) return Natural is
            M : constant Entero := Entero'Max (Cima (A), Cima (B));
         begin
            if Es_Cero (Dc) or else Cima (Dc) < M - 900 then
               return 0;
            elsif Cima (Dc) < M - Tol then
               return 1;
            else
               return 2;
            end if;
         end Nivel;
         L : constant Natural :=
           Natural'Max (Nivel (D.Re, X.E.Re, Y.E.Re), Nivel (D.Im, X.E.Im, Y.E.Im));
      begin
         return (case L is when 0 => "iguales", when 1 => "casi", when others => "distintos");
      end;
   end Compara;

   Semilla : Long_Long_Integer := 198_683;

   function Azar return Num is
   begin
      Semilla := (Semilla * 1_103_515_245 + 12_345) mod 2 ** 31;
      --  en (−5, 5), con 24 bits
      return Hacer (Conv.To_Big_Integer ((Semilla / 2 ** 7) * 10 - 5 * 2 ** 24), -24);
   end Azar;

   function Identidad (A, B : String) return String is
      Ensayos : constant := 12;
      Sust    : Mapas.Map;

      function Ev (T : String) return Positive is
         Pend : Natural := 1;
         J    : Positive := T'First + 1;
         R    : Valor;
      begin
         if Sust.Contains (T) then
            return Sust (T);
         elsif T = "i" then
            return Evalua (T);
         elsif V (Evalua (T)).T = Conocido
           and then Cima (V (Evalua (T)).E) <= 7
         then
            return Evalua (T);
         elsif Ada.Strings.Fixed.Index (A, T) > 0
           and then Ada.Strings.Fixed.Index (B, T) > 0
         then
            R.E := (Azar, Azar);
         else
            while Pend > 0 loop
               Pend := (if T (J) = '^' then Pend + 1 else Pend - 1);
               J := J + 1;
            end loop;
            declare
               Z : constant Positive := Ev (T (T'First + 1 .. J - 1));
               W : constant Positive := Ev (T (J .. T'Last));
            begin
               R := Potencia (Z, W);
            end;
         end if;
         V.Append (R);
         Clase.Append (0);
         Sust.Insert (T, Positive (V.Length));
         return Positive (V.Length);
      end Ev;
   begin
      for K in 1 .. Ensayos loop
         Sust.Clear;
         declare
            X : constant Valor := V (Ev (A));
            Y : constant Valor := V (Ev (B));
         begin
            if X.T /= Conocido or else Y.T /= Conocido then
               return "incierto";
            elsif not Iguales (X.E, Y.E, True) then
               return "distintos";
            end if;
         end;
      end loop;
      return "iguales";
   end Identidad;

begin
   Pot2 (0) := To_Big_Integer (1);
   for I in 1 .. Pot2'Last loop
      Pot2 (I) := Pot2 (I - 1) * To_Big_Integer (2);
   end loop;
   Pi   := Hacer (To_Big_Integer (16) * Arco (5, False)
                  - To_Big_Integer (4) * Arco (239, False), -F);
   Pi_2 := Escala (Pi, -1);
   Ln2  := Hacer (To_Big_Integer (2) * Arco (3, True), -F);
   Uno  := (N (1), (Cero, 0));
   while not End_Of_File loop
      declare
         T : constant String := Get_Line;
         I : Positive;
         S : Natural;
      begin
         if T (T'First) = 'e' then
            --  diagnóstico: tamaño (2^Cima) de Re E e Im E
            I := Evalua (T (3 .. T'Last));
            Put_Line
              ("re 2^" & Entero'Image (Cima (V (I).E.Re)) & " im 2^"
               & Entero'Image (Cima (V (I).E.Im)) & " " & Tipo'Image (V (I).T));
         elsif T (T'First) = '=' then
            S := Ada.Strings.Fixed.Index (T (3 .. T'Last), " ");
            Put_Line (Compara (T (3 .. S - 1), T (S + 1 .. T'Last)) & " 0");
         elsif T (T'First) = '?' then
            S := Ada.Strings.Fixed.Index (T (3 .. T'Last), " ");
            Put_Line (Identidad (T (3 .. S - 1), T (S + 1 .. T'Last)) & " 0");
         else
            I := Evalua (T);
            Put_Line
           ((case V (I).T is
                when Conocido => "conocido",
                when Expo     => (if Signo (Total (V (I).L).Re) < 0 then "diminuto" else "gigante"),
                when Cerca    => "cerca",
                when Mono     => "mono")
            & Natural'Image (Clase_De (I)));
         end if;
      end;
   end loop;
end Bforthen_Torres;
