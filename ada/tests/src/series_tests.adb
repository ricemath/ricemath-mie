with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller, AUnit.Test_Fixtures;
with Fixtures, Ricemath_Mie.Amplitude, Ricemath_Mie.Asymmetry, Ricemath_Mie.Backscatter;
package body Series_Tests is
   use Ricemath_Mie;
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   generic
      type Real is digits <>;
   procedure Check (T : in out Fixture);
   procedure Check (T : in out Fixture) is
      pragma Unreferenced (T);
      package A is new Ricemath_Mie.Amplitude (Real);
      package G is new Ricemath_Mie.Asymmetry (Real);
      package B is new Ricemath_Mie.Backscatter (Real);
      package Replay is new Fixtures.Replay (Real);
      Data : constant Fixtures.Table := Fixtures.Read_File
        ("tests/fixtures/values" & (if Real'Machine_Mantissa = 24 then "_f32" else "") & ".tsv");
      Mode : Natural := 0;
      W : A.Complex_Array (1 .. 20_350);
      U : G.Complex_Array (1 .. 20_350);
      V : B.Complex_Array (1 .. 20_350);
      function Evaluate (Args : Replay.Arguments; Order : Natural; Part : String)
         return Replay.Value_Result
      is
         pragma Unreferenced (Order, Part);
         Z : A.Complex := (0.0, 0.0);
         Y : Real := 0.0;
         E : Error;
      begin
         case Mode is
            when 0 => A.Amplitude_S1 (Args (1), (Args (2), Args (3)), Args (4), W, Z, E);
            when 1 => A.Amplitude_S2 (Args (1), (Args (2), Args (3)), Args (4), W, Z, E);
            when 2 => G.Asymmetry (Args (1), (Args (2), Args (3)), U, Y, E);
            when 3 => G.Q_Pr (Args (1), (Args (2), Args (3)), U, Y, E);
            when others => B.Q_Back (Args (1), (Args (2), Args (3)), V, Y, E);
         end case;
         return (if Mode < 2 then (Z.Re, Z.Im, E) else (Y, 0.0, E));
      end Evaluate;
   begin
      --  Given all fixture rows, when each precision replays, then O/X bounds and error names pass.
      for I in 0 .. 4 loop
         Mode := I;
         declare
            Name : constant String := (case I is when 0 => "amplitude_s1", when 1 => "amplitude_s2",
              when 2 => "asymmetry", when 3 => "q_pr", when others => "q_back");
            R : constant Replay.Report := Replay.Run (Data, Name, Evaluate'Access);
            Rows : constant Natural := (if I >= 2 then 126 elsif Real'Machine_Mantissa /= 24 then 699
              elsif I = 0 then 693 else 687);
         begin
            Assert (R.Rows = Rows and R.Error_Rows = (if I < 2 then 15 else 12)
              and R.Failures = 0, Name & " failures" & R.Failures'Image);
         end;
      end loop;
   end Check;
   procedure Single is new Check (Float);
   procedure Double is new Check (Long_Float);
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Series Float", Single'Access));
      Suite.Add_Test (Caller.Create ("Series Long_Float", Double'Access));
   end Add_To;
end Series_Tests;
