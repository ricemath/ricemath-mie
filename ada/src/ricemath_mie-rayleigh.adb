package body Ricemath_Mie.Rayleigh is
   use Kernel;
   package F renames Kernel.F;
   C_Eight_Thirds : constant Long_Float := 8.0 / 3.0;

   function Valid_Index (M : Complex) return Boolean
   is (Is_Finite (M)
       and then M.Re >= 0.0
       and then M.Im >= 0.0
       and then Modulus (M) > 0.0
       and then Modulus (M) <= Real (1_000.0));

   procedure Finish (V : Real; Value : out Real; Fault : out Error);
   procedure Polar
     (X : Real; M : Complex; K, M2 : out Complex; Fault : out Error);

   procedure Finish (V : Real; Value : out Real; Fault : out Error) is
   begin
      Value := V;
      Fault :=
        (if F.Is_Finite (V)
         then (Kind => Ok)
         else (No_Value, Not_Finite_Result));
   end Finish;

   type Formula_Kind is (Sca, Ab, Ext, Back, Second);

   generic
      Kind : Formula_Kind;
   procedure Formula
     (X : Real; M : Complex; Value : out Real; Fault : out Error);

   procedure Formula
     (X : Real; M : Complex; Value : out Real; Fault : out Error)
   is
      K, M2, M4, Num, Den, Corr, Lead, Sq : Complex;
      Scat, Absorb, X2                    : Real;
   begin
      Value := 0.0;
      Polar (X, M, K, M2, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      X2 := X * X;
      Scat := Real (C_Eight_Thirds) * (X * X) * (X * X) * Norm_Sqr (K);
      Absorb := 4.0 * X * K.Im;
      case Kind is
         when Sca    =>
            Finish (Scat, Value, Fault);

         when Ab     =>
            Finish (Absorb, Value, Fault);

         when Ext    =>
            Finish (Scat + Absorb, Value, Fault);

         when Back   =>
            Finish (4.0 * X2 * X2 * Norm_Sqr (K), Value, Fault);

         when Second =>
            M4 := M2 * M2;
            Num := K * (M4 + Scale (M2, 27.0) + (38.0, 0.0));
            Den := (2.0 * M2.Re + 3.0, 2.0 * M2.Im);
            Corr := (1.0, 0.0) + Scale (Num / Den, X2 / 15.0);
            Lead := K * Corr;
            Sq := K * K;
            Finish
              (Lead.Im
               * (4.0 * X)
               + Sq.Re * (Real (C_Eight_Thirds) * (X * X) * (X * X)),
               Value,
               Fault);
      end case;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Formula;

   --  The shared checks, then K. Value is set only on Ok.
   procedure Polar
     (X : Real; M : Complex; K, M2 : out Complex; Fault : out Error) is
   begin
      K := (0.0, 0.0);
      M2 := (0.0, 0.0);
      if not (F.Is_Finite (X) and then X > 0.0) then
         Fault := (Invalid_Input, Ricemath_Mie.X, Not_Positive);
      elsif not Valid_Index (M) then
         Fault := (Invalid_Input, Ricemath_Mie.M, Bad_Index);
      else
         Fault := (Kind => Ok);
         M2 := M * M;
         K := (M2.Re - 1.0, M2.Im) / (M2.Re + 2.0, M2.Im);
      end if;
   end Polar;

   procedure Q_Sca_Impl is new Formula (Sca);
   procedure Q_Abs_Impl is new Formula (Ab);
   procedure Q_Ext_Impl is new Formula (Ext);
   procedure Q_Back_Impl is new Formula (Back);
   procedure Q_Second_Impl is new Formula (Second);

   procedure Q_Sca (X : Real; M : Complex; Value : out Real; Fault : out Error)
   renames Q_Sca_Impl;
   procedure Q_Abs (X : Real; M : Complex; Value : out Real; Fault : out Error)
   renames Q_Abs_Impl;
   procedure Q_Ext (X : Real; M : Complex; Value : out Real; Fault : out Error)
   renames Q_Ext_Impl;
   procedure Q_Back
     (X : Real; M : Complex; Value : out Real; Fault : out Error)
   renames Q_Back_Impl;
   procedure Q_Ext_Second_Order
     (X : Real; M : Complex; Value : out Real; Fault : out Error)
   renames Q_Second_Impl;

   package Wide is new Ricemath_Mie.Bessel (Long_Float);

   --  d/d(x, m_re, m_im) of the output of the given kind, in Long_Float.
   function Wide_Gradient_Of
     (Kind : Formula_Kind; X, A, B : Long_Float) return U.Wide_Gradient;

   generic
      Kind : Formula_Kind;
   procedure Wide_Call
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error);

   procedure Wide_Call
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error)
   is
      Sd    : constant U.Std_Devs := [X.Std_Dev, M.Re.Std_Dev, M.Im.Std_Dev];
      Wsd   : U.Wide_Gradient;
      Wval  : U.Wide_Gradient;
      Spec  : U.Spec;
      Value : Real;
   begin
      Result := (others => <>);
      Fault := (Kind => Ok);
      U.Check_Std_Devs (Sd);
      U.Check_Correlation (Corr);
      case Kind is
         when Sca    =>
            Q_Sca_Impl (X.Value, (M.Re.Value, M.Im.Value), Value, Fault);

         when Ab     =>
            Q_Abs_Impl (X.Value, (M.Re.Value, M.Im.Value), Value, Fault);

         when Ext    =>
            Q_Ext_Impl (X.Value, (M.Re.Value, M.Im.Value), Value, Fault);

         when Back   =>
            Q_Back_Impl (X.Value, (M.Re.Value, M.Im.Value), Value, Fault);

         when Second =>
            Q_Second_Impl (X.Value, (M.Re.Value, M.Im.Value), Value, Fault);
      end case;
      if Fault.Kind /= Ok then
         return;
      end if;
      Wval :=
        [Long_Float (X.Value),
         Long_Float (M.Re.Value),
         Long_Float (M.Im.Value)];
      Wsd := [Long_Float (Sd (1)), Long_Float (Sd (2)), Long_Float (Sd (3))];
      Spec.Value := Value;
      Spec.Grad := Wide_Gradient_Of (Kind, Wval (1), Wval (2), Wval (3));
      Spec.Warning := U.Near_Limit_Note (Wval, Wsd, With_Modulus => True);
      declare
         Out_List : constant U.Output_Array := U.Propagate ([Spec], Sd, Corr);
      begin
         Result := Out_List (Out_List'First);
      end;
   end Wide_Call;

   function Wide_Gradient_Of
     (Kind : Formula_Kind; X, A, B : Long_Float) return U.Wide_Gradient
   is
      use Wide;
      subtype WC is Wide.Complex;
      M   : constant WC := (A, B);
      Wv  : constant WC := M * M;
      Den : constant WC := (Wv.Re + 2.0, Wv.Im);
      K   : constant WC := (Wv.Re - 1.0, Wv.Im) / Den;
      Dk  : constant WC := (3.0, 0.0) / (Den * Den);
      Wa  : constant WC := Scale (M, 2.0);
      Wb  : constant WC := (-Wa.Im, Wa.Re);
      Ka  : constant WC := Dk * Wa;
      Kb  : constant WC := Dk * Wb;
      K2  : constant Long_Float := Norm_Sqr (K);
      X2  : constant Long_Float := X * X;
      X3  : constant Long_Float := X2 * X;
      X4  : constant Long_Float := X2 * X2;
      C83 : constant Long_Float := 8.0 / 3.0;

      function Dk2 (D : WC) return Long_Float
      is (2.0 * (K.Re * D.Re + K.Im * D.Im));

      function Second return U.Wide_Gradient;

      function Second return U.Wide_Gradient is
         P : constant WC := Wv * Wv + Scale (Wv, 27.0) + (38.0, 0.0);
         D : constant WC := (2.0 * Wv.Re + 3.0, 2.0 * Wv.Im);
         N : constant WC := K * P;
         Q : constant WC := N / D;

         function Dq (Dkk, Dw : WC) return WC;

         function Dq (Dkk, Dw : WC) return WC is
            Dp : constant WC := (Scale (Wv, 2.0) + (27.0, 0.0)) * Dw;
            Dn : constant WC := Dkk * P + K * Dp;
         begin
            return (Dn * D - N * Scale (Dw, 2.0)) / (D * D);
         end Dq;

         C   : constant WC := (1.0, 0.0) + Scale (Q, X2 / 15.0);
         Dcx : constant WC := Scale (Q, 2.0 * X / 15.0);
         Dca : constant WC := Scale (Dq (Ka, Wa), X2 / 15.0);
         Dcb : constant WC := Scale (Dq (Kb, Wb), X2 / 15.0);
         Kc  : constant WC := K * C;
         Kk  : constant WC := K * K;
         Kcx : constant WC := K * Dcx;
         Kka : constant WC := K * Ka;
         Kkb : constant WC := K * Kb;
         Ga  : constant WC := Ka * C + K * Dca;
         Gb  : constant WC := Kb * C + K * Dcb;
      begin
         return
           [4.0 * Kc.Im + 4.0 * X * Kcx.Im + 4.0 * C83 * X3 * Kk.Re,
            4.0 * X * Ga.Im + C83 * X4 * (2.0 * Kka.Re),
            4.0 * X * Gb.Im + C83 * X4 * (2.0 * Kkb.Re)];
      end Second;
   begin
      case Kind is
         when Sca    =>
            return
              [4.0 * C83 * X3 * K2, C83 * X4 * Dk2 (Ka), C83 * X4 * Dk2 (Kb)];

         when Ab     =>
            return [4.0 * K.Im, 4.0 * X * Ka.Im, 4.0 * X * Kb.Im];

         when Ext    =>
            return
              [4.0 * C83 * X3 * K2 + 4.0 * K.Im,
               C83 * X4 * Dk2 (Ka) + 4.0 * X * Ka.Im,
               C83 * X4 * Dk2 (Kb) + 4.0 * X * Kb.Im];

         when Back   =>
            return [16.0 * X3 * K2, 4.0 * X4 * Dk2 (Ka), 4.0 * X4 * Dk2 (Kb)];

         when Second =>
            return Second;
      end case;
   end Wide_Gradient_Of;

   generic
      Kind : Formula_Kind;
   procedure Wide_Plain
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error);

   procedure Wide_Plain
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error)
   is
      procedure Call is new Wide_Call (Kind);
   begin
      Call (X, M, U.Identity, Result, Fault);
   end Wide_Plain;

   procedure Q_Sca_Indep is new Wide_Plain (Sca);
   procedure Q_Sca_Corr is new Wide_Call (Sca);

   procedure Q_Sca
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error)
   renames Q_Sca_Indep;

   procedure Q_Sca
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error)
   renames Q_Sca_Corr;

   procedure Q_Abs_Indep is new Wide_Plain (Ab);
   procedure Q_Abs_Corr is new Wide_Call (Ab);

   procedure Q_Abs
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error)
   renames Q_Abs_Indep;

   procedure Q_Abs
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error)
   renames Q_Abs_Corr;

   procedure Q_Ext_Indep is new Wide_Plain (Ext);
   procedure Q_Ext_Corr is new Wide_Call (Ext);

   procedure Q_Ext
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error)
   renames Q_Ext_Indep;

   procedure Q_Ext
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error)
   renames Q_Ext_Corr;

   procedure Q_Back_Indep is new Wide_Plain (Back);
   procedure Q_Back_Corr is new Wide_Call (Back);

   procedure Q_Back
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error)
   renames Q_Back_Indep;

   procedure Q_Back
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error)
   renames Q_Back_Corr;

   procedure Q_Ext_Second_Order_Indep is new Wide_Plain (Second);
   procedure Q_Ext_Second_Order_Corr is new Wide_Call (Second);

   procedure Q_Ext_Second_Order
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error)
   renames Q_Ext_Second_Order_Indep;

   procedure Q_Ext_Second_Order
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error)
   renames Q_Ext_Second_Order_Corr;
end Ricemath_Mie.Rayleigh;
