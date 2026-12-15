with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Mie.Floats;

package body Ricemath_Mie.Coefficients is
   use Kernel;
   package F renames Kernel.F;
   package Wide is new Ricemath_Mie.Floats (Long_Float);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   procedure Fill
     (X        : Real;
      M        : Complex;
      A, B     : in out Complex_Array;
      Internal : Boolean;
      Fault    : out Error);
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
      if not Is_Finite (M)
        or else M.Re < 0.0
        or else M.Im < 0.0
        or else Modulus (M) = 0.0
        or else Modulus (M) > 1_000.0
      then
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
   function Finite (V : Complex) return Complex;
   function Finite (V : Complex) return Complex is
   begin
      if not Is_Finite (V) then
         raise Constraint_Error;
      end if;
      return V;
   end Finite;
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
