with Ricemath_Mie.Bessel;
with Ricemath_Mie.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Mie.Physical with SPARK_Mode => Off is
   --  SPARK is off: the conversions use floating-point arithmetic.
   package Kernel is new Ricemath_Mie.Bessel (Real);
   subtype Complex is Kernel.Complex;
   package U is new Ricemath_Mie.Uncertain (Real);
   --  m_particle/n_medium, both parts divided; dimensionless. Invalid_Input
   --  checks m (parts finite and >= 0, modulus in (0,1000]), then n_medium
   --  (finite, > 0); No_Value if a part of the result is not finite.
   procedure Relative_Index
     (M_Particle : Complex;
      N_Medium   : Real;
      Value      : out Complex;
      Fault      : out Error);
   --  q*pi*radius*radius, in the unit of radius squared. Invalid_Input checks
   --  q (finite, >= 0), then radius (finite, > 0); No_Value if not finite.
   procedure Cross_Section
     (Q : Real; Radius : Real; Value : out Real; Fault : out Error);
   --  x*wavelength/(2*pi*n_medium), in the unit of wavelength. Invalid_Input
   --  checks x, wavelength, n_medium (each finite, > 0); No_Value as above.
   procedure Radius_From_Size_Parameter
     (X, Wavelength, N_Medium : Real; Value : out Real; Fault : out Error);
   --  2*pi*radius*n_medium/x, in the unit of radius. Invalid_Input checks
   --  x, radius, n_medium (each finite, > 0); No_Value as above.
   procedure Wavelength_From_Size_Parameter
     (X, Radius, N_Medium : Real; Value : out Real; Fault : out Error);

   --  c/(pi*radius*radius), in the unit of c over radius squared.
   --  Invalid_Input checks c (finite, >= 0), then radius (finite, > 0);
   --  No_Value if not finite.
   procedure Efficiency_From_Cross_Section
     (C : Real; Radius : Real; Value : out Real; Fault : out Error);

   --  Uncertainty overloads (inputs in the plain order; 3 x 3 matrix, the
   --  third row and column are unused by these 2-input functions and must be
   --  the identity). The plain calls do not change; Result.Value has the
   --  bits of the plain call. Fault is the plain error. A bad std_dev raises
   --  U.Std_Dev_Error, a bad matrix U.Correlation_Error. The note names the
   --  first input that is within 2 std_dev of its lower limit (0).
   procedure Cross_Section
     (Q, Radius : U.Measured; Result : out U.Output; Fault : out Error);
   procedure Cross_Section
     (Q, Radius : U.Measured;
      Corr      : U.Correlation;
      Result    : out U.Output;
      Fault     : out Error);
   procedure Efficiency_From_Cross_Section
     (C, Radius : U.Measured; Result : out U.Output; Fault : out Error);
   procedure Efficiency_From_Cross_Section
     (C, Radius : U.Measured;
      Corr      : U.Correlation;
      Result    : out U.Output;
      Fault     : out Error);

   --  size_parameter: 2 * Pi * radius * n_medium / wavelength.
   procedure Size_Parameter
     (Radius, Wavelength, N_Medium : Real;
      Value                        : out Real;
      Fault                        : out Error);
   --  mass_extinction_coefficient: 3 * q_ext / (4 * density * radius).
   procedure Mass_Extinction_Coefficient
     (Q_Ext, Radius, Density : Real; Value : out Real; Fault : out Error);
end Ricemath_Mie.Physical;
