with Ricemath_Mie.Floats;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller, AUnit.Test_Fixtures, Fixtures;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Mie.Coefficients;
package body Coefficient_Tests is
   use Ricemath_Mie;
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   generic
      type Real is digits <>;
   procedure Check (T : in out Fixture);
   procedure Check (T : in out Fixture) is
      pragma Unreferenced (T);
      package API is new Ricemath_Mie.Coefficients (Real);
      use API, API.Kernel;
      subtype Complex is API.Complex;
      subtype Complex_Array is API.Complex_Array;
      use type API.Complex;
      package F renames API.Kernel.F;
      package Wide is new Ricemath_Mie.Floats (Long_Float);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package Replay is new Fixtures.Replay (Real);
      Suffix : constant String := (if Real'Machine_Mantissa = 24 then "_f32" else "");
      P, Q : Complex_Array (1 .. 10_176) := [others => (7.0, 7.0)];
      N, L : Natural;
      E : Error;
      Mode : Natural;
      type Reals is array (Positive range <>) of Real;
      function Evaluate (Args : Replay.Arguments; Order : Natural; Part : String)
        return Replay.Value_Result is
      begin
         if Mode = 0 then Terms (Args (1), N, E);
         elsif Mode = 1 then Work_Len (Args (1), N, E);
         else
            API.Coefficients (Args (1), (Args (2), Args (3)), P, Q, N, E);
            if E.Kind = Ok then
               return (if Part = "a" then (P (Order).Re, P (Order).Im, E)
                       else (Q (Order).Re, Q (Order).Im, E));
            end if;
         end if;
         return (Real (N), 0.0, E);
      end Evaluate;
      procedure Internal_Replay is
         Data : Fixtures.Table := Fixtures.Read_File
           ("tests/data/internal_coefficients" & Suffix & ".tsv");
      begin
         Data.Rows.Prepend (Data.Columns);
         for Row of Data.Rows loop
            declare
               function V (I : Positive) return Long_Float is (Fixtures.Number (Row.Element (I)));
               Kind : constant String := Row.Element (6);
               function Distance (Value : Complex; I : Positive) return Long_Float
                 is (Wide.Hypot (Long_Float (Value.Re) - V (I), Long_Float (Value.Im) - V (I + 1)));
            begin
               Internal_Coefficients (Real (V (2)), (Real (V (3)), Real (V (4))),
                 P (1 .. (if Kind = "c" then 0 else 150)),
                 Q (1 .. (if Kind = "d" then 0 else 150)), N, E);
               if Kind = "NoValue" then Assert (E.Kind = No_Value, "internal NoValue");
               elsif Kind /= "-" then
                  Assert (E.Kind = Invalid_Input and then E.Name = Argument_Name'Value (Kind), Kind);
               else
                  Assert (E.Kind = Ok, Message (E));
                  for Part in 0 .. 1 loop
                     declare
                        I : constant Positive := Positive'Value (Row.Element (5));
                        J : constant Positive := 7 + 2 * Part;
                     begin
                        Assert (Distance ((if Part = 0 then P (I) else Q (I)), J)
                          <= V (15) * Long_Float (F.Epsilon) * V (16), "internal oracle");
                        Assert (Wide.Hypot (V (J + 4) - V (J), V (J + 5) - V (J + 1))
                          <= 1.0E-6 * V (16), "internal X");
                     end;
                  end loop;
               end if;
            end;
         end loop;
      end Internal_Replay;
      procedure Properties is
      begin
         --  Given real/absorbing media, when coefficients are computed, then energy is conserved/bounded.
         for X of Reals'[0.001, 0.7, 3.0, 25.0, 300.0] loop
            for M of Complex_Array'[(1.33, 0.0), (0.75, 0.0), (4.0, 0.0), (1.5, 0.01), (0.2, 3.0)] loop
               API.Coefficients (X, M, P, Q, N, E); Assert (E.Kind = Ok, "energy call");
               for I in 1 .. N loop
                  for C of Complex_Array'[P (I), Q (I)] loop
                     Assert ((if M.Im = 0.0 then abs (C.Re - Norm_Sqr (C))
                       else Norm_Sqr (C) - C.Re) <= 64.0 * F.Epsilon, "energy");
                  end loop;
               end loop;
            end loop;
         end loop;
         --  Given tiny spheres, when evaluated, then a1 approaches the dipole formula and b1 vanishes.
         for M of Complex_Array'[(1.5, 0.0), (1.33, 0.1), (0.2, 3.0), (10.0, 10.0)] loop
            declare
               K : constant Complex := (M * M - Complex'(1.0, 0.0)) / (M * M + Complex'(2.0, 0.0));
               X : constant Real := 1.0E-5;
               Want : constant Complex := Scale ((K.Im, -K.Re), Real (Long_Float'(2.0 / 3.0)) * X * X * X);
            begin
               API.Coefficients (X, M, P, Q, N, E);
               Assert (E.Kind = Ok and Modulus (P (1) - Want) <= 1.0E-6 * Modulus (Want), "dipole a");
               Assert (Modulus (Q (1)) <= 1.0E-6 * Modulus (P (1)), "dipole b");
            end;
         end loop;
         --  Given matched media, when evaluated, then external fields vanish and internal fields equal one.
         for X of Reals'[0.001, 0.01, 0.1, 1.0, 10.0, 40.0, 100.0] loop
            for Internal in Boolean loop
               API.Coefficients (X, (1.0, 0.0), P, Q, N, E, Internal);
               Assert (E.Kind = Ok, "matched call");
               for I in 1 .. N loop
                  for C of Complex_Array'[P (I), Q (I)] loop
                     Assert (Modulus (C - Complex'(Real (Boolean'Pos (Internal)), 0.0))
                       <= (if Internal then 64.0 else 512.0) * F.Epsilon, "matched");
                  end loop;
               end loop;
            end loop;
         end loop;
      end Properties;
      procedure Inputs is
      begin
         --  Given simultaneous errors, when called, then argument order holds and buffers do not change.
         for Internal in Boolean loop
            P := [others => (7.0, 7.0)]; Q := P;
            for Case_Id in 0 .. 3 loop
               API.Coefficients ((if Case_Id = 0 then F.NaN else 1.0),
                 (if Case_Id < 2 then (-1.0, 0.0) else (1.5, 0.0)),
                 P (1 .. (if Case_Id < 3 then 2 else 20)), Q (1 .. 2), N, E, Internal);
               Assert (E = Error'(Invalid_Input, (case Case_Id is
                 when 0 => X, when 1 => M, when 2 => (if Internal then C else A),
                 when others => (if Internal then D else B)),
                 (if Case_Id = 0 then Bad_Size elsif Case_Id = 1 then Bad_Index
                  else Work_Too_Short)), "input order");
            end loop;
            Assert (P (1) = Complex'(7.0, 7.0) and Q (1) = P (1), "input writes");
         end loop;
         --  Given subnormal valid indices, when called, then results are finite or No_Value; tails stay intact.
         for X of Reals'[Real (Long_Float'(1.0 / 1_048_576.0)), 1.0E-5, 0.1, 1.0] loop
            for Tiny of Reals'[F.Min_Positive * F.Epsilon, F.Min_Positive * (1.0 - F.Epsilon), F.Min_Positive] loop
               for M of Complex_Array'[(Tiny, 0.0), (0.0, Tiny), (Tiny, Tiny), (1.5, Tiny)] loop
                  P := [others => (7.0, 7.0)]; Q := P;
                  API.Coefficients (X, M, P, Q, N, E);
                  Assert (E.Kind = Ok or E.Kind = No_Value, "tiny index");
                  for I in 1 .. N loop
                     Assert (E.Kind /= Ok or else (Is_Finite (P (I)) and Is_Finite (Q (I))), "finite");
                  end loop;
                  Assert (P (N + 1) = Complex'(7.0, 7.0) and Q (N + 1) = P (N + 1), "tail");
               end loop;
            end loop;
         end loop;
      end Inputs;
      procedure Surface is
         A, B : Complex_Array (1 .. 150);
      begin
         --  Given both fields, when evaluated, then their surface values and derivatives agree.
         for M of Complex_Array'[(1.33, 0.0), (1.5, 0.01), (0.2, 3.0)] loop
            Internal_Coefficients (0.001, M, P, Q, N, E);
            Assert (E.Kind = Ok and Modulus (Q (1) - Complex'(3.0, 0.0)
              / (M * M + Complex'(2.0, 0.0))) < 1.0E-4, "internal dipole");
            for X of Reals'[1.0, 3.0, 10.0] loop
               Internal_Coefficients (X, M, P, Q, N, E); Assert (E.Kind = Ok, "internal surface");
               API.Coefficients (X, M, A, B, L, E); Assert (E.Kind = Ok and L = N, "external surface");
               declare
                  Z : constant Complex := Scale (M, X);
                  PM0 : Complex := (F.Sin (Z.Re) * Math.Cosh (Z.Im), F.Cos (Z.Re) * Math.Sinh (Z.Im));
                  PM : Complex := PM0 / Z - Complex'(F.Cos (Z.Re) * Math.Cosh (Z.Im), -F.Sin (Z.Re) * Math.Sinh (Z.Im));
                  P0 : Real := F.Sin (X); H0 : Real := F.Cos (X);
                  PV : Real := P0 / X - H0; HV : Real := H0 / X + P0;
                  Xi, DX, DPM, Old_PM : Complex; DP, Old : Real;
               begin
                  for I in 1 .. 3 loop
                     Xi := (PV, -HV); DX := Complex'(P0, -H0) - Scale (Xi, Real (I) / X);
                     DP := P0 - Real (I) / X * PV; DPM := PM0 - Scale (PM / Z, Real (I));
                     declare
                        Left : constant Complex_Array := [P (I) * PM, Q (I) * PM, P (I) * DPM, Q (I) * DPM];
                        Right : constant Complex_Array := [(Complex'(PV, 0.0) - B (I) * Xi) * M,
                          Complex'(PV, 0.0) - A (I) * Xi, Complex'(DP, 0.0) - B (I) * DX,
                          (Complex'(DP, 0.0) - A (I) * DX) * M];
                     begin
                        for J in 1 .. 4 loop
                           Assert (Modulus (Left (J) - Right (J)) <= 1.0E3 * F.Epsilon
                             * F.Max (1.0, F.Max (Modulus (Left (J)), Modulus (Right (J)))), "surface");
                        end loop;
                     end;
                     Old_PM := PM; PM := Scale (PM / Z, Real (2 * I + 1)) - PM0; PM0 := Old_PM;
                     Old := PV; PV := Real (2 * I + 1) / X * PV - P0; P0 := Old;
                     Old := HV; HV := Real (2 * I + 1) / X * HV - H0; H0 := Old;
                  end loop;
                  Assert (P (N + 1) = Complex'(7.0, 7.0) and Q (N + 1) = P (N + 1), "surface tail");
               end;
            end loop;
         end loop;
      end Surface;
   begin
      --  Given both precisions, when all fixture rows replay, then bounds and error names pass.
      for M in 0 .. 2 loop
         Mode := M;
         declare
            Name : constant String := (if M = 0 then "terms" elsif M = 1 then "work_len" else "coefficients");
            R : constant Replay.Report := Replay.Run (Fixtures.Read_File
              ("tests/fixtures/values" & Suffix & ".tsv"), Name, Evaluate'Access);
         begin
            Assert (R.Failures = 0 and R.Rows = (if M < 2 then 20
              elsif Real'Machine_Mantissa = 24 then 1275 else 1542)
              and R.Error_Rows = (if M < 2 then 6 else 12), Name);
         end;
      end loop;
      Internal_Replay; Properties; Inputs;
      P := [others => (7.0, 7.0)]; Q := P;
      Surface;
   end Check;
   procedure Single is new Check (Float);
   procedure Double is new Check (Long_Float);
   procedure Cross (T : in out Fixture) is
      pragma Unreferenced (T);
      package S is new Ricemath_Mie.Coefficients (Float);
      package D is new Ricemath_Mie.Coefficients (Long_Float);
      use D.Kernel;
      P, Q : S.Complex_Array (1 .. 60); U, V : D.Complex_Array (1 .. 60);
      N, L : Natural; E : Error;
      type Sizes is array (Positive range <>) of Float;
      M : constant S.Complex := (1.5, 0.01);
   begin
      --  Given equal rounded inputs, when both precisions run, then coefficients agree within the Rust bound.
      for X of Sizes'[0.1, 2.0, 30.0] loop
         S.Coefficients (X, M, P, Q, N, E); Assert (E.Kind = Ok, "f32");
         D.Coefficients (Long_Float (X), (Long_Float (M.Re), Long_Float (M.Im)), U, V, L, E);
         Assert (E.Kind = Ok and L = N, "f64");
         for I in 1 .. N loop
            Assert (Modulus (D.Complex'(Long_Float (P (I).Re), Long_Float (P (I).Im)) - U (I))
              <= 1.0E-4 * Modulus (U (I)) + 1.0E-5 * Modulus (U (1)), "precision");
         end loop;
      end loop;
   end Cross;
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Coefficients Float", Single'Access));
      Suite.Add_Test (Caller.Create ("Coefficients Long_Float", Double'Access));
      Suite.Add_Test (Caller.Create ("Coefficient cross precision", Cross'Access));
   end Add_To;
end Coefficient_Tests;
