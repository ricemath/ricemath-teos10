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
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
      Errs : Natural := 0;
      Eps  : constant Long_Float := Long_Float'Model_Epsilon;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/ct_props3.tsv");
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
         and then Z.Frazil_Properties (0.0, 0.0, 0.0).Failure.Name = "sa_bulk",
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
      Assert (C.Sa_From_Rho (900.0, 10.0, 0.0).Kind = No_Value, "light rho");
      Assert (C.Ct_Maxdensity (120.0, 0.0).Kind = No_Value, "not bracketed");
   end Errors;

   --  Uncertain forms: bits, four outputs, correlation, seam, near limit.
   procedure Uncertain;
   procedure Uncertain is
      Sa   : constant N.Measured := (35.0, 0.01);
      Hb   : constant N.Measured := (-30_000.0, 100.0);
      Pr   : constant N.Measured := (100.0, 1.0);
      Plan : constant Z.Triple_Result :=
        Z.Frazil_Properties (35.0, -30_000.0, 100.0);
      Rho  : constant N.Correlation_3 :=
        [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]];
      A    : constant Z.Triple_Measured := Z.Frazil_Properties (Sa, Hb, Pr);
      B    : constant Z.Triple_Measured :=
        Z.Frazil_Properties (Sa, Hb, Pr, Rho);
      Wide : constant Z.Triple_Measured :=
        Z.Frazil_Properties ((35.0, 0.01), (-30_000.0, 40_000.0), Pr);
      Low  : constant Z.Triple_Measured :=
        Z.Frazil_Properties ((0.01, 1.0), Hb, Pr);
      Pot  : constant Z.Triple_Measured :=
        Z.Frazil_Properties_Potential (Sa, (-30_000.0, 100.0), Pr);
      Rat  : constant Z.Triple_Measured :=
        Z.Frazil_Ratios_Adiabatic (Sa, Pr, (0.1, 0.01));
      Bad  : constant Z.Triple_Measured :=
        Z.Frazil_Properties (Sa, Hb, (100.0, -1.0));
   begin
      Assert (Plan.Kind = Ok, "plain ok");
      for K in 1 .. 3 loop
         Assert (A (K).Kind = Ok, "ok");
         Assert (A (K).Count = 3, "gradient of three inputs");
         Assert
           (A (K).Number = Plan.Values (K), "same bits as the plain call");
         Assert (A (K).Std_Dev >= 0.0, "std_dev");
         Assert (A (K).Note'Length = 0, "no note away from limits");
      end loop;
      Assert (A (2).Std_Dev > 0.0, "ct std_dev");
      --  The ice fraction falls when the enthalpy rises.
      Assert (A (3).Grad (2) /= 0.0, "w_ih depends on h_bulk");
      --  Correlation changes the std_dev by the full quadratic form.
      declare
         G  : constant N.Gradient := A (2).Grad;
         Ua : constant Long_Float :=
           (G (1) * 0.01)**2 + (G (2) * 100.0)**2 + (G (3) * 1.0)**2;
         Ub : constant Long_Float :=
           Ua + 2.0 * 0.5 * G (1) * 0.01 * G (2) * 100.0;
      begin
         Assert
           (abs (A (2).Std_Dev**2 - Ua) <= 1.0E-9 * Ua, "independent var");
         Assert
           (abs (B (2).Std_Dev**2 - Ub) <= 1.0E-9 * abs Ub, "correlated var");
         Assert (B (2).Std_Dev /= A (2).Std_Dev, "correlation matters");
      end;
      Assert (Wide (1).Note = "near_limit: h_bulk", "seam near_limit h_bulk");
      Assert (Low (1).Note = "near_limit: sa_bulk", "near limit sa_bulk");
      Assert (Pot (2).Kind = Ok and then Pot (2).Count = 3, "potential");
      Assert
        (Pot (1).Number
         = Z.Frazil_Properties_Potential (35.0, -30_000.0, 100.0).Values (1),
         "potential bits");
      Assert
        (Rat (1).Kind = Ok
         and then Rat (1).Number
                  = Z.Frazil_Ratios_Adiabatic (35.0, 100.0, 0.1).Values (1),
         "ratios bits");
      Assert
        (Rat (3).Number
         = Z.Frazil_Ratios_Adiabatic (35.0, 100.0, 0.1).Values (3),
         "ratios bits 3");
      Assert
        (Bad (1).Kind = Invalid_Input and then Bad (1).Name = "std_dev",
         "bad std_dev");
      Assert
        (Z.Frazil_Properties ((0.0, 0.0), (0.0, 0.0), (0.0, 0.0)) (1).Kind
         = Invalid_Input,
         "plain error passes through");
   end Uncertain;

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
      Uncertain;
   end Run_Test;
end Frazil_Tests;
