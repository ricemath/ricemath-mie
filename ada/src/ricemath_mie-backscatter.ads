with Ricemath_Mie.Amplitude;

generic
   type Real is digits <>;
package Ricemath_Mie.Backscatter with SPARK_Mode => Off is
   --  SPARK is off: the series use floating-point arithmetic.
   package Shared is new Ricemath_Mie.Amplitude (Real);
   subtype Complex is Shared.Complex;
   subtype Complex_Array is Shared.Complex_Array;
   --  Qback=|sum (2n+1)*(-1)^n*(a-b)|^2/x^2, dimensionless.
   --  Invalid_Input checks x, m, work in order; No_Value if nonfinite.
   procedure Q_Back
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   --  Lidar=8*pi*s_ext/|sum (2n+1)*(-1)^n*(a-b)|^2, steradians.
   --  Invalid_Input checks x, m, work in order; No_Value if nonfinite.
   --  Zero backscatter gives No_Value.
   procedure Lidar_Ratio
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
end Ricemath_Mie.Backscatter;
