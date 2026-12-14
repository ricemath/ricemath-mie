--  Public constants of the Rust crate for one float type.
--  SPARK is off: the unit holds float arithmetic.
generic
   type Real is digits <>;
package Ricemath_Mie.Constants with SPARK_Mode => Off is

   C_Min_Size  : constant Long_Float := 1.0 / 1_048_576.0;
   C_Max_Size  : constant Long_Float := 1.0E4;
   C_Max_Index : constant Long_Float := 1_000.0;

   --  Built from the f64 value, as the Rust code does.
   Min_Size_Parameter : constant Real := Real (C_Min_Size);
   Max_Size_Parameter : constant Real := Real (C_Max_Size);
   Max_Index_Modulus  : constant Real := Real (C_Max_Index);

   type Complex is record
      Re, Im : Real;
   end record;

end Ricemath_Mie.Constants;
