with Ada.Characters.Handling;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixtures is
   use type Ada.Containers.Count_Type;
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Split (Text : String) return Fields is
      Result : Fields;
      Start  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.HT then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;

   procedure Add_Line (Data : in out Table; Text : String; Line : Positive) is
      Row : Fields;
   begin
      if Text'Length > 0 and then Text (Text'First) = '#' then
         return;
      end if;
      Row := Split (Text);
      if Data.Columns.Is_Empty then
         Data.Columns := Row;
      elsif Row.Length /= Data.Columns.Length then
         raise Format_Error
           with
             "fixture line"
             & Positive'Image (Line)
             & ": wrong number of fields";
      else
         Data.Rows.Append (Row);
      end if;
   end Add_Line;

   procedure Check_Header (Data : Table) is
   begin
      if Data.Columns.Is_Empty then
         raise Format_Error with "fixture has no header";
      end if;
   end Check_Header;

   function Parse (Text : String) return Table is
      Data  : Table;
      Start : Positive := Text'First;
      Line  : Positive := 1;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.LF then
            declare
               Last : Integer := I - 1;
            begin
               if Last >= Start and then Text (Last) = ASCII.CR then
                  Last := Last - 1;
               end if;
               Add_Line (Data, Text (Start .. Last), Line);
            end;
            Start := I + 1;
            Line := Line + 1;
         end if;
      end loop;
      if Start <= Text'Last then
         Add_Line (Data, Text (Start .. Text'Last), Line);
      end if;
      Check_Header (Data);
      return Data;
   end Parse;

   function Read_File (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Data : Table;
      Line : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Line := Line + 1;
         Add_Line (Data, Ada.Text_IO.Get_Line (File), Line);
      end loop;
      Ada.Text_IO.Close (File);
      Check_Header (Data);
      return Data;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read_File;

   function Column (Data : Table; Name : String) return Positive is
   begin
      for I in Data.Columns.First_Index .. Data.Columns.Last_Index loop
         if Data.Columns.Element (I) = Name then
            return I;
         end if;
      end loop;
      raise Format_Error with "no column " & Name;
   end Column;

   function Number (Text : String) return Long_Float is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Lower = "nan" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif Lower = "inf" or else Lower = "+inf" then
         return From_Bits (16#7FF0_0000_0000_0000#);
      elsif Lower = "-inf" then
         return From_Bits (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Format_Error with "bad number: " & Text;
   end Number;

   function Optional_Number (Text : String) return Optional_Value is
   begin
      if Text = "-" then
         return (Present => False);
      end if;
      return (True, Number (Text));
   end Optional_Number;

   function Within (Difference, Bound : Long_Float) return Boolean
   is (Difference <= Bound);

   function Norm (Re, Im : Long_Float) return Long_Float is
      Hi : constant Long_Float := Long_Float'Max (abs Re, abs Im);
      Lo : constant Long_Float := Long_Float'Min (abs Re, abs Im);
   begin
      if Hi /= Hi or else Lo /= Lo then
         return Number ("nan");
      elsif Hi = 0.0 then
         return 0.0;
      end if;
      return
        Hi
        * Ada.Numerics.Long_Elementary_Functions.Sqrt
            (1.0 + (Lo / Hi) * (Lo / Hi));
   end Norm;

   package body Replay is
      Epsilon : constant Long_Float := 2.0**(1 - Real'Machine_Mantissa);

      function Field (Data : Table; Row : Fields; Key : String) return String
      is (Row.Element (Column (Data, Key)));

      function Opt (Data : Table; Row : Fields; Key : String) return Long_Float
      is
         Value : constant Optional_Value :=
           Optional_Number (Field (Data, Row, Key));
      begin
         return (if Value.Present then Value.Value else 0.0);
      end Opt;

      procedure Check_Value
        (Data   : Table;
         Row    : Fields;
         Got    : Value_Result;
         Result : in out Report)
      is
         O_Re      : constant Long_Float := Number (Field (Data, Row, "o_re"));
         O_Im      : constant Long_Float := Opt (Data, Row, "o_im");
         Y_Re      : constant Long_Float := Long_Float (Got.Re);
         Y_Im      : constant Long_Float :=
           (if Field (Data, Row, "o_im") = "-"
            then 0.0
            else Long_Float (Got.Im));
         Unit_Size : constant Long_Float :=
           Epsilon * Number (Field (Data, Row, "scale"));
         Bound     : constant Long_Float :=
           Number (Field (Data, Row, "k")) * Unit_Size;
         Diff      : constant Long_Float := Norm (Y_Re - O_Re, Y_Im - O_Im);
      begin
         if Unit_Size > 0.0 then
            Result.Worst := Long_Float'Max (Result.Worst, Diff / Unit_Size);
         end if;
         if not Within (Diff, Bound) then
            Result.Failures := Result.Failures + 1;
         end if;
         if Field (Data, Row, "x_re") /= "-" then
            Result.X_Rows := Result.X_Rows + 1;
            declare
               X_Re : constant Long_Float :=
                 Number (Field (Data, Row, "x_re"));
               X_Im : constant Long_Float := Opt (Data, Row, "x_im");
            begin
               if not Within
                        (Norm (Y_Re - X_Re, Y_Im - X_Im),
                         Bound + Norm (X_Re - O_Re, X_Im - O_Im))
               then
                  Result.Failures := Result.Failures + 1;
               end if;
            end;
         end if;
      end Check_Value;

      procedure Check_Row
        (Data     : Table;
         Row      : Fields;
         Result   : in out Report;
         Evaluate :
           not null access function
             (Args : Arguments; Order : Natural; Part : String)
              return Value_Result)
      is
         Args  : Arguments (1 .. 4);
         Count : Natural := 0;
         Order : Natural := 0;
      begin
         for I in 1 .. 4 loop
            declare
               Key : constant String :=
                 "a" & Character'Val (Character'Pos ('0') + I);
            begin
               if Field (Data, Row, Key) /= "-" then
                  Count := Count + 1;
                  Args (Count) := Real (Number (Field (Data, Row, Key)));
               end if;
            end;
         end loop;
         if Field (Data, Row, "n") /= "-" then
            Order := Natural'Value (Field (Data, Row, "n"));
         end if;
         declare
            Got      : constant Value_Result :=
              Evaluate (Args (1 .. Count), Order, Field (Data, Row, "part"));
            Expected : constant String := Field (Data, Row, "error");
            use Ricemath_Mie;
         begin
            if Expected /= "-" then
               Result.Error_Rows := Result.Error_Rows + 1;
               if Got.Fault.Kind /= Invalid_Input
                 or else Expected
                         /= "InvalidInput:"
                            & Ada.Characters.Handling.To_Lower
                                (Argument_Name'Image (Got.Fault.Name))
               then
                  Result.Failures := Result.Failures + 1;
               end if;
            elsif Got.Fault.Kind /= Ok then
               Result.Failures := Result.Failures + 1;
            else
               Check_Value (Data, Row, Got, Result);
            end if;
         end;
      end Check_Row;

      function Run
        (Data     : Table;
         Name     : String;
         Evaluate :
           not null access function
             (Args : Arguments; Order : Natural; Part : String)
              return Value_Result) return Report
      is
         Result : Report;
      begin
         for Row of Data.Rows loop
            if Field (Data, Row, "function") = Name then
               Result.Rows := Result.Rows + 1;
               Check_Row (Data, Row, Result, Evaluate);
            end if;
         end loop;
         if Result.Rows = 0 then
            raise Format_Error with "no rows of " & Name;
         end if;
         return Result;
      end Run;
   end Replay;
end Fixtures;
