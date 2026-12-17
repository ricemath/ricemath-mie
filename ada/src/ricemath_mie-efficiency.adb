package body Ricemath_Mie.Efficiency
  with SPARK_Mode => Off
is
   use Shared.Kernel;

   procedure Efficiency
     (Kind  : Part;
      X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   is
      Count        : Natural;
      S_Ext, S_Sca : Real;
   begin
      Value := 0.0;
      Shared.Fill_Work (X, M, Work, Count, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      Sums
        (Work (Work'First .. Work'First + Count - 1),
         Work (Work'First + Count .. Work'First + 2 * Count - 1),
         S_Ext,
         S_Sca);
      Value :=
        (case Kind is
           when Extinction => 2.0 * S_Ext / (X * X),
           when Scattering => 2.0 * S_Sca / (X * X),
           when Absorption => 2.0 * (S_Ext - S_Sca) / (X * X));
      Fault :=
        (if F.Is_Finite (Value)
         then (Kind => Ok)
         else (No_Value, Not_Finite_Result));
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Efficiency;

   procedure Q_Abs
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error) is
   begin
      Efficiency (Absorption, X, M, Work, Value, Fault);
   end Q_Abs;

   procedure Q_Ext
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error) is
   begin
      Efficiency (Extinction, X, M, Work, Value, Fault);
   end Q_Ext;

   procedure Q_Sca
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error) is
   begin
      Efficiency (Scattering, X, M, Work, Value, Fault);
   end Q_Sca;

   procedure Single_Scattering_Albedo
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   is
      Count        : Natural;
      S_Ext, S_Sca : Real;
   begin
      Value := 0.0;
      Shared.Fill_Work (X, M, Work, Count, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      if M.Re = 1.0 and then M.Im = 0.0 then
         Fault := (No_Value, Not_Finite_Result);
         return;
      end if;
      Sums
        (Work (Work'First .. Work'First + Count - 1),
         Work (Work'First + Count .. Work'First + 2 * Count - 1),
         S_Ext,
         S_Sca);
      Value := S_Sca / S_Ext;
      if F.Is_Finite (Value) then
         Value := F.Min (F.Max (Value, 0.0), 1.0);
         Fault := (Kind => Ok);
      else
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
      end if;
   exception
      when Constraint_Error =>
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
   end Single_Scattering_Albedo;

   procedure Sums (A, B : Complex_Array; S_Ext, S_Sca : out Real) is
      C : Real;
   begin
      S_Ext := 0.0;
      S_Sca := 0.0;
      for N in 1 .. Natural'Min (A'Length, B'Length) loop
         C := Real (2 * N + 1);
         S_Ext :=
           S_Ext + C * (A (A'First + N - 1).Re + B (B'First + N - 1).Re);
         S_Sca :=
           S_Sca
           + C
             * (Norm_Sqr (A (A'First + N - 1))
                + Norm_Sqr (B (B'First + N - 1)));
      end loop;
   end Sums;
end Ricemath_Mie.Efficiency;
