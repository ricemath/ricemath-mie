with Ada.Exceptions;
with Ada.Containers; use type Ada.Containers.Count_Type;
with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Fixtures;
with Ricemath_Mie.Floats;
with Ricemath_Mie;     use Ricemath_Mie;

package body Fixture_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   LF : constant Character := ASCII.LF;
   HT : constant Character := ASCII.HT;
   CR : constant Character := ASCII.CR;
   procedure Bad (Text : String; Line : String := "fixture") is
      Data : Fixtures.Table;
   begin
      Data := Fixtures.Parse (Text);
      pragma Unreferenced (Data);
      Assert (False, "bad table accepted");
   exception
      when E : Fixtures.Format_Error =>
         Assert
           (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), Line)
            > 0,
            "missing line");
   end Bad;
   procedure Test_Reader (T : in out Fixture) is
      pragma Unreferenced (T);
      Data : constant Fixtures.Table :=
        Fixtures.Parse
          ("# skip" & LF & "a" & HT & "b" & CR & LF & "1" & HT & LF);
      Nan  : constant Long_Float := Fixtures.Number ("NaN");
   begin
      --  Given fixture tables, reading gives the Go reader counts and fields.
      Assert (Data.Rows.Length = 1, "comment or trailing newline");
      Assert (Fixtures.Column (Data, "b") = 2, "CRLF header");
      Assert (Data.Rows.First_Element.Element (2) = "", "empty field");
      Assert (Nan /= Nan, "NaN token");
      Assert (Fixtures.Number ("inf") > Long_Float'Last, "positive infinity");
      Assert
        (Fixtures.Number ("-inf") < Long_Float'First, "negative infinity");
      Assert (Fixtures.Number ("1.25") = 1.25, "decimal parsing");
      Bad ("");
      Bad ("# comment" & LF);
      Bad ("# skip" & LF & "a" & HT & "b" & LF & "one", "line 3");
   end Test_Reader;
   generic
      type Real is digits <>;
   procedure Check_Replay (Path, Name : String);
   procedure Check_Replay (Path, Name : String) is
      package Replay is new Fixtures.Replay (Real);
      Data        : constant Fixtures.Table := Fixtures.Read_File (Path);
      Mode, Index : Natural := 0;
      Result      : Replay.Report;
      function Evaluate
        (Args : Replay.Arguments; Order : Natural; Part : String)
         return Replay.Value_Result
      is
         pragma Unreferenced (Args, Order, Part);
         Row : Fixtures.Fields;
         Got : Replay.Value_Result;
         function Field (Key : String) return String
         is (Row.Element (Fixtures.Column (Data, Key)));
      begin
         loop
            Index := Index + 1;
            Row := Data.Rows.Element (Index);
            exit when Field ("function") = Name;
         end loop;
         if Field ("error") /= "-" and Mode /= 2 then
            declare
               Text : constant String := Field ("error");
            begin
               Got.Fault := (Invalid_Input,
                 Argument_Name'Value (Text (Text'First + 13 .. Text'Last)), Bad_Size);
            end;
         elsif Field ("error") = "-" then
            Got.Re := Real (Fixtures.Number (Field ("o_re")));
            Got.Im := (if Field ("o_im") = "-" then 0.0
                       else Real (Fixtures.Number (Field ("o_im"))));
            case Mode is
               when 1 => Got.Re := Got.Re + 1.0;
               when 3 => Got.Re := Real (Fixtures.Number ("nan"));
               when 4 => Got.Im := Got.Im + 1.0;
               when 5 => Got.Fault := (No_Value, Not_Finite_Result);
               when others => null;
            end case;
         end if;
         return Got;
      end Evaluate;
   begin
      Assert
        (Natural (Data.Rows.Length)
         = (if Real'Machine_Mantissa = 24 then 7845 else 8230),
         "Go row count");
      Assert (Fixtures.Column (Data, "function") = 1, "column lookup");
      --  Given both precisions, replay accepts oracle values and rejects mutations.
      for Mutation in 0 .. (if Name = "coefficients" then 5 else 3) loop
         Mode := Mutation;
         Index := 0;
         Result := Replay.Run (Data, Name, Evaluate'Access);
         Assert
           (Result.Rows > 0 and Result.Error_Rows > 0
             and (Result.X_Rows > 0 or Mode = 5),
            "missing routes");
         Assert ((Result.Failures = 0) = (Mode = 0), "replay verdict");
         Assert
           (Mode /= 2 or else Result.Failures = Result.Error_Rows,
            "error count");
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
   generic
      type Real is digits <>;
   procedure Check_Helpers;
   procedure Check_Helpers is
      package F is new Ricemath_Mie.Floats (Real);
      Neg_Zero : constant Real := Real'Copy_Sign (0.0, -1.0);
      Inf : constant Real := Real (Fixtures.Number ("inf"));
      --  Given Go helper inputs, both precisions agree within 16 epsilon.
      Pairs : constant array (Positive range <>, 1 .. 2) of Real :=
        [[F.Sqrt (4.0), 2.0], [F.Cbrt (27.0), 3.0], [F.Cbrt (-27.0), -3.0],
         [F.Sin (0.0), 0.0], [F.Cos (0.0), 1.0], [F.Hypot (3.0, 4.0), 5.0],
         [F.Hypot (3.0E30, 4.0E30) / 5.0E30, 1.0],
         [F.Hypot (3.0E-30, 4.0E-30) / 5.0E-30, 1.0],
         [F.Cbrt (2.0**(-120)), 2.0**(-40)]];
      Checks : constant array (Positive range <>) of Boolean :=
        [F.Mantissa_Digits = Real'Machine_Mantissa,
         F.Epsilon = 2.0**(1 - Real'Machine_Mantissa),
         F.Min_Positive = 2.0**(Real'Machine_Emin - 1),
         F.From_F64 (0.1) = Real (0.1), F.To_F64 (0.5) = 0.5,
         F.Absolute (-2.5) = 2.5, Real'Copy_Sign (1.0, F.Absolute (Neg_Zero)) = 1.0,
         Real'Copy_Sign (1.0, F.Cbrt (Neg_Zero)) = -1.0,
         F.Min (F.NaN, 2.0) = 2.0, F.Max (F.NaN, 2.0) = 2.0,
         F.Is_NaN (F.Min (2.0, F.NaN)), F.Is_NaN (F.Max (2.0, F.NaN)),
         Real'Copy_Sign (1.0, F.Min (0.0, Neg_Zero)) = -1.0,
         Real'Copy_Sign (1.0, F.Max (0.0, Neg_Zero)) = -1.0,
         F.Min (1.0, 2.0) = 1.0, F.Max (1.0, 2.0) = 2.0,
         F.Is_Finite (1.0), not F.Is_Finite (F.NaN), not F.Is_Finite (Inf),
         F.Is_NaN (F.Cos (F.NaN)), F.Is_NaN (F.Hypot (F.NaN, 1.0)),
         F.Is_NaN (F.Sqrt (-1.0)), F.Is_NaN (F.Sin (Inf)),
         F.Hypot (Inf, F.NaN) > Real'Last];
   begin
      for I in Pairs'Range (1) loop
         Assert (abs (Pairs (I, 1) - Pairs (I, 2)) <= 16.0 * F.Epsilon * abs Pairs (I, 2),
                 "helper value" & I'Image);
      end loop;
      for I in Checks'Range loop
         Assert (Checks (I), "helper property" & I'Image);
      end loop;
   end Check_Helpers;
   procedure Helpers_Float is new Check_Helpers (Float);
   procedure Helpers_Long is new Check_Helpers (Long_Float);
   procedure Test_Helpers (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Helpers_Float;
      Helpers_Long;
   end Test_Helpers;
   procedure Add_Tests (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Float helpers", Test_Helpers'Access));
      Suite.Add_Test (Caller.Create ("Fixture reader", Test_Reader'Access));
      Suite.Add_Test
        (Caller.Create ("Replay both precisions", Test_Replay'Access));
   end Add_Tests;
end Fixture_Tests;
