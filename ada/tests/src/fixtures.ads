with Ada.Containers.Indefinite_Vectors;
with Ricemath_Mie;

package Fixtures
  with SPARK_Mode => Off
is
   --  SPARK is off: test helpers allocate tables and use IEEE values.
   package Field_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Fields is Field_Vectors.Vector;
   use type Field_Vectors.Vector;
   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, Fields);
   type Table is record
      Columns : Fields;
      Rows    : Row_Vectors.Vector;
   end record;
   Format_Error : exception;
   function Parse (Text : String) return Table;
   function Read_File (Path : String) return Table;
   function Column (Data : Table; Name : String) return Positive;
   function Number (Text : String) return Long_Float;
   type Optional_Value (Present : Boolean := False) is record
      case Present is
         when True =>
            Value : Long_Float;

         when False =>
            null;
      end case;
   end record;
   function Optional_Number (Text : String) return Optional_Value;
   function Within (Difference, Bound : Long_Float) return Boolean;

   generic
      type Real is digits <>;
   package Replay is
      type Arguments is array (Positive range <>) of Real;
      type Value_Result is record
         Re, Im : Real := 0.0;
         Fault  : Ricemath_Mie.Error;
      end record;
      type Report is record
         Rows, Error_Rows, X_Rows, Failures : Natural := 0;
         Worst                              : Long_Float := 0.0;
      end record;
      --  Run checks every selected row through routes O and X. Failures are
      --  counted, so callers must assert Failures = 0 as well as row counts.
      function Run
        (Data     : Table;
         Name     : String;
         Evaluate :
           not null access function
             (Args : Arguments; Order : Natural; Part : String)
              return Value_Result) return Report;
   end Replay;
end Fixtures;
