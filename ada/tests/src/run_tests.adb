with Ada.Text_IO;
with Coefficient_Tests;
with Ada.Numerics;
with Ricemath_Mie.Amplitude, Ricemath_Mie.Asymmetry, Ricemath_Mie.Backscatter;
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


   generic
      type Real is digits <>;
   procedure Check_Fixtures (T : in out Fixture);
   procedure Check_Fixtures (T : in out Fixture) is
      pragma Unreferenced (T);
      Sample : constant Fixtures.Table := Fixtures.Parse
        ("# skip" & ASCII.LF & "a" & ASCII.HT & "b" & ASCII.CR & ASCII.LF
         & "1" & ASCII.HT & ASCII.LF);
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
         [F.Hypot (3.0E30, 4.0E30) / 5.0E30, 1.0]];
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
      --  Given comments and empty cells, parsing keeps columns and rows.
      Assert (Sample.Rows.Length = 1 and Fixtures.Column (Sample, "b") = 2, "reader shape");
      Assert (Sample.Rows.First_Element.Element (2) = "", "empty field");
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
   generic
      type Real is digits <>;
   package Series is
      procedure Check (T : in out Fixture);
   end Series;
   package body Series is
      package A is new Ricemath_Mie.Amplitude (Real); package G is new Ricemath_Mie.Asymmetry (Real); package B is new Ricemath_Mie.Backscatter (Real);
      package R is new Fixtures.Replay (Real); use A.Kernel; package F renames A.Kernel.F;
      package Wide is new Ricemath_Mie.Floats (Long_Float);
      Suffix : constant String := (if Real'Machine_Mantissa = 24 then "_f32" else "");
      Data : constant Fixtures.Table := Fixtures.Read_File ("tests/fixtures/values" & Suffix & ".tsv");
      W : A.Complex_Array (1 .. 20_350); U : G.Complex_Array (1 .. 20_350); V : B.Complex_Array (1 .. 20_350);
      Mode : Natural := 0; Last : Natural := W'Last; type Reals is array (Positive range <>) of Real;
      function Invoke (Id : Natural; X, Re, Im : Real; Mu : Real := 0.0) return R.Value_Result is
         Z : A.Complex := (0.0, 0.0); Y : Real := 0.0; E : Error;
      begin
         case Id is
            when 0 => A.Amplitude_S1 (X, (Re, Im), Mu, W (1 .. Last), Z, E);
            when 1 => A.Amplitude_S2 (X, (Re, Im), Mu, W (1 .. Last), Z, E);
            when 2 => G.Asymmetry (X, G.Complex'(Re, Im), U (1 .. Last), Y, E);
            when 3 => G.Q_Pr (X, G.Complex'(Re, Im), U (1 .. Last), Y, E);
            when 4 => B.Q_Back (X, B.Complex'(Re, Im), V (1 .. Last), Y, E);
            when 5 => A.Forward_Amplitude (X, (Re, Im), W (1 .. Last), Z, E);
            when 6 => A.Back_Amplitude (X, (Re, Im), W (1 .. Last), Z, E);
            when 7 => A.Q_Ext_Optical_Theorem (X, (Re, Im), W (1 .. Last), Y, E);
            when others => B.Lidar_Ratio (X, B.Complex'(Re, Im), V (1 .. Last), Y, E);
         end case;
         return (if Id in 0 | 1 | 5 | 6 then (Z.Re, Z.Im, E) else (Y, 0.0, E));
      end Invoke;
      function Evaluate (Args : R.Arguments; Order : Natural; Part : String) return R.Value_Result is
         pragma Unreferenced (Order, Part);
      begin return Invoke (Mode, Args (1), Args (2), Args (3), (if Args'Length = 4 then Args (4) else 0.0)); end Evaluate;
      function Value (Id : Natural; X : Real; Re : Real := 1.5; Im : Real := 0.0; Mu : Real := 0.0) return A.Complex is
         Got : constant R.Value_Result := Invoke (Id, X, Re, Im, Mu);
      begin Assert (Got.Fault.Kind = Ok, Message (Got.Fault)); return (Got.Re, Got.Im); end Value;
      procedure Close (P, Q : A.Complex; Bound : Real) is
      begin Assert (Modulus (P - Q) <= Bound, "series identity"); end Close;
      File : Ada.Text_IO.File_Type; Got : R.Value_Result; N : Natural; E : Error;
      Ext, Sca, Back, Pi : Real; S1, S2, Edge, Dipole : A.Complex;
      procedure Check (T : in out Fixture) is
         pragma Unreferenced (T);
      begin
      --  Given all generated rows, when both precisions replay, then O/X bounds and error names pass.
      for Id in 0 .. 4 loop
         Mode := Id;
         declare Name : constant String := (case Id is when 0 => "amplitude_s1", when 1 => "amplitude_s2", when 2 => "asymmetry", when 3 => "q_pr", when others => "q_back");
            Report : constant R.Report := R.Run (Data, Name, Evaluate'Access);
         begin Assert (Report.Rows = (if Id >= 2 then 126 elsif Suffix = "" then 699 elsif Id = 0 then 693 else 687)
            and Report.Error_Rows = (if Id < 2 then 15 else 12) and Report.Failures = 0, Name); end;
      end loop;
      if Suffix = "" then
         for Row of Data.Rows loop
            declare function Cell (Key : String) return String is (Row.Element (Fixtures.Column (Data, Key)));
               function Num (Key : String) return Real is (Real (Fixtures.Number (Cell (Key)))); begin
               if Cell ("function") = "q_ext" and then Cell ("error") = "-" and then Num ("a1") in 0.5 .. 100.0 then
                  Close ((4.0 * Value (0, Num ("a1"), Num ("a2"), Num ("a3"), 1.0).Re / (Num ("a1") * Num ("a1")), 0.0), (Num ("o_re"), 0.0), 1.0E-10 * abs Num ("o_re"));
               end if;
            end; end loop;
      end if;
      --  Given supplemental rows, when angle-free and lidar functions run, then each row meets its bound or named error.
      for Lidar in Boolean loop
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/" & (if Lidar then "lidar_ratio" else "edge_amplitudes") & Suffix & ".tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare Line : constant String := Ada.Text_IO.Get_Line (File); begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  declare Row : constant Fixtures.Fields := Fixtures.Parse (Line).Columns;
                     function Num (I : Positive) return Long_Float is (if Row.Element (I) = "-" then 0.0 else Fixtures.Number (Row.Element (I)));
                     Kind : constant String := Row.Element (5); Id : constant Natural := (if Lidar then 8 elsif Row.Element (1) = "forward_amplitude" then 5 elsif Row.Element (1) = "back_amplitude" then 6 else 7);
                  begin
                     Last := W'Last;
                     if Kind = "work" then Last := 0; elsif Kind = "InvalidInput:work" then A.Shared.Work_Len (Real (Num (2)), Last, E); Last := Last - 1; end if;
                     Got := Invoke (Id, Real (Num (2)), Real (Num (3)), Real (Num (4)));
                     if Kind = "-" then Assert (Got.Fault.Kind = Ok, "extra value");
                        Assert (Wide.Hypot (Long_Float (Got.Re) - Num (6), Long_Float (Got.Im) - (if Lidar then 0.0 else Num (7)))
                           <= Long_Float (F.Epsilon) * Num (8) * Num ((if Lidar then 7 else 9)), "extra bound");
                     elsif Kind = "NoValue" then Assert (Got.Fault.Kind = No_Value, "zero backscatter"); else
                        Assert (Got.Fault.Kind = Invalid_Input and then Got.Fault.Name = Argument_Name'Value ((if Lidar then Kind (Kind'First + 13 .. Kind'Last) else Kind)), "extra error"); end if;
                  end;
               end if;
            end; end loop; Ada.Text_IO.Close (File);
      end loop; Last := W'Last; Pi := Real (Long_Float'(Ada.Numerics.Pi));
      --  Given real and absorbing spheres, when evaluated, then bounds, angular endpoints, pressure and optical identities hold.
      for X of Reals'[0.001, 0.5, 5.0, 50.0, 500.0] loop
         for M of A.Complex_Array'[(1.33, 0.0), (1.5, 0.01), (0.2, 3.0), (10.0, 10.0)] loop
            Assert (abs Value (2, X, M.Re, M.Im).Re <= 1.0 and Value (4, X, M.Re, M.Im).Re >= 0.0, "physical bounds");
            if X in 0.5 .. 50.0 then
            for Mu of Reals'[1.0, -1.0] loop
               S1 := Value (0, X, M.Re, M.Im, Mu); S2 := Value (1, X, M.Re, M.Im, Mu); Edge := Value ((if Mu = 1.0 then 5 else 6), X, M.Re, M.Im);
               Close (S1, Scale (S2, Mu), 4.0 * F.Epsilon * Modulus (S1)); Close (S1, Edge, 64.0 * F.Epsilon * Modulus (Edge));
            end loop;
            A.Shared.Terms (X, N, E); Ext := 0.0; Sca := 0.0;
            for I in 1 .. N loop Ext := Ext + Real (2 * I + 1) * (W (I).Re + W (N + I).Re); Sca := Sca + Real (2 * I + 1) * (Norm_Sqr (W (I)) + Norm_Sqr (W (N + I))); end loop;
            Ext := 2.0 * Ext / (X * X); Sca := 2.0 * Sca / (X * X); Back := Value (4, X, M.Re, M.Im).Re;
            Close (Value (7, X, M.Re, M.Im), (Ext, 0.0), 64.0 * F.Epsilon * Ext);
            Close (Value (3, X, M.Re, M.Im), (Ext - Value (2, X, M.Re, M.Im).Re * Sca, 0.0), 64.0 * F.Epsilon * Ext);
            Close ((4.0 * Norm_Sqr (Edge) / (X * X), 0.0), (Back, 0.0), 64.0 * F.Epsilon * Back);
            Close (Value (8, X, M.Re, M.Im), (4.0 * Pi * Ext / Back, 0.0), 64.0 * F.Epsilon * Value (8, X, M.Re, M.Im).Re);
            end if;
         end loop; end loop;
      --  Given a dipole sphere, when evaluated, then the amplitude and efficiency limits hold.
      A.Shared.Fill_Work (0.001, (1.5, 0.0), W, N, E); Dipole := Scale (W (1), 1.5); Sca := 0.0;
      for I in 1 .. N loop Sca := Sca + Real (2 * I + 1) * (Norm_Sqr (W (I)) + Norm_Sqr (W (N + I))); end loop; Sca := 2.0 * Sca / (Real'(0.001) * 0.001);
      for Mu of Reals'[0.5, 0.0, -0.5] loop Close (Value (0, 0.001, Mu => Mu), Dipole, 1.0E-5 * Modulus (Dipole)); Close (Value (1, 0.001, Mu => Mu), Scale (Dipole, Mu), 1.0E-5 * Modulus (Dipole)); end loop;
      Assert (abs Value (2, 0.001).Re < 1.0E-5 and abs (Value (4, 0.001).Re / Sca - 1.5) < 1.0E-4, "dipole efficiencies");
      Assert (abs (Value (8, 0.001, 1.33).Re - 8.0 * Pi / 3.0) < 1.0E-5 * Value (8, 0.001, 1.33).Re and Value (2, 100.0, 1.33).Re > 0.5, "dipole lidar and forward peak");
      --  Given simultaneous faults and short buffers, when called, then argument order holds without writes.
      for Id in 0 .. 8 loop
         for Fault in 0 .. 3 loop
            Last := 0; if Fault = 3 then A.Shared.Work_Len (1.0, Last, E); Last := Last - 1; end if; W := [others => (7.0, 7.0)]; Got := Invoke (Id, (if Fault = 0 then F.NaN else 1.0), (if Fault < 2 then -1.0 else 1.5), 0.0, (if Fault < 3 then 1.5 else 0.0));
            Assert (Got.Fault.Kind = Invalid_Input and then Got.Fault.Name = (if Fault = 0 then X elsif Fault = 1 then M elsif Fault = 2 and Id < 2 then Mu else Work) and then W (1).Re = 7.0, "error order");
         end loop;
      end loop;
      end Check;
   end Series;
   package Series_Float is new Series (Float);
   package Series_Long is new Series (Long_Float);
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("Version equals Cargo.toml", Test_Version'Access));
      S.Add_Test (Caller.Create ("Error texts equal the Rust text", Test_Errors'Access));
      S.Add_Test (Caller.Create ("Batch error text", Test_Batch'Access));
      S.Add_Test (Caller.Create ("Constants for Float", Test_Float'Access));
      S.Add_Test (Caller.Create ("Constants for Long_Float", Test_Long'Access));
      S.Add_Test (Caller.Create ("Replay and helpers Float", Replay_Float'Access));
      S.Add_Test (Caller.Create ("Replay and helpers Long_Float", Replay_Long'Access));
      S.Add_Test (Caller.Create ("Series Float", Series_Float.Check'Access));
      S.Add_Test (Caller.Create ("Series Long_Float", Series_Long.Check'Access));
      Coefficient_Tests.Add_To (S);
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
