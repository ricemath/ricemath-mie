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

   procedure Two_Input
     (Is_Cross  : Boolean;
      A, Radius : U.Measured;
      Corr      : U.Correlation;
      Result    : out U.Output;
      Fault     : out Error);

   type Three_Kind is (Size, Radius_From, Wavelength_From, Mass_Extinction);

   procedure Three_Input
     (Kind    : Three_Kind;
      A, B, C : U.Measured;
      Corr    : U.Correlation;
      Result  : out U.Output;
      Fault   : out Error);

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

   --  Shared body of the four 3-input forms. Names: the inputs in plain order.

   procedure Mass_Extinction_Coefficient
     (Q_Ext, Radius, Density : U.Measured;
      Result                 : out U.Output;
      Fault                  : out Error) is
   begin
      Three_Input
        (Mass_Extinction, Q_Ext, Radius, Density, U.Identity, Result, Fault);
   end Mass_Extinction_Coefficient;

   procedure Mass_Extinction_Coefficient
     (Q_Ext, Radius, Density : U.Measured;
      Corr                   : U.Correlation;
      Result                 : out U.Output;
      Fault                  : out Error) is
   begin
      Three_Input
        (Mass_Extinction, Q_Ext, Radius, Density, Corr, Result, Fault);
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

   procedure Radius_From_Size_Parameter
     (X, Wavelength, N_Medium : U.Measured;
      Result                  : out U.Output;
      Fault                   : out Error) is
   begin
      Three_Input
        (Radius_From, X, Wavelength, N_Medium, U.Identity, Result, Fault);
   end Radius_From_Size_Parameter;

   procedure Radius_From_Size_Parameter
     (X, Wavelength, N_Medium : U.Measured;
      Corr                    : U.Correlation;
      Result                  : out U.Output;
      Fault                   : out Error) is
   begin
      Three_Input (Radius_From, X, Wavelength, N_Medium, Corr, Result, Fault);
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

   procedure Relative_Index
     (M_Particle : U.Measured_Complex;
      N_Medium   : U.Measured;
      Re, Im     : out U.Output;
      Fault      : out Error) is
   begin
      Relative_Index (M_Particle, N_Medium, U.Identity, Re, Im, Fault);
   end Relative_Index;

   procedure Relative_Index
     (M_Particle : U.Measured_Complex;
      N_Medium   : U.Measured;
      Corr       : U.Correlation;
      Re, Im     : out U.Output;
      Fault      : out Error)
   is
      Sd    : constant U.Std_Devs :=
        [M_Particle.Re.Std_Dev, M_Particle.Im.Std_Dev, N_Medium.Std_Dev];
      Value : Complex;
   begin
      Re := (others => <>);
      Im := (others => <>);
      Fault := (Kind => Ok);
      U.Check_Std_Devs (Sd);
      U.Check_Correlation (Corr);
      Relative_Index
        ((M_Particle.Re.Value, M_Particle.Im.Value),
         N_Medium.Value,
         Value,
         Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      declare
         Wr   : constant Long_Float := Long_Float (M_Particle.Re.Value);
         Wi   : constant Long_Float := Long_Float (M_Particle.Im.Value);
         Wn   : constant Long_Float := Long_Float (N_Medium.Value);
         Ur   : constant Long_Float := Long_Float (Sd (1));
         Ui   : constant Long_Float := Long_Float (Sd (2));
         Un   : constant Long_Float := Long_Float (Sd (3));
         Note : U.Note;
      begin
         --  Rust order: m_re, m_im, modulus (<= 1000), n_medium.
         if U.Near (Wr, Ur, 0.0, Long_Float'Last, False) then
            Note := (U.Near_Limit, U.Input_M_Re);
         elsif U.Near (Wi, Ui, 0.0, Long_Float'Last, False) then
            Note := (U.Near_Limit, U.Input_M_Im);
         elsif U.Near
                 (Wide.Hypot (Wr, Wi),
                  Wide.Hypot (Ur, Ui),
                  -Long_Float'Last,
                  1_000.0,
                  False)
         then
            Note := (U.Near_Limit, U.Input_M);
         elsif U.Near (Wn, Un, 0.0, Long_Float'Last, True) then
            Note := (U.Near_Limit, U.Input_N_Medium);
         end if;
         U.Evaluate
           (Value.Re, [1.0 / Wn, 0.0, -Wr / (Wn * Wn)], Note, Sd, Corr, Re);
         U.Evaluate
           (Value.Im, [0.0, 1.0 / Wn, -Wi / (Wn * Wn)], Note, Sd, Corr, Im);
      end;
   end Relative_Index;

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

   procedure Size_Parameter
     (Radius, Wavelength, N_Medium : U.Measured;
      Result                       : out U.Output;
      Fault                        : out Error) is
   begin
      Three_Input
        (Size, Radius, Wavelength, N_Medium, U.Identity, Result, Fault);
   end Size_Parameter;

   procedure Size_Parameter
     (Radius, Wavelength, N_Medium : U.Measured;
      Corr                         : U.Correlation;
      Result                       : out U.Output;
      Fault                        : out Error) is
   begin
      Three_Input (Size, Radius, Wavelength, N_Medium, Corr, Result, Fault);
   end Size_Parameter;

   procedure Three_Input
     (Kind    : Three_Kind;
      A, B, C : U.Measured;
      Corr    : U.Correlation;
      Result  : out U.Output;
      Fault   : out Error)
   is
      Sd    : constant U.Std_Devs := [A.Std_Dev, B.Std_Dev, C.Std_Dev];
      Value : Real;
   begin
      Result := (others => <>);
      Fault := (Kind => Ok);
      U.Check_Std_Devs (Sd);
      U.Check_Correlation (Corr);
      case Kind is
         when Size            =>
            Size_Parameter (A.Value, B.Value, C.Value, Value, Fault);

         when Radius_From     =>
            Radius_From_Size_Parameter
              (A.Value, B.Value, C.Value, Value, Fault);

         when Wavelength_From =>
            Wavelength_From_Size_Parameter
              (A.Value, B.Value, C.Value, Value, Fault);

         when Mass_Extinction =>
            Mass_Extinction_Coefficient
              (A.Value, B.Value, C.Value, Value, Fault);
      end case;
      if Fault.Kind /= Ok then
         return;
      end if;
      declare
         Wa    : constant Long_Float := Long_Float (A.Value);
         Wb    : constant Long_Float := Long_Float (B.Value);
         Wc    : constant Long_Float := Long_Float (C.Value);
         Pi    : constant Long_Float := Wide.Pi;
         Xf    : constant Long_Float := 2.0 * Pi * Wa * Wc / Wb;
         Grad  : constant U.Wide_Gradient :=
           (case Kind is
              when Size            => [Xf / Wa, -Xf / Wb, Xf / Wc],
              when Radius_From     =>
                [Wb / (2.0 * Pi * Wc),
                 Wa / (2.0 * Pi * Wc),
                 -(Wa * Wb) / (2.0 * Pi * Wc * Wc)],
              when Wavelength_From =>
                [-(2.0 * Pi * Wb * Wc) / (Wa * Wa),
                 2.0 * Pi * Wc / Wa,
                 2.0 * Pi * Wb / Wa],
              when Mass_Extinction =>
                [3.0 / (4.0 * Wc * Wb),
                 -3.0 * Wa / (4.0 * Wc * Wb * Wb),
                 -3.0 * Wa / (4.0 * Wc * Wc * Wb)]);
         Names : constant array (Three_Kind, 1 .. 3) of U.Input_Name :=
           [Size            =>
              [U.Input_Radius, U.Input_Wavelength, U.Input_N_Medium],
            Radius_From     =>
              [U.Input_X, U.Input_Wavelength, U.Input_N_Medium],
            Wavelength_From => [U.Input_X, U.Input_Radius, U.Input_N_Medium],
            Mass_Extinction =>
              [U.Input_Q_Ext, U.Input_Radius, U.Input_Density]];
         Vals  : constant U.Wide_Gradient := [Wa, Wb, Wc];
         Note  : U.Note;
      begin
         --  Rust near_lower: first input within 2 std_dev of 0; only q_ext of
         --  Mass_Extinction_Coefficient has a closed limit.
         for I in 1 .. 3 loop
            if U.Near
                 (Vals (I),
                  Long_Float (Sd (I)),
                  0.0,
                  Long_Float'Last,
                  not (Kind = Mass_Extinction and then I = 1))
            then
               Note := (U.Near_Limit, Names (Kind, I));
               exit;
            end if;
         end loop;
         U.Evaluate (Value, Grad, Note, Sd, Corr, Result);
      end;
   end Three_Input;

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

   procedure Wavelength_From_Size_Parameter
     (X, Radius, N_Medium : U.Measured;
      Result              : out U.Output;
      Fault               : out Error) is
   begin
      Three_Input
        (Wavelength_From, X, Radius, N_Medium, U.Identity, Result, Fault);
   end Wavelength_From_Size_Parameter;

   procedure Wavelength_From_Size_Parameter
     (X, Radius, N_Medium : U.Measured;
      Corr                : U.Correlation;
      Result              : out U.Output;
      Fault               : out Error) is
   begin
      Three_Input (Wavelength_From, X, Radius, N_Medium, Corr, Result, Fault);
   end Wavelength_From_Size_Parameter;
end Ricemath_Mie.Physical;
