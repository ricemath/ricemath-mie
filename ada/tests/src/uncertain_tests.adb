with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Mie.Rayleigh;
with Ricemath_Mie; use Ricemath_Mie;

package body Uncertain_Tests with SPARK_Mode => Off is
   --  SPARK is off: the tests use files and floating-point arithmetic.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);

   function Has (Text, Part : String) return Boolean
   is (Ada.Strings.Fixed.Index (Text, Part) > 0);

   generic
      type Real is digits <>;
   package Checks is
      procedure Plain_Compatible (T : in out Fixture);
      procedure Reference (T : in out Fixture);
      procedure Covariance (T : in out Fixture);
      procedure Invalid (T : in out Fixture);
      procedure Limits (T : in out Fixture);
      procedure Seams (T : in out Fixture);
   end Checks;

   package body Checks is
      package R is new Ricemath_Mie.Rayleigh (Real);
      use type R.U.Note_Kind;
      use type R.U.Input_Name;
      subtype Out_T is R.U.Output;

      function Me (V, S : Real) return R.U.Measured
      is (Value => V, Std_Dev => S);

      function Mc (Re, Im : R.U.Measured) return R.U.Measured_Complex
      is (Re => Re, Im => Im);

      function Tol return Long_Float
      is (if Real'Machine_Mantissa = 24 then 2.0E-4 else 1.0E-11);

      procedure Call
        (Kind   : Natural;
         X      : R.U.Measured;
         M      : R.U.Measured_Complex;
         Result : out Out_T;
         Fault  : out Error) is
      begin
         case Kind is
            when 0      => R.Q_Sca (X, M, Result, Fault);
            when 1      => R.Q_Abs (X, M, Result, Fault);
            when 2      => R.Q_Ext (X, M, Result, Fault);
            when 3      => R.Q_Back (X, M, Result, Fault);
            when others => R.Q_Ext_Second_Order (X, M, Result, Fault);
         end case;
      end Call;

      procedure Plain
        (Kind : Natural; X, A, B : Real; Value : out Real; Fault : out Error) is
      begin
         case Kind is
            when 0      => R.Q_Sca (X, (A, B), Value, Fault);
            when 1      => R.Q_Abs (X, (A, B), Value, Fault);
            when 2      => R.Q_Ext (X, (A, B), Value, Fault);
            when 3      => R.Q_Back (X, (A, B), Value, Fault);
            when others => R.Q_Ext_Second_Order (X, (A, B), Value, Fault);
         end case;
      end Plain;

      procedure Plain_Compatible (T : in out Fixture) is
         pragma Unreferenced (T);
         V : Real;
         F : Error;
         O : Out_T;
         G : Error;
      begin
         --  Given unqualified plain literals, the plain call compiles unchanged
         --  and the measured call returns the same bits.
         for Kind in 0 .. 4 loop
            Plain (Kind, 0.1, 1.5, 0.01, V, F);
            Assert (F.Kind = Ok, "plain ok");
            Call (Kind, Me (0.1, 0.001), Mc (Me (1.5, 0.01), Me (0.01, 0.0)), O, G);
            Assert (G.Kind = Ok and then R.U.Nominal (O) = V, "plain bits");
         end loop;
         R.Q_Sca (0.1, (1.5, 0.01), V, F);
         Assert (F.Kind = Ok, "unqualified literals");
      end Plain_Compatible;

      function Name_Of (Kind : Natural) return String
      is (case Kind is
            when 0      => "rayleigh_q_sca",
            when 1      => "rayleigh_q_abs",
            when 2      => "rayleigh_q_ext",
            when 3      => "rayleigh_q_back",
            when others => "rayleigh_q_ext_second_order");

      procedure Reference (T : in out Fixture) is
         pragma Unreferenced (T);
         File : Ada.Text_IO.File_Type;
         Rows : Natural := 0;
         Tab  : constant String := [ASCII.HT];
      begin
         --  Given the rayleigh rows of the reference table, the gradients agree.
         Ada.Text_IO.Open
           (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               T1   : constant Natural := Ada.Strings.Fixed.Index (Line, Tab);
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' and then T1 > 0 then
                  for Kind in 0 .. 4 loop
                     if Line (Line'First .. T1 - 1) = Name_Of (Kind) then
                        declare
                           T2   : constant Natural := Ada.Strings.Fixed.Index (Line, Tab, T1 + 1);
                           T3   : constant Natural := Ada.Strings.Fixed.Index (Line, Tab, T2 + 1);
                           Ins  : constant String := Line (T1 + 1 .. T2 - 1);
                           S1   : constant Natural := Ada.Strings.Fixed.Index (Ins, ";");
                           S2   : constant Natural := Ada.Strings.Fixed.Index (Ins, ";", S1 + 1);
                           X    : constant Real := Real'Value (Ins (Ins'First .. S1 - 1));
                           A    : constant Real := Real'Value (Ins (S1 + 1 .. S2 - 1));
                           B    : constant Real := Real'Value (Ins (S2 + 1 .. Ins'Last));
                           Idx  : constant Positive := Positive'Value (Line (T2 + 1 .. T3 - 1)) + 1;
                           Want : constant Long_Float := Long_Float'Value (Line (T3 + 1 .. Line'Last));
                           O    : Out_T;
                           F    : Error;
                        begin
                           Call (Kind, Me (X, 0.0), Mc (Me (A, 0.0), Me (B, 0.0)), O, F);
                           Assert (F.Kind = Ok, "reference call");
                           Assert
                             (abs (Long_Float (O.Grad (Idx)) - Want) <= Tol * (abs Want + 1.0E-6),
                              Name_Of (Kind) & " gradient" & Idx'Image);
                           Rows := Rows + 1;
                        end;
                     end if;
                  end loop;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Rows >= 60, "rows checked");
      end Reference;

      procedure Covariance (T : in out Fixture) is
         pragma Unreferenced (T);
         O1, O2, O3, O4 : Out_T;
         F : Error;
         C : R.U.Correlation := R.U.Identity;
         G : R.U.Gradient;
         V : Long_Float;
      begin
         --  Given independent inputs, variance is the sum of g_i^2 u_i^2.
         R.Q_Ext (Me (0.1, 0.001), Mc (Me (1.5, 0.01), Me (0.01, 0.002)), O1, F);
         G := O1.Grad;
         V := (Long_Float (G (1)) * 0.001) ** 2
              + (Long_Float (G (2)) * 0.01) ** 2
              + (Long_Float (G (3)) * 0.002) ** 2;
         Assert (abs (Long_Float (R.U.Deviation (O1)) ** 2 - V) <= 1.0E-3 * V, "independent");
         --  Given a correlation, the cross term is added.
         C (1, 2) := 0.5;
         C (2, 1) := 0.5;
         R.Q_Ext (Me (0.1, 0.001), Mc (Me (1.5, 0.01), Me (0.01, 0.002)), C, O2, F);
         V := V + 2.0 * 0.5 * Long_Float (G (1)) * Long_Float (G (2)) * 0.001 * 0.01;
         Assert (abs (Long_Float (R.U.Deviation (O2)) ** 2 - V) <= 1.0E-3 * abs V, "correlated");
         --  Given a partly exact input, its gradient is still complete.
         R.Q_Ext (Me (0.1, 0.0), Mc (Me (1.5, 0.01), Me (0.01, 0.002)), O3, F);
         Assert (O3.Grad (1) = G (1) and then O3.Grad (1) /= 0.0, "exact gradient");
         --  Given only exact inputs, the deviation is zero.
         R.Q_Ext (R.U.Exact (0.1), Mc (R.U.Exact (1.5), R.U.Exact (0.01)), O4, F);
         Assert (R.U.Deviation (O4) = 0.0, "all exact");
      end Covariance;

      procedure Invalid (T : in out Fixture) is
         pragma Unreferenced (T);
         O   : Out_T;
         F   : Error;
         Bad : Boolean;
         C   : R.U.Correlation := R.U.Identity;
      begin
         --  Given a negative standard deviation, the exception names std_dev.
         Bad := False;
         begin
            R.Q_Sca (Me (0.1, -1.0), Mc (R.U.Exact (1.5), R.U.Exact (0.0)), O, F);
         exception
            when E : R.U.Std_Dev_Error =>
               Bad := Has (Ada.Exceptions.Exception_Message (E), "std_dev of input x");
         end;
         Assert (Bad, "negative std_dev");
         --  Given a bad correlation, the exception says so.
         C (1, 2) := 2.0;
         Bad := False;
         begin
            R.Q_Sca (R.U.Exact (0.1), Mc (R.U.Exact (1.5), R.U.Exact (0.0)), C, O, F);
         exception
            when R.U.Correlation_Error => Bad := True;
         end;
         Assert (Bad, "bad correlation");
         --  Given an invalid nominal value, Fault is the plain error.
         R.Q_Sca (R.U.Exact (-1.0), Mc (R.U.Exact (1.5), R.U.Exact (0.0)), O, F);
         Assert (F.Kind = Invalid_Input and then F.Name = X, "plain error x");
         R.Q_Sca (R.U.Exact (1.0), Mc (R.U.Exact (-1.5), R.U.Exact (0.0)), O, F);
         Assert (F.Kind = Invalid_Input and then F.Name = M, "plain error m");
         --  Given a fault, the output has no value and access raises.
         Assert (not R.U.Is_Available (O), "no output on a fault");
         begin
            Bad := R.U.Nominal (O) = 0.0;
         exception
            when R.U.Unavailable_Error => Bad := True;
         end;
         Assert (Bad, "unavailable raises");
      end Invalid;

      procedure Limits (T : in out Fixture) is
         pragma Unreferenced (T);
         O : Out_T;
         F : Error;
      begin
         --  Given x within 2 sd of 0, the call succeeds with a near_limit note.
         R.Q_Sca (Me (0.1, 0.06), Mc (R.U.Exact (1.5), R.U.Exact (0.01)), O, F);
         Assert (F.Kind = Ok and then O.Note.Kind = R.U.Near_Limit, "note kind");
         Assert (Has (R.U.Image (O), "(near_limit: x)"), "image x");
         --  Given m_im at its corner 0, the note names m_im.
         R.Q_Sca (R.U.Exact (0.1), Mc (R.U.Exact (1.5), Me (0.0, 0.01)), O, F);
         Assert (Has (R.U.Image (O), "(near_limit: m_im)"), "image m_im");
         --  Given far-from-limit inputs, there is no note.
         R.Q_Sca (Me (0.5, 0.001), Mc (Me (1.5, 0.01), Me (0.1, 0.01)), O, F);
         Assert (O.Note.Kind = R.U.No_Note and then not Has (R.U.Image (O), "near_limit"),
                 "no note");
      end Limits;

      procedure Seams (T : in out Fixture) is
         pragma Unreferenced (T);
         Sd  : constant R.U.Std_Devs := [1.0, 0.0, 0.0];
         S   : R.U.Spec;
         Bad : Boolean := False;
      begin
         S.Value := 1.0;
         S.Seam := R.U.Input_X;
         S.Side_Count := 2;
         --  Given a corner with step 0.005 and u = 1, u+s is reported.
         S.Sides (1) := (1.0, [1.0, 0.0, 0.0]);
         S.Sides (2) := (1.005, [2.0, 0.0, 0.0]);
         declare
            A : constant R.U.Output_Array := R.U.Propagate ([S], Sd);
         begin
            Assert (R.U.Is_Available (A (1)), "corner available");
            Assert (abs (Long_Float (A (1).Std_Dev) - 2.005) < 1.0E-5, "u+s");
            Assert (A (1).Note.Kind = R.U.Near_Limit and then A (1).Note.Input = R.U.Input_X,
                    "seam note");
         end;
         --  Given a jump (s > 0.01 u), the output is unavailable and the
         --  second output survives.
         S.Sides (2) := (2.0, [1.0, 0.0, 0.0]);
         declare
            Other : R.U.Spec;
            A     : R.U.Output_Array (1 .. 2);
         begin
            Other.Value := 3.0;
            Other.Grad := [1.0, 0.0, 0.0];
            A := R.U.Propagate ([S, Other], Sd);
            Assert (not R.U.Is_Available (A (1)), "jump unavailable");
            Assert (R.U.Is_Available (A (2)), "other output kept");
            begin
               Bad := R.U.Nominal (A (1)) = 0.0;
            exception
               when R.U.Unavailable_Error => Bad := True;
            end;
            Assert (Bad, "unavailable access raises");
         end;
         --  Given a jump with no other output, the call fails.
         begin
            declare
               A : constant R.U.Output_Array := R.U.Propagate ([S], Sd);
            begin
               Bad := A'Length = 0;
            end;
         exception
            when R.U.Unavailable_Error => Bad := True;
         end;
         Assert (Bad, "no output fails");
         --  Given equal sides and exact inputs, the output stays exact.
         S.Sides (2) := (1.0, [1.0, 0.0, 0.0]);
         declare
            A : constant R.U.Output_Array := R.U.Propagate ([S], [0.0, 0.0, 0.0]);
         begin
            Assert (R.U.Deviation (A (1)) = 0.0, "zero step exact");
         end;
      end Seams;
   end Checks;

   package Single is new Checks (Float);
   package Double is new Checks (Long_Float);

   procedure Test_Page (T : in out Fixture) is
      pragma Unreferenced (T);
      File    : Ada.Text_IO.File_Type;
      Use_At, Unc_At, Line_No, First_Plain, First_Unc : Natural := 0;
      Both    : Natural := 0;
      Has_Note, Has_Image, Has_Same : Boolean := False;
   begin
      --  Given the Ada page, plain usage precedes the uncertainty section,
      --  which shows both calls and explains Note, Image and plain calls.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "docs/ada.md");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Line_No := Line_No + 1;
            if L = "## Use" then
               Use_At := Line_No;
            elsif L = "## Uncertainty" then
               Unc_At := Line_No;
            end if;
            if First_Plain = 0 and then Has (L, "Q_Sca (") then
               First_Plain := Line_No;
            end if;
            if First_Unc = 0 and then Has (L, "Measured") then
               First_Unc := Line_No;
            end if;
            if Unc_At > 0 then
               Has_Note := Has_Note or else Has (L, "Note");
               Has_Image := Has_Image or else Has (L, "Image");
               Has_Same := Has_Same or else Has (L, "plain calls do not change");
               if Has (L, "U.Measured") or else Has (L, "Measured_Complex") then
                  Both := Both + 1;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Use_At > 0 and then Unc_At > Use_At, "section order");
      Assert (First_Plain > 0 and then First_Plain < First_Unc, "plain first");
      Assert (Has_Note and then Has_Image and then Has_Same and then Both > 0,
              "section content");
   end Test_Page;

   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Uncertainty plain Float", Single.Plain_Compatible'Access));
      Suite.Add_Test (Caller.Create ("Uncertainty plain Long_Float", Double.Plain_Compatible'Access));
      Suite.Add_Test (Caller.Create ("Uncertainty reference Float", Single.Reference'Access));
      Suite.Add_Test (Caller.Create ("Uncertainty reference Long_Float", Double.Reference'Access));
      Suite.Add_Test (Caller.Create ("Uncertainty covariance Float", Single.Covariance'Access));
      Suite.Add_Test (Caller.Create ("Uncertainty covariance Long_Float", Double.Covariance'Access));
      Suite.Add_Test (Caller.Create ("Uncertainty invalid Float", Single.Invalid'Access));
      Suite.Add_Test (Caller.Create ("Uncertainty invalid Long_Float", Double.Invalid'Access));
      Suite.Add_Test (Caller.Create ("Uncertainty limits Float", Single.Limits'Access));
      Suite.Add_Test (Caller.Create ("Uncertainty limits Long_Float", Double.Limits'Access));
      Suite.Add_Test (Caller.Create ("Uncertainty seams Float", Single.Seams'Access));
      Suite.Add_Test (Caller.Create ("Uncertainty seams Long_Float", Double.Seams'Access));
      Suite.Add_Test (Caller.Create ("Uncertainty page", Test_Page'Access));
   end Add_To;
end Uncertain_Tests;
