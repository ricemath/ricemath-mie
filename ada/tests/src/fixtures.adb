with Ada.Characters.Handling;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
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
      Row  : Fields;
      Last : Integer := Text'Last;
   begin
      if Text'Length > 0 and then Text (Text'First) = '#' then
         return;
      end if;
      if Last >= Text'First and then Text (Last) = ASCII.CR then
         Last := Last - 1;
      end if;
      Row := Split (Text (Text'First .. Last));
      if Data.Columns.Is_Empty then
         Data.Columns := Row;
      elsif Row.Length /= Data.Columns.Length then
         raise Format_Error with "fixture line" & Line'Image & ": field count";
      else
         Data.Rows.Append (Row);
      end if;
   end Add_Line;

   function Parse (Text : String) return Table is
      Data  : Table;
      Start : Positive := Text'First;
      Line  : Positive := 1;
      Stop  : Natural;
   begin
      while Start <= Text'Last loop
         Stop := Ada.Strings.Fixed.Index (Text, String'(1 => ASCII.LF), Start);
         if Stop = 0 then
            Stop := Text'Last + 1;
         end if;
         Add_Line (Data, Text (Start .. Stop - 1), Line);
         Start := Stop + 1;
         Line := Line + 1;
      end loop;
      if Data.Columns.Is_Empty then
         raise Format_Error with "fixture has no header";
      end if;
      return Data;
   end Parse;

   function Read_File (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Text : Ada.Strings.Unbounded.Unbounded_String;
      use Ada.Strings.Unbounded;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (To_String (Text));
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

   function Norm (Re, Im : Long_Float) return Long_Float is
      Hi : constant Long_Float := Long_Float'Max (abs Re, abs Im);
      Lo : constant Long_Float := Long_Float'Min (abs Re, abs Im);
   begin
      if Re /= Re or else Im /= Im then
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

      procedure Check_Row
        (Data     : Table;
         Row      : Fields;
         Result   : in out Report;
         Evaluate :
           not null access function
             (Args : Arguments; Order : Natural; Part : String)
              return Value_Result)
      is
         Args         : Arguments (1 .. 4);
         Count, Order : Natural := 0;
         function Cell (Key : String) return String
         is (Row.Element (Column (Data, Key)));
         function Val (Key : String) return Long_Float
         is (if Cell (Key) = "-" then 0.0 else Number (Cell (Key)));
         procedure Check_Value (Got : Value_Result) is
            Re        : constant Long_Float := Long_Float (Got.Re);
            Im        : constant Long_Float :=
              (if Cell ("o_im") = "-" then 0.0 else Long_Float (Got.Im));
            Unit_Size : constant Long_Float := Epsilon * Val ("scale");
            Bound     : constant Long_Float := Val ("k") * Unit_Size;
            Diff      : constant Long_Float :=
              Norm (Re - Val ("o_re"), Im - Val ("o_im"));
         begin
            if Unit_Size > 0.0 then
               Result.Worst := Long_Float'Max (Result.Worst, Diff / Unit_Size);
            end if;
            if not (Diff <= Bound) then
               Result.Failures := Result.Failures + 1;
            end if;
            if Cell ("x_re") /= "-" then
               Result.X_Rows := Result.X_Rows + 1;
               if not (Norm (Re - Val ("x_re"), Im - Val ("x_im"))
                       <= Bound
                          + Norm
                              (Val ("x_re") - Val ("o_re"),
                               Val ("x_im") - Val ("o_im")))
               then
                  Result.Failures := Result.Failures + 1;
               end if;
            end if;
         end Check_Value;
         use Ricemath_Mie;
      begin
         for I in 1 .. 4 loop
            declare
               Key : constant String :=
                 "a" & Character'Val (Character'Pos ('0') + I);
            begin
               if Cell (Key) /= "-" then
                  Count := Count + 1;
                  Args (Count) := Real (Val (Key));
               end if;
            end;
         end loop;
         if Cell ("n") /= "-" then
            Order := Natural'Value (Cell ("n"));
         end if;
         declare
            Got : constant Value_Result :=
              Evaluate (Args (1 .. Count), Order, Cell ("part"));
         begin
            if Cell ("error") /= "-" then
               Result.Error_Rows := Result.Error_Rows + 1;
               if Got.Fault.Kind /= Invalid_Input
                 or else Cell ("error")
                         /= "InvalidInput:"
                            & Ada.Characters.Handling.To_Lower
                                (Argument_Name'Image (Got.Fault.Name))
               then
                  Result.Failures := Result.Failures + 1;
               end if;
            elsif Got.Fault.Kind /= Ok then
               Result.Failures := Result.Failures + 1;
            else
               Check_Value (Got);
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
            if Row.Element (Column (Data, "function")) = Name then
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
