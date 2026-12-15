with Ricemath_Mie.Floats;

generic
   type Real is digits <>;
package Ricemath_Mie.Bessel with SPARK_Mode => Off is
   --  SPARK is off: the recurrences use floating-point arithmetic.
   package F is new Ricemath_Mie.Floats (Real);
   package Values is new Ricemath_Mie.Constants (Real);
   subtype Complex is Values.Complex;
   type Complex_Array is array (Positive range <>) of Complex;
   function "+" (Left, Right : Complex) return Complex
   is ((Left.Re + Right.Re, Left.Im + Right.Im));
   function "-" (Left, Right : Complex) return Complex
   is ((Left.Re - Right.Re, Left.Im - Right.Im));
   function "*" (Left, Right : Complex) return Complex
   is ((Left.Re * Right.Re - Left.Im * Right.Im,
        Left.Re * Right.Im + Left.Im * Right.Re));
   function "/" (Left, Right : Complex) return Complex;
   function Scale (Value : Complex; Factor : Real) return Complex
   is ((Value.Re * Factor, Value.Im * Factor));
   function Norm_Sqr (Value : Complex) return Real
   is (Value.Re * Value.Re + Value.Im * Value.Im);
   function Modulus (Value : Complex) return Real
   is (F.Hypot (Value.Re, Value.Im));
   function Is_Finite (Value : Complex) return Boolean
   is (F.Is_Finite (Value.Re) and then F.Is_Finite (Value.Im));
   --  D_(n-1) = n/z - 1/(D_n+n/z); z and D are dimensionless.
   --  Internal helpers require valid z and caller-owned buffers; no input errors.
   procedure Log_Derivative (Z : Complex; Output : out Complex_Array);
   procedure Log_Derivative_Real
     (X : Real; Low : Natural; Output : in out Complex_Array);
private
   package Wide is new Ricemath_Mie.Floats (Long_Float);
   function Start_Index (Count : Natural; Size : Long_Float) return Natural
   is (Natural'Max (Count, Natural (Long_Float'Ceiling (Size)))
       + Natural (Long_Float'Ceiling (8.0 * Wide.Cbrt (Size)))
       + 16);
end Ricemath_Mie.Bessel;
