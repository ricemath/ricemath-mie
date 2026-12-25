with Ricemath_Mie.Bessel;
with Ricemath_Mie.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Mie.Anomalous_Diffraction with SPARK_Mode => Off is
   --  SPARK is off: the formulas use floating-point arithmetic.
   package Kernel is new Ricemath_Mie.Bessel (Real);
   subtype Complex is Kernel.Complex;
   package U is new Ricemath_Mie.Uncertain (Real);

   --  Qext=4*Re K(w), w=2x(m_im - i(m_re - 1)); the van de Hulst function
   --  K(w)=1/2+e^-w/w+(e^-w-1)/w^2. The sums run in Long_Float and the
   --  result is rounded once to Real. Invalid_Input checks x (finite, > 0),
   --  then m (parts finite and >= 0, 0 < |m| <= 1000); No_Value if the
   --  result is not finite.
   procedure Q_Ext
     (X : Real; M : Complex; Value : out Real; Fault : out Error);
   --  Qabs=2*K(4*x*m_im); 0 for a real m; errors as Q_Ext.
   procedure Q_Abs
     (X : Real; M : Complex; Value : out Real; Fault : out Error);

   --  Uncertainty overloads of the two functions above (inputs x, m_re and
   --  m_im). The value has the bits of the plain call. The gradient is
   --  complete. There is no seam with a value step, so no output is
   --  unavailable for a valid input. A near_limit note names x, m_re or
   --  m_im when it is within 2 standard deviations of 0. A plain error is
   --  returned in Fault. A bad std_dev raises U.Std_Dev_Error, a bad matrix
   --  U.Correlation_Error.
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
end Ricemath_Mie.Anomalous_Diffraction;
