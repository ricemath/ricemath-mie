with Ada.Exceptions;
with Ada.Containers;
use type Ada.Containers.Count_Type;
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
      Assert (Data.Rows.Is_Empty, "bad table accepted");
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
         if Field ("error") /= "-" then
            declare
               Text : constant String := Field ("error");
            begin
               if Mode /= 2 then
                  Got.Fault :=
                    (Invalid_Input,
                     Argument_Name'Value (Text (Text'First + 13 .. Text'Last)),
                     Bad_Size);
               end if;
            end;
         else
            Got.Re := Real (Fixtures.Number (Field ("o_re")));
            if Field ("o_im") /= "-" then
               Got.Im := Real (Fixtures.Number (Field ("o_im")));
            end if;
            if Mode = 1 then
               Got.Re := Got.Re + 1.0;
            elsif Mode = 3 then
               Got.Re := Real (Fixtures.Number ("nan"));
            elsif Mode = 4 then
               Got.Im := Got.Im + 1.0;
            elsif Mode = 5 then
               Got.Fault := (No_Value, Not_Finite_Result);
            end if;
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
      procedure Near (Got, Want : Real) is
      begin
         Assert (abs (Got - Want) <= 16.0 * F.Epsilon * abs Want,
                 "elementary helper differs from Go test value");
      end Near;
      Neg_Zero : constant Real := Real'Copy_Sign (0.0, -1.0);
   begin
      --  Given Go helper inputs, both Ada precisions give the expected values.
      Assert (F.Mantissa_Digits = Real'Machine_Mantissa, "mantissa");
      Assert (F.Epsilon = 2.0**(1 - Real'Machine_Mantissa), "epsilon");
      Assert (F.Min_Positive = 2.0**(Real'Machine_Emin - 1), "normal minimum");
      Assert (F.From_F64 (0.1) = Real (0.1), "narrowing");
      Assert (F.To_F64 (0.5) = 0.5, "widening");
      Near (F.Sqrt (4.0), 2.0);
      Near (F.Cbrt (27.0), 3.0);
      Near (F.Cbrt (-27.0), -3.0);
      Near (F.Sin (0.0), 0.0);
      Near (F.Cos (0.0), 1.0);
      Near (F.Hypot (3.0, 4.0), 5.0);
      Near (F.Hypot (3.0E30, 4.0E30) / 5.0E30, 1.0);
      Near (F.Hypot (3.0E-30, 4.0E-30) / 5.0E-30, 1.0);
      Near (F.Cbrt (Real'Last) / F.Cbrt (Real'Last), 1.0);
      Near (F.Cbrt (2.0**(-120)), 2.0**(-40));
      Assert (Real'Copy_Sign (1.0, F.Cbrt (Neg_Zero)) = -1.0,
              "cube root negative zero");
      Assert (F.Is_NaN (F.Cos (F.NaN)), "cosine NaN");
      Assert (F.Is_NaN (F.Hypot (F.NaN, 1.0)), "hypot NaN");
      if Real'Machine_Mantissa = 24 then
         Assert (not F.Is_Finite (F.From_F64 (Long_Float'Last)),
                 "narrowing overflow");
         Assert (F.From_F64 (2.0**(-149)) = 2.0**(-149),
                 "narrowing subnormal");
         Assert (F.From_F64 (1.0 + 2.0**(-24)) = 1.0,
                 "narrowing even midpoint");
      end if;
      Assert (F.Absolute (-2.5) = 2.5, "absolute value");
      Assert (Real'Copy_Sign (1.0, F.Absolute (Neg_Zero)) = 1.0,
              "absolute negative zero");
      Assert (F.Min (F.NaN, 2.0) = 2.0, "min NaN first");
      Assert (F.Max (F.NaN, 2.0) = 2.0, "max NaN first");
      Assert (F.Is_NaN (F.Min (2.0, F.NaN)), "min NaN second");
      Assert (F.Is_NaN (F.Max (2.0, F.NaN)), "max NaN second");
      Assert (Real'Copy_Sign (1.0, F.Min (0.0, Neg_Zero)) = -1.0,
              "min equal returns second");
      Assert (Real'Copy_Sign (1.0, F.Max (0.0, Neg_Zero)) = -1.0,
              "max equal returns second");
      Assert (F.Min (1.0, 2.0) = 1.0 and F.Max (1.0, 2.0) = 2.0,
              "ordered min/max");
      Assert (F.Is_Finite (1.0) and not F.Is_Finite (F.NaN), "flags");
      Assert (F.Is_NaN (F.Sqrt (-1.0)), "sqrt domain");
      Assert (F.Is_NaN (F.Sin (Real (Fixtures.Number ("inf")))),
              "sine infinity");
      Assert (not F.Is_Finite (Real (Fixtures.Number ("inf"))),
              "infinity flag");
      Assert (F.Hypot (Real (Fixtures.Number ("inf")), F.NaN)
              > Real'Last, "hypot infinity before NaN");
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
