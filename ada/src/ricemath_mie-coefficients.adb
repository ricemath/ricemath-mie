with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Mie.Floats;

package body Ricemath_Mie.Coefficients is
   use Kernel;
   package F is new Ricemath_Mie.Floats (Real);
   package Wide is new Ricemath_Mie.Floats (Long_Float);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   function N_Max (X : Real) return Natural;
   procedure Inputs
     (X             : Real;
      M             : Complex;
      First, Second : Argument_Name;
      Len_A, Len_B  : Natural;
      Count         : out Natural;
      Fault         : out Error);
   procedure Advance
     (X              : Real;
      N, Up          : Natural;
      Derivative     : Real;
      P0, P1, H0, H1 : in out Real);
   procedure Fill
     (X : Real; M : Complex; A, B : in out Complex_Array; Fault : out Error);
   procedure Internal_Fill
     (X : Real; M : Complex; C, D : in out Complex_Array; Fault : out Error);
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
   procedure Coefficients
     (X     : Real;
      M     : Complex;
      A, B  : in out Complex_Array;
      Count : out Natural;
      Fault : out Error) is
   begin
      Inputs
        (X,
         M,
         Ricemath_Mie.A,
         Ricemath_Mie.B,
         A'Length,
         B'Length,
         Count,
         Fault);
      if Fault.Kind = Ok then
         Fill
           (X,
            M,
            A (A'First .. A'First + Count - 1),
            B (B'First .. B'First + Count - 1),
            Fault);
      end if;
   end Coefficients;
   procedure Fill
     (X : Real; M : Complex; A, B : in out Complex_Array; Fault : out Error)
   is
      Up                       : constant Natural :=
        Natural (Long_Float'Floor (Long_Float (X)));
      S                        : constant Real := F.Sin (X);
      Co                       : constant Real := F.Cos (X);
      P0                       : Real := S;
      H0                       : Real := Co;
      P1                       : Real := S / X - Co;
      H1                       : Real := Co / X + S;
      Xi, Prev, NX, DN, DA, DB : Complex;
   begin
      Fault := (Kind => Ok);
      Log_Derivative (Scale (M, X), A);
      Log_Derivative_Real (X, Up, B);
      for N in 1 .. A'Length loop
         Advance (X, N, Up, B (B'First + N - 1).Re, P0, P1, H0, H1);
         Xi := (P1, -H1);
         Prev := (P0, -H0);
         NX := (Real (N) / X, 0.0);
         DN := A (A'First + N - 1);
         DA := DN / M + NX;
         DB := M * DN + NX;
         A (A'First + N - 1) :=
           (Scale (DA, P1) - Complex'(P0, 0.0)) / (DA * Xi - Prev);
         if not Is_Finite (A (A'First + N - 1)) then
            Fault := (No_Value, Not_Finite_Result);
            return;
         end if;
         B (B'First + N - 1) :=
           (Scale (DB, P1) - Complex'(P0, 0.0)) / (DB * Xi - Prev);
         if not Is_Finite (B (B'First + N - 1)) then
            Fault := (No_Value, Not_Finite_Result);
            return;
         end if;
      end loop;
   end Fill;
   procedure Fill_Work
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Count : out Natural;
      Fault : out Error) is
   begin
      Inputs
        (X,
         M,
         Ricemath_Mie.Work,
         Ricemath_Mie.Work,
         Work'Length / 2,
         Work'Length / 2,
         Count,
         Fault);
      if Fault.Kind = Ok then
         Fill
           (X,
            M,
            Work (Work'First .. Work'First + Count - 1),
            Work (Work'First + Count .. Work'First + 2 * Count - 1),
            Fault);
      end if;
   end Fill_Work;
   procedure Inputs
     (X             : Real;
      M             : Complex;
      First, Second : Argument_Name;
      Len_A, Len_B  : Natural;
      Count         : out Natural;
      Fault         : out Error) is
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
      if Len_A < Count then
         Fault := (Invalid_Input, First, Work_Too_Short);
      elsif Len_B < Count then
         Fault := (Invalid_Input, Second, Work_Too_Short);
      end if;
   end Inputs;
   procedure Internal_Coefficients
     (X     : Real;
      M     : Complex;
      C, D  : in out Complex_Array;
      Count : out Natural;
      Fault : out Error) is
   begin
      Inputs
        (X,
         M,
         Ricemath_Mie.C,
         Ricemath_Mie.D,
         C'Length,
         D'Length,
         Count,
         Fault);
      if Fault.Kind = Ok then
         Internal_Fill
           (X,
            M,
            C (C'First .. C'First + Count - 1),
            D (D'First .. D'First + Count - 1),
            Fault);
      end if;
   end Internal_Coefficients;
   procedure Internal_Fill
     (X : Real; M : Complex; C, D : in out Complex_Array; Fault : out Error)
   is
      Z                      : constant Complex := Scale (M, X);
      Up                     : constant Natural :=
        Natural (Long_Float'Floor (Long_Float (X)));
      PM, DN, Xi, DX, DC, DD : Complex;
      IM                     : constant Complex := (-M.Im, M.Re);
      P0                     : Real := F.Sin (X);
      H0                     : Real := F.Cos (X);
      P1                     : Real := P0 / X - H0;
      H1                     : Real := H0 / X + P0;
   begin
      Fault := (No_Value, Not_Finite_Result);
      Log_Derivative (Z, C);
      Log_Derivative_Real (X, Up, D);
      PM :=
        (F.Sin (Z.Re) * Real (Math.Cosh (Long_Float (Z.Im))),
         F.Cos (Z.Re) * Real (Math.Sinh (Long_Float (Z.Im))));
      if not Is_Finite (PM) then
         return;
      end if;
      for N in 1 .. C'Length loop
         Advance (X, N, Up, D (D'First + N - 1).Re, P0, P1, H0, H1);
         DN := C (C'First + N - 1);
         PM := PM / (DN + Complex'(Real (N), 0.0) / Z);
         if not Is_Finite (PM) then
            return;
         end if;
         Xi := (P1, -H1);
         if not Is_Finite (Xi) then
            return;
         end if;
         DX := Complex'(P0, -H0) - Scale (Xi, Real (N) / X);
         DC := PM * (DX - M * DN * Xi);
         DD := PM * (M * DX - DN * Xi);
         if not Is_Finite (DC) or else not Is_Finite (DD) then
            return;
         end if;
         C (C'First + N - 1) := IM / DC;
         if not Is_Finite (C (C'First + N - 1)) then
            return;
         end if;
         D (D'First + N - 1) := IM / DD;
         if not Is_Finite (D (D'First + N - 1)) then
            return;
         end if;
      end loop;
      Fault := (Kind => Ok);
   exception
      when Constraint_Error =>
         --  Ada elementary functions signal overflow; Rust returns a nonfinite value.
         Fault := (No_Value, Not_Finite_Result);
   end Internal_Fill;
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
