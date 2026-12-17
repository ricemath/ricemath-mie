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
   --  Both angular amplitudes in one pass; errors as Angular.
   procedure Amplitudes
     (X      : Real;
      M      : Complex;
      Mu     : Real;
      Work   : in out Complex_Array;
      S1, S2 : out Complex;
      Fault  : out Error);
   generic
      Second : Boolean;
   procedure Angular
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Complex;
      Fault : out Error);
   generic
      Back : Boolean;
   procedure Edge
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Complex;
      Fault : out Error);
   type Observable is (Optical, Mean_Cosine, Pressure, Backscatter, Lidar);
   generic
      Kind : Observable;
   procedure Scalar
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   procedure Fill_Work
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Count : out Natural;
      Fault : out Error;
      Mu    : Real := 0.0);
end Ricemath_Mie.Coefficients;
