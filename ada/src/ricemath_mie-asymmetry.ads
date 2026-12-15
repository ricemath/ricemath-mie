with Ricemath_Mie.Coefficients;

generic
   type Real is digits <>;
package Ricemath_Mie.Asymmetry with SPARK_Mode => Off is
   pragma Elaborate_Body;
   --  SPARK is off: the series use floating-point arithmetic.
   package Shared is new Ricemath_Mie.Coefficients (Real);
   subtype Complex is Shared.Complex;
   subtype Complex_Array is Shared.Complex_Array;
   --  s_sca=sum (2n+1)*(|a|^2+|b|^2); s_ext=sum (2n+1)*Re(a+b).
   --  G=sum n(n+2)/(n+1)*Re(a*conj(a_next)+b*conj(b_next))
   --  plus (2n+1)/(n(n+1))*Re(a*conj(b)). All values are dimensionless.
   --  g=2*G/s_sca; No_Value for zero scattering or a nonfinite result.
   --  Invalid_Input checks x, m, work in order for both procedures.
   procedure Asymmetry is new Shared.Scalar (Shared.Mean_Cosine);
   --  Qpr=2*(s_ext-2*G)/x^2, dimensionless; No_Value if nonfinite.
   procedure Q_Pr is new Shared.Scalar (Shared.Pressure);
end Ricemath_Mie.Asymmetry;
