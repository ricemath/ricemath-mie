with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ricemath_Mie;
with Ricemath_Mie.Efficiency;

package body Mie_Example is
   package Efficiency is new Ricemath_Mie.Efficiency (Long_Float);
   package Float_IO is new Ada.Text_IO.Float_IO (Long_Float);

   function Image (Value : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Float_IO.Put (Text, Value, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Image;

   function Output return String is
      X      : constant Long_Float := 1.0;
      M      : constant Efficiency.Complex := (Re => 1.5, Im => 0.0);
      Count  : Natural;
      Fault  : Ricemath_Mie.Error;
      Value  : Long_Float;
      Result : Unbounded_String;
   begin
      Efficiency.Shared.Work_Len (X, Count, Fault);
      declare
         Work : Efficiency.Complex_Array (1 .. Count);
      begin
         Efficiency.Q_Ext (X, M, Work, Value, Fault);
         Append (Result, "q_ext = " & Image (Value) & ASCII.LF);
         Efficiency.Q_Sca (X, M, Work, Value, Fault);
         Append (Result, "q_sca = " & Image (Value) & ASCII.LF);
         Efficiency.Single_Scattering_Albedo (X, M, Work, Value, Fault);
         Append (Result, "albedo = " & Image (Value) & ASCII.LF);
         Efficiency.Q_Ext (0.0, M, Work, Value, Fault);
         Append (Result, "error = " & Ricemath_Mie.Message (Fault) & ASCII.LF);
      end;
      return To_String (Result);
   end Output;
end Mie_Example;
