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
end Ricemath_Mie.Rayleigh;
