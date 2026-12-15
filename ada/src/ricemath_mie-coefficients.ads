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
   --  Build one coefficient pair in caller buffers. All quantities are dimensionless.
   --  a=((D/m+n/x)psi-psi_prev)/((D/m+n/x)xi-xi_prev); b uses m*D.
   --  For internal fields, c=i*m/[psi(mx)*(xi'-m*D*xi)],
   --  d=i*m/[psi(mx)*(m*xi'-D*xi)]. Check x, m, First, Second in order.
   --  Short buffers give Invalid_Input; nonfinite results give No_Value.
   --  Only the first Terms(x) elements can change, including on No_Value.
   generic
      First, Second : Argument_Name;
      Internal : Boolean;
   procedure Pair
     (X     : Real;
      M     : Complex;
      A, B  : in out Complex_Array;
      Count : out Natural;
      Fault : out Error);
   --  External a, b: formula, units and errors as Pair, checked as x, m, a, b.
   procedure Coefficients is new Pair (A, B, False);
   --  Internal c, d: formula, units and errors as Pair, checked as x, m, c, d.
   procedure Internal_Coefficients is new Pair (C, D, True);
   --  Internal layout: a then b, each Terms(x) elements; dimensionless.
   --  Check x, m, work in order; short work gives Invalid_Input.
   --  Nonfinite coefficients give No_Value, as Coefficients.
   procedure Fill_Work
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Count : out Natural;
      Fault : out Error);
end Ricemath_Mie.Coefficients;
