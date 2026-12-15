with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with GNAT.OS_Lib;
with Ada.Exceptions, Ada.Containers, Ada.Strings.Fixed;
with Fixtures, Ricemath_Mie.Floats;
use type Ada.Containers.Count_Type;
with Ricemath_Mie;     use Ricemath_Mie;

procedure Run_Tests with SPARK_Mode => Off is
   --  SPARK is off: these tests use files and floating-point arithmetic.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);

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
         Bad : Fixtures.Table;
      begin
         Bad := Fixtures.Parse ("# skip" & ASCII.LF & "a" & ASCII.HT & "b" & ASCII.LF & "one");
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
   procedure Check_Fixtures (T : in out Fixture);
   procedure Check_Fixtures (T : in out Fixture) is
      pragma Unreferenced (T);
      package F is new Ricemath_Mie.Floats (Real);
      package Replay is new Fixtures.Replay (Real);
      Data : constant Fixtures.Table := Fixtures.Read_File
        ("tests/fixtures/values" & (if Real'Machine_Mantissa = 24 then "_f32" else "") & ".tsv");
      Index, Mode : Natural := 0;
      Result : Replay.Report;
      function Evaluate (Args : Replay.Arguments; Order : Natural; Part : String)
         return Replay.Value_Result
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
              (Invalid_Input, Argument_Name'Value (Cell ("error") (Cell ("error")'First + 13 .. Cell ("error")'Last)),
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
      Assert (Natural (Data.Rows.Length) = (if Real'Machine_Mantissa = 24 then 7845 else 8230), "Go row count");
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
   end Check_Fixtures;
   procedure Replay_Float is new Check_Fixtures (Float);
   procedure Replay_Long is new Check_Fixtures (Long_Float);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("Version equals Cargo.toml", Test_Version'Access));
      S.Add_Test (Caller.Create ("Error texts equal the Rust text", Test_Errors'Access));
      S.Add_Test (Caller.Create ("Batch error text", Test_Batch'Access));
      S.Add_Test (Caller.Create ("Constants for Float", Test_Float'Access));
      S.Add_Test (Caller.Create ("Constants for Long_Float", Test_Long'Access));
      S.Add_Test (Caller.Create ("Fixture reader", Test_Reader'Access));
      S.Add_Test (Caller.Create ("Replay and helpers Float", Replay_Float'Access));
      S.Add_Test (Caller.Create ("Replay and helpers Long_Float", Replay_Long'Access));
      return S;
   end Suite;

   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : constant AUnit.Status := Runner (Reporter);
   use type AUnit.Status;
begin
   if Status /= AUnit.Success then
      GNAT.OS_Lib.OS_Exit (1);
   end if;
end Run_Tests;
