with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Geostrophy;

package body Geostrophy_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;

   Path : constant String := "tests/data/geo_frazil.tsv";
   Tab  : constant Character := Character'Val (9);

   type Cells is array (1 .. 8) of Long_Float;

   --  Splits one data row at tabs into its function name and numbers.
   procedure Split (Line : String; Name : out String; Item : out Cells);
   procedure Split (Line : String; Name : out String; Item : out Cells) is
      First : Positive;
      Pos   : Natural := Ada.Strings.Fixed.Index (Line, [Tab]);
      Count : Natural := 0;
   begin
      Item := [others => 0.0];
      Name := [others => ' '];
      Name (Name'First .. Name'First + Pos - Line'First - 1) :=
        Line (Line'First .. Pos - 1);
      First := Pos + 1;
      while First <= Line'Last loop
         Pos := Ada.Strings.Fixed.Index (Line (First .. Line'Last), [Tab]);
         declare
            Last : constant Natural :=
              (if Pos = 0 then Line'Last else Pos - 1);
         begin
            Count := Count + 1;
            Item (Count) := Fixture_Reader.To_Float (Line (First .. Last));
            First := Last + 2;
         end;
      end loop;
   end Split;

   generic
      type Real is digits <>;
      Rel : Long_Float;
   procedure Check_Rows;

   procedure Check_Rows is
      package N is new Ricemath_Teos10.Numerics (Real);
      package G is new N.Geostrophy;
      File                 : Ada.Text_IO.File_Type;
      SA, CT, P, Dyn, Mont : G.Vector (1 .. 4) := [others => 0.0];
      Want_D, Want_M       : G.Vector (1 .. 4) := [others => 0.0];
      Levels               : Natural := 0;
      Coriolis_Rows        : Natural := 0;

      function Near (Got : Real; Want : Long_Float) return Boolean
      is (abs (Long_Float (Got) - Want) <= Rel * abs Want + 1.0E-30);
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Name : String (1 .. 40);
            Item : Cells;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Split (Line, Name, Item);
               if Ada.Strings.Fixed.Head (Name, 8) = "coriolis" then
                  declare
                     R : constant N.Result := G.Coriolis (Real (Item (1)));
                  begin
                     Assert (R.Kind = Ok, "coriolis ok");
                     Assert (Near (R.Value, Item (2)), "coriolis value");
                     Coriolis_Rows := Coriolis_Rows + 1;
                  end;
               elsif Ada.Strings.Fixed.Head (Name, 7) = "geo_str" then
                  Levels := Levels + 1;
                  SA (Levels) := Real (Item (1));
                  CT (Levels) := Real (Item (2));
                  P (Levels) := Real (Item (3));
                  Want_D (Levels) := Real (Item (4));
                  Want_M (Levels) := Real (Item (5));
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Coriolis_Rows = 4 and then Levels = 4, "rows read");
      Assert
        (G.Geo_Strf_Dyn_Height_Trapz (SA, CT, P, 1000.0, Dyn).Kind = Ok,
         "dyn ok");
      Assert
        (G.Geo_Strf_Montgomery_Trapz (SA, CT, P, 1000.0, Mont).Kind = Ok,
         "montgomery ok");
      for I in 1 .. 4 loop
         Assert (Near (Dyn (I), Long_Float (Want_D (I))), "dyn" & I'Image);
         Assert (Near (Mont (I), Long_Float (Want_M (I))), "mont" & I'Image);
      end loop;
   end Check_Rows;

   procedure Check_64 is new Check_Rows (Long_Float, 1.0E-9);
   procedure Check_32 is new Check_Rows (Float, 2.0E-3);

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given geostrophy functions, when replayed, then rows pass");
   end Name;

   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package G is new N.Geostrophy;

   function Is_Invalid (R : N.Result; Name : String) return Boolean
   is (R.Kind = Invalid_Input and then R.Failure.Name = Name);

   procedure Errors;
   procedure Errors is
      SA   : constant G.Vector := [35.0, 35.0, 35.0];
      CT   : constant G.Vector := [10.0, 8.0, 5.0];
      P    : constant G.Vector := [0.0, 500.0, 1000.0];
      Out3 : G.Vector (1 .. 3) := [others => 0.0];
      Out2 : G.Vector (1 .. 2) := [others => 0.0];
      Out1 : G.Vector (1 .. 1) := [others => 0.0];
   begin
      Assert
        (Is_Invalid
           (G.Geo_Strf_Dyn_Height_Trapz ([35.0], [10.0], [0.0], 0.0, Out1),
            "sa"),
         "one level");
      Assert
        (Is_Invalid
           (G.Geo_Strf_Dyn_Height_Trapz (SA, CT, P, 2000.0, Out3), "p_ref"),
         "p_ref outside");
      Assert
        (Is_Invalid
           (G.Geo_Strf_Dyn_Height_Trapz (SA, CT, P, 500.0, Out2), "out"),
         "out length");
      Assert
        (Is_Invalid
           (G.Geo_Strf_Dyn_Height_Trapz
              (SA, CT, [0.0, 500.0, 500.0], 500.0, Out3),
            "p"),
         "p not increasing");
      Assert
        (G.Geo_Strf_Dyn_Height_Trapz (SA, CT, P, 500.0, Out3).Kind = Ok,
         "ok");
      Assert (Out3 (2) = 0.0, "zero at p_ref");
      Assert (Is_Invalid (G.Coriolis (91.0), "lat"), "lat");
      Assert (G.Coriolis (0.0).Value = 0.0, "equator");
      Assert
        (Is_Invalid (G.Geostrophic_Velocity (1.0, 2.0, 0.0, 30.0), "distance"),
         "distance");
      Assert
        (Is_Invalid (G.Geostrophic_Velocity (1.0, 2.0, 1.0E3, 0.0), "lat"),
         "lat zero");
      Assert
        (abs
           (G.Geostrophic_Velocity (1.0, 2.0, 1.0E3, 30.0).Value
            - 1.0 / (G.Coriolis (30.0).Value * 1.0E3))
         < 1.0E-12,
         "velocity");
   end Errors;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Check_64;
      Check_32;
      Errors;
   end Run_Test;
end Geostrophy_Tests;
