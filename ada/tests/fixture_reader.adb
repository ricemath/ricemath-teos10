with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;

package body Fixture_Reader is
   use type Ada.Containers.Count_Type;

   Tab : constant Character := Ada.Characters.Latin_1.HT;

   procedure Fail (Name : String; Line : Natural; Why : String);
   procedure Fail (Name : String; Line : Natural; Why : String) is
   begin
      raise Fixture_Error
        with
          Name
          & ":"
          & Ada.Strings.Fixed.Trim (Line'Image, Ada.Strings.Left)
          & ": "
          & Why;
   end Fail;

   function Split (Line : String) return Text_Vectors.Vector;
   function Split (Line : String) return Text_Vectors.Vector is
      Result : Text_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   function Parse (Name : String; Text : String) return Table is
      Result : Table;
      First  : Positive := Text'First;
      Number : Natural := 0;

      procedure Add (Line : String);
      procedure Add (Line : String) is
      begin
         Number := Number + 1;
         if Line'Length > 0 and then Line (Line'First) = '#' then
            return;
         end if;
         declare
            Parts : constant Text_Vectors.Vector := Split (Line);
         begin
            if Result.Columns.Is_Empty then
               Result.Columns := Parts;
            elsif Parts.Length /= Result.Columns.Length then
               Fail
                 (Name,
                  Number,
                  "row has"
                  & Parts.Length'Image
                  & " fields, want"
                  & Result.Columns.Length'Image);
            else
               for Part of Parts loop
                  Result.Fields.Append (Part);
               end loop;
            end if;
         end;
      end Add;
   begin
      for I in Text'Range loop
         if Text (I) = Ada.Characters.Latin_1.LF then
            Add (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Add (Text (First .. Text'Last));
      end if;
      if Result.Columns.Is_Empty then
         Fail (Name, Number, "no column names");
      end if;
      return Result;
   end Parse;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Text : Ada.Strings.Unbounded.Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Ada.Strings.Unbounded.Append (Text, Ada.Text_IO.Get_Line (File));
         Ada.Strings.Unbounded.Append (Text, Ada.Characters.Latin_1.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (Path, Ada.Strings.Unbounded.To_String (Text));
   end Read;

   function Row_Count (Item : Table) return Natural is
   begin
      return Natural (Item.Fields.Length / Item.Columns.Length);
   end Row_Count;

   function Column_Count (Item : Table) return Natural is
   begin
      return Natural (Item.Columns.Length);
   end Column_Count;

   function Column (Item : Table; Name : String) return Natural is
   begin
      for I in 1 .. Column_Count (Item) loop
         if Item.Columns (I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Field
     (Item : Table; Row : Positive; Col : Positive) return String is
   begin
      return Item.Fields ((Row - 1) * Column_Count (Item) + Col);
   end Field;

   function To_Float (Field : String) return Long_Float is
      Zero : constant Long_Float := Long_Float'Value ("0.0");
      One  : constant Long_Float := Long_Float'Value ("1.0");
   begin
      if Field = "nan" then
         return Zero / Zero;
      elsif Field = "inf" then
         return One / Zero;
      elsif Field = "-inf" then
         return -(One / Zero);
      end if;
      return Long_Float'Value (Field);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number " & Field;
   end To_Float;
end Fixture_Reader;
