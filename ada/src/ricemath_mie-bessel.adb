package body Ricemath_Mie.Bessel is
   package Wide is new Ricemath_Mie.Floats (Long_Float);
   function Start_Index (Count : Natural; Size : Long_Float) return Natural;
   function "*" (Left, Right : Complex) return Complex
   is ((Left.Re * Right.Re - Left.Im * Right.Im,
        Left.Re * Right.Im + Left.Im * Right.Re));
   function "+" (Left, Right : Complex) return Complex
   is ((Left.Re + Right.Re, Left.Im + Right.Im));
   function "-" (Left, Right : Complex) return Complex
   is ((Left.Re - Right.Re, Left.Im - Right.Im));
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
   function Is_Finite (Value : Complex) return Boolean
   is (F.Is_Finite (Value.Re) and then F.Is_Finite (Value.Im));
   procedure Log_Derivative (Z : Complex; Output : out Complex_Array) is
      D        : Complex := (0.0, 0.0);
      NX       : Complex;
      NT, V, S : Real;
      On_Real  : Boolean :=
        Z.Im = 0.0
        and then Real'Copy_Sign (1.0, Z.Im) > 0.0
        and then Z.Re > 0.0
        and then F.Is_Finite (Z.Re);
      On_Imag  : Boolean :=
        Z.Re = 0.0
        and then Real'Copy_Sign (1.0, Z.Re) > 0.0
        and then Z.Im > 0.0
        and then F.Is_Finite (Z.Im);
   begin
      for N in reverse
        1 .. Start_Index (Output'Length, Long_Float (Modulus (Z)))
      loop
         if N <= Output'Length then
            Output (Output'First + N - 1) := D;
         end if;
         NT := Real (N);
         if On_Real then
            V := NT / Z.Re;
            S := D.Re + V;
            if S /= 0.0 then
               D := (V - 1.0 / S, 0.0);
            else
               On_Real := False;
            end if;
         elsif On_Imag then
            V := -NT / Z.Im;
            S := D.Im + V;
            if S /= 0.0 then
               D := (0.0, V - (-1.0) / S);
            else
               On_Imag := False;
            end if;
         end if;
         if not On_Real and then not On_Imag then
            NX := Complex'(NT, 0.0) / Z;
            D := NX - Complex'(1.0, 0.0) / (D + NX);
         end if;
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
   function Modulus (Value : Complex) return Real
   is (F.Hypot (Value.Re, Value.Im));
   function Norm_Sqr (Value : Complex) return Real
   is (Value.Re * Value.Re + Value.Im * Value.Im);
   function Scale (Value : Complex; Factor : Real) return Complex
   is ((Value.Re * Factor, Value.Im * Factor));
   function Start_Index (Count : Natural; Size : Long_Float) return Natural
   is (Natural'Max (Count, Natural (Long_Float'Ceiling (Size)))
       + Natural (Long_Float'Ceiling (8.0 * Wide.Cbrt (Size)))
       + 16);
end Ricemath_Mie.Bessel;
