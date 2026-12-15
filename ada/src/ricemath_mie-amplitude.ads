with Ricemath_Mie.Backscatter;

generic
   type Real is digits <>;
package Ricemath_Mie.Amplitude with SPARK_Mode => Off is
   --  SPARK is off: the series use floating-point arithmetic.
   pragma Elaborate_Body;
   package Shared is new Ricemath_Mie.Backscatter (Real);
   package Coeff renames Shared.Coeff;
   package Kernel renames Shared.Kernel;
   subtype Complex is Shared.Complex;
   subtype Complex_Array is Shared.Complex_Array;
   --  S1=sum c*(a*pi+b*tau), S2=sum c*(a*tau+b*pi), c=(2n+1)/(n(n+1)).
   --  Dimensionless. Invalid_Input checks x, m, mu, work; No_Value if nonfinite.
   procedure Amplitude_S1 is new Shared.Angular (False);
   procedure Amplitude_S2 is new Shared.Angular (True);
   --  S(0)=sum (2n+1)*(a+b)/2; S1(pi)=sum (2n+1)*(-1)^(n+1)*(a-b)/2.
   --  Dimensionless. Invalid_Input checks x, m, work; No_Value if nonfinite.
   procedure Forward_Amplitude is new Shared.Edge (False);
   procedure Back_Amplitude is new Shared.Edge (True);
   --  Qext=4*Re(S(0))/x^2, dimensionless; errors as Forward_Amplitude.
   procedure Q_Ext_Optical_Theorem is new Shared.Scalar (Shared.Optical);
end Ricemath_Mie.Amplitude;
