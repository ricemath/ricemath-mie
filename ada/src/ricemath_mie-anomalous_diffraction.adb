with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Mie.Anomalous_Diffraction is
   package Wide is new Ricemath_Mie.Bessel (Long_Float);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   use Wide;
   subtype WC is Wide.Complex;

   Eps : constant Long_Float := 2.0**(-52);

   function K_Of (W : WC) return WC;
   function K_Prime (W : WC) return WC;
   function Valid_Index (M : Complex) return Boolean;
   procedure Check (X : Real; M : Complex; Fault : out Error);
   procedure Finish (V : Long_Float; Value : out Real; Fault : out Error);
   function Gradient_Of
     (Ext : Boolean; X, Re, Im : Long_Float) return U.Wide_Gradient;
   procedure Call
     (Ext    : Boolean;
      X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error);

   --  K(w) for Re w >= 0, in Long_Float.
   procedure Call
     (Ext    : Boolean;
      X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error)
   is
      Sd    : constant U.Std_Devs := [X.Std_Dev, M.Re.Std_Dev, M.Im.Std_Dev];
      Wsd   : constant U.Wide_Gradient :=
        [Long_Float (Sd (1)), Long_Float (Sd (2)), Long_Float (Sd (3))];
      Wval  : constant U.Wide_Gradient :=
        [Long_Float (X.Value),
         Long_Float (M.Re.Value),
         Long_Float (M.Im.Value)];
      Spec  : U.Spec;
      Value : Real;
   begin
      Result := (others => <>);
      Fault := (Kind => Ok);
      U.Check_Std_Devs (Sd);
      U.Check_Correlation (Corr);
      if Ext then
         Q_Ext (X.Value, (M.Re.Value, M.Im.Value), Value, Fault);
      else
         Q_Abs (X.Value, (M.Re.Value, M.Im.Value), Value, Fault);
      end if;
      if Fault.Kind /= Ok then
         return;
      end if;
      Spec.Value := Value;
      Spec.Grad := Gradient_Of (Ext, Wval (1), Wval (2), Wval (3));
      Spec.Warning := U.Near_Limit_Note (Wval, Wsd, With_Modulus => False);
      declare
         Out_List : constant U.Output_Array := U.Propagate ([Spec], Sd, Corr);
      begin
         Result := Out_List (Out_List'First);
      end;
   end Call;

   procedure Check (X : Real; M : Complex; Fault : out Error) is
   begin
      if not (Kernel.F.Is_Finite (X) and then X > 0.0) then
         Fault := (Invalid_Input, Ricemath_Mie.X, Not_Positive);
      elsif not Valid_Index (M) then
         Fault := (Invalid_Input, Ricemath_Mie.M, Bad_Index);
      else
         Fault := (Kind => Ok);
      end if;
   end Check;

   procedure Finish (V : Long_Float; Value : out Real; Fault : out Error) is
   begin
      Value := 0.0;
      Fault := (No_Value, Not_Finite_Result);
      if V >= Long_Float (Real'First) and then V <= Long_Float (Real'Last)
      then
         Value := Real (V);
         if Kernel.F.Is_Finite (Value) then
            Fault := (Kind => Ok);
         end if;
      end if;
   exception
      when Constraint_Error =>
         Value := 0.0;
         Fault := (No_Value, Not_Finite_Result);
   end Finish;

   function Gradient_Of
     (Ext : Boolean; X, Re, Im : Long_Float) return U.Wide_Gradient is
   begin
      if Ext then
         declare
            W : constant WC := (2.0 * X * Im, -(2.0 * X * (Re - 1.0)));
            K : constant WC := K_Prime (W);
         begin
            return
              [4.0 * (K.Re * W.Re - K.Im * W.Im) / X,
               8.0 * X * K.Im,
               8.0 * X * K.Re];
         end;
      end if;
      declare
         K : constant WC := K_Prime ((4.0 * X * Im, 0.0));
      begin
         return [8.0 * Im * K.Re, 0.0, 8.0 * X * K.Re];
      end;
   end Gradient_Of;

   function K_Of (W : WC) return WC is
   begin
      if Norm_Sqr (W) < 0.25 then
         declare
            Term : WC := Scale (W, 1.0 / 3.0);
            Sum  : WC := Term;
            F    : Long_Float;
         begin
            for J in 1 .. 59 loop
               F :=
                 -(Long_Float (J + 2))
                 / (Long_Float (J + 1) * Long_Float (J + 3));
               Term := Scale (Term * W, F);
               Sum := Sum + Term;
               exit when Norm_Sqr (Term) <= Eps * Eps * Norm_Sqr (Sum);
            end loop;
            return Sum;
         end;
      end if;
      declare
         Mag : constant Long_Float := Math.Exp (-W.Re);
         E   : constant WC :=
           (Mag * Math.Cos (W.Im), -(Mag * Math.Sin (W.Im)));
         One : constant WC := (1.0, 0.0);
         A   : constant WC := E / W;
         B   : constant WC := (E - One) / (W * W);
      begin
         return (0.5 + A.Re + B.Re, A.Im + B.Im);
      end;
   end K_Of;

   --  dK/dw in Long_Float.

   function K_Prime (W : WC) return WC is
   begin
      if Norm_Sqr (W) < 0.25 then
         declare
            Term : WC := (1.0 / 3.0, 0.0);
            Sum  : WC := Term;
            F    : Long_Float;
         begin
            for J in 1 .. 59 loop
               F :=
                 -(Long_Float (J + 2))
                 / (Long_Float (J) * Long_Float (J + 3));
               Term := Scale (Term * W, F);
               Sum := Sum + Term;
               exit when Norm_Sqr (Term) <= 1.0E-34 * Norm_Sqr (Sum);
            end loop;
            return Sum;
         end;
      end if;
      declare
         Mag : constant Long_Float := Math.Exp (-W.Re);
         E   : constant WC :=
           (Mag * Math.Cos (W.Im), -(Mag * Math.Sin (W.Im)));
         One : constant WC := (1.0, 0.0);
         W2  : constant WC := W * W;
         A   : constant WC := E / W;
         B   : constant WC := E / W2;
         C   : constant WC := (E - One) / (W2 * W);
      begin
         return
           (-(A.Re + 2.0 * B.Re + 2.0 * C.Re),
            -(A.Im + 2.0 * B.Im + 2.0 * C.Im));
      end;
   end K_Prime;

   procedure Q_Abs
     (X : Real; M : Complex; Value : out Real; Fault : out Error) is
   begin
      Value := 0.0;
      Check (X, M, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      Finish
        (2.0 * K_Of ((4.0 * Long_Float (X) * Long_Float (M.Im), 0.0)).Re,
         Value,
         Fault);
   end Q_Abs;

   procedure Q_Abs
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error) is
   begin
      Call (False, X, M, U.Identity, Result, Fault);
   end Q_Abs;

   procedure Q_Abs
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error) is
   begin
      Call (False, X, M, Corr, Result, Fault);
   end Q_Abs;

   procedure Q_Ext
     (X : Real; M : Complex; Value : out Real; Fault : out Error)
   is
      Xw : constant Long_Float := Long_Float (X);
   begin
      Value := 0.0;
      Check (X, M, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      declare
         S : constant Long_Float := 2.0 * Xw;
         W : constant WC :=
           (S * Long_Float (M.Im), -(S * (Long_Float (M.Re) - 1.0)));
      begin
         Finish (4.0 * K_Of (W).Re, Value, Fault);
      end;
   end Q_Ext;

   procedure Q_Ext
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error) is
   begin
      Call (True, X, M, U.Identity, Result, Fault);
   end Q_Ext;

   procedure Q_Ext
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error) is
   begin
      Call (True, X, M, Corr, Result, Fault);
   end Q_Ext;

   function Valid_Index (M : Complex) return Boolean
   is (Kernel.Is_Finite (M)
       and then M.Re >= 0.0
       and then M.Im >= 0.0
       and then Kernel.Modulus (M) > 0.0
       and then Kernel.Modulus (M) <= Real (1_000.0));
end Ricemath_Mie.Anomalous_Diffraction;
