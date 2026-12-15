with Ricemath_Mie.Coefficients;

generic
   type Real is digits <>;
package Ricemath_Mie.Asymmetry with SPARK_Mode => Off is
   --  SPARK is off: the series use floating-point arithmetic.
   package Shared is new Ricemath_Mie.Coefficients (Real);
   subtype Complex is Shared.Complex;
   subtype Complex_Array is Shared.Complex_Array;
   --  s_sca=sum (2n+1)*(|a|^2+|b|^2); s_ext=sum (2n+1)*Re(a+b).
   --  G=sum n(n+2)/(n+1)*Re(a*conj(a_next)+b*conj(b_next))
   --  +(2n+1)/(n(n+1))*Re(a*conj(b)); all values are dimensionless.
   --  Dimensionless: g=2*G/s_sca; Qpr=2*(s_ext-2*G)/x^2.
   --  Invalid_Input: x, m, work; No_Value: nonfinite or g with zero scattering.
   procedure Asymmetry is new Shared.Scalar (Shared.Mean_Cosine);
   procedure Q_Pr is new Shared.Scalar (Shared.Pressure);
end Ricemath_Mie.Asymmetry;
