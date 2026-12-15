with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller, AUnit.Test_Fixtures;
with Fixtures, Ricemath_Mie.Mueller, Ricemath_Mie.Phase;
with Ricemath_Mie; use Ricemath_Mie;
package body Angular_Tests with SPARK_Mode => Off is
   --  SPARK is off: these tests use files and floating-point arithmetic.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   generic
      type Real is digits <>;
   package Checks is
      procedure Replay (T : in out Fixture);
      procedure Properties (T : in out Fixture);
   end Checks;
   package body Checks is
      package M is new Ricemath_Mie.Mueller (Real);
      package P is new Ricemath_Mie.Phase (Real);
      package R is new Fixtures.Replay (Real);
      W : M.Complex_Array (1 .. 20_350);
      V : P.Complex_Array (1 .. 20_350);
      Mode : Natural := 0;
      Last : Natural := W'Last;
      Eps : constant Real := 2.0 ** (1 - Real'Machine_Mantissa);
      type Reals is array (Positive range <>) of Real;
      function Invoke (Id : Natural; X, Re, Im, Mu : Real) return R.Value_Result is
         Y : Real := 0.0;
         E : Error;
      begin
         case Id is
            when 0 => M.Mueller_S11 (X, (Re, Im), Mu, W (1 .. Last), Y, E);
            when 1 => M.Mueller_S12 (X, (Re, Im), Mu, W (1 .. Last), Y, E);
            when 2 => M.Mueller_S33 (X, (Re, Im), Mu, W (1 .. Last), Y, E);
            when 3 => M.Mueller_S34 (X, (Re, Im), Mu, W (1 .. Last), Y, E);
            when 4 => P.Phase_Function (X, (Re, Im), Mu, V (1 .. Last), Y, E);
            when others => P.Linear_Polarization (X, (Re, Im), Mu, V (1 .. Last), Y, E);
         end case;
         return (Y, 0.0, E);
      end Invoke;
      function Evaluate (Args : R.Arguments; Order : Natural; Part : String)
         return R.Value_Result is
         pragma Unreferenced (Order, Part);
      begin
         return Invoke (Mode, Args (1), Args (2), Args (3), Args (4));
      end Evaluate;
      function Value (Id : Natural; X, Re, Im, Mu : Real) return Real is
         Got : constant R.Value_Result := Invoke (Id, X, Re, Im, Mu);
      begin
         Assert (Got.Fault.Kind = Ok, Message (Got.Fault));
         return Got.Re;
      end Value;
      procedure Replay (T : in out Fixture) is
         pragma Unreferenced (T);
         Single : constant Boolean := Real'Machine_Mantissa = 24;
         Data : constant Fixtures.Table := Fixtures.Read_File
           ("tests/fixtures/values" & (if Single then "_f32" else "") & ".tsv");
      begin
         --  Given both precision fixtures, replay every O/X and input-error row.
         for Id in 0 .. 5 loop
            Mode := Id;
            declare
               Name : constant String := (case Id is
                 when 0 => "mueller_s11", when 1 => "mueller_s12",
                 when 2 => "mueller_s33", when 3 => "mueller_s34",
                 when 4 => "phase_function", when others => "linear_polarization");
               Report : constant R.Report := R.Run (Data, Name, Evaluate'Access);
               Count : constant Natural := (if not Single or Id >= 4 then 699
                 elsif Id = 0 then 693 elsif Id = 3 then 656 else 685);
            begin
               Assert (Report.Rows = Count and Report.Error_Rows = 15, Name & " count");
               Assert (Report.X_Rows > 0 and Report.Failures = 0,
                       Name & " failures" & Report.Failures'Image);
            end;
         end loop;
      end Replay;
      procedure Properties (T : in out Fixture) is
         pragma Unreferenced (T);
         Got : R.Value_Result;
         S11, S12, S33, S34, Pol, Sum, Weight : Real;
         N : Natural;
         E : Error;
      begin
         --  Given simultaneous invalid inputs, the first argument error wins.
         for Id in 0 .. 5 loop
            Last := 0;
            for K in 0 .. 3 loop
               Got := Invoke (Id, (if K = 0 then 0.0 else 0.5),
                 (if K < 2 then -1.0 else 1.5), 0.0, (if K < 3 then 1.5 else 0.0));
               Assert (Got.Fault.Kind = Invalid_Input and then Got.Fault.Name =
                 (case K is when 0 => X, when 1 => Ricemath_Mie.M, when 2 => Mu, when others => Work),
                 "error order");
            end loop;
            M.Shared.Work_Len (0.5, N, E);
            Last := N - 1;
            Got := Invoke (Id, 0.5, 1.5, 0.0, 0.0);
            Assert (Got.Fault = Error'(Invalid_Input, Work, Work_Too_Short), "short work");
            Last := W'Last;
            Got := Invoke (Id, 0.5, 1.0, 0.0, 0.0);
            Assert (Got.Fault.Kind = (if Id >= 4 then No_Value else Ok), "zero scattering");
         end loop;
         --  Given sphere amplitudes, the Mueller identity and polarization bounds hold.
         for X of Reals'(0.5, 5.0, 50.0) loop
            for J in 1 .. 3 loop
               for Mu of Reals'(1.0, 0.5, 0.0, -0.5, -1.0) loop
                  declare
                     Re : constant Real := (case J is when 1 => 1.33, when 2 => 1.5, when others => 0.2);
                     Im : constant Real := (case J is when 1 => 0.0, when 2 => 0.01, when others => 3.0);
                  begin
                     S11 := Value (0, X, Re, Im, Mu); S12 := Value (1, X, Re, Im, Mu);
                     S33 := Value (2, X, Re, Im, Mu); S34 := Value (3, X, Re, Im, Mu);
                     Assert (S11 > 0.0 and abs (S11*S11 - (S12*S12 + S33*S33 + S34*S34))
                       <= 4500.0 * Eps * S11*S11, "matrix identity");
                     Pol := Value (5, X, Re, Im, Mu);
                     Assert (abs Pol <= 1.0, "polarization bound");
                     if abs Mu = 1.0 then
                        Assert (abs S12 <= 450.0*Eps*S11 and abs S34 <= 450.0*Eps*S11
                          and abs Pol <= 450.0*Eps, "endpoints");
                     end if;
                  end;
               end loop;
            end loop;
         end loop;
         for Mu of Reals'(0.5, 0.0, -0.5) loop
            Pol := Value (5, 0.001, 1.5, 0.0, Mu);
            Assert (abs (Pol - (1.0-Mu*Mu)/(1.0+Mu*Mu)) < 1.0E-5, "Rayleigh limit");
         end loop;
         --  Given phase values, Simpson integration over the sphere gives one.
         for Im of Reals'(0.0, 0.01) loop
            Sum := 0.0;
            for J in 0 .. 2000 loop
               Weight := (if J = 0 or J = 2000 then 1.0 elsif J mod 2 = 0 then 2.0 else 4.0);
               Sum := Sum + Weight * Value (4, 0.5, 1.5, Im, -1.0 + Real (J)*0.001);
            end loop;
            Assert (abs (2.0*M.Shared.Kernel.F.Pi*0.001*Sum/3.0 - 1.0)
              < Real'Max (1.0E-6, 40.0*Eps), "normalization");
         end loop;
      end Properties;
   end Checks;
   package Single is new Checks (Float);
   package Double is new Checks (Long_Float);
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Angular replay Float", Single.Replay'Access));
      Suite.Add_Test (Caller.Create ("Angular replay Long_Float", Double.Replay'Access));
      Suite.Add_Test (Caller.Create ("Angular properties Float", Single.Properties'Access));
      Suite.Add_Test (Caller.Create ("Angular properties Long_Float", Double.Properties'Access));
   end Add_To;
end Angular_Tests;
