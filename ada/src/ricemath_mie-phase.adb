package body Ricemath_Mie.Phase is
   use Shared.Kernel;
   procedure Evaluate
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   is
      S1, S2           : Complex;
      I1, I2, Ext, Sca : Real;
      Count            : Natural;
   begin
      Value := 0.0;
      Shared.Amplitudes (X, M, Mu, Work, S1, S2, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      I1 := Norm_Sqr (S1);
      I2 := Norm_Sqr (S2);
      if Polarization then
         Value := (I1 - I2) / (I1 + I2);
      else
         Shared.Terms (X, Count, Fault);
         if Fault.Kind /= Ok then
            return;
         end if;
         Efficiency.Sums
           (Work (Work'First .. Work'First + Count - 1),
            Work (Work'First + Count .. Work'First + 2 * Count - 1),
            Ext,
            Sca);
         Value := (I1 + I2) / (4.0 * F.Pi * Sca);
      end if;
      Fault :=
        (if F.Is_Finite (Value)
         then (Kind => Ok)
         else (No_Value, Not_Finite_Result));
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Evaluate;
   procedure Phase_Function_Impl is new Evaluate (False);
   procedure Phase_Function
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   renames Phase_Function_Impl;
   procedure Linear_Polarization_Impl is new Evaluate (True);
   procedure Linear_Polarization
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error)
   renames Linear_Polarization_Impl;
end Ricemath_Mie.Phase;
