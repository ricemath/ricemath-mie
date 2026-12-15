with Ricemath_Mie.Coefficients;

generic
   type Real is digits <>;
package Ricemath_Mie.Amplitude with SPARK_Mode => Off is
   --  SPARK is off: the series use floating-point arithmetic.
   package Coeff is new Ricemath_Mie.Coefficients (Real);
   package Kernel renames Coeff.Kernel;
   subtype Complex is Kernel.Complex;
   subtype Complex_Array is Kernel.Complex_Array;
   --  S1=sum c*(a*pi+b*tau); S2=sum c*(a*tau+b*pi), c=(2n+1)/(n(n+1)).
   --  Dimensionless. Invalid_Input checks x, m, mu, work; No_Value if nonfinite.
   generic
      Second : Boolean;
   procedure Angular
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Complex;
      Fault : out Error);
   procedure Amplitude_S1 is new Angular (False);
   procedure Amplitude_S2 is new Angular (True);
   --  S(0)=sum (2n+1)*(a+b)/2; S1(pi)=sum (2n+1)*(-1)^(n+1)*(a-b)/2.
   --  Dimensionless, descending order. Invalid_Input: x, m, work; No_Value: nonfinite.
   generic
      Back : Boolean;
   procedure Edge
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Complex;
      Fault : out Error);
   procedure Forward_Amplitude is new Edge (False);
   procedure Back_Amplitude is new Edge (True);
   type Observable is (Optical, Mean_Cosine, Pressure, Backscatter, Lidar);
   --  Internal scalar dispatcher; formulas and units are on the public instances.
   --  Invalid_Input checks x, m, work; No_Value if nonfinite or a zero divisor.
   generic
      Kind : Observable;
   procedure Scalar
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   --  Qext=4*Re(S(0))/x^2, dimensionless; errors as Scalar.
   procedure Q_Ext_Optical_Theorem is new Scalar (Optical);
   --  Internal series helpers. All inputs and outputs are dimensionless.
   --  Check x, m, then work; use Invalid_Input and No_Value as above.
   procedure Fill_Work
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Count : out Natural;
      Fault : out Error;
      Mu    : Real := 0.0);
   procedure Amplitudes
     (X      : Real;
      M      : Complex;
      Mu     : Real;
      Work   : in out Complex_Array;
      S1, S2 : out Complex;
      Fault  : out Error);
   function Scalar_Value (Value : Real) return Error
   is (if Kernel.F.Is_Finite (Value)
       then (Kind => Ok)
       else (No_Value, Not_Finite_Result));
end Ricemath_Mie.Amplitude;
