with Ada.Numerics;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Fixtures;
with Ricemath_Mie.Physical;
with Ricemath_Mie.Sampling;
with Ricemath_Mie; use Ricemath_Mie;

package body Physical_Tests with SPARK_Mode => Off is
   --  SPARK is off: the tests use files and floating-point arithmetic.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);

   generic
      type Real is digits <>;
   package Checks is
      procedure Values_Replay (T : in out Fixture);
      procedure Data_Replay (T : in out Fixture);
      procedure Invalid_Input (T : in out Fixture);
   end Checks;

   package body Checks is
      package P is new Ricemath_Mie.Physical (Real);
      package S is new Ricemath_Mie.Sampling (Real);
      package R is new Fixtures.Replay (Real);
      Suffix : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32" else "");
      Eps    : constant Long_Float := 2.0**(1 - Real'Machine_Mantissa);
      Mode   : Natural := 0;

      function Evaluate
        (Args : R.Arguments; Order : Natural; Part : String)
         return R.Value_Result
      is
         pragma Unreferenced (Order, Part);
         Result : R.Value_Result;
         Y      : Real := 0.0;
         M      : P.Complex;
      begin
         if Mode = 0 then
            P.Cross_Section (Args (1), Args (2), Y, Result.Fault);
            Result.Re := Y;
         else
            P.Relative_Index ((Args (1), Args (2)), Args (3), M, Result.Fault);
            Result.Re := M.Re;
            Result.Im := M.Im;
         end if;
         return Result;
      end Evaluate;

      procedure Values_Replay (T : in out Fixture) is
         pragma Unreferenced (T);
         Data : constant Fixtures.Table :=
           Fixtures.Read_File ("tests/fixtures/values" & Suffix & ".tsv");
      begin
         --  Given the fixture rows, cross_section and relative_index pass.
         for Id in 0 .. 1 loop
            Mode := Id;
            declare
               Name   : constant String :=
                 (if Id = 0 then "cross_section" else "relative_index");
               Report : constant R.Report :=
                 R.Run (Data, Name, Evaluate'Access);
            begin
               Assert (Report.Failures = 0, Name & " failures");
               Assert (Report.Error_Rows > 0, Name & " error rows");
            end;
         end loop;
      end Values_Replay;

      --  Compare one value with the oracle at k * eps * scale; return a
      --  failure count (0 or 1). Columns are given by position; Scale 0 means
      --  max(|oracle|, 1), the rule of the Rust sampling test.
      function Differs
        (Got : Real; Row : Fixtures.Fields; Oracle, K : Positive; Scale : Natural)
         return Natural
      is
         Want  : constant Long_Float := Fixtures.Number (Row.Element (Oracle));
         Bound : constant Long_Float :=
           Fixtures.Number (Row.Element (K))
           * Eps
           * (if Scale = 0
              then Long_Float'Max (abs Want, 1.0)
              else abs Fixtures.Number (Row.Element (Scale)));
      begin
         return Boolean'Pos (not (abs (Long_Float (Got) - Want) <= Bound));
      end Differs;

      --  A '-' cell belongs to another function of the same file.
      function Num (Text : String) return Real
      is (if Text = "-" then 0.0 else Real (Fixtures.Number (Text)));

      function Error_Name (Fault : Error) return String
      is (if Fault.Kind = Invalid_Input
          then (case Fault.Name is
                  when X => "x", when Radius => "radius", when Q => "q", when Wavelength => "wavelength",
                  when N_Medium => "n_medium", when G => "g",
                  when U => "u", when Mu => "mu", when others => "?")
          elsif Fault.Kind = No_Value then "NoValue" else "-");

      procedure Data_Replay (T : in out Fixture) is
         pragma Unreferenced (T);
         Sampling : constant Fixtures.Table :=
           Fixtures.Read_File ("tests/data/phase_sampling" & Suffix & ".tsv");
         Physical : constant Fixtures.Table :=
           Fixtures.Read_File ("tests/data/physical_more" & Suffix & ".tsv");
         --  The header of both files is a comment, so the parser takes the
         --  first data row as the column names; it is put back here.
         Sampling_Rows : Fixtures.Row_Vectors.Vector := Sampling.Rows;
         Physical_Rows : Fixtures.Row_Vectors.Vector := Physical.Rows;
         Seen     : array (1 .. 6) of Natural := [others => 0];
         Failures : Natural := 0;
         Errors   : Natural := 0;

         procedure Judge
           (Id : Positive; Got : Real; Fault : Error; Row : Fixtures.Fields;
            Oracle, K, Err : Positive; Scale : Natural)
         is
            Want : constant String := Row.Element (Err);
         begin
            Seen (Id) := Seen (Id) + 1;
            if Want /= "-" then
               Errors := Errors + 1;
               Failures := Failures + Boolean'Pos (Error_Name (Fault) /= Want);
            elsif Fault.Kind /= Ok then
               Failures := Failures + 1;
            else
               Failures := Failures + Differs (Got, Row, Oracle, K, Scale);
            end if;
         end Judge;
      begin
         --  Given the sampling rows, each function matches the oracle.
         Sampling_Rows.Prepend (Sampling.Columns);
         for Row of Sampling_Rows loop
            declare
               Name : constant String := Row.Element (1);
               A    : constant Real :=
                 Num (Row.Element (2));
               B    : constant Real :=
                 Num (Row.Element (3));
               Y    : Real := 0.0;
               F    : Error;
            begin
               if Name = "henyey_greenstein_phase" then
                  S.Henyey_Greenstein_Phase (A, B, Y, F);
                  Judge (1, Y, F, Row, 4, 7, 8, 0);
               elsif Name = "henyey_greenstein_sample" then
                  S.Henyey_Greenstein_Sample (A, B, Y, F);
                  Judge (2, Y, F, Row, 4, 7, 8, 0);
               elsif Name = "rayleigh_phase" then
                  S.Rayleigh_Phase (B, Y, F);
                  Judge (3, Y, F, Row, 4, 7, 8, 0);
               elsif Name = "rayleigh_phase_sample" then
                  S.Rayleigh_Phase_Sample (B, Y, F);
                  Judge (4, Y, F, Row, 4, 7, 8, 0);
               end if;
            end;
         end loop;
         --  Given the physical rows, both inversions match the oracle.
         Physical_Rows.Prepend (Physical.Columns);
         for Row of Physical_Rows loop
            declare
               Name : constant String := Row.Element (1);
               A    : constant Real := Num (Row.Element (2));
               B    : constant Real := Num (Row.Element (3));
               C    : constant Real := Num (Row.Element (4));
               Y    : Real := 0.0;
               F    : Error;
            begin
               if Name = "radius_from_size_parameter" then
                  P.Radius_From_Size_Parameter (A, B, C, Y, F);
                  Judge (5, Y, F, Row, 6, 8, 5, 7);
               elsif Name = "wavelength_from_size_parameter" then
                  P.Wavelength_From_Size_Parameter (A, B, C, Y, F);
                  Judge (6, Y, F, Row, 6, 8, 5, 7);
               end if;
            end;
         end loop;
         for I in Seen'Range loop
            Assert (Seen (I) > 0, "rows of function" & I'Image);
         end loop;
         Assert (Errors > 0, "error rows");
         Assert (Failures = 0, "failures" & Failures'Image);
      end Data_Replay;

      procedure Invalid_Input (T : in out Fixture) is
         pragma Unreferenced (T);
         Y : Real := 0.0;
         F : Error;
         M : P.Complex;
      begin
         --  Given g = 1, the phase function names g; mu is checked after g.
         S.Henyey_Greenstein_Phase (1.0, 0.0, Y, F);
         Assert (F.Kind = Invalid_Input and then F.Name = G, "hg g");
         S.Henyey_Greenstein_Phase (0.5, 1.5, Y, F);
         Assert (F.Kind = Invalid_Input and then F.Name = Mu, "hg mu");
         --  Given u outside [0,1], the samplers name u.
         S.Henyey_Greenstein_Sample (0.5, 1.5, Y, F);
         Assert (F.Kind = Invalid_Input and then F.Name = U, "hg u");
         S.Rayleigh_Phase_Sample (-0.1, Y, F);
         Assert (F.Kind = Invalid_Input and then F.Name = U, "rayleigh u");
         S.Rayleigh_Phase (2.0, Y, F);
         Assert (F.Kind = Invalid_Input and then F.Name = Mu, "rayleigh mu");
         --  Given the ends of u, the samplers give the ends of mu.
         S.Henyey_Greenstein_Sample (0.5, 0.0, Y, F);
         Assert (Y = -1.0, "hg u=0");
         S.Rayleigh_Phase_Sample (0.5, Y, F);
         Assert (Y = 0.0, "rayleigh u=0.5");
         --  Given a bad index or medium, relative_index names it.
         P.Relative_Index ((-1.0, 0.0), 1.0, M, F);
         Assert (F.Kind = Invalid_Input and then F.Name = Ricemath_Mie.M, "m");
         P.Relative_Index ((1.5, 0.0), 0.0, M, F);
         Assert (F.Kind = Invalid_Input and then F.Name = N_Medium, "n_medium");
         --  Given a negative q or radius, cross_section names it.
         P.Cross_Section (-1.0, 1.0, Y, F);
         Assert (F.Kind = Invalid_Input and then F.Name = Q, "q");
         P.Cross_Section (1.0, 0.0, Y, F);
         Assert (F.Kind = Invalid_Input and then F.Name = Radius, "radius");
         --  Given an overflow, the result is No_Value and no exception crosses.
         P.Cross_Section (Real'Last, Real'Last, Y, F);
         Assert (F.Kind = No_Value, "overflow");
         --  Given the Rust doc examples, the three added functions agree.
         P.Size_Parameter (0.5, 0.5, 1.33, Y, F);
         Assert
           (F.Kind = Ok
            and then abs (Long_Float (Y) - 2.0 * Ada.Numerics.Pi * 1.33)
                     <= 8.0 * Eps * 2.0 * Ada.Numerics.Pi * 1.33,
            "size_parameter");
         P.Size_Parameter (0.5, 0.0, 1.33, Y, F);
         Assert
           (F.Kind = Invalid_Input and then F.Name = Wavelength,
            "size_parameter wavelength");
         P.Cross_Section (2.0, 0.5, Y, F);
         P.Efficiency_From_Cross_Section (Y, 0.5, Y, F);
         Assert
           (F.Kind = Ok and then abs (Long_Float (Y) - 2.0) <= 8.0 * Eps,
            "efficiency_from_cross_section");
         P.Efficiency_From_Cross_Section (-1.0, 0.5, Y, F);
         Assert
           (F.Kind = Invalid_Input and then F.Name = C, "efficiency c");
         P.Mass_Extinction_Coefficient (2.0, 1.0E-6, 1500.0, Y, F);
         Assert
           (F.Kind = Ok and then abs (Long_Float (Y) - 1000.0) <= 8.0 * Eps * 1000.0,
            "mass_extinction_coefficient");
         P.Mass_Extinction_Coefficient (0.0, 1.0E-6, 1500.0, Y, F);
         Assert (F.Kind = Ok and then Y = 0.0, "mass extinction zero");
         P.Mass_Extinction_Coefficient (2.0, 1.0E-6, 0.0, Y, F);
         Assert
           (F.Kind = Invalid_Input and then F.Name = Density, "density");
      end Invalid_Input;
   end Checks;

   package Single is new Checks (Float);
   package Double is new Checks (Long_Float);

   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Physical values Float", Single.Values_Replay'Access));
      Suite.Add_Test (Caller.Create ("Physical values Long_Float", Double.Values_Replay'Access));
      Suite.Add_Test (Caller.Create ("Physical data Float", Single.Data_Replay'Access));
      Suite.Add_Test (Caller.Create ("Physical data Long_Float", Double.Data_Replay'Access));
      Suite.Add_Test (Caller.Create ("Physical errors Float", Single.Invalid_Input'Access));
      Suite.Add_Test (Caller.Create ("Physical errors Long_Float", Double.Invalid_Input'Access));
   end Add_To;
end Physical_Tests;
