with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Mie;     use Ricemath_Mie;
with Ricemath_Mie.Constants;

package body Ricemath_Mie_Tests is

   procedure Test_Version (T : in out Fixture) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      --  The gate runs from the repository root.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 10
              and then Line (Line'First .. Line'First + 9) = "version = "
            then
               Assert (Line = "version = """ & Version & """",
                       "version differs: " & Line);
               Found := True;
               exit;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "no version line in Cargo.toml");
   end Test_Version;

   procedure Check (E : Error; Expected : String) is
   begin
      Assert (Message (E) = Expected, "got: " & Message (E));
   end Check;

   procedure Test_Errors (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Check ((Invalid_Input, X, Bad_Size),
             "invalid input x: must be finite and between 2^-20 and 1e4");
      Check ((Invalid_Input, M, Bad_Index),
             "invalid input m: both parts must be finite and at least 0, "
             & "the modulus greater than 0 and at most 1000");
      Check ((Invalid_Input, Mu, Not_Unit_Range),
             "invalid input mu: must be finite and between -1 and 1");
      Check ((Invalid_Input, Radius, Not_Positive),
             "invalid input radius: must be finite and greater than 0");
      Check ((Invalid_Input, A, Not_Nonnegative),
             "invalid input a: must be finite and at least 0");
      Check ((Invalid_Input, Work, Work_Too_Short),
             "invalid input work: is shorter than the stated rule "
             & "(see work_len)");
      Check ((No_Value, Why => Not_Finite_Result),
             "no value: the result is not a finite value of the type");
      Check ((No_Value, Why => All_Weights_Zero),
             "no value: all weights are zero");
      Check ((No_Value, Why => Order_Overflow),
             "no value: series order exceeds u32");
   end Test_Errors;

   procedure Test_Batch (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Assert (Message (Batch_Error'(Batch_Out, 3, 2))
              = "length mismatch for out: expected 3, got 2",
              "batch text");
   end Test_Batch;

   generic
      type Real is digits <>;
   procedure Check_Constants;

   procedure Check_Constants is
      package C is new Ricemath_Mie.Constants (Real);
   begin
      Assert (C.Min_Size_Parameter = Real (1.0 / 1_048_576.0), "min size");
      Assert (C.Max_Size_Parameter = Real (1.0E4), "max size");
      Assert (C.Max_Index_Modulus = Real (1_000.0), "max index");
   end Check_Constants;

   procedure Check_Float is new Check_Constants (Float);
   procedure Check_Long is new Check_Constants (Long_Float);

   procedure Test_Float (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Check_Float;
   end Test_Float;

   procedure Test_Long (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Check_Long;
   end Test_Long;

end Ricemath_Mie_Tests;
