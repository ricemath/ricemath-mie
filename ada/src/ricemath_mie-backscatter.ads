with Ricemath_Mie.Coefficients;

generic
   type Real is digits <>;
package Ricemath_Mie.Backscatter with SPARK_Mode => Off is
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
   --  Qback=|sum (2n+1)*(-1)^n*(a-b)|^2/x^2, dimensionless.
   --  Invalid_Input checks x, m, work; No_Value if nonfinite.
   procedure Q_Back
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   --  Lidar=8*pi*s_ext/|sum (2n+1)*(-1)^n*(a-b)|^2, steradians.
   --  Invalid_Input checks x, m, work; No_Value if nonfinite or zero backscatter.
   procedure Lidar_Ratio
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
end Ricemath_Mie.Backscatter;
