with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Mie.Floats;

package body Ricemath_Mie.Coefficients is
   use Kernel;
   package F is new Ricemath_Mie.Floats (Real);
   package Wide is new Ricemath_Mie.Floats (Long_Float);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   Names : constant array (Pair_Kind, Boolean) of Argument_Name :=
     [[B, A], [D, C]];
   procedure Fill
     (X        : Real;
      M        : Complex;
      A, B     : in out Complex_Array;
      Internal : Boolean;
      Fault    : out Error);
   function N_Max (X : Real) return Natural;
   function Check_M (M : Complex) return Error
   is (if not Is_Finite (M)
         or else M.Re < 0.0
         or else M.Im < 0.0
         or else Modulus (M) = 0.0
         or else Modulus (M) > 1_000.0
       then (Invalid_Input, Ricemath_Mie.M, Bad_Index)
       else (Kind => Ok));
   function Check_X (X : Real) return Error
   is (if not F.Is_Finite (X)
         or else X < Kernel.Values.Min_Size_Parameter
         or else X > Kernel.Values.Max_Size_Parameter
       then (Invalid_Input, Ricemath_Mie.X, Bad_Size)
       else (Kind => Ok));
   procedure Advance
     (X              : Real;
      N, Up          : Natural;
      Derivative     : Real;
      P0, P1, H0, H1 : in out Real)
   is
      K, P2, H2 : Real;
   begin
      if N >= 2 then
         K := Real (2 * N - 1) / X;
         H2 := K * H1 - H0;
         P2 :=
           (if N <= Up then K * P1 - P0 else P1 / (Derivative + Real (N) / X));
         H0 := H1;
         H1 := H2;
         P0 := P1;
         P1 := P2;
      elsif Up < 1 then
         P1 := P0 / (Derivative + 1.0 / X);
      end if;
   end Advance;
   procedure Compute
     (X     : Real;
      M     : Complex;
      A, B  : in out Complex_Array;
      Count : out Natural;
      Fault : out Error)
   is
      Internal : constant Boolean := Kind = Internal_Field;
   begin
      Count := 0;
      Fault := Check_X (X);
      if Fault.Kind /= Ok then
         return;
      end if;
      Fault := Check_M (M);
      if Fault.Kind /= Ok then
         return;
      end if;
      Count := N_Max (X);
      if A'Length < Count then
         Fault := (Invalid_Input, Names (Kind, True), Work_Too_Short);
      elsif B'Length < Count then
         Fault := (Invalid_Input, Names (Kind, False), Work_Too_Short);
      else
         Fill
           (X,
            M,
            A (A'First .. A'First + Count - 1),
            B (B'First .. B'First + Count - 1),
            Internal,
            Fault);
      end if;
   end Compute;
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
           (F.Sin (Z.Re) * Real (Math.Cosh (Long_Float (Z.Im))),
            F.Cos (Z.Re) * Real (Math.Sinh (Long_Float (Z.Im))));
         if not Is_Finite (PM) then
            return;
         end if;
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
         Xi := (P1, -H1);
         Prev := (P0, -H0);
         NX := (Real (N) / X, 0.0);
         DN := A (A'First + N - 1);
         if Internal then
            PM := PM / (DN + Complex'(Real (N), 0.0) / Z);
            if not Is_Finite (PM) or else not Is_Finite (Xi) then
               return;
            end if;
            Prev := Prev - Scale (Xi, Real (N) / X);
            DA := PM * (Prev - M * DN * Xi);
            DB := PM * (M * Prev - DN * Xi);
            if not Is_Finite (DA) or else not Is_Finite (DB) then
               return;
            end if;
            A (A'First + N - 1) := IM / DA;
         else
            DA := DN / M + NX;
            DB := M * DN + NX;
            A (A'First + N - 1) :=
              (Scale (DA, P1) - Complex'(P0, 0.0)) / (DA * Xi - Prev);
         end if;
         if not Is_Finite (A (A'First + N - 1)) then
            return;
         end if;
         B (B'First + N - 1) :=
           (if Internal
            then IM / DB
            else (Scale (DB, P1) - Complex'(P0, 0.0)) / (DB * Xi - Prev));
         if not Is_Finite (B (B'First + N - 1)) then
            return;
         end if;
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
      Fault : out Error) is
   begin
      Terms (X, Count, Fault);
      if Fault.Kind = Ok then
         if Work'Length < 2 * Count then
            Fault := Check_M (M);
            if Fault.Kind = Ok then
               Fault := (Invalid_Input, Ricemath_Mie.Work, Work_Too_Short);
            end if;
         else
            Coefficients
              (X,
               M,
               Work (Work'First .. Work'First + Count - 1),
               Work (Work'First + Count .. Work'First + 2 * Count - 1),
               Count,
               Fault);
         end if;
      end if;
   end Fill_Work;
   function N_Max (X : Real) return Natural is
      V : constant Long_Float := Long_Float (X);
   begin
      return Natural (Long_Float'Floor (V + 8.0 * Wide.Cbrt (V) + 3.0));
   end N_Max;
   procedure Terms (X : Real; Count : out Natural; Fault : out Error) is
   begin
      Count := 0;
      Fault := Check_X (X);
      if Fault.Kind = Ok then
         Count := N_Max (X);
      end if;
   end Terms;
   procedure Work_Len (X : Real; Count : out Natural; Fault : out Error) is
   begin
      Terms (X, Count, Fault);
      Count := 2 * Count;
   end Work_Len;
end Ricemath_Mie.Coefficients;
