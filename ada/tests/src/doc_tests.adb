with Ada.Containers.Vectors;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Mie_Example;

package body Doc_Tests with SPARK_Mode => Off is
   --  SPARK is off: the tests read files.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);

   package Line_Vectors is new Ada.Containers.Vectors (Positive, Unbounded_String);
   subtype Lines is Line_Vectors.Vector;

   Page : constant String := "docs/ada.md";

   --  The gate runs from the repository root.
   function Read (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (To_Unbounded_String (Ada.Text_IO.Get_Line (File)));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   --  The lines of the fenced block that follows the marker line.
   function Block_After (Text : Lines; Marker : String) return Lines is
      Result : Lines;
      Index  : Natural := 0;
   begin
      for I in Text.First_Index .. Text.Last_Index loop
         if To_String (Text (I)) = Marker then
            Index := I;
            exit;
         end if;
      end loop;
      Assert (Index > 0, "no marker in " & Page & ": " & Marker);
      Index := Index + 2;
      while Index <= Text.Last_Index and then To_String (Text (Index)) /= "```" loop
         Result.Append (Text (Index));
         Index := Index + 1;
      end loop;
      return Result;
   end Block_After;

   procedure Same (Expected, Actual : Lines; Label : String) is
      Count : constant Natural := Natural'Max (Natural (Expected.Length), Natural (Actual.Length));
   begin
      for I in 1 .. Count loop
         declare
            Left  : constant String :=
              (if I <= Natural (Expected.Length) then To_String (Expected (I)) else "<none>");
            Right : constant String :=
              (if I <= Natural (Actual.Length) then To_String (Actual (I)) else "<none>");
         begin
            Assert (Left = Right,
                    Label & " line" & I'Image & " differs: page has '" & Left
                    & "' but the program has '" & Right & "'");
         end;
      end loop;
   end Same;

   function Split (Text : String) return Lines is
      Result : Lines;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.LF then
            Result.Append (To_Unbounded_String (Text (First .. I - 1)));
            First := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   procedure Test_Example_Output (T : in out Fixture) is
      pragma Unreferenced (T);
      Text : constant Lines := Read (Page);
   begin
      Same (Block_After (Text, "<!-- expected output of ada/examples/show_example -->"),
            Split (Mie_Example.Output), "example output");
   end Test_Example_Output;

   procedure Test_Example_Code (T : in out Fixture) is
      pragma Unreferenced (T);
      Text : constant Lines := Read (Page);
   begin
      Same (Block_After (Text, "<!-- code of ada/examples/mie_example.adb -->"),
            Read ("ada/examples/mie_example.adb"), "example code");
   end Test_Example_Code;

   Names : constant String :=
     " Terms Work_Len Coefficients Internal_Coefficients Q_Ext Q_Sca Q_Abs"
     & " Single_Scattering_Albedo Forward_Amplitude Back_Amplitude"
     & " Q_Ext_Optical_Theorem Amplitude_S1 Amplitude_S2 Asymmetry Q_Pr Q_Back"
     & " Lidar_Ratio Mueller_S11 Mueller_S12 Mueller_S33 Mueller_S34"
     & " Phase_Function Linear_Polarization Rayleigh_Q_Sca Rayleigh_Q_Abs"
     & " Rayleigh_Q_Ext Rayleigh_Q_Back Rayleigh_Q_Ext_Second_Order ";

   procedure Test_Functions_Documented (T : in out Fixture) is
      pragma Unreferenced (T);
      Text : constant Lines := Read (Page);
   begin
      for I in Names'First + 1 .. Names'Last loop
         if Names (I - 1) = ' ' then
            declare
               Last  : Natural := I;
               Found : Boolean := False;
            begin
               while Names (Last + 1) /= ' ' loop
                  Last := Last + 1;
               end loop;
               for Line of Text loop
                  Found := Found or else To_String (Line) = "### " & Names (I .. Last);
               end loop;
               Assert (Found, "no section for " & Names (I .. Last) & " in " & Page);
            end;
         end if;
      end loop;
   end Test_Functions_Documented;

   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Page example output", Test_Example_Output'Access));
      Suite.Add_Test (Caller.Create ("Page example code", Test_Example_Code'Access));
      Suite.Add_Test (Caller.Create ("Page names every function", Test_Functions_Documented'Access));
   end Add_To;
end Doc_Tests;
