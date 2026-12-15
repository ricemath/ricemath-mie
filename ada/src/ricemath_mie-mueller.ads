with Ricemath_Mie.Coefficients;

generic
   type Real is digits <>;
package Ricemath_Mie.Mueller with SPARK_Mode => Off is
   --  SPARK is off: the matrix uses floating-point arithmetic.
   package Shared is new Ricemath_Mie.Coefficients (Real);
   subtype Complex is Shared.Complex;
   subtype Complex_Array is Shared.Complex_Array;
   type Element_Kind is (S11, S12, S33, S34);
   --  All elements are dimensionless. Invalid_Input checks x, m, mu, work
   --  in order; No_Value for nonfinite amplitudes or matrix elements.
   generic
      Kind : Element_Kind;
   procedure Element
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   --  S11=(|S1|^2+|S2|^2)/2; units and errors as Element.
   procedure Mueller_S11
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   --  S12=(|S2|^2-|S1|^2)/2; units and errors as Element.
   procedure Mueller_S12
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   --  S33=Re(S2*conj(S1)); units and errors as Element.
   procedure Mueller_S33
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   --  S34=Im(S2*conj(S1)); units and errors as Element.
   procedure Mueller_S34
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
end Ricemath_Mie.Mueller;
