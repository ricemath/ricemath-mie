with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Mie.Floats;

package body Ricemath_Mie.Coefficients is
   use Kernel;
   package F renames Kernel.F;
   package Wide is new Ricemath_Mie.Floats (Long_Float);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   function Valid_Index (M : Complex) return Boolean
   is (Is_Finite (M)
       and then M.Re >= 0.0
       and then M.Im >= 0.0
       and then Modulus (M) > 0.0
       and then Modulus (M) <= 1_000.0);
   function Finite (V : Complex) return Complex;
   procedure Fill
     (X        : Real;
      M        : Complex;
      A, B     : in out Complex_Array;
      Internal : Boolean;
      Fault    : out Error);
   procedure Amplitudes
     (X      : Real;
      M      : Complex;
      Mu     : Real;
      Work   : in out Complex_Array;
      S1, S2 : out Complex;
      Fault  : out Error)
   is
      Count          : Natural;
      P0             : Real := 0.0;
      P1             : Real := 1.0;
      Next_P, Tau, C : Real;
      A, B           : Complex;
   begin
      S1 := (0.0, 0.0);
      S2 := (0.0, 0.0);
      Fill_Work (X, M, Work, Count, Fault, Mu);
      if Fault.Kind /= Ok then
         return;
      end if;
      for N in 1 .. Count loop
         if N >= 2 then
            Next_P :=
              (Real (2 * N - 1) * Mu * P1 - Real (N) * P0) / Real (N - 1);
            P0 := P1;
            P1 := Next_P;
         end if;
         Tau := Real (N) * Mu * P1 - Real (N + 1) * P0;
         C := Real (Long_Float (2 * N + 1) / Long_Float (N * (N + 1)));
         A := Work (Work'First + N - 1);
         B := Work (Work'First + Count + N - 1);
         S1 := S1 + Scale (Scale (A, P1) + Scale (B, Tau), C);
         S2 := S2 + Scale (Scale (A, Tau) + Scale (B, P1), C);
      end loop;
      if not Is_Finite (S1) or else not Is_Finite (S2) then
         Fault := (No_Value, Not_Finite_Result);
      end if;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Amplitudes;
   procedure Angular
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Complex;
      Fault : out Error)
   is
      S1, S2 : Complex;
   begin
      Amplitudes (X, M, Mu, Work, S1, S2, Fault);
      Value := (if Second then S2 else S1);
   end Angular;
   procedure Coefficients
     (X        : Real;
      M        : Complex;
      A, B     : in out Complex_Array;
      Count    : out Natural;
      Fault    : out Error;
      Internal : Boolean := False) is
   begin
      Terms (X, Count, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      if not Valid_Index (M) then
         Fault := (Invalid_Input, Ricemath_Mie.M, Bad_Index);
         return;
      end if;
      if A'Length < Count then
         Fault :=
           (Invalid_Input,
            (if Internal then C else Ricemath_Mie.A),
            Work_Too_Short);
      elsif B'Length < Count then
         Fault :=
           (Invalid_Input,
            (if Internal then D else Ricemath_Mie.B),
            Work_Too_Short);
      else
         Fill
           (X,
            M,
            A (A'First .. A'First + Count - 1),
            B (B'First .. B'First + Count - 1),
            Internal,
            Fault);
      end if;
   end Coefficients;
   procedure Edge
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Complex;
      Fault : out Error)
   is
      Count : Natural;
      C     : Real;
      Pair  : Complex;
   begin
      Value := (0.0, 0.0);
      Fill_Work (X, M, Work, Count, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      for N in reverse 1 .. Count loop
         C := Real (2 * N + 1) * 0.5;
         Pair := Work (Work'First + N - 1);
         if Back then
            C := (if N mod 2 = 0 then -C else C);
            Pair := Pair - Work (Work'First + Count + N - 1);
         else
            Pair := Pair + Work (Work'First + Count + N - 1);
         end if;
         Value := Value + Scale (Pair, C);
      end loop;
      if not Is_Finite (Value) then
         Fault := (No_Value, Not_Finite_Result);
      end if;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Edge;
   procedure Fill
     (X        : Real;
      M        : Complex;
      A, B     : in out Complex_Array;
      Internal : Boolean;
      Fault    : out Error)
   is
      Z                            : constant Complex := Scale (M, X);
      Up                           : constant Natural :=
        Natural (Real'Floor (X));
      P0                           : Real := F.Sin (X);
      H0                           : Real := F.Cos (X);
      P1                           : Real := P0 / X - H0;
      H1                           : Real := H0 / X + P0;
      PM, Xi, Prev, NX, DN, DA, DB : Complex;
      IM                           : constant Complex := (-M.Im, M.Re);
      K, P2, H2                    : Real;
   begin
      Fault := (No_Value, Not_Finite_Result);
      Log_Derivative (Z, A);
      Log_Derivative_Real (X, Up, B);
      if Internal then
         PM :=
           Finite
             ((F.Sin (Z.Re) * Real (Math.Cosh (Long_Float (Z.Im))),
               F.Cos (Z.Re) * Real (Math.Sinh (Long_Float (Z.Im)))));
      end if;
      for N in 1 .. A'Length loop
         if N >= 2 then
            K := Real (2 * N - 1) / X;
            H2 := K * H1 - H0;
            P2 :=
              (if N <= Up
               then K * P1 - P0
               else P1 / (B (B'First + N - 1).Re + Real (N) / X));
            H0 := H1;
            H1 := H2;
            P0 := P1;
            P1 := P2;
         elsif Up < 1 then
            P1 := P0 / (B (B'First).Re + 1.0 / X);
         end if;
         Xi := (if Internal then Finite ((P1, -H1)) else (P1, -H1));
         Prev := (P0, -H0);
         NX := (Real (N) / X, 0.0);
         DN := A (A'First + N - 1);
         if Internal then
            PM := Finite (PM / (DN + Complex'(Real (N), 0.0) / Z));
            Prev := Prev - Scale (Xi, Real (N) / X);
            DA := Finite (PM * (Prev - M * DN * Xi));
            DB := Finite (PM * (M * Prev - DN * Xi));
            A (A'First + N - 1) := IM / DA;
         else
            DA := DN / M + NX;
            DB := M * DN + NX;
            A (A'First + N - 1) :=
              (Scale (DA, P1) - Complex'(P0, 0.0)) / (DA * Xi - Prev);
         end if;
         A (A'First + N - 1) := Finite (A (A'First + N - 1));
         B (B'First + N - 1) :=
           (if Internal
            then IM / DB
            else (Scale (DB, P1) - Complex'(P0, 0.0)) / (DB * Xi - Prev));
         B (B'First + N - 1) := Finite (B (B'First + N - 1));
      end loop;
      Fault := (Kind => Ok);
   exception
      when Constraint_Error =>
         --  Ada math signals overflow; Rust produces a nonfinite result.
         Fault := (No_Value, Not_Finite_Result);
   end Fill;
   procedure Fill_Work
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Count : out Natural;
      Fault : out Error;
      Mu    : Real := 0.0) is
   begin
      Terms (X, Count, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      if not Valid_Index (M) then
         Fault := (Invalid_Input, Ricemath_Mie.M, Bad_Index);
         return;
      end if;
      if not F.Is_Finite (Mu) or else Mu < -1.0 or else Mu > 1.0 then
         Fault := (Invalid_Input, Ricemath_Mie.Mu, Not_Unit_Range);
         return;
      end if;
      if Work'Length < 2 * Count then
         Fault := (Invalid_Input, Ricemath_Mie.Work, Work_Too_Short);
         return;
      end if;
      Coefficients
        (X,
         M,
         Work (Work'First .. Work'First + Count - 1),
         Work (Work'First + Count .. Work'First + 2 * Count - 1),
         Count,
         Fault);
   end Fill_Work;
   function Finite (V : Complex) return Complex is
   begin
      if not Is_Finite (V) then
         raise Constraint_Error;
      end if;
      return V;
   end Finite;
   procedure Forward_Amplitude is new Edge (False);
   procedure Scalar
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   is
      Count              : Natural;
      Ext, Sca, G, C, W  : Real := 0.0;
      A, B, A1, B1, Back : Complex := (0.0, 0.0);
      Pi64               : constant Long_Float := Ada.Numerics.Pi;
   begin
      Value := 0.0;
      if Kind = Optical then
         Forward_Amplitude (X, M, Work, Back, Fault);
      else
         Fill_Work (X, M, Work, Count, Fault);
      end if;
      if Fault.Kind /= Ok then
         return;
      end if;
      if Kind = Optical then
         Value := 4.0 * Back.Re / (X * X);
      else
         for N in 1 .. Count loop
            A := Work (Work'First + N - 1);
            B := Work (Work'First + Count + N - 1);
            C := Real (2 * N + 1);
            Ext := Ext + C * (A.Re + B.Re);
            if Kind in Mean_Cosine | Pressure then
               Sca := Sca + C * (Norm_Sqr (A) + Norm_Sqr (B));
               if N < Count then
                  A1 := Work (Work'First + N);
                  B1 := Work (Work'First + Count + N);
                  W := Real (Long_Float (N * (N + 2)) / Long_Float (N + 1));
                  C :=
                    A.Re * A1.Re + A.Im * A1.Im + B.Re * B1.Re + B.Im * B1.Im;
                  G := G + W * C;
               end if;
               W := Real (Long_Float (2 * N + 1) / Long_Float (N * (N + 1)));
               G := G + W * (A.Re * B.Re + A.Im * B.Im);
            else
               Back :=
                 Back + Scale (A - B, C * (if N mod 2 = 0 then 1.0 else -1.0));
            end if;
         end loop;
         Value :=
           (case Kind is
              when Mean_Cosine => 2.0 * G / Sca,
              when Pressure    => 2.0 * (Ext - 2.0 * G) / (X * X),
              when Backscatter => Norm_Sqr (Back) / (X * X),
              when Lidar       => 8.0 * Real (Pi64) * Ext / Norm_Sqr (Back),
              when Optical     => 0.0);
      end if;
      Fault :=
        (if F.Is_Finite (Value)
         then (Kind => Ok)
         else (No_Value, Not_Finite_Result));
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Scalar;
   procedure Terms (X : Real; Count : out Natural; Fault : out Error) is
   begin
      Count := 0;
      if not F.Is_Finite (X)
        or else X < Kernel.Values.Min_Size_Parameter
        or else X > Kernel.Values.Max_Size_Parameter
      then
         Fault := (Invalid_Input, Ricemath_Mie.X, Bad_Size);
      else
         Count :=
           Natural
             (Long_Float'Floor
                (Long_Float (X) + 8.0 * Wide.Cbrt (Long_Float (X)) + 3.0));
         Fault := (Kind => Ok);
      end if;
   end Terms;
   procedure Work_Len (X : Real; Count : out Natural; Fault : out Error) is
   begin
      Terms (X, Count, Fault);
      Count := 2 * Count;
   end Work_Len;
end Ricemath_Mie.Coefficients;
