with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Fixtures;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Mie.Coefficients;
with Ricemath_Mie.Floats;
package body Coefficient_Tests is
   use Ricemath_Mie;
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);
   generic
      type Real is digits <>;
   package Typed_Tests is
      procedure Check (T : in out Fixture);
   end Typed_Tests;
   package body Typed_Tests is
      package API is new Ricemath_Mie.Coefficients (Real);
      use API;
      use API.Kernel;
      use type API.Complex;
      package F is new Ricemath_Mie.Floats (Real);
      package Wide is new Ricemath_Mie.Floats (Long_Float);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      package Replay is new Fixtures.Replay (Real);
      Suffix : constant String := (if Real'Machine_Mantissa = 24 then "_f32" else "");
      Data : constant Fixtures.Table := Fixtures.Read_File
        ("tests/fixtures/values" & Suffix & ".tsv");
      Selected : Natural := 0;
      function Evaluate (Args : Replay.Arguments; Order : Natural; Part : String)
        return Replay.Value_Result
      is
         N : Natural;
         E : Error;
         P, Q : API.Complex_Array (1 .. 10_175) := [others => (0.0, 0.0)];
      begin
         if Selected = 0 then
            Terms (Args (1), N, E);
         elsif Selected = 1 then
            Work_Len (Args (1), N, E);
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
         Rows : Fixtures.Table := Fixtures.Read_File
           ("tests/data/internal_coefficients" & Suffix & ".tsv");
         Count : Natural := 0;
      begin
         Rows.Rows.Prepend (Rows.Columns);
         for Row of Rows.Rows loop
            declare
               function V (I : Positive) return Real is (Real (Fixtures.Number (Row.Element (I))));
               P, Q : API.Complex_Array (1 .. 150) := [others => (0.0, 0.0)];
               N, Expected : Natural;
               E : Error;
               function W (I : Positive) return Long_Float
               is (Fixtures.Number (Row.Element (I)));
               function Distance (Got : API.Complex; I : Positive) return Long_Float
               is (Wide.Hypot (Long_Float (Got.Re) - W (I), Long_Float (Got.Im) - W (I + 1)));
               Kind : constant String := Row.Element (6);
            begin
               Internal_Coefficients (V (2), (V (3), V (4)),
                 P (1 .. (if Kind = "c" then 0 else 150)),
                 Q (1 .. (if Kind = "d" then 0 else 150)), N, E);
               if Kind = "NoValue" then
                  Assert (E.Kind = No_Value, "internal NoValue");
               elsif Kind /= "-" then
                  Assert (E.Kind = Invalid_Input and then E.Name = Argument_Name'Value (Kind),
                          "internal input " & Kind);
               else
                  Assert (E.Kind = Ok, "internal " & Message (E));
                  Terms (V (2), Expected, E);
                  Assert (E.Kind = Ok and N = Expected, "internal terms");
                  Assert (P (N + 1) = API.Complex'(0.0, 0.0)
                          and Q (N + 1) = P (N + 1), "internal tail");
                  declare
                     I : constant Positive := Positive'Value (Row.Element (5));
                     Bound : constant Long_Float := W (15) * Long_Float (F.Epsilon) * W (16);
                  begin
                     Assert (Distance (P (I), 7) <= Bound, "internal c row" & Count'Image);
                     Assert (Distance (Q (I), 9) <= Bound, "internal d row" & Count'Image);
                     Assert (Wide.Hypot (W (11) - W (7), W (12) - W (8)) <= 1.0E-6 * W (16), "X c");
                     Assert (Wide.Hypot (W (13) - W (9), W (14) - W (10)) <= 1.0E-6 * W (16), "X d");
                  end;
               end if;
               Count := Count + 1;
            end;
         end loop;
         Assert (Count = (if Real'Machine_Mantissa = 24 then 211 else 217), "internal count");
      end Internal_Replay;
      P, Q : API.Complex_Array (4 .. 603) := [others => (7.0, 7.0)];
      W : API.Complex_Array (1 .. 301) := [others => (7.0, 7.0)];
      N, L : Natural;
      E : Error;
      type Reals is array (Positive range <>) of Real;
      Sizes : constant Reals := [0.001, 0.7, 3.0, 25.0, 300.0];
      Indices : constant API.Complex_Array := [(1.33, 0.0), (0.75, 0.0), (4.0, 0.0),
                                          (1.5, 0.01), (0.2, 3.0)];
      procedure Expect (Name : Argument_Name) is
      begin
         Assert (E = Error'(Invalid_Input, Name, (if Name = X then Bad_Size
                 elsif Name = M then Bad_Index else Work_Too_Short)), "error order");
      end Expect;
      procedure Replay_All is
      begin
      --  Given each fixture precision, replay all O, X and error rows through the API.
      for Mode in 0 .. 2 loop
         Selected := Mode;
         declare
            Name : constant String := (if Mode = 0 then "terms" elsif Mode = 1 then "work_len"
                                       else "coefficients");
            R : constant Replay.Report := Replay.Run (Data, Name, Evaluate'Access);
         begin
            Assert (R.Failures = 0, Name & " failures" & R.Failures'Image);
            Assert (R.Rows = (if Mode < 2 then 20 elsif Real'Machine_Mantissa = 24
                             then 1275 else 1542), Name & " rows");
            Assert (R.Error_Rows = (if Mode < 2 then 6 else 12), Name & " errors");
         end;
      end loop;
      Internal_Replay;
      end Replay_All;
      procedure Inputs_And_Work is
      begin
      --  Given invalid arguments together, checks report the first input and preserve buffers.
      API.Coefficients (F.NaN, (-1.0, 0.0), P (4 .. 5), Q, N, E); Expect (X);
      API.Coefficients (1.0, (-1.0, 0.0), P (4 .. 5), Q, N, E); Expect (M);
      API.Coefficients (1.0, (1.5, 0.0), P (4 .. 5), Q, N, E); Expect (A);
      API.Coefficients (1.0, (1.5, 0.0), P, Q (4 .. 5), N, E); Expect (B);
      Fill_Work (1.0, (1.5, 0.0), W (1 .. 23), N, E); Expect (Work);
      Assert (P (4) = API.Complex'(7.0, 7.0) and Q (4) = P (4), "input writes");
      Terms (1.0, N, E); Assert (E.Kind = Ok and N = 12, "term rule");
      Terms (1.0E-6, N, E); Assert (E.Kind = Ok and N = 3, "tiny term rule");
      Work_Len (1.0E4, N, E); Assert (E.Kind = Ok and N = 20_350, "work rule");
      API.Coefficients (1.0, (1.33, 0.01), P, Q, N, E);
      Assert (E.Kind = Ok and N = 12 and P (16) = API.Complex'(7.0, 7.0)
              and Q (16) = P (16), "extra elements");
      Fill_Work (1.0, (1.33, 0.01), W, L, E);
      Assert (E.Kind = Ok and L = N and W (25) = API.Complex'(7.0, 7.0), "work count");
      for I in 1 .. N loop
         Assert (W (I) = P (I + 3) and W (N + I) = Q (I + 3), "work layout");
      end loop;
      end Inputs_And_Work;
      procedure Energy is
      begin
      --  Given real or absorbing indices, each coefficient satisfies the energy bound.
      for Size of Sizes loop
         for Index of Indices loop
            API.Coefficients (Size, Index, P, Q, N, E);
            Assert (E.Kind = Ok, "energy computation");
            for I in 4 .. N + 3 loop
               Assert ((if Index.Im = 0.0 then abs (P (I).Re - Norm_Sqr (P (I)))
                        else Norm_Sqr (P (I)) - P (I).Re) <= 64.0 * F.Epsilon, "energy a");
               Assert ((if Index.Im = 0.0 then abs (Q (I).Re - Norm_Sqr (Q (I)))
                        else Norm_Sqr (Q (I)) - Q (I).Re) <= 64.0 * F.Epsilon, "energy b");
            end loop;
         end loop;
         end loop;
         for Size of Reals'[0.001, 0.1, 1.0, 10.0, 100.0] loop
         Internal_Coefficients (Size, (1.0, 0.0), P, Q, N, E);
         Assert (E.Kind = Ok, "matched internal");
         for I in 4 .. N + 3 loop
            Assert (Modulus (P (I) - API.Complex'(1.0, 0.0)) <= 64.0 * F.Epsilon
                    and Modulus (Q (I) - API.Complex'(1.0, 0.0)) <= 64.0 * F.Epsilon, "matched");
         end loop;
      end loop;
      end Energy;
      procedure Dipole_And_Matched is
      begin
      --  Given a small sphere, the first coefficients approach the dipole formula.
      for Index of API.Complex_Array'[(1.5, 0.0), (1.33, 0.1), (0.2, 3.0), (10.0, 10.0)] loop
         declare
            Size : constant Real := 1.0E-5;
            M2 : constant API.Complex := Index * Index;
            K : constant API.Complex := (M2 - API.Complex'(1.0, 0.0)) / (M2 + API.Complex'(2.0, 0.0));
            Want : constant API.Complex := Scale ((K.Im, -K.Re), Real (Long_Float'(2.0 / 3.0))
                                             * Size * Size * Size);
         begin
            API.Coefficients (Size, Index, P, Q, N, E);
            Assert (E.Kind = Ok and Modulus (P (4) - Want) <= 1.0E-6 * Modulus (Want), "dipole a");
            Assert (Modulus (Q (4)) <= 1.0E-6 * Modulus (P (4)), "dipole b");
         end;
      end loop;
      --  Given m=1, external scattering vanishes within recurrence roundoff.
      for Size of Reals'[0.01, 1.0, 40.0] loop
         API.Coefficients (Size, (1.0, 0.0), P, Q, N, E);
         Assert (E.Kind = Ok, "matched external");
         for I in 4 .. N + 3 loop
            Assert (Modulus (P (I)) <= 512.0 * F.Epsilon
                    and Modulus (Q (I)) <= 512.0 * F.Epsilon, "no scattering");
         end loop;
      end loop;
      end Dipole_And_Matched;
      procedure Subnormal_Inputs is
         Tiny : constant Real := F.Min_Positive * F.Epsilon;
         Small : constant Reals := [Tiny, F.Min_Positive - Tiny, F.Min_Positive];
         Xs : constant Reals := [Real (Long_Float'(1.0 / 1_048_576.0)), 1.0E-5, 0.1, 1.0];
      begin
         --  Given tiny valid indices, return finite coefficients or a No_Value error.
         for Size of Xs loop
            for V of Small loop
               for Index of API.Complex_Array'[(V, 0.0), (0.0, V), (V, V), (1.5, V)] loop
                  P := [others => (7.0, 7.0)]; Q := P;
                  API.Coefficients (Size, Index, P, Q, N, E);
                  Assert (E.Kind = Ok or E.Kind = No_Value, "tiny valid index");
                  if E.Kind = Ok then
                     for I in 4 .. N + 3 loop
                        Assert (Is_Finite (P (I)) and Is_Finite (Q (I)), "tiny finite");
                     end loop;
                  end if;
                  Assert (P (N + 4) = API.Complex'(7.0, 7.0)
                          and Q (N + 4) = P (N + 4), "tiny tail");
               end loop;
            end loop;
         end loop;
      end Subnormal_Inputs;
      procedure Surface_Continuity is
         External_A, External_B : API.Complex_Array (1 .. 150);
      begin
         --  Given internal and external fields, both fields and derivatives agree at the surface.
         for Index of API.Complex_Array'[(1.33, 0.0), (1.5, 0.01), (0.2, 3.0)] loop
            Internal_Coefficients (0.001, Index, P, Q, N, E);
            Assert (E.Kind = Ok and Modulus (Q (4) - API.Complex'(3.0, 0.0)
                    / (Index * Index + API.Complex'(2.0, 0.0))) < 1.0E-4, "internal dipole");
            for Size of Reals'[1.0, 3.0, 10.0] loop
               Internal_Coefficients (Size, Index, P, Q, N, E);
               Assert (E.Kind = Ok, "internal surface");
               API.Coefficients (Size, Index, External_A, External_B, L, E);
               Assert (E.Kind = Ok and L = N, "external surface");
               declare
                  Z : constant API.Complex := Scale (Index, Size);
                  PM0 : API.Complex := (F.Sin (Z.Re) * Math.Cosh (Z.Im),
                                       F.Cos (Z.Re) * Math.Sinh (Z.Im));
                  PM : API.Complex := PM0 / Z - API.Complex'
                    (F.Cos (Z.Re) * Math.Cosh (Z.Im), -F.Sin (Z.Re) * Math.Sinh (Z.Im));
                  P0 : Real := F.Sin (Size); H0 : Real := F.Cos (Size);
                  PV : Real := P0 / Size - H0; HV : Real := H0 / Size + P0;
                  Prev, Xi, DX, DPM : API.Complex;
                  DP, Old : Real;
               begin
                  for I in 1 .. 3 loop
                     Xi := (PV, -HV); DX := API.Complex'(P0, -H0) - Scale (Xi, Real (I) / Size);
                     DP := P0 - Real (I) / Size * PV; DPM := PM0 - Scale (PM / Z, Real (I));
                     declare
                        Left : constant API.Complex_Array := [P (I + 3) * PM, Q (I + 3) * PM,
                                                              P (I + 3) * DPM, Q (I + 3) * DPM];
                        Right : constant API.Complex_Array :=
                          [(API.Complex'(PV, 0.0) - External_B (I) * Xi) * Index,
                           API.Complex'(PV, 0.0) - External_A (I) * Xi,
                           API.Complex'(DP, 0.0) - External_B (I) * DX,
                           (API.Complex'(DP, 0.0) - External_A (I) * DX) * Index];
                     begin
                        for J in Left'Range loop
                           Assert (Modulus (Left (J) - Right (J)) <= 1.0E3 * F.Epsilon
                             * F.Max (1.0, F.Max (Modulus (Left (J)), Modulus (Right (J)))), "surface");
                        end loop;
                     end;
                     Prev := PM; PM := Scale (PM / Z, Real (2 * I + 1)) - PM0; PM0 := Prev;
                     Old := PV; PV := Real (2 * I + 1) / Size * PV - P0; P0 := Old;
                     Old := HV; HV := Real (2 * I + 1) / Size * HV - H0; H0 := Old;
                  end loop;
               end;
            end loop;
         end loop;
      end Surface_Continuity;
      procedure Check (T : in out Fixture) is
         pragma Unreferenced (T);
      begin
         Replay_All;
         Inputs_And_Work;
         Energy;
         Dipole_And_Matched;
         Subnormal_Inputs;
         Surface_Continuity;
      end Check;
   end Typed_Tests;
   package Single is new Typed_Tests (Float);
   package Double is new Typed_Tests (Long_Float);
   procedure Cross_Precision (T : in out Fixture) is
      pragma Unreferenced (T);
      package S is new Ricemath_Mie.Coefficients (Float);
      package D is new Ricemath_Mie.Coefficients (Long_Float);
      use D.Kernel;
      P, Q : S.Complex_Array (1 .. 60);
      U, V : D.Complex_Array (1 .. 60);
      N, L : Natural;
      E : Error;
      type Sizes is array (Positive range <>) of Float;
      Index : constant S.Complex := (1.5, 0.01);
   begin
      --  Given the same f32 inputs, f32 and f64 coefficients agree within the Rust bound.
      for X of Sizes'[0.1, 2.0, 30.0] loop
         S.Coefficients (X, Index, P, Q, N, E); Assert (E.Kind = Ok, "f32 comparison");
         D.Coefficients (Long_Float (X), (Long_Float (Index.Re), Long_Float (Index.Im)),
                         U, V, L, E);
         Assert (E.Kind = Ok and L = N, "f64 comparison");
         for I in 1 .. N loop
            Assert (Modulus (D.Complex'(Long_Float (P (I).Re), Long_Float (P (I).Im)) - U (I))
                    <= 1.0E-4 * Modulus (U (I)) + 1.0E-5 * Modulus (U (1)), "precision");
         end loop;
      end loop;
   end Cross_Precision;
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Coefficient replay and properties Float", Single.Check'Access));
      Suite.Add_Test (Caller.Create ("Coefficient replay and properties Long_Float", Double.Check'Access));
      Suite.Add_Test (Caller.Create ("Coefficient cross precision", Cross_Precision'Access));
   end Add_To;
end Coefficient_Tests;
