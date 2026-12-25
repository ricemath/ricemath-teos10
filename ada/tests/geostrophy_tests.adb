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

   function Split (Line : String) return Cells;
   function Split (Line : String) return Cells is
      Item  : Cells := [others => 0.0];
      Count : Natural := 0;
      First : Natural := 0;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            if First > 0 then
               Count := Count + 1;
               Item (Count) := Fixture_Reader.To_Float (Line (First .. I - 1));
            end if;
            First := I + 1;
         end if;
      end loop;
      Count := Count + 1;
      Item (Count) := Fixture_Reader.To_Float (Line (First .. Line'Last));
      return Item;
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

      function Near (Got : Real; Want : Long_Float) return Boolean
      is (abs (Long_Float (Got) - Want) <= Rel * abs Want + 1.0E-30);
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 8 and then Line (Line'First) /= '#' then
               declare
                  Item : constant Cells := Split (Line);
               begin
                  if Line (Line'First .. Line'First + 7) = "coriolis" then
                     declare
                        R : constant N.Result := G.Coriolis (Real (Item (1)));
                     begin
                        Assert (R.Kind = Ok, "coriolis ok");
                        Assert (Near (R.Value, Item (2)), "coriolis value");
                     end;
                  elsif Line (Line'First .. Line'First + 6) = "geo_str" then
                     Levels := Levels + 1;
                     SA (Levels) := Real (Item (1));
                     CT (Levels) := Real (Item (2));
                     P (Levels) := Real (Item (3));
                     Want_D (Levels) := Real (Item (4));
                     Want_M (Levels) := Real (Item (5));
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert
        (G.Geo_Strf_Dyn_Height_Trapz (SA, CT, P, 1000.0, Dyn).Kind = Ok
         and then G.Geo_Strf_Montgomery_Trapz (SA, CT, P, 1000.0, Mont).Kind
                  = Ok,
         "dyn and montgomery ok");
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

   --  Uncertain Coriolis: value bits, slope against a central difference,
   --  seam-free corner at the pole and the near_limit note.
   procedure Uncertain_Coriolis;
   procedure Uncertain_Coriolis is
      H     : constant Long_Float := 1.0E-4;
      Lat   : constant Long_Float := 45.0;
      Got   : constant N.Measured_Result := G.Coriolis ((Lat, 0.1));
      Plain : constant N.Result := G.Coriolis (Lat);
      Diff  : constant Long_Float :=
        (G.Coriolis (Lat + H).Value - G.Coriolis (Lat - H).Value) / (2.0 * H);
      Near  : constant N.Measured_Result := G.Coriolis ((89.9, 0.1));
      Bad   : constant N.Measured_Result := G.Coriolis ((91.0, 0.1));
      Neg   : constant N.Measured_Result := G.Coriolis ((10.0, -1.0));
   begin
      Assert (Got.Kind = Ok, "uncertain coriolis ok");
      Assert (Got.Number = Plain.Value, "uncertain coriolis value bits");
      Assert
        (abs (Got.Grad (1) - Diff) <= 1.0E-6 * abs (Diff),
         "uncertain coriolis slope");
      Assert
        (abs (Got.Std_Dev - abs (Got.Grad (1)) * 0.1) <= 1.0E-18,
         "uncertain coriolis std_dev");
      Assert (Got.Note = "", "no note");
      Assert
        (Near.Kind = Ok and then Near.Note = "near_limit: lat",
         "near_limit lat");
      Assert (Bad.Kind = Invalid_Input, "lat above 90");
      Assert (Neg.Kind = Invalid_Input, "negative std_dev");
   end Uncertain_Coriolis;

   procedure Uncertain_Velocity;
   procedure Uncertain_Velocity is
      function M (V, U : Long_Float) return N.Measured
      is ((V, U));
      Plain : constant N.Result :=
        G.Geostrophic_Velocity (1.0, 2.0, 1.0E3, 30.0);
      Got   : constant N.Measured_Result :=
        G.Geostrophic_Velocity
          (M (1.0, 0.1), M (2.0, 0.1), M (1.0E3, 10.0), M (30.0, 0.5));
      Near  : constant N.Measured_Result :=
        G.Geostrophic_Velocity
          (M (1.0, 0.1), M (2.0, 0.1), M (1.0E3, 10.0), M (89.9, 0.5));
      Close : constant N.Measured_Result :=
        G.Geostrophic_Velocity
          (M (1.0, 0.1), M (2.0, 0.1), M (1.0E3, 600.0), M (30.0, 0.5));
      Zero  : constant N.Measured_Result :=
        G.Geostrophic_Velocity
          (M (1.0, 0.1), M (2.0, 0.1), M (1.0E3, 10.0), M (0.0, 0.5));
      Sd    : constant N.Gradient (1 .. 4) := [0.1, 0.1, 10.0, 0.5];
      Rc    : G.Correlation_4 := G.Independent_4;
      Cor   : N.Measured_Result;
      Var   : Long_Float := 0.0;
      H     : constant Long_Float := 1.0E-4;
      Dl    : constant Long_Float :=
        (G.Geostrophic_Velocity (1.0, 2.0, 1.0E3, 30.0 + H).Value
         - G.Geostrophic_Velocity (1.0, 2.0, 1.0E3, 30.0 - H).Value)
        / (2.0 * H);
   begin
      Assert (Got.Kind = Ok and then Got.Count = 4, "four gradients");
      Assert (Got.Number = Plain.Value, "same value bits");
      Assert
        (abs (Got.Grad (1) + 1.0 / (G.Coriolis (30.0).Value * 1.0E3))
         < 1.0E-15,
         "gradient of strf_a");
      Assert
        (abs (Got.Grad (3) + Plain.Value / 1.0E3) < 1.0E-18, "d distance");
      Assert (abs (Got.Grad (4) - Dl) <= 1.0E-6 * abs Dl, "d lat");
      for I in 1 .. 4 loop
         Var := Var + (Got.Grad (I) * Sd (I)) ** 2;
      end loop;
      Assert (abs (Got.Std_Dev ** 2 - Var) <= 1.0E-12 * Var, "variance");
      Rc (1, 2) := 1.0;
      Rc (2, 1) := 1.0;
      Cor :=
        G.Geostrophic_Velocity
          (M (1.0, 0.1), M (2.0, 0.1), M (1.0E3, 10.0), M (30.0, 0.5), Rc);
      Assert
        (abs
           (Cor.Std_Dev ** 2
            - (Var + 2.0 * Got.Grad (1) * Got.Grad (2) * 0.01))
         <= 1.0E-12 * Var,
         "correlated variance");
      Assert (Near.Note = "near_limit: lat", "near_limit lat");
      Assert (Close.Note = "near_limit: distance", "near_limit distance");
      Assert (Zero.Kind = Invalid_Input, "plain error at lat 0");
   end Uncertain_Velocity;

   procedure Errors;
   procedure Errors is
      SA  : constant G.Vector := [35.0, 35.0, 35.0];
      CT  : constant G.Vector := [10.0, 8.0, 5.0];
      P   : constant G.Vector := [0.0, 500.0, 1000.0];
      O3  : G.Vector (1 .. 3) := [others => 0.0];
      Vel : constant N.Result :=
        G.Geostrophic_Velocity (1.0, 2.0, 1.0E3, 30.0);
   begin
      Assert
        (Is_Invalid
           (G.Geo_Strf_Dyn_Height_Trapz (SA, CT, P, 2000.0, O3), "p_ref"),
         "p_ref outside");
      Assert
        (abs (Vel.Value - 1.0 / (G.Coriolis (30.0).Value * 1.0E3)) < 1.0E-12,
         "velocity");
   end Errors;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Check_64;
      Check_32;
      Errors;
      Uncertain_Coriolis;
      Uncertain_Velocity;
   end Run_Test;
end Geostrophy_Tests;
