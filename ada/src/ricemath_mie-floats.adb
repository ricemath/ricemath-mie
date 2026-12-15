package body Ricemath_Mie.Floats is
   function NaN return Real
   is (Real (From_Bits (16#7FF8_0000_0000_0000#)));
   function Cbrt (Value : Real) return Real is
      C_Third : constant Long_Float := 1.0 / 3.0;
      Power   : Integer;
   begin
      if Value = 0.0 or else not Is_Finite (Value) then
         return Value;
      end if;
      --  Reduce the exponent before the power to retain tiny and large inputs.
      Power := Real'Exponent (Value);
      return
        Real'Copy_Sign
          (Real'Scaling
             (Math."**"
                (Real'Scaling (Real'Fraction (abs Value), Power rem 3),
                 Real (C_Third)),
              Power / 3),
           Value);
   end Cbrt;
   function Cos (Value : Real) return Real
   is (if Is_Finite (Value) then Math.Cos (Value) else NaN);
   function Hypot (Left, Right : Real) return Real is
      A     : constant Real := abs Left;
      B     : constant Real := abs Right;
      Hi    : constant Real := Max (A, B);
      Lo    : constant Real := Min (A, B);
      Ratio : constant Real :=
        (if not Is_Finite (Hi) or else Hi = 0.0 then 0.0 else Lo / Hi);
   begin
      return
        (if A > Real'Last
         then A
         elsif B > Real'Last
         then B
         elsif Is_NaN (A) or else Is_NaN (B)
         then NaN
         else Hi * Math.Sqrt (1.0 + Ratio * Ratio));
   end Hypot;
   function Sin (Value : Real) return Real
   is (if not Is_Finite (Value)
       then NaN
       elsif Value = 0.0
       then Value
       else Math.Sin (Value));
   function Sqrt (Value : Real) return Real
   is (if Is_NaN (Value) or else Value < 0.0
       then NaN
       elsif Value = 0.0 or else not Is_Finite (Value)
       then Value
       else Math.Sqrt (Value));
end Ricemath_Mie.Floats;
