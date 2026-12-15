with Ada.Exceptions;
with Ada.Containers;
use type Ada.Containers.Count_Type;
with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Fixtures;
with Ricemath_Mie;

package body Fixture_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);

   procedure Test_Tables (T : in out Fixture) is
      pragma Unreferenced (T);
      procedure Check (Name : String; Expected : Natural) is
         Table : constant Fixtures.Table := Fixtures.Read_File (Name);
      begin
         Assert (Natural (Table.Rows.Length) = Expected, Name & ": row count");
         Assert (Fixtures.Column (Table, "function") = 1, "column lookup");
      end Check;
   begin
      --  Given each table, reading it gives the Go TestFixtureTables count.
      Check ("tests/fixtures/values.tsv", 8230);
      Check ("tests/fixtures/values_f32.tsv", 7845);
   end Test_Tables;

   procedure Test_Bad_Row (T : in out Fixture) is
      pragma Unreferenced (T);
      Table : Fixtures.Table;
   begin
      --  Given a bad row, parsing reports its physical line number.
      Table :=
        Fixtures.Parse
          ("# comment" & ASCII.LF & "a" & ASCII.HT & "b" & ASCII.LF & "one");
      Assert (Table.Rows.Is_Empty, "bad row accepted");
      Assert (False, "bad row accepted");
   exception
      when E : Fixtures.Format_Error =>
         Assert
           (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line 3")
            > 0,
            "missing line number");
   end Test_Bad_Row;

   procedure Test_Fields (T : in out Fixture) is
      pragma Unreferenced (T);
      Table : constant Fixtures.Table :=
        Fixtures.Parse
          ("# comment"
           & ASCII.LF
           & "a"
           & ASCII.HT
           & "b"
           & ASCII.LF
           & "1"
           & ASCII.HT
           & ASCII.LF
           & "# skip"
           & ASCII.LF);
      Row   : constant Fixtures.Fields := Table.Rows.First_Element;
      Nan   : constant Long_Float := Fixtures.Number ("NaN");
   begin
      --  Given empty fields and IEEE tokens, parsing preserves their meaning.
      Assert (Table.Rows.Length = 1, "comment or trailing newline");
      Assert (Row.Element (2) = "", "empty field lost");
      Assert (Nan /= Nan, "NaN token");
      Assert (Fixtures.Number ("inf") > Long_Float'Last, "positive infinity");
      Assert
        (Fixtures.Number ("-inf") < Long_Float'First, "negative infinity");
      Assert (not Fixtures.Optional_Number ("-").Present, "missing marker");
      Assert (Fixtures.Optional_Number ("0").Value = 0.0, "optional zero");
   end Test_Fields;

   procedure Test_Bounds (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      --  Given replay boundaries, exact bounds pass and NaN cannot pass.
      Assert (Fixtures.Within (1.0, 1.0), "inclusive bound");
      Assert (not Fixtures.Within (1.0, 0.0), "mutation accepted");
      Assert
        (not Fixtures.Within (Fixtures.Number ("nan"), 1.0), "NaN accepted");
   end Test_Bounds;

   generic
      type Real is digits <>;
   procedure Check_Replay (Path, Name : String);

   procedure Check_Replay (Path, Name : String) is
      package Replay is new Fixtures.Replay (Real);
      Data     : constant Fixtures.Table := Fixtures.Read_File (Path);
      Selected : Fixtures.Table;
      Mutate   : Natural := 0;
      Index    : Natural := 0;
      Result   : Replay.Report;
      function Evaluate
        (Args : Replay.Arguments; Order : Natural; Part : String)
         return Replay.Value_Result
      is
         pragma Unreferenced (Args, Order, Part);
         Row : Fixtures.Fields;
         function Field (Key : String) return String
         is (Row.Element (Fixtures.Column (Data, Key)));
         use Ricemath_Mie;
      begin
         Index := Index + 1;
         Row := Selected.Rows.Element (Index);
         if Field ("error") /= "-" then
            declare
               Text : constant String := Field ("error");
               Name : constant Argument_Name :=
                 Argument_Name'Value (Text (Text'First + 13 .. Text'Last));
            begin
               if Mutate = 2 then
                  return (0.0, 0.0, (Kind => Ok));
               end if;
               return (0.0, 0.0, (Invalid_Input, Name, Bad_Size));
            end;
         end if;
         return
           ((if Mutate = 3
             then Real (Fixtures.Number ("nan"))
             else
               Real (Fixtures.Number (Field ("o_re")))
               + (if Mutate = 1 then 1.0 else 0.0)),
            (if Field ("o_im") = "-"
             then 7.0
             else Real (Fixtures.Number (Field ("o_im")))),
            (Kind => Ok));
      end Evaluate;
   begin
      --  Given oracle replay, both precisions pass; a wrong result must fail.
      Selected.Columns := Data.Columns;
      for Row of Data.Rows loop
         if Row.Element (Fixtures.Column (Data, "function")) = Name then
            Selected.Rows.Append (Row);
         end if;
      end loop;
      Result := Replay.Run (Selected, Name, Evaluate'Access);
      Assert
        (Result.Rows > 0 and Result.Error_Rows > 0 and Result.X_Rows > 0,
         "missing replay routes");
      Assert (Result.Failures = 0, "oracle replay rejected");
      Mutate := 1;
      Index := 0;
      Result := Replay.Run (Selected, Name, Evaluate'Access);
      Assert (Result.Failures > 0, "replay accepted wrong output");
      Mutate := 2;
      Index := 0;
      Result := Replay.Run (Selected, Name, Evaluate'Access);
      Assert
        (Result.Failures = Result.Error_Rows,
         "replay accepted missing input errors");
   end Check_Replay;

   procedure Replay_Float is new Check_Replay (Float);
   procedure Replay_Long is new Check_Replay (Long_Float);

   procedure Test_Replay (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Replay_Float ("tests/fixtures/values_f32.tsv", "size_parameter");
      Replay_Long ("tests/fixtures/values.tsv", "size_parameter");
      Replay_Float ("tests/fixtures/values_f32.tsv", "coefficients");
      Replay_Long ("tests/fixtures/values.tsv", "coefficients");
   end Test_Replay;

   procedure Test_Parse_Errors (T : in out Fixture) is
      pragma Unreferenced (T);
      procedure Bad_Table (Text : String) is
         Data : Fixtures.Table;
      begin
         Data := Fixtures.Parse (Text);
         Assert (Data.Rows.Is_Empty, "malformed table accepted");
         Assert (False, "malformed table accepted");
      exception
         when Fixtures.Format_Error =>
            null;
      end Bad_Table;
      procedure Bad_Number (Text : String) is
         Value : Long_Float;
      begin
         Value := Fixtures.Number (Text);
         Assert (Value /= Value, "malformed number accepted");
         Assert (False, "malformed number accepted");
      exception
         when Fixtures.Format_Error =>
            null;
      end Bad_Number;
   begin
      --  Given missing headers or bad numbers, parsing raises Format_Error.
      Bad_Table ("");
      Bad_Table ("# comment" & ASCII.LF);
      Bad_Table ("a" & ASCII.LF & "1" & ASCII.HT & "2");
      Bad_Number ("");
      Bad_Number ("-");
      Bad_Number ("bad");
      Assert (Fixtures.Number ("1.25") = 1.25, "decimal parsing");
   end Test_Parse_Errors;

   procedure Add_Tests (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test
        (Caller.Create ("Fixture parse failures", Test_Parse_Errors'Access));
      Suite.Add_Test
        (Caller.Create ("Fixture row counts", Test_Tables'Access));
      Suite.Add_Test
        (Caller.Create ("Fixture bad row line", Test_Bad_Row'Access));
      Suite.Add_Test
        (Caller.Create ("Fixture fields and numbers", Test_Fields'Access));
      Suite.Add_Test
        (Caller.Create ("Replay bound rules", Test_Bounds'Access));
      Suite.Add_Test
        (Caller.Create
           ("Replay both precisions and mutations", Test_Replay'Access));
   end Add_Tests;
end Fixture_Tests;
