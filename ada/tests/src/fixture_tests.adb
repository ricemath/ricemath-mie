with Ada.Exceptions;
with Ada.Containers;
use type Ada.Containers.Count_Type;
with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Fixtures;
with Ricemath_Mie;     use Ricemath_Mie;

package body Fixture_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);

   procedure Bad (Text : String; Line : String := "") is
      Data : Fixtures.Table;
   begin
      Data := Fixtures.Parse (Text);
      Assert (Data.Rows.Is_Empty, "bad table accepted");
      Assert (False, "bad table accepted");
   exception
      when E : Fixtures.Format_Error =>
         Assert
           (Line = ""
            or else Ada.Strings.Fixed.Index
                      (Ada.Exceptions.Exception_Message (E), Line)
                    > 0,
            "missing line");
   end Bad;

   procedure Test_Reader (T : in out Fixture) is
      pragma Unreferenced (T);
      Data : constant Fixtures.Table :=
        Fixtures.Parse
          ("# skip"
           & ASCII.LF
           & "a"
           & ASCII.HT
           & "b"
           & ASCII.CR
           & ASCII.LF
           & "1"
           & ASCII.HT
           & ASCII.LF);
      Nan  : constant Long_Float := Fixtures.Number ("NaN");
      procedure Check (Path : String; Rows : Natural) is
         Table : constant Fixtures.Table := Fixtures.Read_File (Path);
      begin
         Assert (Natural (Table.Rows.Length) = Rows, Path & ": row count");
         Assert (Fixtures.Column (Table, "function") = 1, "column lookup");
      end Check;
   begin
      --  Given fixture tables, reading gives the Go reader counts and fields.
      Check ("tests/fixtures/values.tsv", 8230);
      Check ("tests/fixtures/values_f32.tsv", 7845);
      Assert (Data.Rows.Length = 1, "comment or trailing newline");
      Assert (Fixtures.Column (Data, "b") = 2, "CRLF header");
      Assert (Data.Rows.First_Element.Element (2) = "", "empty field");
      Assert (Nan /= Nan, "NaN token");
      Assert (Fixtures.Number ("inf") > Long_Float'Last, "positive infinity");
      Assert
        (Fixtures.Number ("-inf") < Long_Float'First, "negative infinity");
      Assert (Fixtures.Number ("1.25") = 1.25, "decimal parsing");
      Bad ("");
      Bad ("# comment" & ASCII.LF);
      Bad
        ("# skip" & ASCII.LF & "a" & ASCII.HT & "b" & ASCII.LF & "one",
         "line 3");
      for Text of Fixtures.Fields'(Data.Rows.First_Element) loop
         begin
            declare
               Value : constant Long_Float := Fixtures.Number (Text);
            begin
               Assert (Text = "1" and Value = 1.0, "bad number accepted");
            end;
         exception
            when Fixtures.Format_Error =>
               Assert (Text = "", "valid number rejected");
         end;
      end loop;
   end Test_Reader;

   generic
      type Real is digits <>;
   procedure Check_Replay (Path, Name : String);

   procedure Check_Replay (Path, Name : String) is
      package Replay is new Fixtures.Replay (Real);
      Data        : constant Fixtures.Table := Fixtures.Read_File (Path);
      Selected    : Fixtures.Table;
      Mode, Index : Natural := 0;
      Result      : Replay.Report;
      function Evaluate
        (Args : Replay.Arguments; Order : Natural; Part : String)
         return Replay.Value_Result
      is
         pragma Unreferenced (Args, Order, Part);
         function Field (Key : String) return String
         is (Selected.Rows.Element (Index).Element
               (Fixtures.Column (Data, Key)));
      begin
         Index := Index + 1;
         if Field ("error") /= "-" then
            declare
               Text : constant String := Field ("error");
               Name : constant Argument_Name :=
                 Argument_Name'Value (Text (Text'First + 13 .. Text'Last));
            begin
               return
                 (0.0,
                  0.0,
                  (if Mode = 2
                   then Error'(Kind => Ok)
                   else (Invalid_Input, Name, Bad_Size)));
            end;
         end if;
         return
           ((if Mode = 3
             then Real (Fixtures.Number ("nan"))
             else
               Real (Fixtures.Number (Field ("o_re")))
               + (if Mode = 1 then 1.0 else 0.0)),
            (if Field ("o_im") = "-"
             then 7.0
             else Real (Fixtures.Number (Field ("o_im")))),
            (Kind => Ok));
      end Evaluate;
   begin
      Selected.Columns := Data.Columns;
      for Row of Data.Rows loop
         if Row.Element (Fixtures.Column (Data, "function")) = Name then
            Selected.Rows.Append (Row);
         end if;
      end loop;
      --  Given both precisions, replay accepts oracle values and rejects mutations.
      for Mutation in 0 .. 3 loop
         Mode := Mutation;
         Index := 0;
         Result := Replay.Run (Selected, Name, Evaluate'Access);
         Assert
           (Result.Rows > 0 and Result.Error_Rows > 0 and Result.X_Rows > 0,
            "missing routes");
         Assert
           ((if Mode = 0
             then Result.Failures = 0
             elsif Mode = 2
             then Result.Failures = Result.Error_Rows
             else Result.Failures > 0),
            "replay verdict");
      end loop;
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

   procedure Add_Tests (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Fixture reader", Test_Reader'Access));
      Suite.Add_Test
        (Caller.Create ("Replay both precisions", Test_Replay'Access));
   end Add_Tests;
end Fixture_Tests;
