with Ricemath_Mie.Bessel;
with Ricemath_Mie.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Mie.Rayleigh with SPARK_Mode => Off is
   --  SPARK is off: the formulas use floating-point arithmetic.
   package Kernel is new Ricemath_Mie.Bessel (Real);
   subtype Complex is Kernel.Complex;
   package U is new Ricemath_Mie.Uncertain (Real);
   --  K=(m^2-1)/(m^2+2). x and all results are dimensionless. Invalid_Input
   --  checks x (finite, > 0), then m; No_Value if the result is not finite.
   --  Qsca=(8/3)*x^4*|K|^2.
   procedure Q_Sca
     (X : Real; M : Complex; Value : out Real; Fault : out Error);
   --  Qabs=4*x*Im(K); errors as Q_Sca.
   procedure Q_Abs
     (X : Real; M : Complex; Value : out Real; Fault : out Error);
   --  Qext=Qsca+Qabs; errors as Q_Sca.
   procedure Q_Ext
     (X : Real; M : Complex; Value : out Real; Fault : out Error);
   --  Qback=4*x^4*|K|^2; errors as Q_Sca.
   procedure Q_Back
     (X : Real; M : Complex; Value : out Real; Fault : out Error);
   --  Qext=4*x*Im(K*(1+x^2/15*(m^4+27*m^2+38)/(2*m^2+3)))+(8/3)*x^4*Re(K^2);
   --  errors as Q_Sca.
   procedure Q_Ext_Second_Order
     (X : Real; M : Complex; Value : out Real; Fault : out Error);

   --  Uncertainty overloads of the five functions above (inputs x, m_re and
   --  m_im, in the plain argument order). The plain calls do not change.
   --  Result.Value has the bits of the plain call. The first form takes
   --  independent inputs, the second a correlation matrix. Fault is the plain
   --  error. A std_dev that is negative, infinite or NaN raises
   --  U.Std_Dev_Error, a bad matrix U.Correlation_Error.
   procedure Q_Sca
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error);
   procedure Q_Sca
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error);
   procedure Q_Abs
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error);
   procedure Q_Abs
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error);
   procedure Q_Ext
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error);
   procedure Q_Ext
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error);
   procedure Q_Back
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error);
   procedure Q_Back
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error);
   procedure Q_Ext_Second_Order
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Result : out U.Output;
      Fault  : out Error);
   procedure Q_Ext_Second_Order
     (X      : U.Measured;
      M      : U.Measured_Complex;
      Corr   : U.Correlation;
      Result : out U.Output;
      Fault  : out Error);
end Ricemath_Mie.Rayleigh;
