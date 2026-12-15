package body Ricemath_Mie.Rayleigh is
   use Kernel;
   package F renames Kernel.F;
   C_Eight_Thirds : constant Long_Float := 8.0 / 3.0;
   C_Num          : constant array (1 .. 5) of Long_Float :=
     [2.0, 4.0, 27.0, 38.0, 15.0];

   function Valid_Index (M : Complex) return Boolean
   is (Is_Finite (M)
       and then M.Re >= 0.0
       and then M.Im >= 0.0
       and then Modulus (M) > 0.0
       and then Modulus (M) <= Real (1_000.0));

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
         K := (M2.Re - 1.0, M2.Im) / (M2.Re + Real (C_Num (1)), M2.Im);
      end if;
   end Polar;

   procedure Finish (V : Real; Value : out Real; Fault : out Error) is
   begin
      Value := V;
      Fault :=
        (if F.Is_Finite (V)
         then (Kind => Ok)
         else (No_Value, Not_Finite_Result));
   end Finish;

   generic
      Kind : Natural;
   procedure Formula
     (X : Real; M : Complex; Value : out Real; Fault : out Error);

   procedure Formula
     (X : Real; M : Complex; Value : out Real; Fault : out Error)
   is
      K, M2, M4, Num, Den, Corr : Complex;
      Sca, Ab, X2               : Real;
   begin
      Value := 0.0;
      Polar (X, M, K, M2, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      Sca := Real (C_Eight_Thirds) * (X * X) * (X * X) * Norm_Sqr (K);
      Ab := Real (C_Num (2)) * X * K.Im;
      X2 := X * X;
      case Kind is
         when 1 =>
            Finish (Sca, Value, Fault);
         when 2 =>
            Finish (Ab, Value, Fault);
         when 3 =>
            Finish (Sca + Ab, Value, Fault);
         when 4 =>
            Finish (Real (C_Num (2)) * 2.0 * X2 * X2 * Norm_Sqr (K), Value, Fault);
         when others =>
            M4 := M2 * M2;
            Num := K * (M4 + Scale (M2, Real (C_Num (3))) + (Real (C_Num (4)), 0.0) + (0.0, 0.0));
            Den := (Real (C_Num (1)) * M2.Re + 3.0, Real (C_Num (1)) * M2.Im);
            Corr := (1.0, 0.0) + Scale (Num / Den, X2 / Real (C_Num (5)));
            Finish
              ((K * Corr).Im * (Real (C_Num (2)) * 2.0 * X)
               + (K * K).Re * (Real (C_Eight_Thirds) * X2 * X2),
               Value,
               Fault);
      end case;
   exception
      when Constraint_Error =>
         Fault := (No_Value, Not_Finite_Result);
   end Formula;
end Ricemath_Mie.Rayleigh;
