with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Mie.Anomalous_Diffraction;
with Ricemath_Mie; use Ricemath_Mie;

package body Anomalous_Forms_Tests with SPARK_Mode => Off is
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
      package A is new Ricemath_Mie.Anomalous_Diffraction (Real);
      use type A.U.Note_Kind;
      use type A.U.Input_Name;

      function Tol return Long_Float
      is (if Real'Machine_Mantissa = 24 then 2.0E-4 else 1.0E-11);

      function Mm (V, Sd : Real) return A.U.Measured
      is (Value => V, Std_Dev => Sd);

      procedure Run
        (Ext    : Boolean;
         X, Re, Im, Sx, Sre, Sim : Real;
         Corr   : A.U.Correlation;
         Plain  : out Real;
         Result : out A.U.Output;
         Fault  : out Error)
      is
         F1 : Error;
      begin
         if Ext then
            A.Q_Ext (X, (Re, Im), Plain, F1);
            A.Q_Ext (Mm (X, Sx), A.U.Measured_Complex'(Mm (Re, Sre), Mm (Im, Sim)), Corr,
                     Result, Fault);
         else
            A.Q_Abs (X, (Re, Im), Plain, F1);
            A.Q_Abs (Mm (X, Sx), A.U.Measured_Complex'(Mm (Re, Sre), Mm (Im, Sim)), Corr,
                     Result, Fault);
         end if;
         Assert (F1.Kind = Fault.Kind, "same fault kind");
      end Run;

      procedure Reference (T : in out Fixture) is
         pragma Unreferenced (T);
         File : Ada.Text_IO.File_Type;
         Rows : Natural := 0;
         Tab  : constant String := [ASCII.HT];
      begin
         --  Given the reference rows of the two functions, the gradients agree.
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
                 and then Line (Line'First .. T1 - 1)
                          in "anomalous_diffraction_q_ext"
                           | "anomalous_diffraction_q_abs"
               then
                  declare
                     Ext  : constant Boolean := Line (T1 - 1) = 't';
                     T2   : constant Natural :=
                       Ada.Strings.Fixed.Index (Line, Tab, T1 + 1);
                     T3   : constant Natural :=
                       Ada.Strings.Fixed.Index (Line, Tab, T2 + 1);
                     Ins  : constant String := Line (T1 + 1 .. T2 - 1);
                     S1   : constant Natural :=
                       Ada.Strings.Fixed.Index (Ins, ";");
                     S2   : constant Natural :=
                       Ada.Strings.Fixed.Index (Ins, ";", S1 + 1);
                     X    : constant Real :=
                       Real'Value (Ins (Ins'First .. S1 - 1));
                     Re   : constant Real := Real'Value (Ins (S1 + 1 .. S2 - 1));
                     Im   : constant Real := Real'Value (Ins (S2 + 1 .. Ins'Last));
                     Idx  : constant Positive :=
                       Positive'Value (Line (T2 + 1 .. T3 - 1)) + 1;
                     Want : constant Long_Float :=
                       Long_Float'Value (Line (T3 + 1 .. Line'Last));
                     Plain  : Real;
                     Result : A.U.Output;
                     Fault  : Error;
                  begin
                     Run (Ext, X, Re, Im, 0.0, 0.0, 0.0, A.U.Identity,
                          Plain, Result, Fault);
                     Assert (Fault.Kind = Ok, "reference call");
                     Assert
                       (abs (Long_Float (Result.Grad (Idx)) - Want)
                        <= Tol * (abs Want + 1.0E-6),
                        "gradient" & Idx'Image & " " & Line (Line'First .. T1 - 1));
                     Rows := Rows + 1;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Rows >= 12, "reference rows were used");
      end Reference;

      procedure Plain_Bits (T : in out Fixture) is
         pragma Unreferenced (T);
         Plain  : Real;
         Result : A.U.Output;
         Fault  : Error;
      begin
         --  Given the same input values, plain and uncertain values are equal.
         for Ext in Boolean loop
            Run (Ext, 10.0, 1.05, 0.01, 0.0, 0.0, 0.0, A.U.Identity,
                 Plain, Result, Fault);
            Assert (Fault.Kind = Ok and then Result.Value = Plain, "bits exact");
            Run (Ext, 10.0, 1.05, 0.01, 0.5, 0.01, 0.001, A.U.Identity,
                 Plain, Result, Fault);
            Assert (Fault.Kind = Ok and then Result.Value = Plain, "bits with sd");
         end loop;
      end Plain_Bits;

      procedure Special_Cases (T : in out Fixture) is
         pragma Unreferenced (T);
         R2     : constant A.U.Correlation :=
           [[1.0, 0.0, 0.0], [0.0, 1.0, 0.5], [0.0, 0.5, 1.0]];
         Plain  : Real;
         Cor    : A.U.Output;
         Ind    : A.U.Output;
         Near   : A.U.Output;
         Fault  : Error;
         Want   : Long_Float;
         G2     : Long_Float;
         G3     : Long_Float;
      begin
         --  Given a correlated case, the std_dev includes the correlation.
         Run (True, 10.0, 1.05, 0.01, 0.0, 0.01, 0.005, R2,
              Plain, Cor, Fault);
         Run (True, 10.0, 1.05, 0.01, 0.0, 0.01, 0.005, A.U.Identity,
              Plain, Ind, Fault);
         G2 := Long_Float (Cor.Grad (2));
         G3 := Long_Float (Cor.Grad (3));
         Want :=
           G2 ** 2 * 0.01 ** 2 + G3 ** 2 * 0.005 ** 2
           + 2.0 * 0.5 * G2 * G3 * 0.01 * 0.005;
         Assert
           (abs (Long_Float (A.U.Deviation (Cor)) ** 2 - Want)
            <= 1.0E-3 * abs Want + 1.0E-9,
            "correlated variance");
         Assert
           (A.U.Deviation (Cor) /= A.U.Deviation (Ind),
            "correlation changes std_dev");
         --  Given x within 2 std_dev of 0, the note names x.
         Run (True, 0.5, 1.05, 0.01, 0.4, 0.0, 0.0, A.U.Identity,
              Plain, Near, Fault);
         Assert
           (Near.Note.Kind = A.U.Near_Limit
            and then Near.Note.Input = A.U.Input_X,
            "near_limit x");
         --  Given m_im within 2 std_dev of 0, the note names m_im.
         Run (False, 10.0, 1.05, 0.001, 0.0, 0.0, 0.001, A.U.Identity,
              Plain, Near, Fault);
         Assert
           (Near.Note.Kind = A.U.Near_Limit
            and then Near.Note.Input = A.U.Input_M_Im,
            "near_limit m_im");
         --  Given a valid input, the output is available (no value step).
         Assert (A.U.Is_Available (Near), "available");
         --  Given an invalid input, the fault is the plain fault.
         Run (True, -1.0, 1.05, 0.01, 0.0, 0.0, 0.0, A.U.Identity,
              Plain, Near, Fault);
         Assert (Fault.Kind = Invalid_Input, "plain fault");
      end Special_Cases;
   end Checks;

   package Single is new Checks (Float);
   package Double is new Checks (Long_Float);

   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test
        (Caller.Create ("anomalous f32 reference", Single.Reference'Access));
      Suite.Add_Test
        (Caller.Create ("anomalous f64 reference", Double.Reference'Access));
      Suite.Add_Test
        (Caller.Create ("anomalous f32 bits", Single.Plain_Bits'Access));
      Suite.Add_Test
        (Caller.Create ("anomalous f64 bits", Double.Plain_Bits'Access));
      Suite.Add_Test
        (Caller.Create ("anomalous f32 special", Single.Special_Cases'Access));
      Suite.Add_Test
        (Caller.Create ("anomalous f64 special", Double.Special_Cases'Access));
   end Add_To;
end Anomalous_Forms_Tests;
