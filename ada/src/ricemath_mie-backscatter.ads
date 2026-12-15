with Ricemath_Mie.Coefficients;

generic
   type Real is digits <>;
package Ricemath_Mie.Backscatter with SPARK_Mode => Off is
   --  SPARK is off: the series use floating-point arithmetic.
   pragma Elaborate_Body;
   package Shared is new Ricemath_Mie.Coefficients (Real);
   subtype Complex is Shared.Complex;
   subtype Complex_Array is Shared.Complex_Array;
   --  Qback=|sum (2n+1)*(-1)^n*(a-b)|^2/x^2, dimensionless.
   --  Invalid_Input checks x, m, work; No_Value if nonfinite.
   procedure Q_Back is new Shared.Scalar (Shared.Backscatter);
   --  Lidar=8*pi*s_ext/|sum (2n+1)*(-1)^n*(a-b)|^2, steradians.
   --  Invalid_Input checks x, m, work; No_Value if nonfinite or zero backscatter.
   procedure Lidar_Ratio is new Shared.Scalar (Shared.Lidar);
end Ricemath_Mie.Backscatter;
