with Ada.Exceptions;
with Ada.Containers; use type Ada.Containers.Count_Type;
with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Fixtures;
with Ricemath_Mie.Floats;
with Ricemath_Mie; use Ricemath_Mie;
package body Fixture_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   procedure Test_Reader (T : in out Fixture) is
      pragma Unreferenced (T);
      Data : constant Fixtures.Table := Fixtures.Parse
        ("# skip" & ASCII.LF & "a" & ASCII.HT & "b" & ASCII.CR & ASCII.LF
         & "1" & ASCII.HT & ASCII.LF);
   begin
      --  Given comments and empty cells, parsing keeps columns and rows.
      Assert (Data.Rows.Length = 1 and Fixtures.Column (Data, "b") = 2, "reader shape");
      Assert (Data.Rows.First_Element.Element (2) = "", "empty field");
      Assert (Fixtures.Number ("1.25") = 1.25, "decimal parsing");
      declare
         Bad : constant Fixtures.Table := Fixtures.Parse
           ("# skip" & ASCII.LF & "a" & ASCII.HT & "b" & ASCII.LF & "one");
      begin
         Assert (Bad.Rows.Is_Empty, "bad row accepted");
         Assert (False, "bad row accepted");
      exception
         when E : Fixtures.Format_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line 3") > 0, "missing line");
      end;
   end Test_Reader;
   generic
      type Real is digits <>;
   procedure Check (Path : String; Rows : Natural);
   procedure Check (Path : String; Rows : Natural) is
      package F is new Ricemath_Mie.Floats (Real);
      package Replay is new Fixtures.Replay (Real);
      Data : constant Fixtures.Table := Fixtures.Read_File (Path);
      Index, Mode : Natural := 0;
      Result : Replay.Report;
      function Evaluate
        (Args : Replay.Arguments; Order : Natural; Part : String) return Replay.Value_Result
      is
         pragma Unreferenced (Args, Order, Part);
         function Cell (Key : String) return String
         is (Data.Rows.Element (Index).Element (Fixtures.Column (Data, Key)));
      begin
         loop
            Index := Index + 1;
            exit when Cell ("function") = "coefficients";
         end loop;
         if Cell ("error") /= "-" then
            return (0.0, 0.0, (if Mode = 2 then (Kind => Ok) else
              (Invalid_Input, Argument_Name'Value (Cell ("error") (14 .. Cell ("error")'Last)),
               Bad_Size)));
         end if;
         return ((if Mode = 3 then F.NaN else Real (Fixtures.Number (Cell ("o_re")))
                  + (if Mode = 1 then 1.0 else 0.0)),
                 Real (Fixtures.Number (Cell ("o_im"))) + (if Mode = 4 then 1.0 else 0.0),
                 (if Mode = 5 then (No_Value, Not_Finite_Result) else (Kind => Ok)));
      end Evaluate;
      Inf : constant Real := Real (Fixtures.Number ("inf"));
      Z : constant Real := Real'Copy_Sign (0.0, -1.0);
      type Pair is array (1 .. 2) of Real;
      Pairs : constant array (Positive range <>) of Pair :=
        [[F.Sqrt (4.0), 2.0], [F.Cbrt (27.0), 3.0], [F.Cbrt (-27.0), -3.0],
         [F.Sin (0.0), 0.0], [F.Cos (0.0), 1.0], [F.Hypot (3.0, 4.0), 5.0],
         [F.Hypot (3.0E30, 4.0E30) / 5.0E30, 1.0],
         [F.Hypot (3.0E-30, 4.0E-30) / 5.0E-30, 1.0], [F.Cbrt (2.0**(-120)), 2.0**(-40)]];
      Checks : constant array (Positive range <>) of Boolean :=
        [F.Epsilon = 2.0**(1 - Real'Machine_Mantissa),
         F.Min_Positive = 2.0**(Real'Machine_Emin - 1), F.Mantissa_Digits = Real'Machine_Mantissa,
         F.From_F64 (0.1) = Real (0.1), F.To_F64 (0.5) = 0.5, F.Absolute (-2.5) = 2.5,
         Real'Copy_Sign (1.0, F.Absolute (Z)) = 1.0, Real'Copy_Sign (1.0, F.Cbrt (Z)) = -1.0,
         F.Min (F.NaN, 2.0) = 2.0, F.Max (F.NaN, 2.0) = 2.0,
         F.Is_NaN (F.Min (2.0, F.NaN)), F.Is_NaN (F.Max (2.0, F.NaN)),
         Real'Copy_Sign (1.0, F.Min (0.0, Z)) = -1.0,
         Real'Copy_Sign (1.0, F.Max (0.0, Z)) = -1.0,
         F.Min (1.0, 2.0) = 1.0, F.Max (1.0, 2.0) = 2.0, F.Is_Finite (1.0),
         not F.Is_Finite (F.NaN), not F.Is_Finite (Inf), F.Is_NaN (F.Cos (F.NaN)),
         F.Is_NaN (F.Hypot (F.NaN, 1.0)), F.Is_NaN (F.Sqrt (-1.0)), F.Is_NaN (F.Sin (Inf)),
         F.Hypot (Inf, F.NaN) > Real'Last, Fixtures.Number ("-inf") < Long_Float'First];
   begin
      --  Given each precision, the reader gives the Go count and replay rejects mutations.
      Assert (Natural (Data.Rows.Length) = Rows, "Go row count");
      for Mutation in 0 .. 5 loop
         Mode := Mutation;
         Index := 0;
         Result := Replay.Run (Data, "coefficients", Evaluate'Access);
         Assert (Result.Rows > 0 and Result.Error_Rows > 0, "missing routes");
         Assert (Result.X_Rows > 0 or Mode = 5, "missing X route");
         Assert ((Result.Failures = 0) = (Mode = 0), "replay verdict");
      end loop;
      --  Given Go helper inputs, both Ada precisions agree within 16 epsilon.
      for I in Pairs'Range loop
         Assert (abs (Pairs (I) (1) - Pairs (I) (2)) <= 16.0 * F.Epsilon * abs Pairs (I) (2),
                 "helper value" & I'Image);
      end loop;
      for I in Checks'Range loop
         Assert (Checks (I), "helper property" & I'Image);
      end loop;
   end Check;
   procedure Check_Float is new Check (Float);
   procedure Check_Long is new Check (Long_Float);
   procedure Test_Replay (T : in out Fixture) is
      pragma Unreferenced (T);
   begin
      Check_Float ("tests/fixtures/values_f32.tsv", 7845);
      Check_Long ("tests/fixtures/values.tsv", 8230);
   end Test_Replay;
   procedure Add_Tests (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Fixture reader", Test_Reader'Access));
      Suite.Add_Test (Caller.Create ("Replay and helpers, both precisions", Test_Replay'Access));
   end Add_Tests;
end Fixture_Tests;
