package body Ricemath_Mie.Floats is

   function From_F64 (Value : Long_Float) return Real
   is (Real (Value));
   function To_F64 (Value : Real) return Long_Float
   is (Long_Float (Value));
   function Absolute (Value : Real) return Real
   is (abs Value);
   function Min (Left, Right : Real) return Real
   is (if Left < Right then Left else Right);
   function Max (Left, Right : Real) return Real
   is (if Left > Right then Left else Right);
   function Is_NaN (Value : Real) return Boolean
   is (Value /= Value);
   function Is_Finite (Value : Real) return Boolean
   is (Value >= Real'First and then Value <= Real'Last);
   function NaN return Real
   is (Real (From_Bits (16#7FF8_0000_0000_0000#)));

   function Cbrt (Value : Real) return Real is
      C_Third : constant Long_Float := 1.0 / 3.0;
      Power   : Integer;
      Root    : Real;
   begin
      if Value = 0.0 or else not Is_Finite (Value) then
         return Value;
      end if;
      --  Reduce the exponent before the power to retain tiny and large inputs.
      Power := Real'Exponent (Value);
      Root :=
        Math."**"
          (Real'Scaling (Real'Fraction (abs Value), Power rem 3),
           Real (C_Third));
      return Real'Copy_Sign (Real'Scaling (Root, Power / 3), Value);
   end Cbrt;

   function Cos (Value : Real) return Real is
   begin
      if not Is_Finite (Value) then
         return NaN;
      end if;
      return Math.Cos (Value);
   end Cos;

   function Hypot (Left, Right : Real) return Real is
      A             : constant Real := abs Left;
      B             : constant Real := abs Right;
      Hi, Lo, Ratio : Real;
   begin
      if A > Real'Last then
         return A;
      elsif B > Real'Last then
         return B;
      elsif Is_NaN (A) or else Is_NaN (B) then
         return NaN;
      end if;
      Hi := Max (A, B);
      Lo := Min (A, B);
      if Hi = 0.0 then
         return 0.0;
      end if;
      Ratio := Lo / Hi;
      return Hi * Math.Sqrt (1.0 + Ratio * Ratio);
   end Hypot;

   function Sin (Value : Real) return Real is
   begin
      if not Is_Finite (Value) then
         return NaN;
      elsif Value = 0.0 then
         return Value;
      end if;
      return Math.Sin (Value);
   end Sin;

   function Sqrt (Value : Real) return Real is
   begin
      if Is_NaN (Value) or else Value < 0.0 then
         return NaN;
      elsif Value = 0.0 or else not Is_Finite (Value) then
         return Value;
      end if;
      return Math.Sqrt (Value);
   end Sqrt;

end Ricemath_Mie.Floats;
