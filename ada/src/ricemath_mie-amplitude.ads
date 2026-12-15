with Ricemath_Mie.Coefficients;

generic
   type Real is digits <>;
package Ricemath_Mie.Amplitude with SPARK_Mode => Off is
   --  SPARK is off: the series use floating-point arithmetic.
   package Coeff is new Ricemath_Mie.Coefficients (Real);
   package Kernel renames Coeff.Kernel;
   subtype Complex is Kernel.Complex;
   subtype Complex_Array is Kernel.Complex_Array;
   --  S1=sum (2n+1)/(n(n+1))*(a*pi+b*tau), dimensionless.
   --  Invalid_Input checks x, m, mu, work in order; No_Value if nonfinite.
   procedure Amplitude_S1
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Complex;
      Fault : out Error);
   --  S2=sum (2n+1)/(n(n+1))*(a*tau+b*pi), dimensionless.
   --  Invalid_Input checks x, m, mu, work in order; No_Value if nonfinite.
   procedure Amplitude_S2
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Complex;
      Fault : out Error);
   --  S(0)=sum (2n+1)*(a+b)/2, dimensionless, descending order.
   --  Invalid_Input checks x, m, work in order; No_Value if nonfinite.
   procedure Forward_Amplitude
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Complex;
      Fault : out Error);
   --  S1(pi)=sum (2n+1)*(-1)^(n+1)*(a-b)/2, dimensionless.
   --  Invalid_Input checks x, m, work in order; No_Value if nonfinite.
   procedure Back_Amplitude
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Complex;
      Fault : out Error);
   --  Qext=4*Re(S(0))/x^2, dimensionless.
   --  Invalid_Input checks x, m, work in order; No_Value if nonfinite.
   procedure Q_Ext_Optical_Theorem
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   --  Internal series helpers. All inputs and outputs are dimensionless.
   --  Check x, m, then work; use Invalid_Input and No_Value as above.
   procedure Inputs
     (X : Real; M : Complex; Count : out Natural; Fault : out Error);
   procedure Fill_Work
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Count : out Natural;
      Fault : out Error);
   procedure Amplitudes
     (X      : Real;
      M      : Complex;
      Mu     : Real;
      Work   : in out Complex_Array;
      S1, S2 : out Complex;
      Fault  : out Error);
   procedure Scalar_Value (Value : Real; Fault : out Error);
end Ricemath_Mie.Amplitude;
