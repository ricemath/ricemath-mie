with Ada.Text_IO;
with Ricemath_Mie;
with Ricemath_Mie.Sampling;

--  The plain call and the call with uncertainty of Henyey_Greenstein_Phase (docs/ada.md).
procedure Uncertain_Example is
   package Sampling is new Ricemath_Mie.Sampling (Long_Float);
   package U renames Sampling.Unc;

   Value  : Long_Float;
   Result : U.Output;
   Fault  : Ricemath_Mie.Error;
begin
   Sampling.Henyey_Greenstein_Phase (0.5, 0.25, Value, Fault);
   Ada.Text_IO.Put_Line ("plain value = " & Long_Float'Image (Value));
   Sampling.Henyey_Greenstein_Phase
     ((0.5, 0.01), (0.25, 0.02), Result, Fault);
   Ada.Text_IO.Put_Line ("with uncertainty = " & U.Image (Result));
end Uncertain_Example;
