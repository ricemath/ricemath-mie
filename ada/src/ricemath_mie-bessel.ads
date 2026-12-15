with Ricemath_Mie.Floats;

generic
   type Real is digits <>;
package Ricemath_Mie.Bessel with SPARK_Mode => Off is
   --  SPARK is off: the recurrences use floating-point arithmetic.
   package Values is new Ricemath_Mie.Constants (Real);
   subtype Complex is Values.Complex;
   type Complex_Array is array (Positive range <>) of Complex;
   function "+" (Left, Right : Complex) return Complex;
   function "-" (Left, Right : Complex) return Complex;
   function "*" (Left, Right : Complex) return Complex;
   function "/" (Left, Right : Complex) return Complex;
   function Scale (Value : Complex; Factor : Real) return Complex;
   function Norm_Sqr (Value : Complex) return Real;
   function Modulus (Value : Complex) return Real;
   function Is_Finite (Value : Complex) return Boolean;
   --  D_(n-1) = n/z - 1/(D_n+n/z); z and D are dimensionless.
   --  Internal helpers require valid z and caller-owned buffers; no input errors.
   procedure Log_Derivative (Z : Complex; Output : out Complex_Array);
   procedure Log_Derivative_Real
     (X : Real; Low : Natural; Output : in out Complex_Array);
private
   package F is new Ricemath_Mie.Floats (Real);
end Ricemath_Mie.Bessel;
