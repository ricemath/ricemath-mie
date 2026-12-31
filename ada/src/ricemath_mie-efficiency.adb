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

   procedure Mean_Efficiency
     (Kind    : Part;
      Xs      : Real_Vector;
      Weights : Real_Vector;
      M       : Complex;
      Work    : in out Complex_Array;
      Value   : out Real;
      Fault   : out Error)
   is
      Max_X, Max_W : Real := 0.0;
      Q, Area      : Real;
      Num, Den     : Real := 0.0;
      Count        : Natural;
      Dummy        : Real;
   begin
      Value := 0.0;
      if Xs'Length = 0 then
         Fault := (Invalid_Input, Ricemath_Mie.Xs, Bad_Size);
         return;
      elsif Weights'Length /= Xs'Length then
         Fault := (Invalid_Input, Ricemath_Mie.Weights, Bad_Size);
         return;
      end if;
      for I in Xs'Range loop
         if not (F.Is_Finite (Xs (I)) and then Xs (I) > 0.0) then
            Fault := (Invalid_Input, Ricemath_Mie.X, Not_Positive);
            return;
         end if;
         Max_X := F.Max (Max_X, Xs (I));
      end loop;
      for I in Weights'Range loop
         if not (F.Is_Finite (Weights (I)) and then Weights (I) >= 0.0) then
            Fault := (Invalid_Input, Ricemath_Mie.Weights, Not_Nonnegative);
            return;
         end if;
         Max_W := F.Max (Max_W, Weights (I));
      end loop;
      --  Work length and M are checked by the first node of the largest x.
      Shared.Fill_Work (Max_X, M, Work, Count, Fault);
      if Fault.Kind /= Ok then
         Value := 0.0;
         return;
      end if;
      if Max_W = 0.0 then
         Fault := (No_Value, All_Weights_Zero);
         return;
      end if;
      for I in Xs'Range loop
         if Weights (I) > 0.0 then
            Efficiency (Kind, Xs (I), M, Work, Q, Fault);
            if Fault.Kind /= Ok then
               Value := 0.0;
               return;
            end if;
            if Xs'Length = 1 then
               Value := Q;
               return;
            end if;
            Area := (Weights (I) / Max_W) * Xs (I) * Xs (I);
            Num := Num + Area * Q;
            Den := Den + Area;
         end if;
      end loop;
      Dummy := Num / Den;
      if F.Is_Finite (Dummy) then
         Value := Dummy;
         Fault := (Kind => Ok);
      else
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
      end if;
   exception
      when Constraint_Error =>
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
   end Mean_Efficiency;

   procedure Mean_Q_Abs
     (Xs      : Real_Vector;
      Weights : Real_Vector;
      M       : Complex;
      Work    : in out Complex_Array;
      Value   : out Real;
      Fault   : out Error) is
   begin
      Mean_Efficiency (Absorption, Xs, Weights, M, Work, Value, Fault);
   end Mean_Q_Abs;

   procedure Mean_Q_Sca
     (Xs      : Real_Vector;
      Weights : Real_Vector;
      M       : Complex;
      Work    : in out Complex_Array;
      Value   : out Real;
      Fault   : out Error) is
   begin
      Mean_Efficiency (Scattering, Xs, Weights, M, Work, Value, Fault);
   end Mean_Q_Sca;

   procedure Mean_Q_Ext
     (Xs      : Real_Vector;
      Weights : Real_Vector;
      M       : Complex;
      Work    : in out Complex_Array;
      Value   : out Real;
      Fault   : out Error) is
   begin
      Mean_Efficiency (Extinction, Xs, Weights, M, Work, Value, Fault);
   end Mean_Q_Ext;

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
