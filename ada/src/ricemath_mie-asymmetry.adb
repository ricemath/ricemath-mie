package body Ricemath_Mie.Asymmetry is
   use Shared.Kernel;
   procedure Sums
     (X           : Real;
      M           : Complex;
      Work        : in out Complex_Array;
      Ext, Sca, G : out Real;
      Fault       : out Error);
   procedure Asymmetry
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   is
      Ext, Sca, G : Real;
   begin
      Value := 0.0;
      Sums (X, M, Work, Ext, Sca, G, Fault);
      if Fault.Kind = Ok then
         Value := 2.0 * G / Sca;
         Shared.Scalar_Value (Value, Fault);
      end if;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Asymmetry;
   procedure Q_Pr
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   is
      Ext, Sca, G : Real;
   begin
      Value := 0.0;
      Sums (X, M, Work, Ext, Sca, G, Fault);
      if Fault.Kind = Ok then
         Value := 2.0 * (Ext - 2.0 * G) / (X * X);
         Shared.Scalar_Value (Value, Fault);
      end if;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Q_Pr;
   procedure Sums
     (X           : Real;
      M           : Complex;
      Work        : in out Complex_Array;
      Ext, Sca, G : out Real;
      Fault       : out Error)
   is
      Count                : Natural;
      A, B, Next_A, Next_B : Complex;
      C, W                 : Real;
   begin
      Ext := 0.0;
      Sca := 0.0;
      G := 0.0;
      Shared.Fill_Work (X, M, Work, Count, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      for N in 1 .. Count loop
         A := Work (Work'First + N - 1);
         B := Work (Work'First + Count + N - 1);
         C := Real (2 * N + 1);
         Ext := Ext + C * (A.Re + B.Re);
         Sca := Sca + C * (Norm_Sqr (A) + Norm_Sqr (B));
         if N < Count then
            Next_A := Work (Work'First + N);
            Next_B := Work (Work'First + Count + N);
            W := Real (Long_Float (N * (N + 2)) / Long_Float (N + 1));
            G :=
              G
              + W
                * (A.Re
                   * Next_A.Re
                   + A.Im * Next_A.Im
                   + B.Re * Next_B.Re
                   + B.Im * Next_B.Im);
         end if;
         W := Real (Long_Float (2 * N + 1) / Long_Float (N * (N + 1)));
         G := G + W * (A.Re * B.Re + A.Im * B.Im);
      end loop;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Sums;
end Ricemath_Mie.Asymmetry;
