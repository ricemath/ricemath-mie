with Ricemath_Mie.Bessel;

generic
   type Real is digits <>;
package Ricemath_Mie.Coefficients with SPARK_Mode => Off is
   --  SPARK is off: the coefficient formulas use floating-point arithmetic.
   package Kernel is new Ricemath_Mie.Bessel (Real);
   subtype Complex is Kernel.Complex;
   subtype Complex_Array is Kernel.Complex_Array;
   --  floor(x + 8 cbrt(x) + 3), evaluated in f64; x is dimensionless.
   --  Invalid_Input names x unless finite and in [2^-20, 1e4].
   procedure Terms (X : Real; Count : out Natural; Fault : out Error);
   --  2*Terms(x) complex elements; x is dimensionless; errors as Terms.
   procedure Work_Len (X : Real; Count : out Natural; Fault : out Error);
   --  a=((D/m+n/x)psi-psi_prev)/((D/m+n/x)xi-xi_prev); b uses m*D.
   --  x, m, a, b are dimensionless. Check x, m, a, b in order.
   --  Short buffers give Invalid_Input; nonfinite coefficients give No_Value.
   --  Only the first Terms(x) elements can change, including on No_Value.
   procedure Coefficients
     (X        : Real;
      M        : Complex;
      A, B     : in out Complex_Array;
      Count    : out Natural;
      Fault    : out Error;
      Internal : Boolean := False);
   --  c=i*m/[psi(mx)*(xi'-m*D*xi)], d=i*m/[psi(mx)*(m*xi'-D*xi)].
   --  All quantities are dimensionless. Check x, m, c, d in order.
   --  Short buffers give Invalid_Input; nonfinite intermediates give No_Value.
   --  Only the first Terms(x) elements can change, including on No_Value.
   procedure Internal_Coefficients
     (X        : Real;
      M        : Complex;
      C, D     : in out Complex_Array;
      Count    : out Natural;
      Fault    : out Error;
      Internal : Boolean := True)
   renames Coefficients;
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
   function Scalar_Value (Value : Real) return Error
   is (if Kernel.F.Is_Finite (Value)
       then (Kind => Ok)
       else (No_Value, Not_Finite_Result));
end Ricemath_Mie.Coefficients;
