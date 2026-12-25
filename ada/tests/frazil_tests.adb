with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Ct_Props;
with Ricemath_Teos10.Numerics.Frazil;

package body Frazil_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;

   Tab : constant Character := Character'Val (9);

   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package C is new N.Ct_Props;
   package Z is new N.Frazil;

   --  The text of field Index (1 ..) of a tab-separated line.
   function Field (Line : String; Index : Positive) return String;
   function Field (Line : String; Index : Positive) return String is
      First : Natural := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            if Count = Index then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Count = Index then Line (First .. Line'Last) else "");
   end Field;

   function Num (Line : String; Index : Positive) return Long_Float
   is (Fixture_Reader.To_Float (Field (Line, Index)));

   function Starts (Line, Name : String) return Boolean
   is (Line'Length > Name'Length
       and then Line (Line'First .. Line'First + Name'Length - 1) = Name
       and then Line (Line'First + Name'Length) = Tab);

   function Near (Got, Want, Rel : Long_Float) return Boolean
   is (abs (Got - Want) <= Rel * abs Want + 1.0E-30);

   --  Rows of tests/data/ct_props3.tsv: function variant a1 a2 a3 error o
   --  o_dec scale k x. The bound is k * epsilon * scale, as in the Rust test.
   procedure Check_Ct_Props;
   procedure Check_Ct_Props is
      File  : Ada.Text_IO.File_Type;
      Rows  : Natural := 0;
      Errs  : Natural := 0;
      Eps   : constant Long_Float := Long_Float'Model_Epsilon;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/ct_props3.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Sa_R  : constant Boolean := Starts (Line, "sa_from_rho");
            Max_R : constant Boolean := Starts (Line, "ct_maxdensity");
         begin
            if Sa_R or else Max_R then
               declare
                  Want : constant String := Field (Line, 6);
                  R    : constant N.Result :=
                    (if Sa_R
                     then
                       C.Sa_From_Rho
                         (Num (Line, 3), Num (Line, 4), Num (Line, 5))
                     else C.Ct_Maxdensity (Num (Line, 3), Num (Line, 4)));
               begin
                  Rows := Rows + 1;
                  if Want = "-" then
                     Assert (R.Kind = Ok, "ok row: " & Line);
                     Assert
                       (abs (R.Value - Num (Line, 7))
                        <= Num (Line, 10) * Eps * Num (Line, 9),
                        "value: " & Line);
                  elsif Want = "NoValue" then
                     Errs := Errs + 1;
                     Assert (R.Kind = No_Value, "no value: " & Line);
                  else
                     Errs := Errs + 1;
                     Assert (R.Kind = Invalid_Input, "invalid: " & Line);
                     Assert
                       (R.Failure.Name = Want (Want'First + 13 .. Want'Last),
                        "name: " & Line);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= 50 and then Errs >= 8, "rows replayed");
   end Check_Ct_Props;

   --  Rows of tests/data/geo_frazil.tsv for the three frazil functions.
   procedure Check_Frazil;
   procedure Check_Frazil is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/geo_frazil.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Starts (Line, "frazil_properties") then
               declare
                  R : constant Z.Triple_Result :=
                    Z.Frazil_Properties
                      (Num (Line, 2), Num (Line, 3), Num (Line, 4));
               begin
                  Seen := Seen + 1;
                  Assert (R.Kind = Ok, "frazil_properties ok");
                  Assert (Near (R.Values (1), Num (Line, 5), 1.0E-9), "sa");
                  Assert (Near (R.Values (2), Num (Line, 6), 1.0E-9), "ct");
                  Assert (Near (R.Values (3), Num (Line, 7), 1.0E-8), "w");
               end;
            elsif Starts (Line, "frazil_properties_potential") then
               declare
                  R : constant Z.Triple_Result :=
                    Z.Frazil_Properties_Potential
                      (Num (Line, 2), Num (Line, 3), Num (Line, 4));
               begin
                  Seen := Seen + 1;
                  Assert (R.Kind = Ok, "potential ok");
                  Assert (Near (R.Values (1), Num (Line, 5), 1.0E-9), "sa");
                  Assert (Near (R.Values (2), Num (Line, 6), 1.0E-9), "ct");
                  Assert (Near (R.Values (3), Num (Line, 7), 1.0E-8), "w");
               end;
            elsif Starts (Line, "frazil_ratios_adiabatic") then
               declare
                  R : constant Z.Triple_Result :=
                    Z.Frazil_Ratios_Adiabatic
                      (Num (Line, 2), Num (Line, 3), Num (Line, 4));
               begin
                  Seen := Seen + 1;
                  Assert (R.Kind = Ok, "ratios ok");
                  Assert (Near (R.Values (1), Num (Line, 5), 1.0E-8), "ratio");
                  Assert (Near (R.Values (2), Num (Line, 6), 1.0E-8), "dsa");
                  Assert (Near (R.Values (3), Num (Line, 7), 1.0E-8), "dct");
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 15, "fifteen frazil rows");
   end Check_Frazil;

   procedure Errors;
   procedure Errors is
      Warm : constant Z.Triple_Result :=
        Z.Frazil_Properties (35.0, 40_000.0, 0.0);
      Pot  : constant Z.Triple_Result :=
        Z.Frazil_Properties_Potential (35.0, 10.0 * N.CP0, 0.0);
   begin
      Assert
        (Z.Frazil_Properties (0.0, 0.0, 0.0).Kind = Invalid_Input
         and then Z.Frazil_Properties (0.0, 0.0, 0.0).Failure.Name
                  = "sa_bulk",
         "sa_bulk");
      Assert
        (Z.Frazil_Properties_Potential (35.0, 0.0, -1.0).Failure.Name = "p",
         "p");
      Assert
        (Z.Frazil_Ratios_Adiabatic (35.0, 0.0, 1.0).Failure.Name = "w_ih",
         "w_ih");
      Assert (Warm.Kind = Ok and then Warm.Values (3) = 0.0, "warm no ice");
      Assert
        (Pot.Kind = Ok and then abs (Pot.Values (2) - 10.0) < 1.0E-6,
         "warm potential");
      Assert
        (C.Sa_From_Rho (900.0, 10.0, 0.0).Kind = No_Value, "light rho");
      Assert
        (C.Ct_Maxdensity (120.0, 0.0).Kind = No_Value, "not bracketed");
   end Errors;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given frazil, sa_from_rho and ct_maxdensity, when replayed,"
           & " then rows pass");
   end Name;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Check_Ct_Props;
      Check_Frazil;
      Errors;
   end Run_Test;
end Frazil_Tests;
