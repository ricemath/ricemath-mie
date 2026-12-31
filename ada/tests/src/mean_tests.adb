with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Ricemath_Mie.Efficiency;
with Ricemath_Mie; use Ricemath_Mie;

package body Mean_Tests with SPARK_Mode => Off is
   --  SPARK is off: the tests use files and floating-point arithmetic.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   package Caller is new AUnit.Test_Caller (Fixture);

   generic
      type Real is digits <>;
   package Checks is
      procedure Reference (T : in out Fixture);
      procedure Invalid (T : in out Fixture);
   end Checks;

   package body Checks is
      package E is new Ricemath_Mie.Efficiency (Real);

      Tab    : constant String := [ASCII.HT];
      Suffix : constant String :=
        (if Real'Machine_Mantissa = 24 then "_f32" else "");
      --  Absolute tolerance: the efficiencies are of order 1, and the
      --  absorption of a real index is a rounding residue near 0.
      Tol    : constant Long_Float :=
        (if Real'Machine_Mantissa = 24 then 2.0E-4 else 1.0E-11);

      --  Field N (1 based) of a tab separated line.
      function Field (Line : String; N : Positive) return String is
         First : Natural := Line'First;
         Stop  : Natural;
      begin
         for I in 2 .. N loop
            First := Ada.Strings.Fixed.Index (Line, Tab, First) + 1;
         end loop;
         Stop := Ada.Strings.Fixed.Index (Line, Tab, First);
         if Stop = 0 then
            return Line (First .. Line'Last);
         end if;
         return Line (First .. Stop - 1);
      end Field;

      --  A number of the data. nan and inf are not in Ada 'Value; the
      --  rows that have them are error rows, so -1.0 gives the same fault.
      function Num (S : String) return Real is
        (if S = "nan" or else S = "inf" or else S = "-inf"
         then -1.0 else Real'Value (S));

      --  Comma separated numbers, indexed from 1.
      function List (S : String) return E.Real_Vector is
         Count : Natural := 1;
         Pos   : Natural := S'First;
         Next  : Natural;
      begin
         if S'Length = 0 then
            return E.Real_Vector'(1 .. 0 => 0.0);
         end if;
         for I in S'Range loop
            if S (I) = ',' then
               Count := Count + 1;
            end if;
         end loop;
         declare
            V : E.Real_Vector (1 .. Count);
         begin
            for I in V'Range loop
               Next := Ada.Strings.Fixed.Index (S, ",", Pos);
               if Next = 0 then
                  Next := S'Last + 1;
               end if;
               V (I) := Num (S (Pos .. Next - 1));
               Pos := Next + 1;
            end loop;
            return V;
         end;
      end List;

      Buffer : E.Complex_Array (1 .. 20_350);

      procedure Reference (T : in out Fixture) is
         pragma Unreferenced (T);
         File : Ada.Text_IO.File_Type;
         Rows : Natural := 0;
      begin
         --  Given the size distribution rows, each mean matches its reference.
         Ada.Text_IO.Open
           (File, Ada.Text_IO.In_File,
            "tests/data/size_distribution" & Suffix & ".tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  declare
                     Name : constant String := Field (Line, 1);
                     Xs   : constant E.Real_Vector := List (Field (Line, 2));
                     Ws   : constant E.Real_Vector := List (Field (Line, 3));
                     M    : constant E.Complex :=
                       (Real'Value (Field (Line, 4)),
                        Real'Value (Field (Line, 5)));
                     Want : constant Long_Float :=
                       Long_Float'Value (Field (Line, 7));
                     Err  : constant String := Field (Line, 11);
                     Work : E.Complex_Array :=
                       (if Err = "work" then Buffer (1 .. 0) else Buffer);
                     Y    : Real := 0.0;
                     F    : Error;
                  begin
                     if Name = "mean_q_ext" then
                        E.Mean_Q_Ext (Xs, Ws, M, Work, Y, F);
                     elsif Name = "mean_q_sca" then
                        E.Mean_Q_Sca (Xs, Ws, M, Work, Y, F);
                     elsif Name = "mean_q_abs" then
                        E.Mean_Q_Abs (Xs, Ws, M, Work, Y, F);
                     else
                        goto Next_Line;
                     end if;
                     if Err = "-" then
                        Assert (F.Kind = Ok, "mean call " & Name);
                        Assert
                          (abs (Long_Float (Y) - Want) <= Tol,
                           "mean value " & Name);
                     else
                        --  Given an error row, the fault is the named one.
                        Assert
                          (F.Kind = (if Err = "NoValue" then No_Value
                                     else Invalid_Input),
                           "fault " & Err);
                     end if;
                     Rows := Rows + 1;
                  end;
               end if;
               <<Next_Line>>
               null;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Rows = 117, "mean rows were used");
      end Reference;

      procedure Invalid (T : in out Fixture) is
         pragma Unreferenced (T);
         Y : Real := 0.0;
         F : Error;
         M : constant E.Complex := (1.5, 0.1);
         Xs : constant E.Real_Vector := [1 => 1.0, 2 => 0.0];
         Ws : constant E.Real_Vector := [1.0, 1.0];
      begin
         --  Given a zero size node, the caller gets Invalid_Input for x.
         E.Mean_Q_Ext (Xs, Ws, M, Buffer, Y, F);
         Assert (F.Kind = Invalid_Input and then F.Name = Ricemath_Mie.X,
                 "zero node");
         --  Given a weight vector of another length, the name is weights.
         E.Mean_Q_Abs (Xs (1 .. 1), Ws, M, Buffer, Y, F);
         Assert (F.Kind = Invalid_Input and then F.Name = Weights,
                 "weights length");
      end Invalid;
   end Checks;

   package Single is new Checks (Float);
   package Double is new Checks (Long_Float);

   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("mean f32 reference", Single.Reference'Access));
      Suite.Add_Test (Caller.Create ("mean f64 reference", Double.Reference'Access));
      Suite.Add_Test (Caller.Create ("mean f32 invalid", Single.Invalid'Access));
      Suite.Add_Test (Caller.Create ("mean f64 invalid", Double.Invalid'Access));
   end Add_To;
end Mean_Tests;
