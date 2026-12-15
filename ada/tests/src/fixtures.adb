with Ada.Characters.Handling; use Ada.Characters.Handling;
with Ada.Text_IO;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ricemath_Mie.Floats;

package body Fixtures is
   use type Ada.Containers.Count_Type;
   package F is new Ricemath_Mie.Floats (Long_Float);
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   function Split
     (Text : String; Separator : Character := ASCII.HT) return Fields
   is
      Result : Fields;
      Start : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Separator then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;
   function Parse (Text : String) return Table is
      Data : Table;
      Lines : constant Fields := Split (Text, ASCII.LF);
   begin
      for Line in Lines.First_Index .. Lines.Last_Index loop
         declare
            Text : constant String := Lines.Element (Line);
            Last : constant Integer := Text'Last
              - Boolean'Pos (Text'Length > 0 and then Text (Text'Last) = ASCII.CR);
            Row : constant Fields := Split (Text (Text'First .. Last));
         begin
            exit when Text'Length = 0 and then Line = Lines.Last_Index;
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               if Data.Columns.Is_Empty then
                  Data.Columns := Row;
               elsif Row.Length /= Data.Columns.Length then
                  raise Format_Error with "fixture line" & Line'Image & ": field count";
               else
                  Data.Rows.Append (Row);
               end if;
            end if;
         end;
      end loop;
      if Data.Columns.Is_Empty then
         raise Format_Error with "fixture has no header";
      end if;
      return Data;
   end Parse;
   function Read_File (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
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
   function Column (Data : Table; Name : String) return Positive
   is (if Data.Columns.Contains (Name) then Data.Columns.Find_Index (Name)
       else raise Format_Error with "no column " & Name);
   function Number (Text : String) return Long_Float is
      Lower : constant String := To_Lower (Text);
   begin
      return (if Lower = "nan" then F.NaN
              elsif Lower = "inf" or else Lower = "+inf"
              then From_Bits (16#7FF0_0000_0000_0000#)
              elsif Lower = "-inf" then From_Bits (16#FFF0_0000_0000_0000#)
              else Long_Float'Value (Text));
   exception
      when Constraint_Error =>
         raise Format_Error with "bad number: " & Text;
   end Number;
   package body Replay is
      function Run
        (Data : Table; Name : String;
         Evaluate : not null access function
           (Args : Arguments; Order : Natural; Part : String) return Value_Result)
         return Report
      is
         Result : Report;
         Epsilon : constant Long_Float := 2.0**(1 - Real'Machine_Mantissa);
         procedure Check_Row (Row : Fields) is
            Args : Arguments (1 .. 4);
            Count : Natural := 0;
            function Cell (Key : String) return String
            is (Row.Element (Column (Data, Key)));
            function Val (Key : String) return Long_Float
            is (if Cell (Key) = "-" then 0.0 else Number (Cell (Key)));
            procedure Check_Value (Got : Value_Result) is
               Re : constant Long_Float := Long_Float (Got.Re);
               Im : constant Long_Float :=
                 (if Cell ("o_im") = "-" then 0.0 else Long_Float (Got.Im));
               Bound : constant Long_Float := Val ("k") * (Epsilon * Val ("scale"));
               function Distance (Prefix : String) return Long_Float
               is (F.Hypot (Re - Val (Prefix & "_re"), Im - Val (Prefix & "_im")));
            begin
               Result.Failures := Result.Failures + Boolean'Pos (not (Distance ("o") <= Bound));
               if Cell ("x_re") /= "-" then
                  Result.X_Rows := Result.X_Rows + 1;
                  Result.Failures := Result.Failures + Boolean'Pos
                    (not (Distance ("x") <= Bound + F.Hypot
                      (Val ("x_re") - Val ("o_re"), Val ("x_im") - Val ("o_im"))));
               end if;
            end Check_Value;
            use Ricemath_Mie;
         begin
            for I in 1 .. 4 loop
               if Cell ("a" & Character'Val (Character'Pos ('0') + I)) /= "-" then
                  Count := Count + 1;
                  Args (Count) := Real (Val ("a" & Character'Val (Character'Pos ('0') + I)));
               end if;
            end loop;
            declare
               Got : constant Value_Result := Evaluate
                 (Args (1 .. Count), Natural (Val ("n")), Cell ("part"));
            begin
               if Cell ("error") /= "-" then
                  Result.Error_Rows := Result.Error_Rows + 1;
                  Result.Failures := Result.Failures + Boolean'Pos
                    (Got.Fault.Kind /= Invalid_Input or else Cell ("error") /= "InvalidInput:"
                     & To_Lower (Argument_Name'Image (Got.Fault.Name)));
               elsif Got.Fault.Kind /= Ok then
                  Result.Failures := Result.Failures + 1;
               else
                  Check_Value (Got);
               end if;
            end;
         end Check_Row;
      begin
         for Row of Data.Rows loop
            if Row.Element (Column (Data, "function")) = Name then
               Result.Rows := Result.Rows + 1;
               Check_Row (Row);
            end if;
         end loop;
         if Result.Rows = 0 then
            raise Format_Error with "no rows of " & Name;
         end if;
         return Result;
      end Run;
   end Replay;
end Fixtures;
