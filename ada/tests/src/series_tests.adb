with Ada.Numerics, Ada.Text_IO;
with Ricemath_Mie.Floats;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller, AUnit.Test_Fixtures;
with Fixtures, Ricemath_Mie.Amplitude, Ricemath_Mie.Asymmetry, Ricemath_Mie.Backscatter;
package body Series_Tests is
   use Ricemath_Mie;
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   generic
      type Real is digits <>;
   package Checks is
      procedure Check (T : in out Fixture);
   end Checks;
   package body Checks is
      package A is new Ricemath_Mie.Amplitude (Real);
      package G is new Ricemath_Mie.Asymmetry (Real);
      package B is new Ricemath_Mie.Backscatter (Real);
      package Replay is new Fixtures.Replay (Real);
      Data : constant Fixtures.Table := Fixtures.Read_File
        ("tests/fixtures/values" & (if Real'Machine_Mantissa = 24 then "_f32" else "") & ".tsv");
      Mode : Natural := 0;
      use A.Kernel;
      use type A.Complex;
      package F renames A.Kernel.F;
      package Wide is new Ricemath_Mie.Floats (Long_Float);
      Suffix : constant String := (if Real'Machine_Mantissa = 24 then "_f32" else "");
      type Reals is array (Positive range <>) of Real;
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
      function Extra_Table (Path : String) return Fixtures.Table is
         File : Ada.Text_IO.File_Type;
         D : Fixtures.Table;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare Line : constant String := Ada.Text_IO.Get_Line (File); begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  D.Rows.Append (Fixtures.Parse (Line).Columns);
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         return D;
      end Extra_Table;
      procedure More_Replay is
         procedure Run (Lidar : Boolean) is
            D : constant Fixtures.Table := Extra_Table
              ("tests/data/" & (if Lidar then "lidar_ratio" else "edge_amplitudes") & Suffix & ".tsv");
            Seen : Natural := 0;
         begin
            for Row of D.Rows loop
               declare
                  function Num (I : Positive) return Long_Float is
                    (if Row.Element (I) = "-" then 0.0 else Fixtures.Number (Row.Element (I)));
                  X : constant Real := Real (Num (2));
                  M : constant A.Complex := (Real (Num (3)), Real (Num (4)));
                  Kind : constant String := Row.Element (5);
                  Z : A.Complex := (0.0, 0.0);
                  Y : Real := 0.0;
                  E : Error;
                  Last : Natural := W'Last;
               begin
                  if Kind = "work" then Last := 0;
                  elsif Kind = "InvalidInput:work" then
                     A.Coeff.Work_Len (X, Last, E); Last := Last - 1;
                  end if;
                  if Lidar then
                     B.Lidar_Ratio (X, (M.Re, M.Im), V (1 .. Last), Y, E);
                     Z.Re := Y;
                  elsif Row.Element (1) = "forward_amplitude" then
                     A.Forward_Amplitude (X, M, W (1 .. Last), Z, E);
                  elsif Row.Element (1) = "back_amplitude" then
                     A.Back_Amplitude (X, M, W (1 .. Last), Z, E);
                  else
                     A.Q_Ext_Optical_Theorem (X, M, W (1 .. Last), Y, E); Z.Re := Y;
                  end if;
                  if Kind = "-" then
                     Assert (E.Kind = Ok, Message (E));
                     Assert (Wide.Hypot (Long_Float (Z.Re) - Num (6), Long_Float (Z.Im)
                       - (if Lidar then 0.0 else Num (7))) <= Long_Float (F.Epsilon)
                       * Num (8) * Num ((if Lidar then 7 else 9)), "extra fixture " & Row.Element (1));
                  elsif Kind = "NoValue" then Assert (E.Kind = No_Value, "zero backscatter");
                  else
                     Assert (E.Kind = Invalid_Input and then E.Name = Argument_Name'Value
                       ((if Lidar then Kind (Kind'First + 13 .. Kind'Last) else Kind)), "extra error");
                  end if;
                  Seen := Seen + 1;
               end;
            end loop;
            Assert (Seen > 0, "extra rows");
         end Run;
      begin Run (False); Run (True); end More_Replay;
      procedure Properties is
         S1, S2, Edge, Dipole : A.Complex;
         E : Error;
         N : Natural;
         Ext, Sca, Gval, Pressure, Back, Lidar, Optical : Real;
         Pi : constant Real := Real (Long_Float'(Ada.Numerics.Pi));
      begin
         --  Given real and absorbing spheres, when evaluated, then g is bounded and backscatter is positive.
         for X of Reals'[0.001, 0.5, 5.0, 50.0, 500.0] loop
            for M of A.Complex_Array'[(1.33, 0.0), (1.5, 0.01), (0.2, 3.0), (10.0, 10.0)] loop
               G.Asymmetry (X, (M.Re, M.Im), U, Gval, E);
               Assert (E.Kind = Ok and Gval >= -1.0 and Gval <= 1.0, "g bounds");
               B.Q_Back (X, (M.Re, M.Im), V, Back, E);
               Assert (E.Kind = Ok and Back >= 0.0, "back bounds");
            end loop;
         end loop;
         G.Asymmetry (100.0, (1.33, 0.0), U, Gval, E);
         Assert (E.Kind = Ok and Gval > 0.5 and Gval < 1.0, "forward peak");
         --  Given endpoints, when amplitudes run, then S1=mu*S2 and angle-free sums agree.
         for X of Reals'[0.5, 5.0, 50.0] loop
            for M of A.Complex_Array'[(1.33, 0.0), (0.2, 3.0), (1.5, 0.01)] loop
               for Mu of Reals'[1.0, -1.0] loop
                  A.Amplitudes (X, M, Mu, W, S1, S2, E); Assert (E.Kind = Ok, "angles");
                  Assert (Modulus (S1 - Scale (S2, Mu)) <= 4.0 * F.Epsilon * Modulus (S1), "endpoints");
                  if Mu = 1.0 then A.Forward_Amplitude (X, M, W, Edge, E);
                  else A.Back_Amplitude (X, M, W, Edge, E); end if;
                  Assert (E.Kind = Ok and Modulus (Edge - S1) <= 64.0 * F.Epsilon * Modulus (Edge), "edge");
               end loop;
               --  Given coefficient sums, when pressure and optical extinction run, then identities hold.
               A.Coeff.Terms (X, N, E); Ext := 0.0; Sca := 0.0;
               for I in 1 .. N loop
                  Ext := Ext + Real (2 * I + 1) * (W (I).Re + W (N + I).Re);
                  Sca := Sca + Real (2 * I + 1) * (Norm_Sqr (W (I)) + Norm_Sqr (W (N + I)));
               end loop;
               Ext := 2.0 * Ext / (X * X); Sca := 2.0 * Sca / (X * X);
               A.Q_Ext_Optical_Theorem (X, M, W, Optical, E); Assert (E.Kind = Ok, "optical");
               Assert (abs (Optical - Ext) <= 64.0 * F.Epsilon * abs (Ext), "optical identity");
               G.Asymmetry (X, (M.Re, M.Im), U, Gval, E); Assert (E.Kind = Ok, "g");
               G.Q_Pr (X, (M.Re, M.Im), U, Pressure, E); Assert (E.Kind = Ok, "pressure");
               Assert (abs (Pressure - (Ext - Gval * Sca)) <= 64.0 * F.Epsilon * Ext, "pressure identity");
               B.Q_Back (X, (M.Re, M.Im), V, Back, E); Assert (E.Kind = Ok, "back");
               Assert (abs (4.0 * Norm_Sqr (Edge) / (X * X) - Back)
                 <= 64.0 * F.Epsilon * Back, "back amplitude");
               B.Lidar_Ratio (X, (M.Re, M.Im), V, Lidar, E); Assert (E.Kind = Ok, "lidar");
               Assert (abs (Lidar - 4.0 * Pi * Ext / Back) <= 64.0 * F.Epsilon * Lidar, "lidar identity");
            end loop;
         end loop;
         --  Given a small transparent sphere, when evaluated, then dipole limits hold.
         A.Fill_Work (0.001, (1.5, 0.0), W, N, E); Assert (E.Kind = Ok, "dipole coefficients");
         Dipole := Scale (W (1), 1.5); Sca := 0.0;
         for I in 1 .. N loop Sca := Sca + Real (2 * I + 1)
           * (Norm_Sqr (W (I)) + Norm_Sqr (W (N + I))); end loop;
         Sca := 2.0 / (Real'(0.001) * 0.001) * Sca;
         for Mu of Reals'[0.5, 0.0, -0.5] loop
            A.Amplitudes (0.001, (1.5, 0.0), Mu, W, S1, S2, E); Assert (E.Kind = Ok, "dipole");
            Assert (Modulus (S1 - Dipole) <= 1.0E-5 * Modulus (Dipole), "dipole S1");
            Assert (Modulus (S2 - Scale (Dipole, Mu)) <= 1.0E-5
              * Modulus (Dipole) * (if Mu = 0.0 then 1.0 else abs Mu), "dipole S2");
         end loop;
         G.Asymmetry (0.001, (1.5, 0.0), U, Gval, E);
         Assert (E.Kind = Ok and abs Gval < 1.0E-5, "dipole g");
         B.Q_Back (0.001, (1.5, 0.0), V, Back, E);
         Assert (E.Kind = Ok and abs (Back / Sca - 1.5) < 1.0E-4, "dipole back");
         B.Lidar_Ratio (0.001, (1.33, 0.0), V, Lidar, E);
         Assert (E.Kind = Ok and abs (Lidar - 8.0 * Pi / 3.0) < 1.0E-5 * Lidar, "dipole lidar");
      end Properties;
      procedure Fixture_Identities is
         E : Error; S : A.Complex; Y : Real; Checked : Natural := 0;
      begin
         --  Given independent extinction/back-amplitude rows, when evaluated, then optical identities hold.
         if Real'Machine_Mantissa /= 53 then return; end if;
         for Row of Data.Rows loop
            declare
               function Cell (Key : String) return String is (Row.Element (Fixtures.Column (Data, Key)));
               function Num (Key : String) return Real is (Real (Fixtures.Number (Cell (Key))));
            begin
               if Cell ("error") = "-" and then Cell ("function") = "q_ext" and then Num ("a1") in 0.5 .. 100.0 then
                  A.Amplitude_S1 (Num ("a1"), (Num ("a2"), Num ("a3")), 1.0, W, S, E);
                  Y := 4.0 * S.Re / (Num ("a1") * Num ("a1"));
                  Assert (E.Kind = Ok and abs (Y - Num ("o_re")) <= 1.0E-10 * abs Num ("o_re"), "fixture optical"); Checked := Checked + 1;
               elsif Cell ("error") = "-" and then Cell ("function") = "amplitude_s1" and then Num ("a4") = -1.0 and then Num ("a1") in 0.1 .. 10.0 then
                  B.Q_Back (Num ("a1"), (Num ("a2"), Num ("a3")), V, Y, E);
                  S := (Num ("o_re"), Num ("o_im")); S := Scale (S, 2.0 / Num ("a1"));
                  Assert (E.Kind = Ok and abs (Y - Norm_Sqr (S)) <= 1.0E-10 * Norm_Sqr (S), "fixture back"); Checked := Checked + 1;
               end if;
            end;
         end loop;
         Assert (Checked > 0, "independent identities");
      end Fixture_Identities;
      procedure Inputs is
         E : Error; Z : A.Complex; Y : Real; N : Natural;
      begin
         --  Given simultaneous faults and sentinel buffers, when called, then input order holds without writes.
         for Id in 0 .. 4 loop
            declare
               X : constant Real := (if Id = 0 then F.NaN else 1.0);
               M : constant A.Complex := (if Id < 2 then (-1.0, 0.0) else (1.5, 0.0));
               Mu : constant Real := (if Id < 3 then 1.5 else 0.0);
               Want : constant Argument_Name := (case Id is when 0 => Ricemath_Mie.X,
                 when 1 => Ricemath_Mie.M, when 2 => Ricemath_Mie.Mu, when others => Work);
               Last : Natural := 0;
            begin
               if Id = 4 then A.Coeff.Work_Len (X, Last, E); Last := Last - 1; end if;
               W := [others => (7.0, 7.0)]; U := [others => (7.0, 7.0)]; V := [others => (7.0, 7.0)];
               A.Amplitude_S1 (X, M, Mu, W (1 .. Last), Z, E);
               Assert (E.Kind = Invalid_Input and then E.Name = Want, "S1 order");
               A.Amplitude_S2 (X, M, Mu, W (1 .. Last), Z, E);
               Assert (E.Kind = Invalid_Input and then E.Name = Want, "S2 order");
               if Id /= 2 then
                  for Mode in 0 .. 6 loop
                     case Mode is
                        when 0 => G.Asymmetry (X, (M.Re, M.Im), U (1 .. Last), Y, E);
                        when 1 => G.Q_Pr (X, (M.Re, M.Im), U (1 .. Last), Y, E);
                        when 2 => B.Q_Back (X, (M.Re, M.Im), V (1 .. Last), Y, E);
                        when 3 => B.Lidar_Ratio (X, (M.Re, M.Im), V (1 .. Last), Y, E);
                        when 4 => A.Forward_Amplitude (X, M, W (1 .. Last), Z, E);
                        when 5 => A.Back_Amplitude (X, M, W (1 .. Last), Z, E);
                        when others => A.Q_Ext_Optical_Theorem (X, M, W (1 .. Last), Y, E);
                     end case;
                     Assert (E.Kind = Invalid_Input and then E.Name = Want, "series order");
                  end loop;
               end if;
               Assert (W (1) = A.Complex'(7.0, 7.0) and U (1).Re = 7.0 and V (1).Re = 7.0, "sentinels");
            end;
         end loop;
         B.Lidar_Ratio (1.0, (1.0, 0.0), V, Y, E); Assert (E.Kind = No_Value, "matched lidar");
         G.Asymmetry (1.0, (1.0, 0.0), U, Y, E);
         Assert (E.Kind = No_Value or else (E.Kind = Ok and then F.Is_Finite (Y)), "matched g");
         A.Scalar_Value (F.NaN, E); Assert (E.Kind = No_Value, "nonfinite scalar");
         A.Fill_Work (1.0, (1.5, 0.0), W (7 .. 100), N, E);
         Assert (E.Kind = Ok and W (6) = A.Complex'(7.0, 7.0)
           and W (7 + 2 * N) = A.Complex'(7.0, 7.0), "slice origin and tail");
      end Inputs;
      procedure Check (T : in out Fixture) is
         pragma Unreferenced (T);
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
      More_Replay; Properties; Inputs; Fixture_Identities;
      end Check;
   end Checks;
   package Single is new Checks (Float);
   package Double is new Checks (Long_Float);
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Series Float", Single.Check'Access));
      Suite.Add_Test (Caller.Create ("Series Long_Float", Double.Check'Access));
   end Add_To;
end Series_Tests;
