with Ricemath_Mie.Floats;

generic
   type Real is digits <>;
package Ricemath_Mie.Sampling with SPARK_Mode => Off is
   --  SPARK is off: the phase and sampling formulas use floating-point arithmetic.
   package F is new Ricemath_Mie.Floats (Real);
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
   procedure Rayleigh_Phase
     (Mu : Real; Value : out Real; Fault : out Error);
   --  Inverse-CDF cosine of the Rayleigh phase function; u=0.5 gives 0.
   --  Invalid_Input names u (finite, [0,1]).
   procedure Rayleigh_Phase_Sample
     (U : Real; Value : out Real; Fault : out Error);
end Ricemath_Mie.Sampling;
