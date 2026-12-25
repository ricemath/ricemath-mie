package body Ricemath_Mie.Physical is
   use Kernel;
   package F renames Kernel.F;

   function Bad (Name : Argument_Name; Why : Reason_Kind) return Error
   is (Invalid_Input, Name, Why);

   function Positive_Input (V : Real) return Boolean
   is (F.Is_Finite (V) and then V > 0.0);

   procedure Finish (V : Real; Value : out Real; Fault : out Error);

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
           (Real (3.0) * Q_Ext / (Real (4.0) * Density * Radius), Value, Fault);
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

   procedure Size_Parameter
     (Radius, Wavelength, N_Medium : Real;
      Value                        : out Real;
      Fault                        : out Error) is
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
