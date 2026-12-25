with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Mie.Physical;
with Ricemath_Mie.Sampling;
with Ricemath_Mie; use Ricemath_Mie;

package body Uncertain_Forms_Tests with SPARK_Mode => Off is
   --  SPARK is off: the tests use files and floating-point arithmetic.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);

   generic
      type Real is digits <>;
   package Checks is
      procedure Reference (T : in out Fixture);
      procedure Plain_Bits (T : in out Fixture);
      procedure Special_Cases (T : in out Fixture);
   end Checks;

   package body Checks is
      package P is new Ricemath_Mie.Physical (Real);
      package S is new Ricemath_Mie.Sampling (Real);
      use type S.Unc.Note_Kind;
      use type S.Unc.Input_Name;
      use type P.U.Note_Kind;
      use type P.U.Input_Name;

      Kinds : constant := 4;
      type Grad_Array is array (1 .. 3) of Real;

      function Name_Of (Kind : Natural) return String
      is (case Kind is
            when 0      => "cross_section",
            when 1      => "efficiency_from_cross_section",
            when 2      => "henyey_greenstein_phase",
            when others => "henyey_greenstein_sample");

      function Tol return Long_Float
      is (if Real'Machine_Mantissa = 24 then 2.0E-4 else 1.0E-11);

      function Mp (V, Sd : Real) return P.U.Measured
      is (Value => V, Std_Dev => Sd);

      function Ms (V, Sd : Real) return S.Unc.Measured
      is (Value => V, Std_Dev => Sd);

      --  Plain and uncertain call of one kind: value, uncertain value, grad.
      procedure Both
        (Kind    : Natural;
         A, B    : Real;
         Plain   : out Real;
         Unc     : out Real;
         Grad    : out Grad_Array;
         Ok_Both : out Boolean)
      is
         F1, F2 : Error;
         Op     : P.U.Output;
         Os     : S.Unc.Output;
      begin
         Grad := [others => 0.0];
         case Kind is
            when 0      =>
               P.Cross_Section (A, B, Plain, F1);
               P.Cross_Section (Mp (A, 0.0), Mp (B, 0.0), Op, F2);
            when 1      =>
               P.Efficiency_From_Cross_Section (A, B, Plain, F1);
               P.Efficiency_From_Cross_Section
                 (Mp (A, 0.0), Mp (B, 0.0), Op, F2);
            when 2      =>
               S.Henyey_Greenstein_Phase (A, B, Plain, F1);
               S.Henyey_Greenstein_Phase (Ms (A, 0.0), Ms (B, 0.0), Os, F2);
            when others =>
               S.Henyey_Greenstein_Sample (A, B, Plain, F1);
               S.Henyey_Greenstein_Sample (Ms (A, 0.0), Ms (B, 0.0), Os, F2);
         end case;
         Ok_Both := F1.Kind = Ok and then F2.Kind = Ok;
         if Kind < 2 then
            Unc := Op.Value;
            Grad := Grad_Array (Op.Grad);
         else
            Unc := Os.Value;
            Grad := Grad_Array (Os.Grad);
         end if;
      end Both;

      procedure Reference (T : in out Fixture) is
         pragma Unreferenced (T);
         File : Ada.Text_IO.File_Type;
         Rows : Natural := 0;
         Tab  : constant String := [ASCII.HT];
      begin
         --  Given the reference rows of the four functions, the gradients agree.
         Ada.Text_IO.Open
           (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               T1   : constant Natural := Ada.Strings.Fixed.Index (Line, Tab);
            begin
               if Line'Length > 0
                 and then Line (Line'First) /= '#'
                 and then T1 > 0
               then
                  for Kind in 0 .. Kinds - 1 loop
                     if Line (Line'First .. T1 - 1) = Name_Of (Kind) then
                        declare
                           T2   : constant Natural :=
                             Ada.Strings.Fixed.Index (Line, Tab, T1 + 1);
                           T3   : constant Natural :=
                             Ada.Strings.Fixed.Index (Line, Tab, T2 + 1);
                           Ins  : constant String := Line (T1 + 1 .. T2 - 1);
                           S1   : constant Natural :=
                             Ada.Strings.Fixed.Index (Ins, ";");
                           A    : constant Real :=
                             Real'Value (Ins (Ins'First .. S1 - 1));
                           B    : constant Real :=
                             Real'Value (Ins (S1 + 1 .. Ins'Last));
                           Idx  : constant Positive :=
                             Positive'Value (Line (T2 + 1 .. T3 - 1)) + 1;
                           Want : constant Long_Float :=
                             Long_Float'Value (Line (T3 + 1 .. Line'Last));
                           V1, V2 : Real;
                           Gr     : Grad_Array;
                           Good   : Boolean;
                        begin
                           Both (Kind, A, B, V1, V2, Gr, Good);
                           Assert (Good, "reference call");
                           Assert
                             (abs (Long_Float (Gr (Idx)) - Want)
                              <= Tol * (abs Want + 1.0E-6),
                              Name_Of (Kind) & " gradient" & Idx'Image);
                           Rows := Rows + 1;
                        end;
                     end if;
                  end loop;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Rows >= 12, "reference rows were used");
      end Reference;

      procedure Plain_Bits (T : in out Fixture) is
         pragma Unreferenced (T);
         V1, V2 : Real;
         Gr     : Grad_Array;
         Good   : Boolean;
      begin
         --  Given the same input values, plain and uncertain values are equal.
         for Kind in 0 .. Kinds - 1 loop
            Both (Kind, 0.4, 0.3, V1, V2, Gr, Good);
            Assert (Good and then V1 = V2, Name_Of (Kind) & " bits");
         end loop;
      end Plain_Bits;

      procedure Special_Cases (T : in out Fixture) is
         pragma Unreferenced (T);
         R2   : constant S.Unc.Correlation :=
           [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]];
         Cor  : S.Unc.Output;
         Ind  : S.Unc.Output;
         Near : S.Unc.Output;
         Cp   : P.U.Output;
         F    : Error;
         Want : Long_Float;
      begin
         --  Given a correlated case, the std_dev includes the correlation.
         S.Henyey_Greenstein_Phase
           (Ms (0.5, 0.01), Ms (0.3, 0.02), R2, Cor, F);
         S.Henyey_Greenstein_Phase (Ms (0.5, 0.01), Ms (0.3, 0.02), Ind, F);
         Assert (F.Kind = Ok, "ok");
         Want :=
           Long_Float (Cor.Grad (1)) ** 2 * 0.01 ** 2
           + Long_Float (Cor.Grad (2)) ** 2 * 0.02 ** 2
           + 2.0 * 0.5 * Long_Float (Cor.Grad (1)) * Long_Float (Cor.Grad (2))
             * 0.01 * 0.02;
         Assert
           (abs (Long_Float (S.Unc.Deviation (Cor)) ** 2 - Want)
            <= 1.0E-3 * abs Want + 1.0E-9,
            "correlated variance");
         Assert
           (S.Unc.Deviation (Cor) /= S.Unc.Deviation (Ind),
            "correlation changes std_dev");
         --  Given g within 2 std_dev of 1, the note names g.
         S.Henyey_Greenstein_Phase (Ms (0.99, 0.01), Ms (0.3, 0.0), Near, F);
         Assert
           (Near.Note.Kind = S.Unc.Near_Limit
            and then Near.Note.Input = S.Unc.Input_G,
            "near_limit g");
         --  Given q at 2 std_dev from 0, the note names q.
         P.Cross_Section (Mp (0.01, 0.01), Mp (1.0, 0.0), Cp, F);
         Assert
           (Cp.Note.Kind = P.U.Near_Limit and then Cp.Note.Input = P.U.Input_Q,
            "near_limit q");
         --  Given an invalid input, the fault is the plain fault.
         P.Cross_Section (Mp (1.0, 0.0), Mp (-1.0, 0.0), Cp, F);
         Assert (F.Kind = Invalid_Input, "plain fault");
      end Special_Cases;
   end Checks;

   package Single is new Checks (Float);
   package Double is new Checks (Long_Float);

   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test
        (Caller.Create ("forms f32 reference", Single.Reference'Access));
      Suite.Add_Test
        (Caller.Create ("forms f64 reference", Double.Reference'Access));
      Suite.Add_Test
        (Caller.Create ("forms f32 bits", Single.Plain_Bits'Access));
      Suite.Add_Test
        (Caller.Create ("forms f64 bits", Double.Plain_Bits'Access));
      Suite.Add_Test
        (Caller.Create ("forms f32 special", Single.Special_Cases'Access));
      Suite.Add_Test
        (Caller.Create ("forms f64 special", Double.Special_Cases'Access));
   end Add_To;
end Uncertain_Forms_Tests;
