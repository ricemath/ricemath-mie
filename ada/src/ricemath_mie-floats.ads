with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;
with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Mie.Floats with SPARK_Mode => Off is
   --  SPARK is off: these helpers use floating-point arithmetic and IEEE values.
   Zero            : constant Real := 0.0;
   One             : constant Real := 1.0;
   Two             : constant Real := 2.0;
   Half            : constant Real := 0.5;
   C_Pi            : constant Long_Float := 3.14159265358979323846;
   Pi              : constant Real := Real (C_Pi);
   Epsilon         : constant Real := 2.0**(1 - Real'Machine_Mantissa);
   Min_Positive    : constant Real := 2.0**(Real'Machine_Emin - 1);
   Mantissa_Digits : constant Positive := Real'Machine_Mantissa;

   function From_F64 (Value : Long_Float) return Real;
   function To_F64 (Value : Real) return Long_Float;
   function Absolute (Value : Real) return Real;
   --  Equal or unordered inputs return the second argument, as in Rust.
   function Min (Left, Right : Real) return Real;
   function Max (Left, Right : Real) return Real;
   function Sqrt (Value : Real) return Real;
   function Cbrt (Value : Real) return Real;
   function Sin (Value : Real) return Real;
   function Cos (Value : Real) return Real;
   function Hypot (Left, Right : Real) return Real;
   function Is_NaN (Value : Real) return Boolean;
   function Is_Finite (Value : Real) return Boolean;
   function NaN return Real;

private
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
end Ricemath_Mie.Floats;
