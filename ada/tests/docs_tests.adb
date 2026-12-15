with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Example_Demo;

package body Docs_Tests is
   use AUnit.Assertions;

   Doc_Path : constant String := "docs/ada.md";

   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Lines is Line_Vectors.Vector;

   function Read (Path : String) return Lines;
   function Read (Path : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   --  The index of the first line after the fence that starts at From and
   --  whose next line is Next_Prefix, or 0.
   function Block_Start
     (Doc : Lines; Fence : String; Next_Prefix : String) return Natural;
   function Block_Start
     (Doc : Lines; Fence : String; Next_Prefix : String) return Natural is
   begin
      for I in Doc.First_Index .. Doc.Last_Index - 1 loop
         if Doc (I) = Fence
           and then Ada.Strings.Fixed.Head
                      (Doc (I + 1), Next_Prefix'Length) = Next_Prefix
         then
            return I + 1;
         end if;
      end loop;
      return 0;
   end Block_Start;

   --  Each line of Expected must equal the doc line from Start on.
   procedure Compare
     (Doc : Lines; Start : Natural; Expected : Lines; Label : String);
   procedure Compare
     (Doc : Lines; Start : Natural; Expected : Lines; Label : String) is
   begin
      Assert (Start /= 0, Label & ": block not found in " & Doc_Path);
      for K in Expected.First_Index .. Expected.Last_Index loop
         declare
            At_Line : constant Natural := Start + K - 1;
         begin
            Assert
              (At_Line <= Doc.Last_Index and then Doc (At_Line) = Expected (K),
               Doc_Path
               & " line"
               & Natural'Image (At_Line)
               & " ("
               & Label
               & "): expected '"
               & Expected (K)
               & "'");
         end;
      end loop;
      Assert
        (Start + Natural (Expected.Length) <= Doc.Last_Index
         and then Doc (Start + Natural (Expected.Length)) = "```",
         Doc_Path & " (" & Label & "): the block is longer than the file");
   end Compare;

   function Split (Text : String) return Lines;
   function Split (Text : String) return Lines is
      Result : Lines;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.LF then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   procedure Check_Example (Doc : Lines);
   procedure Check_Example (Doc : Lines) is
      Output : constant Lines := Split (Example_Demo.Output);
      Code   : constant Lines :=
        Read ("ada/examples/example_demo.adb");
      Mark   : constant String :=
        "<!-- expected output of ada/examples/example_demo.adb -->";
   begin
      Compare (Doc, Block_Start (Doc, "```ada", "--  Copyright"), Code, "code");
      Compare
        (Doc,
         Block_Start (Doc, Mark, "```text") + 1,
         Output,
         "output");
   end Check_Example;

   function Is_Helper (Name : String) return Boolean;
   function Is_Helper (Name : String) return Boolean is
     (Name in "Gibbs_Unchecked" | "Gibbs_Ice_Unchecked" | "Dpow" | "Dbasis"
              | "Derivative" | "Eval" | "Newton");

   function Has_Section (Doc : Lines; Name : String) return Boolean;
   function Has_Section (Doc : Lines; Name : String) return Boolean is
   begin
      for Line of Doc loop
         if Line = "### " & Name then
            return True;
         end if;
      end loop;
      return False;
   end Has_Section;

   procedure Check_Spec (Doc : Lines; Path : String; Count : in out Natural);
   procedure Check_Spec (Doc : Lines; Path : String; Count : in out Natural) is
      Prefix : constant String := "   function ";
   begin
      for Line of Read (Path) loop
         if Line'Length > Prefix'Length
           and then Line (Line'First .. Line'First + Prefix'Length - 1)
                    = Prefix
         then
            declare
               Rest : constant String :=
                 Line (Line'First + Prefix'Length .. Line'Last);
               Stop : Natural := Rest'First;
            begin
               while Stop <= Rest'Last
                 and then Rest (Stop) not in ' ' | '('
               loop
                  Stop := Stop + 1;
               end loop;
               if not Is_Helper (Rest (Rest'First .. Stop - 1)) then
                  Count := Count + 1;
                  Assert
                    (Has_Section (Doc, Rest (Rest'First .. Stop - 1)),
                     Doc_Path
                     & ": no section for "
                     & Rest (Rest'First .. Stop - 1)
                     & " of "
                     & Path);
               end if;
            end;
         end if;
      end loop;
   end Check_Spec;

   procedure Check_Functions (Doc : Lines);
   procedure Check_Functions (Doc : Lines) is
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      Count  : Natural := 0;
   begin
      Ada.Directories.Start_Search
        (Search, "ada/src", "ricemath_teos10-numerics-*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         Check_Spec (Doc, Ada.Directories.Full_Name (Item), Count);
      end loop;
      Ada.Directories.End_Search (Search);
      Assert (Count > 70, "too few public functions found:" & Count'Image);
   end Check_Functions;

   procedure Check_Alire;
   procedure Check_Alire is
      Keys : constant array (1 .. 8) of access constant String :=
        [new String'("description = "),
         new String'("long-description = "),
         new String'("website = "),
         new String'("authors = [""Kevin J. Rice""]"),
         new String'("maintainers = [""Kevin J. Rice <info@ricemath.com>""]"),
         new String'("licenses = "),
         new String'("tags = "),
         new String'("maintainers-logins = [""justanyone""]")];
      Alire : constant Lines := Read ("ada/alire.toml");
      Seen  : Natural := 0;
   begin
      for Key of Keys loop
         for Line of Alire loop
            if Ada.Strings.Fixed.Head (Line, Key'Length) = Key.all then
               Seen := Seen + 1;
               if Key.all = "description = " then
                  Assert (Line'Length - 16 <= 72, "description is too long");
               end if;
               exit;
            end if;
         end loop;
      end loop;
      Assert (Seen = Keys'Length, "ada/alire.toml lacks a field");
   end Check_Alire;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given docs/ada.md, when checked, then example, functions and "
           & "alire.toml match");
   end Name;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
      Doc : constant Lines := Read (Doc_Path);
   begin
      Check_Example (Doc);
      Check_Functions (Doc);
      Check_Alire;
   end Run_Test;
end Docs_Tests;
