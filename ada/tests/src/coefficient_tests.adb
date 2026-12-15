with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ada.Containers;
with Ada.Numerics.Generic_Elementary_Functions;
with Fixtures;
with Ricemath_Mie.Coefficients;
with Ricemath_Mie.Floats;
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
      use API;
      use API.Kernel;
      package F is new Ricemath_Mie.Floats (Real);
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
         P, Q : Complex_Array (1 .. 10_175) := [others => (0.0, 0.0)];
      begin
         if Selected = 0 then
            Terms (Args (1), N, E);
         elsif Selected = 1 then
            Work_Len (Args (1), N, E);
         else
            Coefficients (Args (1), (Args (2), Args (3)), P, Q, N, E);
            if E.Kind = Ok then
               return (if Part = "a" then (P (Order).Re, P (Order).Im, E)
                       else (Q (Order).Re, Q (Order).Im, E));
            end if;
         end if;
         return (Real (N), 0.0, E);
      end Evaluate;
      procedure Internal_Replay is
         use type Ada.Containers.Count_Type;
         Rows : constant Fixtures.Table := Fixtures.Read_File
           ("tests/data/internal_coefficients" & Suffix & ".tsv");
         Count : Natural := 0;
      begin
         for Row of Rows.Rows loop
            declare
               function V (I : Positive) return Real is (Real (Fixtures.Number (Row.Element (I))));
               P, Q : Complex_Array (1 .. 150) := [others => (0.0, 0.0)];
               N : Natural;
               E : Error;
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
                  declare
                     I : constant Positive := Positive'Value (Row.Element (5));
                     Bound : constant Real := V (15) * F.Epsilon * V (16);
                  begin
                     Assert (Modulus (P (I) - Complex'(V (7), V (8))) <= Bound,
                             "internal c row" & Count'Image);
                     Assert (Modulus (Q (I) - Complex'(V (9), V (10))) <= Bound,
                             "internal d row" & Count'Image);
                     Assert (Modulus (Complex'(V (11), V (12)) - Complex'(V (7), V (8)))
                             <= 1.0E-6 * V (16), "internal X c");
                     Assert (Modulus (Complex'(V (13), V (14)) - Complex'(V (9), V (10)))
                             <= 1.0E-6 * V (16), "internal X d");
                  end;
               end if;
               Count := Count + 1;
            end;
         end loop;
         Assert (Count = (if Real'Machine_Mantissa = 24 then 211 else 217), "internal count");
      end Internal_Replay;
      P, Q : Complex_Array (4 .. 153) := [others => (7.0, 7.0)];
      W : Complex_Array (1 .. 301) := [others => (7.0, 7.0)];
      N, L : Natural;
      E : Error;
      type Reals is array (Positive range <>) of Real;
      Sizes : constant Reals := [0.001, 0.7, 3.0, 25.0, 100.0];
      Indices : constant Complex_Array := [(1.33, 0.0), (0.75, 0.0), (4.0, 0.0),
                                          (1.5, 0.01), (0.2, 3.0)];
      procedure Expect (Name : Argument_Name) is
      begin
         Assert (E = Error'(Invalid_Input, Name, (if Name = X then Bad_Size
                 elsif Name = M then Bad_Index else Work_Too_Short)), "error order");
      end Expect;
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
      --  Given invalid arguments together, checks report the first input and preserve buffers.
      Coefficients (F.NaN, (-1.0, 0.0), P (4 .. 5), Q, N, E); Expect (X);
      Coefficients (1.0, (-1.0, 0.0), P (4 .. 5), Q, N, E); Expect (M);
      Coefficients (1.0, (1.5, 0.0), P (4 .. 5), Q, N, E); Expect (A);
      Coefficients (1.0, (1.5, 0.0), P, Q (4 .. 5), N, E); Expect (B);
      Fill_Work (1.0, (1.5, 0.0), W (1 .. 23), N, E); Expect (Work);
      Assert (P (4) = Complex'(7.0, 7.0) and Q (4) = P (4), "input writes");
      Terms (1.0, N, E); Assert (E.Kind = Ok and N = 12, "term rule");
      Terms (1.0E-6, N, E); Assert (E.Kind = Ok and N = 3, "tiny term rule");
      Work_Len (1.0E4, N, E); Assert (E.Kind = Ok and N = 20_350, "work rule");
      Coefficients (1.0, (1.33, 0.01), P, Q, N, E);
      Assert (E.Kind = Ok and N = 12 and P (16) = Complex'(7.0, 7.0)
              and Q (16) = P (16), "extra elements");
      Fill_Work (1.0, (1.33, 0.01), W, L, E);
      Assert (E.Kind = Ok and L = N and W (25) = Complex'(7.0, 7.0), "work count");
      for I in 1 .. N loop
         Assert (W (I) = P (I + 3) and W (N + I) = Q (I + 3), "work layout");
      end loop;
      --  Given real or absorbing indices, each coefficient satisfies the energy bound.
      for Size of Sizes loop
         for Index of Indices loop
            Coefficients (Size, Index, P, Q, N, E);
            Assert (E.Kind = Ok, "energy computation");
            for I in 4 .. N + 3 loop
               Assert ((if Index.Im = 0.0 then abs (P (I).Re - Norm_Sqr (P (I)))
                        else Norm_Sqr (P (I)) - P (I).Re) <= 64.0 * F.Epsilon, "energy a");
               Assert ((if Index.Im = 0.0 then abs (Q (I).Re - Norm_Sqr (Q (I)))
                        else Norm_Sqr (Q (I)) - Q (I).Re) <= 64.0 * F.Epsilon, "energy b");
            end loop;
         end loop;
         Internal_Coefficients (Size, (1.0, 0.0), P, Q, N, E);
         Assert (E.Kind = Ok, "matched internal");
         for I in 4 .. N + 3 loop
            Assert (Modulus (P (I) - Complex'(1.0, 0.0)) <= 64.0 * F.Epsilon
                    and Modulus (Q (I) - Complex'(1.0, 0.0)) <= 64.0 * F.Epsilon, "matched");
         end loop;
      end loop;
      --  Given a small sphere, the first coefficients approach the dipole formula.
      for Index of Indices loop
         declare
            Size : constant Real := 1.0E-5;
            M2 : constant Complex := Index * Index;
            K : constant Complex := (M2 - Complex'(1.0, 0.0)) / (M2 + Complex'(2.0, 0.0));
            Want : constant Complex := Scale ((K.Im, -K.Re), Real (Long_Float'(2.0 / 3.0))
                                             * Size * Size * Size);
         begin
            Coefficients (Size, Index, P, Q, N, E);
            Assert (E.Kind = Ok and Modulus (P (4) - Want) <= 1.0E-6 * Modulus (Want), "dipole a");
            Assert (Modulus (Q (4)) <= 1.0E-6 * Modulus (P (4)), "dipole b");
         end;
      end loop;
      --  Given m=1, external scattering vanishes within recurrence roundoff.
      for Size of Sizes loop
         Coefficients (Size, (1.0, 0.0), P, Q, N, E);
         Assert (E.Kind = Ok, "matched external");
         for I in 4 .. N + 3 loop
            Assert (Modulus (P (I)) <= 512.0 * F.Epsilon
                    and Modulus (Q (I)) <= 512.0 * F.Epsilon, "no scattering");
         end loop;
      end loop;
   end Check;
   procedure Check_Float is new Check (Float);
   procedure Check_Long is new Check (Long_Float);
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Coefficient replay and properties Float", Check_Float'Access));
      Suite.Add_Test (Caller.Create ("Coefficient replay and properties Long_Float", Check_Long'Access));
   end Add_To;
end Coefficient_Tests;
