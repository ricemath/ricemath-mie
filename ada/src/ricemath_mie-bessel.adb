package body Ricemath_Mie.Bessel is

   function "/" (Left, Right : Complex) return Complex is
      Ratio, Denom : Real;
   begin
      if abs Right.Re >= abs Right.Im then
         Ratio := Right.Im / Right.Re;
         Denom := Right.Re + Right.Im * Ratio;
         return
           ((Left.Re + Left.Im * Ratio) / Denom,
            (Left.Im - Left.Re * Ratio) / Denom);
      else
         Ratio := Right.Re / Right.Im;
         Denom := Right.Re * Ratio + Right.Im;
         return
           ((Left.Re * Ratio + Left.Im) / Denom,
            (Left.Im * Ratio - Left.Re) / Denom);
      end if;
   end "/";

   procedure Log_Derivative (Z : Complex; Output : out Complex_Array) is
      D  : Complex := (0.0, 0.0);
      NX : Complex;
   begin
      for N in reverse
        1 .. Start_Index (Output'Length, Long_Float (Modulus (Z)))
      loop
         if N <= Output'Length then
            Output (Output'First + N - 1) := D;
         end if;
         NX := Complex'(Real (N), 0.0) / Z;
         D := NX - Complex'(1.0, 0.0) / (D + NX);
      end loop;
   end Log_Derivative;
   procedure Log_Derivative_Real
     (X : Real; Low : Natural; Output : in out Complex_Array)
   is
      D  : Real := 0.0;
      NX : Real;
   begin
      for N in reverse Low + 1 .. Start_Index (Output'Length, Long_Float (X))
      loop
         if N <= Output'Length then
            Output (Output'First + N - 1).Re := D;
         end if;
         NX := Real (N) / X;
         D := NX - 1.0 / (D + NX);
      end loop;
   end Log_Derivative_Real;

end Ricemath_Mie.Bessel;
