with Ada.Characters.Handling;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Text_IO;

package body Fixture_Support is
   function Location (Line : Positive) return String
   is ("line " & Ada.Strings.Fixed.Trim (Line'Image, Ada.Strings.Both));

   function Split (Text : String) return Row;
   function Split (Text : String) return Row is
      Result : Row;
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

   function Read
     (Path  : String;
      Visit : access procedure (Columns, Data : Row; Line : Positive) := null)
      return Natural
   is
      File    : Ada.Text_IO.File_Type;
      Columns : Row;
      Line    : Natural := 0;
      Count   : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw  : constant String := Ada.Text_IO.Get_Line (File);
            Text : constant String :=
              (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
               then Raw (Raw'First .. Raw'Last - 1)
               else Raw);
         begin
            Line := Line + 1;
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               declare
                  Data : constant Row := Split (Text);
                  use type Ada.Containers.Count_Type;
               begin
                  if Columns.Is_Empty then
                     Columns := Data;
                  elsif Data.Length /= Columns.Length then
                     raise Constraint_Error with Path & ": " & Location (Line);
                  else
                     Count := Count + 1;
                     if Visit /= null then
                        Visit (Columns, Data, Line);
                     end if;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Columns.Is_Empty then
         raise Constraint_Error with Path & ": missing header";
      end if;
      return Count;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Field (Columns, Data : Row; Name : String) return String is
   begin
      for I in Columns.First_Index .. Columns.Last_Index loop
         if Columns (I) = Name then
            return Data (I);
         end if;
      end loop;
      raise Constraint_Error with "missing column " & Name;
   end Field;

   function Parse (Text : String; Line : Positive := 1) return Number is
      Lower : constant String := Ada.Characters.Handling.To_Lower (Text);
   begin
      if Text = "-" then
         return (Kind => Missing);
      elsif Lower = "nan" then
         return (Kind => Not_A_Number);
      elsif Lower = "inf" or Lower = "+inf" then
         return (Kind => Positive_Infinity);
      elsif Lower = "-inf" then
         return (Kind => Negative_Infinity);
      end if;
      return (Finite, Long_Float'Value (Text));
   exception
      when Constraint_Error =>
         raise Constraint_Error with Location (Line) & ": bad number " & Text;
   end Parse;

   function Within (Value, Expected, Tolerance : Long_Float) return Boolean
   is (Tolerance >= 0.0 and then abs (Value - Expected) <= Tolerance);

   function Replay
     (Path  : String;
      Solve : not null access function (Columns, Data : Row) return Long_Float)
      return Natural
   is
      Failures : Natural := 0;
      procedure Check (Columns, Data : Row; Line : Positive);
      procedure Check (Columns, Data : Row; Line : Positive) is
         O   : constant Long_Float :=
           Parse (Field (Columns, Data, "o"), Line).Value;
         Tol : constant Long_Float :=
           Parse (Field (Columns, Data, "tol"), Line).Value;
         X   : constant Number := Parse (Field (Columns, Data, "x"), Line);
         V   : constant Long_Float := Solve (Columns, Data);
      begin
         if not Within (V, O, Tol)
           or else (X.Kind = Finite
                    and then not Within (V, X.Value, Tol + abs (X.Value - O)))
         then
            Failures := Failures + 1;
         end if;
      end Check;
      Count    : Natural;
      pragma Unreferenced (Count);
   begin
      Count := Read (Path, Check'Access);
      return Failures;
   end Replay;
end Fixture_Support;
