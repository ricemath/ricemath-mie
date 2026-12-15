with Ada.Numerics;

package body Ricemath_Mie.Backscatter is
   use Shared.Kernel;
   procedure Sums
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Back  : out Complex;
      Ext   : out Real;
      Fault : out Error);
   procedure Lidar_Ratio
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   is
      Back : Complex;
      Ext  : Real;
      Pi64 : constant Long_Float := Ada.Numerics.Pi;
   begin
      Value := 0.0;
      Sums (X, M, Work, Back, Ext, Fault);
      if Fault.Kind = Ok then
         Value := 8.0 * Real (Pi64) * Ext / Norm_Sqr (Back);
         Shared.Scalar_Value (Value, Fault);
      end if;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Lidar_Ratio;
   procedure Q_Back
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   is
      Back : Complex;
      Ext  : Real;
   begin
      Value := 0.0;
      Sums (X, M, Work, Back, Ext, Fault);
      if Fault.Kind = Ok then
         Value := Norm_Sqr (Back) / (X * X);
         Shared.Scalar_Value (Value, Fault);
      end if;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Q_Back;
   procedure Sums
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Back  : out Complex;
      Ext   : out Real;
      Fault : out Error)
   is
      Count   : Natural;
      A, B    : Complex;
      C, Sign : Real;
   begin
      Back := (0.0, 0.0);
      Ext := 0.0;
      Shared.Fill_Work (X, M, Work, Count, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      for N in 1 .. Count loop
         A := Work (Work'First + N - 1);
         B := Work (Work'First + Count + N - 1);
         C := Real (2 * N + 1);
         Ext := Ext + C * (A.Re + B.Re);
         Sign := (if N mod 2 = 0 then 1.0 else -1.0);
         Back := Back + Scale (A - B, C * Sign);
      end loop;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Sums;
end Ricemath_Mie.Backscatter;
