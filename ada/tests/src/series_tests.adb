with Ada.Numerics, Ada.Text_IO;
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
      package A is new Ricemath_Mie.Amplitude (Real); package G is new Ricemath_Mie.Asymmetry (Real); package B is new Ricemath_Mie.Backscatter (Real);
      package R is new Fixtures.Replay (Real); use A.Kernel; package F renames A.Kernel.F;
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
   begin
      --  Given all generated rows, when both precisions replay, then O/X bounds and error names pass.
      for Id in 0 .. 4 loop
         Mode := Id;
         declare Name : constant String := (case Id is when 0 => "amplitude_s1", when 1 => "amplitude_s2", when 2 => "asymmetry", when 3 => "q_pr", when others => "q_back");
            Report : constant R.Report := R.Run (Data, Name, Evaluate'Access);
         begin Assert (Report.Rows = (if Id >= 2 then 126 elsif Suffix = "" then 699 elsif Id = 0 then 693 else 687)
            and Report.Error_Rows = (if Id < 2 then 15 else 12) and Report.Failures = 0, Name); end;
      end loop;
      --  Given supplemental rows, when angle-free and lidar functions run, then each row meets its bound or named error.
      for Lidar in Boolean loop
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/" & (if Lidar then "lidar_ratio" else "edge_amplitudes") & Suffix & ".tsv"); N := 0;
         while not Ada.Text_IO.End_Of_File (File) loop
            declare Line : constant String := Ada.Text_IO.Get_Line (File); begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  declare Row : constant Fixtures.Fields := Fixtures.Parse (Line).Columns;
                     function Num (I : Positive) return Long_Float is (if Row.Element (I) = "-" then 0.0 else Fixtures.Number (Row.Element (I)));
                     Kind : constant String := Row.Element (5); Id : constant Natural := (if Lidar then 8 elsif Row.Element (1) = "forward_amplitude" then 5 elsif Row.Element (1) = "back_amplitude" then 6 else 7);
                  begin
                     Last := W'Last;
                     if Kind = "work" then Last := 0; elsif Kind = "InvalidInput:work" then A.Coeff.Work_Len (Real (Num (2)), Last, E); Last := Last - 1; end if;
                     Got := Invoke (Id, Real (Num (2)), Real (Num (3)), Real (Num (4)));
                     if Kind = "-" then Assert (Got.Fault.Kind = Ok, "extra value");
                        Assert (Long_Float (Modulus ((Real (Long_Float (Got.Re) - Num (6)), Real (Long_Float (Got.Im) - (if Lidar then 0.0 else Num (7))))))
                           <= Long_Float (F.Epsilon) * Num (8) * Num ((if Lidar then 7 else 9)), "extra bound");
                     elsif Kind = "NoValue" then Assert (Got.Fault.Kind = No_Value, "zero backscatter"); else
                        Assert (Got.Fault.Kind = Invalid_Input and then Got.Fault.Name = Argument_Name'Value ((if Lidar then Kind (Kind'First + 13 .. Kind'Last) else Kind)), "extra error"); end if;
                     N := N + 1;
                  end;
               end if;
            end;
         end loop; Ada.Text_IO.Close (File); Assert (N > 0, "extra rows");
      end loop; Last := W'Last; Pi := Real (Long_Float'(Ada.Numerics.Pi));
      --  Given real and absorbing spheres, when evaluated, then bounds, angular endpoints, pressure and optical identities hold.
      for X of Reals'[0.001, 0.5, 5.0, 50.0, 500.0] loop
         for M of A.Complex_Array'[(1.33, 0.0), (1.5, 0.01), (0.2, 3.0), (10.0, 10.0)] loop
            Assert (abs Value (2, X, M.Re, M.Im).Re <= 1.0 and Value (4, X, M.Re, M.Im).Re >= 0.0, "physical bounds");
            for Mu of Reals'[1.0, -1.0] loop
               S1 := Value (0, X, M.Re, M.Im, Mu); S2 := Value (1, X, M.Re, M.Im, Mu); Edge := Value ((if Mu = 1.0 then 5 else 6), X, M.Re, M.Im);
               Close (S1, Scale (S2, Mu), 4.0 * F.Epsilon * Modulus (S1)); Close (S1, Edge, 64.0 * F.Epsilon * Modulus (Edge));
            end loop;
            A.Coeff.Terms (X, N, E); Ext := 0.0; Sca := 0.0;
            for I in 1 .. N loop Ext := Ext + Real (2 * I + 1) * (W (I).Re + W (N + I).Re); Sca := Sca + Real (2 * I + 1) * (Norm_Sqr (W (I)) + Norm_Sqr (W (N + I))); end loop;
            Ext := 2.0 * Ext / (X * X); Sca := 2.0 * Sca / (X * X); Back := Value (4, X, M.Re, M.Im).Re;
            Close (Value (7, X, M.Re, M.Im), (Ext, 0.0), 64.0 * F.Epsilon * Ext);
            Close (Value (3, X, M.Re, M.Im), (Ext - Value (2, X, M.Re, M.Im).Re * Sca, 0.0), 64.0 * F.Epsilon * Ext);
            Close ((4.0 * Norm_Sqr (Edge) / (X * X), 0.0), (Back, 0.0), 64.0 * F.Epsilon * Back);
            Close (Value (8, X, M.Re, M.Im), (4.0 * Pi * Ext / Back, 0.0), 64.0 * F.Epsilon * Value (8, X, M.Re, M.Im).Re);
         end loop;
      end loop;
      --  Given a dipole sphere, when evaluated, then the amplitude and efficiency limits hold.
      A.Shared.Fill_Work (0.001, (1.5, 0.0), W, N, E); Dipole := Scale (W (1), 1.5); Sca := 0.0;
      for I in 1 .. N loop Sca := Sca + Real (2 * I + 1) * (Norm_Sqr (W (I)) + Norm_Sqr (W (N + I))); end loop; Sca := 2.0 * Sca / (Real'(0.001) * 0.001);
      for Mu of Reals'[0.5, 0.0, -0.5] loop Close (Value (0, 0.001, Mu => Mu), Dipole, 1.0E-5 * Modulus (Dipole)); Close (Value (1, 0.001, Mu => Mu), Scale (Dipole, Mu), 1.0E-5 * Modulus (Dipole)); end loop;
      Assert (abs Value (2, 0.001).Re < 1.0E-5 and abs (Value (4, 0.001).Re / Sca - 1.5) < 1.0E-4, "dipole efficiencies");
      Assert (abs (Value (8, 0.001, 1.33).Re - 8.0 * Pi / 3.0) < 1.0E-5 * Value (8, 0.001, 1.33).Re and Value (2, 100.0, 1.33).Re > 0.5, "dipole lidar and forward peak");
      --  Given simultaneous faults and short buffers, when called, then argument order holds without writes.
      for Id in 0 .. 8 loop
         for Fault in 0 .. 3 loop
            Last := 0; W := [others => (7.0, 7.0)]; Got := Invoke (Id, (if Fault = 0 then F.NaN else 1.0), (if Fault < 2 then -1.0 else 1.5), 0.0, 1.5);
            Assert (Got.Fault.Kind = Invalid_Input and then Got.Fault.Name = (if Fault = 0 then X elsif Fault = 1 then M elsif Id < 2 then Mu else Work) and then W (1).Re = 7.0, "error order");
         end loop;
      end loop;
   end Check;
   procedure Single is new Check (Float); procedure Double is new Check (Long_Float);
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is begin
      Suite.Add_Test (Caller.Create ("Series Float", Single'Access)); Suite.Add_Test (Caller.Create ("Series Long_Float", Double'Access));
   end Add_To;
end Series_Tests;
