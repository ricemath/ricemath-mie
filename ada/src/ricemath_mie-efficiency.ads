with Ricemath_Mie.Coefficients;

generic
   type Real is digits <>;
package Ricemath_Mie.Efficiency with SPARK_Mode => Off is
   --  SPARK is off: the sums use floating-point arithmetic.
   package Shared is new Ricemath_Mie.Coefficients (Real);
   subtype Complex is Shared.Complex;
   subtype Complex_Array is Shared.Complex_Array;
   type Part is (Extinction, Scattering, Absorption);
   --  s_ext=sum (2n+1)*Re(a+b); s_sca=sum (2n+1)*(|a|^2+|b|^2),
   --  in ascending order. A holds a_1..a_n and B holds b_1..b_n.
   procedure Sums (A, B : Complex_Array; S_Ext, S_Sca : out Real);
   --  Qext=2*s_ext/x^2; Qsca=2*s_sca/x^2; Qabs=2*(s_ext-s_sca)/x^2.
   --  All values are dimensionless. Invalid_Input checks x, m, work in
   --  this order; No_Value if the result is not finite.
   procedure Efficiency
     (Kind  : Part;
      X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   procedure Q_Abs
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   procedure Q_Ext
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   procedure Q_Sca
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   type Real_Vector is array (Positive range <>) of Real;
   --  Area-weighted mean of Q_Ext, Q_Sca or Q_Abs over a size distribution:
   --  sum(w x^2 Q)/sum(w x^2), with w scaled by max(w). Xs and Weights
   --  have the same nonempty length. Invalid_Input checks Xs (finite, > 0),
   --  then Weights (finite, >= 0), then M and Work (length of the largest
   --  x); All_Weights_Zero if no weight is positive; No_Value if the
   --  result is not finite. Errors of one node are returned as Q_Ext.
   procedure Mean_Efficiency
     (Kind    : Part;
      Xs      : Real_Vector;
      Weights : Real_Vector;
      M       : Complex;
      Work    : in out Complex_Array;
      Value   : out Real;
      Fault   : out Error);
   procedure Mean_Q_Ext
     (Xs      : Real_Vector;
      Weights : Real_Vector;
      M       : Complex;
      Work    : in out Complex_Array;
      Value   : out Real;
      Fault   : out Error);
   procedure Mean_Q_Sca
     (Xs      : Real_Vector;
      Weights : Real_Vector;
      M       : Complex;
      Work    : in out Complex_Array;
      Value   : out Real;
      Fault   : out Error);
   procedure Mean_Q_Abs
     (Xs      : Real_Vector;
      Weights : Real_Vector;
      M       : Complex;
      Work    : in out Complex_Array;
      Value   : out Real;
      Fault   : out Error);
   --  Albedo=Qsca/Qext, bounded to [0,1]; dimensionless.
   --  Errors as Q_Ext; m=1+0i or zero extinction gives No_Value.
   procedure Single_Scattering_Albedo
     (X     : Real;
      M     : Complex;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
end Ricemath_Mie.Efficiency;
