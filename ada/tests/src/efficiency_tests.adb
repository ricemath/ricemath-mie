with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Fixtures;
with Ricemath_Mie.Efficiency;
with Ricemath_Mie; use Ricemath_Mie;

package body Efficiency_Tests with SPARK_Mode => Off is
   --  SPARK is off: the tests use files and floating-point arithmetic.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);

   generic
      type Real is digits <>;
   package Checks is
      procedure Replay (T : in out Fixture);
      procedure Rust_Tests (T : in out Fixture);
   end Checks;

   package body Checks is
      package E is new Ricemath_Mie.Efficiency (Real);
      package R is new Fixtures.Replay (Real);
      Suffix : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32" else "");
      Buffer : E.Complex_Array (1 .. 20_350);
      Mode   : Natural := 0;

      function Run (Id : Natural; X, Re, Im : Real) return R.Value_Result is
         Y : Real := 0.0;
         F : Error;
      begin
         case Id is
            when 0      => E.Q_Ext (X, (Re, Im), Buffer, Y, F);
            when 1      => E.Q_Sca (X, (Re, Im), Buffer, Y, F);
            when 2      => E.Q_Abs (X, (Re, Im), Buffer, Y, F);
            when others => E.Single_Scattering_Albedo (X, (Re, Im), Buffer, Y, F);
         end case;
         return (Y, 0.0, F);
      end Run;

      function Evaluate
        (Args : R.Arguments; Order : Natural; Part : String)
         return R.Value_Result
      is
         pragma Unreferenced (Order, Part);
      begin
         return Run (Mode, Args (1), Args (2), Args (3));
      end Evaluate;

      procedure Replay (T : in out Fixture) is
         pragma Unreferenced (T);
         Data : constant Fixtures.Table :=
           Fixtures.Read_File ("tests/fixtures/values" & Suffix & ".tsv");
      begin
         --  Given the fixture rows, every row passes at its tolerance.
         for Id in 0 .. 2 loop
            Mode := Id;
            declare
               Name   : constant String :=
                 (case Id is
                    when 0 => "q_ext",
                    when 1 => "q_sca",
                    when others => "q_abs");
               Report : constant R.Report :=
                 R.Run (Data, Name, Evaluate'Access);
            begin
               Assert (Report.Rows = (if Suffix = "_f32" and Id = 2 then 103 else 126), Name & " rows");
               Assert (Report.Error_Rows > 0, Name & " error rows");
               Assert (Report.Failures = 0, Name & " failures");
            end;
         end loop;
      end Replay;

      procedure Rust_Tests (T : in out Fixture) is
         pragma Unreferenced (T);
         Eps  : constant Real := 2.0**(1 - Real'Machine_Mantissa);
         Got  : R.Value_Result;
         Last : Real;
      begin
         --  Given a real index, absorption is zero up to rounding.
         Got := Run (2, 1.0, 1.5, 0.0);
         Assert (Got.Fault.Kind = Ok and abs Got.Re < 100.0 * Eps, "abs");
         --  Given a large sphere, extinction approaches 2.
         Got := Run (0, 1000.0, 1.33, 0.0);
         Assert (Got.Fault.Kind = Ok and abs (Got.Re - 2.0) < 0.05, "paradox");
         --  Given a small sphere, scattering follows the Rayleigh limit.
         Got := Run (1, 0.001, 1.5, 0.0);
         Last := 8.0 / 3.0 * 1.0E-12 * (1.25 / 4.25) ** 2;
         Assert (Got.Fault.Kind = Ok and abs (Got.Re - Last) < 1.0E-3 * Last,
                 "rayleigh");
         --  Given an absorbing index, ext = sca + abs.
         declare
            Q : constant R.Value_Result := Run (0, 2.0, 1.5, 0.1);
            S : constant R.Value_Result := Run (1, 2.0, 1.5, 0.1);
            A : constant R.Value_Result := Run (2, 2.0, 1.5, 0.1);
         begin
            Assert (abs (Q.Re - S.Re - A.Re) < 100.0 * Eps * Q.Re, "energy");
         end;
         --  Given an absorbing index, the albedo lies in [0, 1].
         Got := Run (3, 1.0, 1.5, 0.1);
         Assert (Got.Fault.Kind = Ok and Got.Re in 0.0 .. 1.0, "albedo");
         --  Given m = 1, the albedo has no value.
         Got := Run (3, 1.0, 1.0, 0.0);
         Assert (Got.Fault.Kind = No_Value, "albedo m=1");
         --  Given a bad x or m, the error names it; x is checked first.
         for Id in 0 .. 3 loop
            Got := Run (Id, 0.0, -1.0, 0.0);
            Assert (Got.Fault.Kind = Invalid_Input and then Got.Fault.Name = X,
                    "x first");
            Got := Run (Id, 1.0, -1.0, 0.0);
            Assert (Got.Fault.Kind = Invalid_Input and then Got.Fault.Name = M,
                    "m second");
         end loop;
         --  Given a short work buffer, the error names work.
         declare
            Short : E.Complex_Array (1 .. 2);
            Y     : Real;
            F     : Error;
         begin
            E.Q_Ext (1.0, (1.5, 0.0), Short, Y, F);
            Assert (F.Kind = Invalid_Input and then F.Name = Work, "work");
         end;
      end Rust_Tests;
   end Checks;

   package Single is new Checks (Float);
   package Double is new Checks (Long_Float);

   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Efficiency replay Float", Single.Replay'Access));
      Suite.Add_Test (Caller.Create ("Efficiency replay Long_Float", Double.Replay'Access));
      Suite.Add_Test (Caller.Create ("Efficiency Rust tests Float", Single.Rust_Tests'Access));
      Suite.Add_Test (Caller.Create ("Efficiency Rust tests Long_Float", Double.Rust_Tests'Access));
   end Add_To;
end Efficiency_Tests;
