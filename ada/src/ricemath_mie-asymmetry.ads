with Ricemath_Mie.Amplitude;

generic
   type Real is digits <>;
package Ricemath_Mie.Asymmetry with SPARK_Mode => Off is
   --  SPARK is off: the series use floating-point arithmetic.
   package Shared is new Ricemath_Mie.Amplitude (Real);
   subtype Complex is Shared.Complex;
   subtype Complex_Array is Shared.Complex_Array;
   --  s_sca=sum (2n+1)*(|a|^2+|b|^2); s_ext=sum (2n+1)*Re(a+b).
   --  g=2*G/s_sca, the dimensionless mean scattering cosine.
   --  Invalid_Input checks x, m, work in order; No_Value if nonfinite.
   --  G sums n(n+2)/(n+1)*Re(a*conj(a_next)+b*conj(b_next))
   --  and (2n+1)/(n(n+1))*Re(a*conj(b)); zero scattering gives No_Value.
   procedure Asymmetry
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   --  Qpr=2*(s_ext-2*G)/x^2, dimensionless radiation pressure.
   --  Invalid_Input checks x, m, work in order; No_Value if nonfinite.
   procedure Q_Pr
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
end Ricemath_Mie.Asymmetry;
