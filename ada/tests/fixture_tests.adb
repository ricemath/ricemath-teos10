with Ada.Characters.Latin_1;
with Ada.Exceptions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;

package body Fixture_Tests is
   use AUnit.Assertions;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given a fixture file, when it is read, then rows agree");
   end Name;

   --  Counts the lines that are not comments, less the column line.
   function Count_Rows (Path : String) return Natural;
   function Count_Rows (Path : String) return Natural is
      File  : Ada.Text_IO.File_Type;
      Lines : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               Lines := Lines + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Lines - 1;
   end Count_Rows;

   procedure Check_File (Path : String);
   procedure Check_File (Path : String) is
      Item : constant Fixture_Reader.Table := Fixture_Reader.Read (Path);
   begin
      Assert
        (Fixture_Reader.Row_Count (Item) = Count_Rows (Path),
         Path & ": row count");
      Assert
        (Fixture_Reader.Row_Count (Item) = 4_134, Path & ": 4134 rows");
      Assert (Fixture_Reader.Column (Item, "function") = 1, "column 1");
      Assert (Fixture_Reader.Column (Item, "x") = 15, "column x");
      Assert (Fixture_Reader.Column (Item, "none") = 0, "absent column");
      Assert
        (Fixture_Reader.Field (Item, 1, 1) = "gibbs", Path & ": first row");
   end Check_File;

   procedure Check_Bad_Row;
   procedure Check_Bad_Row is
      Tab    : constant Character := Ada.Characters.Latin_1.HT;
      LF     : constant Character := Ada.Characters.Latin_1.LF;
      Raised : Boolean := False;
   begin
      declare
         Item : constant Fixture_Reader.Table :=
           Fixture_Reader.Parse
             ("t.tsv",
              "# note" & LF & "a" & Tab & "b" & LF & "1" & Tab & "" & LF);
      begin
         Assert (Fixture_Reader.Row_Count (Item) = 1, "empty field kept");
         Assert (Fixture_Reader.Field (Item, 1, 2) = "", "empty field");
      end;
      begin
         declare
            Item : constant Fixture_Reader.Table :=
              Fixture_Reader.Parse
                ("t.tsv", "# note" & LF & "a" & Tab & "b" & LF & "1" & LF);
         begin
            Assert (Fixture_Reader.Row_Count (Item) = 0, "unreachable");
         end;
      exception
         when Error : Fixture_Reader.Fixture_Error =>
            Raised := True;
            Assert
              (Ada.Exceptions.Exception_Message (Error)
               = "t.tsv:3: row has 1 fields, want 2",
               "message names the line: "
               & Ada.Exceptions.Exception_Message (Error));
      end;
      Assert (Raised, "bad row raises");
   end Check_Bad_Row;

   procedure Check_Numbers;
   procedure Check_Numbers is
      NaN : constant Long_Float := Fixture_Reader.To_Float ("nan");
      Inf : constant Long_Float := Fixture_Reader.To_Float ("inf");
   begin
      Assert (NaN /= NaN, "nan");
      Assert (Inf > Long_Float'Last, "inf");
      Assert (Fixture_Reader.To_Float ("-inf") < -Long_Float'Last, "-inf");
      Assert (Fixture_Reader.To_Float ("0.5") = 0.5, "decimal");
      Assert (Fixture_Reader.To_Float ("1e-05") = 1.0E-5, "exponent");
   end Check_Numbers;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Check_File ("tests/fixtures/values.tsv");
      Check_File ("tests/fixtures/values_f32.tsv");
      Check_Bad_Row;
      Check_Numbers;
   end Run_Test;
end Fixture_Tests;
