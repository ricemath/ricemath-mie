with Ricemath_Mie.Floats;

package body Ricemath_Mie.Physical is
   use Kernel;

   package F renames Kernel.F;

   function Bad (Name : Argument_Name; Why : Reason_Kind) return Error
   is (Invalid_Input, Name, Why);

   function Positive_Input (V : Real) return Boolean
   is (F.Is_Finite (V) and then V > 0.0);

   procedure Finish (V : Real; Value : out Real; Fault : out Error);

   package Wide is new Ricemath_Mie.Floats (Long_Float);

   --  Shared body: Is_Cross picks q*pi*r*r, otherwise c/(pi*r*r).

   procedure Size_Parameter
     (Radius, Wavelength, N_Medium : Real; Value : out Real; Fault : out Error)
   is
   begin
      Value := 0.0;
      if not Positive_Input (Radius) then
         Fault := Bad (Ricemath_Mie.Radius, Not_Positive);
      elsif not Positive_Input (Wavelength) then
         Fault := Bad (Ricemath_Mie.Wavelength, Not_Positive);
      elsif not Positive_Input (N_Medium) then
         Fault := Bad (Ricemath_Mie.N_Medium, Not_Positive);
      else
         Finish (F.Two * F.Pi * Radius * N_Medium / Wavelength, Value, Fault);
      end if;
   exception
      when Constraint_Error =>
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
   end Size_Parameter;

   procedure Two_Input
     (Is_Cross  : Boolean;
      A, Radius : U.Measured;
      Corr      : U.Correlation;
      Result    : out U.Output;
      Fault     : out Error);

   procedure Cross_Section
     (Q : Real; Radius : Real; Value : out Real; Fault : out Error) is
   begin
      Value := 0.0;
      if not (F.Is_Finite (Q) and then Q >= 0.0) then
         Fault := Bad (Ricemath_Mie.Q, Not_Nonnegative);
      elsif not Positive_Input (Radius) then
         Fault := Bad (Ricemath_Mie.Radius, Not_Positive);
      else
         Finish (Q * F.Pi * Radius * Radius, Value, Fault);
      end if;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Cross_Section;

   procedure Cross_Section
     (Q, Radius : U.Measured; Result : out U.Output; Fault : out Error) is
   begin
      Two_Input (True, Q, Radius, U.Identity, Result, Fault);
   end Cross_Section;

   procedure Cross_Section
     (Q, Radius : U.Measured;
      Corr      : U.Correlation;
      Result    : out U.Output;
      Fault     : out Error) is
   begin
      Two_Input (True, Q, Radius, Corr, Result, Fault);
   end Cross_Section;

   procedure Efficiency_From_Cross_Section
     (C : Real; Radius : Real; Value : out Real; Fault : out Error) is
   begin
      Value := 0.0;
      if not (F.Is_Finite (C) and then C >= 0.0) then
         Fault := Bad (Ricemath_Mie.C, Not_Nonnegative);
      elsif not Positive_Input (Radius) then
         Fault := Bad (Ricemath_Mie.Radius, Not_Positive);
      else
         Finish (C / (F.Pi * Radius * Radius), Value, Fault);
      end if;
   exception
      when Constraint_Error =>
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
   end Efficiency_From_Cross_Section;

   procedure Efficiency_From_Cross_Section
     (C, Radius : U.Measured; Result : out U.Output; Fault : out Error) is
   begin
      Two_Input (False, C, Radius, U.Identity, Result, Fault);
   end Efficiency_From_Cross_Section;

   procedure Efficiency_From_Cross_Section
     (C, Radius : U.Measured;
      Corr      : U.Correlation;
      Result    : out U.Output;
      Fault     : out Error) is
   begin
      Two_Input (False, C, Radius, Corr, Result, Fault);
   end Efficiency_From_Cross_Section;

   procedure Finish (V : Real; Value : out Real; Fault : out Error) is
   begin
      Value := V;
      Fault :=
        (if F.Is_Finite (V)
         then (Kind => Ok)
         else (No_Value, Not_Finite_Result));
   exception
      when Constraint_Error =>
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
   end Finish;

   procedure Mass_Extinction_Coefficient
     (Q_Ext, Radius, Density : Real; Value : out Real; Fault : out Error) is
   begin
      Value := 0.0;
      if not (F.Is_Finite (Q_Ext) and then Q_Ext >= 0.0) then
         Fault := Bad (Ricemath_Mie.Q_Ext, Not_Nonnegative);
      elsif not Positive_Input (Radius) then
         Fault := Bad (Ricemath_Mie.Radius, Not_Positive);
      elsif not Positive_Input (Density) then
         Fault := Bad (Ricemath_Mie.Density, Not_Positive);
      else
         Finish
           (Real (3.0) * Q_Ext / (Real (4.0) * Density * Radius),
            Value,
            Fault);
      end if;
   exception
      when Constraint_Error =>
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
   end Mass_Extinction_Coefficient;

   procedure Radius_From_Size_Parameter
     (X, Wavelength, N_Medium : Real; Value : out Real; Fault : out Error) is
   begin
      Value := 0.0;
      if not Positive_Input (X) then
         Fault := Bad (Ricemath_Mie.X, Not_Positive);
      elsif not Positive_Input (Wavelength) then
         Fault := Bad (Ricemath_Mie.Wavelength, Not_Positive);
      elsif not Positive_Input (N_Medium) then
         Fault := Bad (Ricemath_Mie.N_Medium, Not_Positive);
      else
         Finish (X * Wavelength / (F.Two * F.Pi * N_Medium), Value, Fault);
      end if;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Radius_From_Size_Parameter;

   procedure Relative_Index
     (M_Particle : Complex;
      N_Medium   : Real;
      Value      : out Complex;
      Fault      : out Error) is
   begin
      Value := (0.0, 0.0);
      if not (Is_Finite (M_Particle)
              and then M_Particle.Re >= 0.0
              and then M_Particle.Im >= 0.0
              and then Modulus (M_Particle) > 0.0
              and then Modulus (M_Particle) <= Real (1_000.0))
      then
         Fault := Bad (Ricemath_Mie.M, Bad_Index);
      elsif not Positive_Input (N_Medium) then
         Fault := Bad (Ricemath_Mie.N_Medium, Not_Positive);
      else
         declare
            Re : constant Real := M_Particle.Re / N_Medium;
            Im : constant Real := M_Particle.Im / N_Medium;
         begin
            if F.Is_Finite (Re) and then F.Is_Finite (Im) then
               Value := (Re, Im);
               Fault := (Kind => Ok);
            else
               Fault := (No_Value, Not_Finite_Result);
            end if;
         end;
      end if;
   exception
      when Constraint_Error =>
         Value := (0.0, 0.0);
         Fault := (No_Value, Not_Finite_Result);
   end Relative_Index;

   procedure Two_Input
     (Is_Cross  : Boolean;
      A, Radius : U.Measured;
      Corr      : U.Correlation;
      Result    : out U.Output;
      Fault     : out Error)
   is
      Sd    : constant U.Std_Devs := [A.Std_Dev, Radius.Std_Dev, 0.0];
      Value : Real;
   begin
      Result := (others => <>);
      Fault := (Kind => Ok);
      U.Check_Std_Devs (Sd);
      U.Check_Correlation (Corr);
      if Is_Cross then
         Cross_Section (A.Value, Radius.Value, Value, Fault);
      else
         Efficiency_From_Cross_Section (A.Value, Radius.Value, Value, Fault);
      end if;
      if Fault.Kind /= Ok then
         return;
      end if;
      declare
         Wa   : constant Long_Float := Long_Float (A.Value);
         Wr   : constant Long_Float := Long_Float (Radius.Value);
         Pi   : constant Long_Float := Wide.Pi;
         Grad : constant U.Wide_Gradient :=
           (if Is_Cross
            then [Pi * Wr * Wr, 2.0 * Wa * Pi * Wr, 0.0]
            else [1.0 / (Pi * Wr * Wr), -2.0 * Wa / (Pi * Wr * Wr * Wr), 0.0]);
         Note : U.Note;
      begin
         --  Rust: Cross_Section and Efficiency_From_Cross_Section use the
         --  closed lower limit 0 for the first input and the open one for
         --  the radius.
         if U.Near (Wa, Long_Float (Sd (1)), 0.0, Long_Float'Last, False) then
            Note :=
              (U.Near_Limit, (if Is_Cross then U.Input_Q else U.Input_C));
         elsif U.Near (Wr, Long_Float (Sd (2)), 0.0, Long_Float'Last, True)
         then
            Note := (U.Near_Limit, U.Input_Radius);
         end if;
         U.Evaluate (Value, Grad, Note, Sd, Corr, Result);
      end;
   end Two_Input;

   procedure Wavelength_From_Size_Parameter
     (X, Radius, N_Medium : Real; Value : out Real; Fault : out Error) is
   begin
      Value := 0.0;
      if not Positive_Input (X) then
         Fault := Bad (Ricemath_Mie.X, Not_Positive);
      elsif not Positive_Input (Radius) then
         Fault := Bad (Ricemath_Mie.Radius, Not_Positive);
      elsif not Positive_Input (N_Medium) then
         Fault := Bad (Ricemath_Mie.N_Medium, Not_Positive);
      else
         Finish (F.Two * F.Pi * Radius * N_Medium / X, Value, Fault);
      end if;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Wavelength_From_Size_Parameter;
end Ricemath_Mie.Physical;
