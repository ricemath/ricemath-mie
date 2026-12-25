with Ricemath_Mie.Floats;
with Ricemath_Mie.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Mie.Sampling with SPARK_Mode => Off is
   --  SPARK is off: the phase and sampling formulas use floating-point arithmetic.
   package F is new Ricemath_Mie.Floats (Real);
   package Unc is new Ricemath_Mie.Uncertain (Real);
   --  (1-g^2)/(4*pi*d*sqrt(d)), d=(1-g)^2+2*g*(1-mu); in sr^-1. Invalid_Input
   --  checks g (finite, strictly between -1 and 1), then mu (finite, in
   --  [-1,1]); No_Value if the result is not finite.
   procedure Henyey_Greenstein_Phase
     (G, Mu : Real; Value : out Real; Fault : out Error);
   --  Inverse-CDF cosine for u in [0,1]; u=0 gives -1 and u=1 gives 1. No
   --  random number is drawn. Invalid_Input checks g, then u (finite, [0,1]).
   procedure Henyey_Greenstein_Sample
     (G, U : Real; Value : out Real; Fault : out Error);
   --  3*(1+mu^2)/(16*pi), in sr^-1. Invalid_Input names mu (finite, [-1,1]).
   procedure Rayleigh_Phase (Mu : Real; Value : out Real; Fault : out Error);
   --  Inverse-CDF cosine of the Rayleigh phase function; u=0.5 gives 0.
   --  Invalid_Input names u (finite, [0,1]).
   procedure Rayleigh_Phase_Sample
     (U : Real; Value : out Real; Fault : out Error);

   --  Uncertainty overloads of the two Henyey-Greenstein calls (inputs in the
   --  plain order). The plain calls do not change; Result.Value has the bits
   --  of the plain call. The second form takes a correlation matrix (3 x 3,
   --  the third row and column are not used by these 2-input functions and
   --  must be the identity). Fault is the plain error. A bad std_dev raises
   --  Unc.Std_Dev_Error, a bad matrix Unc.Correlation_Error. The note names g
   --  when g plus or minus 2 std_dev reaches -1 or 1, and mu (or u) when it
   --  leaves its closed range.
   procedure Henyey_Greenstein_Phase
     (G, Mu : Unc.Measured; Result : out Unc.Output; Fault : out Error);
   procedure Henyey_Greenstein_Phase
     (G, Mu  : Unc.Measured;
      Corr   : Unc.Correlation;
      Result : out Unc.Output;
      Fault  : out Error);
   procedure Henyey_Greenstein_Sample
     (G, U : Unc.Measured; Result : out Unc.Output; Fault : out Error);
   procedure Henyey_Greenstein_Sample
     (G, U   : Unc.Measured;
      Corr   : Unc.Correlation;
      Result : out Unc.Output;
      Fault  : out Error);

   --  Uncertainty overloads of Rayleigh_Phase (input mu) and
   --  Rayleigh_Phase_Sample (input u): one input; the correlation matrix is
   --  3 x 3 and the other rows and columns must be the identity. The note
   --  names mu (or u) when it plus or minus 2 std_dev leaves [-1, 1] (or
   --  [0, 1]). Fault is the plain error.
   procedure Rayleigh_Phase
     (Mu : Unc.Measured; Result : out Unc.Output; Fault : out Error);
   procedure Rayleigh_Phase
     (Mu     : Unc.Measured;
      Corr   : Unc.Correlation;
      Result : out Unc.Output;
      Fault  : out Error);
   procedure Rayleigh_Phase_Sample
     (U : Unc.Measured; Result : out Unc.Output; Fault : out Error);
   procedure Rayleigh_Phase_Sample
     (U      : Unc.Measured;
      Corr   : Unc.Correlation;
      Result : out Unc.Output;
      Fault  : out Error);
end Ricemath_Mie.Sampling;
