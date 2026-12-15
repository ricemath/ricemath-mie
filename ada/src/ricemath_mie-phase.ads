with Ricemath_Mie.Efficiency;

generic
   type Real is digits <>;
package Ricemath_Mie.Phase with SPARK_Mode => Off is
   --  SPARK is off: the phase functions use floating-point arithmetic.
   package Efficiency is new Ricemath_Mie.Efficiency (Real);
   package Shared renames Efficiency.Shared;
   subtype Complex is Shared.Complex;
   subtype Complex_Array is Shared.Complex_Array;
   --  Invalid_Input checks x, m, mu, work in order. No_Value for nonfinite
   --  amplitudes, zero scattering or intensity, or a nonfinite result.
   generic
      Polarization : Boolean;
   procedure Evaluate
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   --  p=(|S1|^2+|S2|^2)/(4*pi*s_sca), in sr^-1; errors as Evaluate.
   procedure Phase_Function
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
   --  P=(|S1|^2-|S2|^2)/(|S1|^2+|S2|^2), dimensionless; errors as Evaluate.
   procedure Linear_Polarization
     (X     : Real;
      M     : Complex;
      Mu    : Real;
      Work  : in out Complex_Array;
      Value : out Real;
      Fault : out Error);
end Ricemath_Mie.Phase;
