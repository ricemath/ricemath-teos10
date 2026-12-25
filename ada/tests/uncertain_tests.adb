with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Chemical;
with Ricemath_Teos10.Numerics.Ct_Props;
with Ricemath_Teos10.Numerics.Density;
with Ricemath_Teos10.Numerics.Energy;
with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Freezing;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Ice;
with Ricemath_Teos10.Numerics.Potential;
with Ricemath_Teos10.Numerics.Salinity;

package body Uncertain_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;

   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package I is new N.Ice;
   package Dn is new N.Density;
   package En is new N.Energy;
   package Gb is new N.Gibbs;
   package Ch is new N.Chemical;
   package Sl is new N.Salinity;
   package Cp is new N.Ct_Props;
   package Fz is new N.Freezing;
   package Cv is new N.Conservative;
   package Po is new N.Potential;
   Good      : constant Status_Kind := Ok;
   Bad_Input : constant Status_Kind := Invalid_Input;

   Path : constant String := "tests/data/uncertain_reference.tsv";
   Tab  : constant Character := Character'Val (9);

   type Cells is array (1 .. 8) of Long_Float;

   function Split (Line : String; Name_End : out Natural) return Cells;
   function Split (Line : String; Name_End : out Natural) return Cells is
      Item  : Cells := [others => 0.0];
      Count : Natural := 0;
      First : Natural := 0;
   begin
      Name_End := 0;
      for K in Line'Range loop
         if Line (K) = Tab then
            if First > 0 then
               Count := Count + 1;
               Item (Count) := Fixture_Reader.To_Float (Line (First .. K - 1));
            else
               Name_End := K - 1;
            end if;
            First := K + 1;
         end if;
      end loop;
      Count := Count + 1;
      Item (Count) := Fixture_Reader.To_Float (Line (First .. Line'Last));
      return Item;
   end Split;

   function Close (A, B : Long_Float; Rel : Long_Float) return Boolean
   is (abs (A - B) <= Rel * Long_Float'Max (abs B, 1.0E-300) + 1.0E-300);

   function Supported (Name : String) return Boolean;
   function Supported (Name : String) return Boolean
   is (Name
       in "rho_ice"
        | "specvol_ice"
        | "entropy_ice"
        | "enthalpy_ice"
        | "internal_energy_ice"
        | "helmholtz_energy_ice"
        | "chem_potential_water_ice"
        | "cp_ice"
        | "alpha_wrt_t_ice"
        | "adiabatic_lapse_rate_ice"
        | "kappa_t_ice"
        | "kappa_ice"
        | "sound_speed_ice"
        | "pressure_coefficient_ice");

   function Call
     (Name : String; T, P : N.Measured; Rho : Long_Float := 0.0)
      return N.Measured_Result;
   function Call
     (Name : String; T, P : N.Measured; Rho : Long_Float := 0.0)
      return N.Measured_Result is
   begin
      if Name = "rho_ice" then
         return I.Rho_Ice (T, P, Rho);
      elsif Name = "specvol_ice" then
         return I.Specvol_Ice (T, P, Rho);
      elsif Name = "entropy_ice" then
         return I.Entropy_Ice (T, P, Rho);
      elsif Name = "enthalpy_ice" then
         return I.Enthalpy_Ice (T, P, Rho);
      elsif Name = "internal_energy_ice" then
         return I.Internal_Energy_Ice (T, P, Rho);
      elsif Name = "helmholtz_energy_ice" then
         return I.Helmholtz_Energy_Ice (T, P, Rho);
      elsif Name = "cp_ice" then
         return I.Cp_Ice (T, P, Rho);
      elsif Name = "alpha_wrt_t_ice" then
         return I.Alpha_Wrt_T_Ice (T, P, Rho);
      elsif Name = "adiabatic_lapse_rate_ice" then
         return I.Adiabatic_Lapse_Rate_Ice (T, P, Rho);
      elsif Name = "kappa_t_ice" then
         return I.Kappa_T_Ice (T, P, Rho);
      elsif Name = "kappa_ice" then
         return I.Kappa_Ice (T, P, Rho);
      elsif Name = "sound_speed_ice" then
         return I.Sound_Speed_Ice (T, P, Rho);
      elsif Name = "pressure_coefficient_ice" then
         return I.Pressure_Coefficient_Ice (T, P, Rho);
      end if;
      return I.Chem_Potential_Water_Ice (T, P, Rho);
   end Call;

   function Plain (Name : String; T, P : Long_Float) return N.Result;
   function Plain (Name : String; T, P : Long_Float) return N.Result is
   begin
      if Name = "rho_ice" then
         return I.Rho_Ice (T, P);
      elsif Name = "specvol_ice" then
         return I.Specvol_Ice (T, P);
      elsif Name = "entropy_ice" then
         return I.Entropy_Ice (T, P);
      elsif Name = "enthalpy_ice" then
         return I.Enthalpy_Ice (T, P);
      elsif Name = "internal_energy_ice" then
         return I.Internal_Energy_Ice (T, P);
      elsif Name = "helmholtz_energy_ice" then
         return I.Helmholtz_Energy_Ice (T, P);
      elsif Name = "cp_ice" then
         return I.Cp_Ice (T, P);
      elsif Name = "alpha_wrt_t_ice" then
         return I.Alpha_Wrt_T_Ice (T, P);
      elsif Name = "adiabatic_lapse_rate_ice" then
         return I.Adiabatic_Lapse_Rate_Ice (T, P);
      elsif Name = "kappa_t_ice" then
         return I.Kappa_T_Ice (T, P);
      elsif Name = "kappa_ice" then
         return I.Kappa_Ice (T, P);
      elsif Name = "sound_speed_ice" then
         return I.Sound_Speed_Ice (T, P);
      elsif Name = "pressure_coefficient_ice" then
         return I.Pressure_Coefficient_Ice (T, P);
      end if;
      return I.Chem_Potential_Water_Ice (T, P);
   end Plain;

   procedure Check_Row (Name : String; Cell : Cells);
   procedure Check_Row (Name : String; Cell : Cells) is
      Got  : constant N.Measured_Result :=
        Call (Name, (Cell (1), 0.0), (Cell (2), 0.0));
      Same : constant N.Result := Plain (Name, Cell (1), Cell (2));
   begin
      Assert (Got.Kind = Good, Name & ": error");
      Assert
        (Got.Number = Same.Value, Name & ": value bits differ from plain");
      Assert (Close (Got.Number, Cell (4), 1.0E-9), Name & ": value");
      Assert (Close (Got.Grad (1), Cell (5), 1.0E-8), Name & ": d_t");
      Assert (Close (Got.Grad (2), Cell (6), 1.0E-8), Name & ": d_p");
      Assert (Got.Std_Dev = 0.0, Name & ": exact input");
   end Check_Row;

   procedure Reference_Rows;
   procedure Reference_Rows is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Stop : Natural := 0;
            Cell : Cells;
         begin
            if Line'Length > 8
              and then Line (Line'First) /= '#'
              and then Line (Line'First .. Line'First + 7) /= "function"
            then
               Cell := Split (Line, Stop);
               if Supported (Line (Line'First .. Stop)) then
                  Seen := Seen + 1;
                  Check_Row (Line (Line'First .. Stop), Cell);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 70, "expected 70 supported reference rows");
   end Reference_Rows;

   function Sw_Supported (Name : String) return Boolean
   is (Name
       in "sw:alpha_wrt_t"
        | "sw:beta_const_t"
        | "sw:kappa_t"
        | "sw:kappa_const_t"
        | "sw:entropy_t"
        | "sw:enthalpy_t"
        | "sw:internal_energy_t"
        | "sw:cp_t"
        | "sw:chem_potential_water_t"
        | "sw:chem_potential_relative_t"
        | "sw:dilution_coefficient_t"
        | "sw:rho_t"
        | "sw:specvol_t"
        | "sw:sound_speed_t");

   function Sw_Call
     (Name : String; A, T, P : N.Measured; R : N.Correlation_3)
      return N.Measured_Result;
   function Sw_Call
     (Name : String; A, T, P : N.Measured; R : N.Correlation_3)
      return N.Measured_Result is
   begin
      if Name = "sw:alpha_wrt_t" then
         return Dn.Alpha_Wrt_T (A, T, P, R);
      elsif Name = "sw:beta_const_t" then
         return Dn.Beta_Const_T (A, T, P, R);
      elsif Name = "sw:kappa_t" then
         return Dn.Kappa_T (A, T, P, R);
      elsif Name = "sw:kappa_const_t" then
         return Dn.Kappa_Const_T (A, T, P, R);
      elsif Name = "sw:entropy_t" then
         return En.Entropy_T (A, T, P, R);
      elsif Name = "sw:enthalpy_t" then
         return En.Enthalpy_T (A, T, P, R);
      elsif Name = "sw:internal_energy_t" then
         return En.Internal_Energy_T (A, T, P, R);
      elsif Name = "sw:cp_t" then
         return En.Cp_T (A, T, P, R);
      elsif Name = "sw:rho_t" then
         return Dn.Rho_T (A, T, P, R);
      elsif Name = "sw:specvol_t" then
         return Dn.Specvol_T (A, T, P, R);
      elsif Name = "sw:sound_speed_t" then
         return Dn.Sound_Speed_T (A, T, P, R);
      elsif Name = "sw:chem_potential_water_t" then
         return Ch.Chem_Potential_Water_T (A, T, P, R);
      elsif Name = "sw:chem_potential_relative_t" then
         return Ch.Chem_Potential_Relative_T (A, T, P, R);
      end if;
      return Ch.Dilution_Coefficient_T (A, T, P, R);
   end Sw_Call;

   function Sw_Plain (Name : String; A, T, P : Long_Float) return N.Result;
   function Sw_Plain (Name : String; A, T, P : Long_Float) return N.Result is
   begin
      if Name = "sw:alpha_wrt_t" then
         return Dn.Alpha_Wrt_T (A, T, P);
      elsif Name = "sw:beta_const_t" then
         return Dn.Beta_Const_T (A, T, P);
      elsif Name = "sw:kappa_t" then
         return Dn.Kappa_T (A, T, P);
      elsif Name = "sw:kappa_const_t" then
         return Dn.Kappa_Const_T (A, T, P);
      elsif Name = "sw:entropy_t" then
         return En.Entropy_T (A, T, P);
      elsif Name = "sw:enthalpy_t" then
         return En.Enthalpy_T (A, T, P);
      elsif Name = "sw:internal_energy_t" then
         return En.Internal_Energy_T (A, T, P);
      elsif Name = "sw:cp_t" then
         return En.Cp_T (A, T, P);
      elsif Name = "sw:rho_t" then
         return Dn.Rho_T (A, T, P);
      elsif Name = "sw:specvol_t" then
         return Dn.Specvol_T (A, T, P);
      elsif Name = "sw:sound_speed_t" then
         return Dn.Sound_Speed_T (A, T, P);
      elsif Name = "sw:chem_potential_water_t" then
         return Ch.Chem_Potential_Water_T (A, T, P);
      elsif Name = "sw:chem_potential_relative_t" then
         return Ch.Chem_Potential_Relative_T (A, T, P);
      end if;
      return Ch.Dilution_Coefficient_T (A, T, P);
   end Sw_Plain;

   procedure Check_Sw_Row (Name : String; Cell : Cells);
   procedure Check_Sw_Row (Name : String; Cell : Cells) is
      Got  : constant N.Measured_Result :=
        Sw_Call
          (Name,
           (Cell (1), 0.0),
           (Cell (2), 0.0),
           (Cell (3), 0.0),
           N.Independent_3);
      Same : constant N.Result :=
        Sw_Plain (Name, Cell (1), Cell (2), Cell (3));
   begin
      Assert (Got.Kind = Good, Name & ": error");
      Assert (Got.Number = Same.Value, Name & ": value bits differ");
      Assert (Close (Got.Number, Cell (4), 1.0E-9), Name & ": value");
      Assert (Close (Got.Grad (1), Cell (5), 1.0E-7), Name & ": d_sa");
      Assert (Close (Got.Grad (2), Cell (6), 1.0E-7), Name & ": d_t");
      Assert (Close (Got.Grad (3), Cell (7), 1.0E-7), Name & ": d_p");
      Assert (Got.Std_Dev = 0.0, Name & ": exact input");
   end Check_Sw_Row;

   procedure Sw_Reference_Rows;
   procedure Sw_Reference_Rows is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Stop : Natural := 0;
            Cell : Cells;
         begin
            if Line'Length > 3
              and then Line (Line'First .. Line'First + 2) = "sw:"
            then
               Cell := Split (Line, Stop);
               if Sw_Supported (Line (Line'First .. Stop)) then
                  Seen := Seen + 1;
                  Check_Sw_Row (Line (Line'First .. Stop), Cell);
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 70, "expected 70 seawater reference rows");
   end Sw_Reference_Rows;

   procedure Sw_Correlation_Seam_Near;
   procedure Sw_Correlation_Seam_Near is
      A     : constant N.Measured := (35.0, 0.02);
      T     : constant N.Measured := (10.0, 0.1);
      P     : constant N.Measured := (1000.0, 5.0);
      Free  : constant N.Measured_Result := Dn.Alpha_Wrt_T (A, T, P);
      Corr  : N.Correlation_3 := N.Independent_3;
      Full  : N.Measured_Result;
      Bad   : N.Correlation_3 := N.Independent_3;
      Var   : Long_Float := 0.0;
      Seam  : constant N.Measured_Result := Dn.Alpha_Wrt_T ((0.0, 0.1), T, P);
      Seam0 : constant N.Measured_Result := Dn.Alpha_Wrt_T ((0.0, 0.0), T, P);
      Near  : constant N.Measured_Result := Dn.Alpha_Wrt_T ((0.05, 0.1), T, P);
      Nearp : constant N.Measured_Result := Dn.Alpha_Wrt_T (A, T, (1.0, 1.0));
      U     : constant array (1 .. 3) of Long_Float :=
        [A.Std_Dev, T.Std_Dev, P.Std_Dev];
   begin
      Corr (1, 2) := 0.5;
      Corr (2, 1) := 0.5;
      Corr (1, 3) := -0.3;
      Corr (3, 1) := -0.3;
      Full := Dn.Alpha_Wrt_T (A, T, P, Corr);
      for I in 1 .. 3 loop
         for J in 1 .. 3 loop
            Var :=
              Var
              + Free.Grad (I) * Free.Grad (J) * U (I) * U (J) * Corr (I, J);
         end loop;
      end loop;
      Assert (Close (Full.Std_Dev**2, Var, 1.0E-12), "full correlation");
      Assert (Full.Number = Free.Number, "correlation keeps the value");
      Bad (1, 2) := 0.9;
      Assert (Dn.Alpha_Wrt_T (A, T, P, Bad).Kind = Bad_Input, "asymmetric r");
      Bad := N.Independent_3;
      Bad (1, 2) := 1.0;
      Bad (2, 1) := 1.0;
      Bad (1, 3) := 1.0;
      Bad (3, 1) := -1.0;
      Assert (Dn.Alpha_Wrt_T (A, T, P, Bad).Kind = Bad_Input, "bad r");
      Assert (Seam.Kind = No_Value, "seam with std_dev is unavailable");
      Assert (Seam0.Kind = Good, "seam with exact sa is a value");
      Assert (Near.Note = "near_limit: sa", "near_limit names sa");
      Assert (Nearp.Note = "near_limit: p", "near_limit names p");
      Assert (Free.Note'Length = 0, "no note far from the limit");
      --  Rho_T, Specvol_T, Sound_Speed_T: seam and near_limit as above.
      Assert (Dn.Rho_T ((0.0, 0.1), T, P).Kind = No_Value, "rho_t: seam");
      Assert
        (Dn.Specvol_T ((0.0, 0.0), T, P).Kind = Good, "specvol_t: exact seam");
      Assert
        (Dn.Sound_Speed_T ((0.05, 0.1), T, P).Note = "near_limit: sa",
         "sound_speed_t: near_limit");
      Assert
        (Dn.Rho_T (A, T, P, Corr).Number = Dn.Rho_T (A, T, P).Number,
         "rho_t: correlation keeps the value");
      Assert
        (Dn.Sound_Speed_T (A, T, P, Corr).Std_Dev
         /= Dn.Sound_Speed_T (A, T, P).Std_Dev,
         "sound_speed_t: correlation changes std_dev");
   end Sw_Correlation_Seam_Near;

   procedure Gibbs_Overload;
   procedure Gibbs_Overload is
      A    : constant N.Measured := (35.0, 0.02);
      T    : constant N.Measured := (10.0, 0.1);
      P    : constant N.Measured := (1000.0, 5.0);
      Zero : constant N.Measured := (0.0, 0.0);
      Edge : constant N.Measured := (0.0, 0.1);
      Low  : constant N.Measured := (0.05, 0.1);
      R    : N.Correlation_3 := N.Independent_3;
      Got  : N.Measured_Result := Gb.Gibbs (0, 0, 0, A, T, P);
      Same : N.Result := Gb.Gibbs (0, 0, 0, 35.0, 10.0, 1000.0);
      Free : N.Measured_Result;
   begin
      --  The value has the bits of the plain call; the gradient is the
      --  plain derivative of the next order (p per Pa to per dbar).
      Assert (Got.Kind = Good, "gibbs_u: error");
      Assert (Got.Number = Same.Value, "gibbs_u: value bits differ");
      Same := Gb.Gibbs (1, 0, 0, 35.0, 10.0, 1000.0);
      Assert (Got.Grad (1) = Same.Value, "gibbs_u: d_sa");
      Same := Gb.Gibbs (0, 1, 0, 35.0, 10.0, 1000.0);
      Assert (Got.Grad (2) = Same.Value, "gibbs_u: d_t");
      Same := Gb.Gibbs (0, 0, 1, 35.0, 10.0, 1000.0);
      Assert (Got.Grad (3) = N.Dbar_To_Pa * Same.Value, "gibbs_u: d_p");
      --  Correlation changes the variance by the cross terms.
      Free := Got;
      R (1, 2) := 0.5;
      R (2, 1) := 0.5;
      Got := Gb.Gibbs (0, 0, 0, A, T, P, R);
      Assert
        (abs (Got.Std_Dev
              **2
              - Free.Std_Dev**2
              - 2.0 * 0.5 * Free.Grad (1) * Free.Grad (2) * 0.02 * 0.1)
         < 1.0E-9 * Free.Std_Dev**2,
         "gibbs_u: correlated variance");
      --  Seam: SA = 0 with std_dev 0 works, with std_dev above 0 fails.
      Assert
        (Gb.Gibbs (0, 0, 0, Zero, T, P).Kind = Good, "gibbs_u: exact seam");
      Assert (Gb.Gibbs (0, 0, 0, Edge, T, P).Kind = No_Value, "gibbs_u: seam");
      --  Near limit: SA - 2 std_dev < 0 gives the note.
      Got := Gb.Gibbs (0, 0, 0, Low, T, P);
      Assert
        (Got.Kind = Good and then Got.Note = "near_limit: sa",
         "gibbs_u: near_limit");
      --  Order and input errors are the plain errors.
      Assert (Gb.Gibbs (0, 1, 1, A, T, P).Kind = No_Value, "gibbs_u: order 2");
      Assert
        (Gb.Gibbs (0, 0, 3, A, T, P).Kind = Invalid_Input,
         "gibbs_u: plain order error");
   end Gibbs_Overload;

   procedure Correlation_And_Exact;
   procedure Correlation_And_Exact is
      T    : constant N.Measured := (-10.0, 0.1);
      P    : constant N.Measured := (1000.0, 5.0);
      Zero : constant N.Measured_Result :=
        I.Specvol_Ice ((T.Value, 0.0), (P.Value, 0.0));
      Free : constant N.Measured_Result := I.Specvol_Ice (T, P);
      Corr : constant N.Measured_Result := I.Specvol_Ice (T, P, 0.5);
      Ut   : constant Long_Float := Free.Grad (1) * T.Std_Dev;
      Up   : constant Long_Float := Free.Grad (2) * P.Std_Dev;
   begin
      Assert (Zero.Std_Dev = 0.0, "all-exact inputs give std_dev 0");
      Assert
        (Close (Free.Std_Dev**2, Ut * Ut + Up * Up, 1.0E-12),
         "identity correlation");
      Assert
        (Close (Corr.Std_Dev**2, Ut * Ut + Up * Up + Ut * Up, 1.0E-12),
         "correlation 0.5");
      Assert (I.Specvol_Ice (T, P, 1.5).Kind = Bad_Input, "r range");
   end Correlation_And_Exact;

   procedure Near_Limit_And_Errors;
   procedure Near_Limit_And_Errors is
      Near    : constant N.Measured_Result :=
        I.Rho_Ice ((-10.0, 0.1), (1.0, 1.0));
      Far     : constant N.Measured_Result :=
        I.Rho_Ice ((-10.0, 0.1), (1000.0, 1.0));
      Bad     : constant N.Measured_Result :=
        I.Rho_Ice ((-10.0, -1.0), (1.0, 1.0));
      Inf     : constant N.Measured_Result :=
        I.Rho_Ice ((-10.0, 0.1), (1.0, Fixture_Reader.To_Float ("inf")));
      Out_P   : constant N.Measured_Result :=
        I.Rho_Ice ((-10.0, 0.1), (-1.0, 1.0));
      Plain_P : constant N.Result := I.Rho_Ice (-10.0, -1.0);
      Raised  : Boolean := False;
      Unused  : Long_Float;
   begin
      Assert (Near.Kind = Good, "near limit gives the full result");
      Assert (Near.Note = "near_limit: p", "near_limit note names p");
      Assert
        (Ada.Strings.Fixed.Index (N.Image (Near), "near_limit") > 0,
         "Image shows the note");
      Assert (Far.Note'Length = 0, "no note far from the limit");
      Assert (Bad.Kind = Bad_Input, "negative std_dev is an error");
      Assert (Bad.Name = "std_dev", "error names std_dev");
      Assert (Inf.Kind = Bad_Input, "infinite std_dev is an error");
      Assert (Out_P.Kind = Plain_P.Kind, "out of range: plain-call error");
      Assert (Out_P.Name = Plain_P.Failure.Name, "same input name");
      begin
         Unused := N.Value_Of (Bad);
      exception
         when N.Unavailable_Output =>
            Raised := True;
      end;
      Assert (Raised, "Value_Of of an unavailable output raises");
   end Near_Limit_And_Errors;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("uncertain ice overloads");
   end Name;

   --  Rows gibbs_ice_<nt>_<np> of the reference file (part 2 overload).
   procedure Gibbs_Ice_Rows;
   procedure Gibbs_Ice_Rows is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Stop : Natural := 0;
            Cell : Cells;
         begin
            if Line'Length > 20
              and then Line (Line'First .. Line'First + 9) = "gibbs_ice_"
            then
               Cell := Split (Line, Stop);
               declare
                  F    : constant Positive := Line'First;
                  Nt   : constant Natural :=
                    Character'Pos (Line (F + 10)) - Character'Pos ('0');
                  Np   : constant Natural :=
                    Character'Pos (Line (F + 12)) - Character'Pos ('0');
                  Got  : constant N.Measured_Result :=
                    I.Gibbs_Ice (Nt, Np, (Cell (1), 0.0), (Cell (2), 0.0));
                  Same : constant N.Result :=
                    I.Gibbs_Ice (Nt, Np, Cell (1), Cell (2));
               begin
                  Seen := Seen + 1;
                  Assert (Got.Kind = Good, "gibbs_ice: error");
                  Assert (Got.Number = Same.Value, "gibbs_ice: value bits");
                  Assert (Close (Got.Number, Cell (4), 1.0E-9), "gibbs_ice");
                  Assert (Close (Got.Grad (1), Cell (5), 1.0E-8), "d_t");
                  Assert (Close (Got.Grad (2), Cell (6), 1.0E-8), "d_p");
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 30, "expected 30 gibbs_ice reference rows");
      declare
         Corr : constant N.Measured_Result :=
           I.Gibbs_Ice (0, 0, (-10.0, 0.5), (1000.0, 10.0), 0.5);
         Near : constant N.Measured_Result :=
           I.Gibbs_Ice (0, 0, (-10.0, 0.5), (5.0, 10.0));
         Bad  : constant N.Measured_Result :=
           I.Gibbs_Ice (3, 0, (-10.0, 0.5), (5.0, 10.0));
         Ind  : constant N.Measured_Result :=
           I.Gibbs_Ice (0, 0, (-10.0, 0.5), (1000.0, 10.0));
      begin
         Assert (Corr.Kind = Good and then Ind.Kind = Good, "correlated");
         Assert (Corr.Std_Dev /= Ind.Std_Dev, "correlation has no effect");
         Assert
           (Near.Kind = Good and then Near.Note = "near_limit: p",
            "near_limit");
         Assert (Bad.Kind = Bad_Input, "order error");
      end;
   end Gibbs_Ice_Rows;

   procedure Salinity_Overloads;
   procedure Salinity_Overloads is
      Sp     : constant N.Measured := (35.0, 0.1);
      Dsa    : constant N.Measured := (0.02, 0.05);
      Plain  : constant N.Result := Sl.Sr_From_Sp (35.0);
      Unc    : constant N.Measured_Result := Sl.Sr_From_Sp (Sp);
      Back   : constant N.Measured_Result :=
        Sl.Sp_From_Sr ((Plain.Value, 0.1));
      Ind    : constant N.Measured_Result := Sl.Sa_From_Sp (Sp, Dsa);
      Corr   : constant N.Measured_Result := Sl.Sa_From_Sp (Sp, Dsa, 0.5);
      Sa_Inv : constant N.Measured_Result := Sl.Sp_From_Sa ((35.0, 0.1), Dsa);
      Near   : constant N.Measured_Result := Sl.Sr_From_Sp ((0.1, 0.1));
      Bad    : constant N.Measured_Result := Sl.Sr_From_Sp ((-1.0, 0.1));
      Neg    : constant N.Measured_Result := Sl.Sr_From_Sp ((1.0, -0.1));
   begin
      --  The value has the bits of the plain call.
      Assert (Unc.Kind = Good and then Unc.Number = Plain.Value, "sr value");
      Assert
        (Sl.Sa_From_Sp (Sp, Dsa).Number = Sl.Sa_From_Sp (35.0, 0.02).Value,
         "sa value");
      --  The gradient is the slope of the linear form.
      Assert (abs (Unc.Grad (1) - Plain.Value / 35.0) < 1.0E-12, "sr grad");
      Assert (abs (Unc.Std_Dev - Unc.Grad (1) * 0.1) < 1.0E-12, "sr sd");
      Assert (abs (Back.Grad (1) * Unc.Grad (1) - 1.0) < 1.0E-12, "inverse");
      Assert (Ind.Count = 2 and then Ind.Grad (2) = 1.0, "sa grad");
      Assert (Sa_Inv.Grad (2) = -Sa_Inv.Grad (1), "sp_from_sa grad");
      --  Correlation: variance uses the cross term.
      Assert (Corr.Std_Dev > Ind.Std_Dev, "correlation has an effect");
      --  Near limit and errors.
      Assert (Near.Kind = Good and then Near.Note = "near_limit: sp", "near");
      Assert (Unc.Note = "", "no note");
      Assert (Bad.Kind = Bad_Input, "plain error");
      Assert (Neg.Kind = Bad_Input, "std_dev error");
   end Salinity_Overloads;

   --  Ct_Props overloads: value bits, gradient against central
   --  differences of the plain call, correlation, seam and near_limit.
   procedure Ct_Props_Overloads;
   procedure Ct_Props_Overloads is
      type Plain_Fn is
        access function (SA, CT, P : Long_Float) return N.Result;
      type Unc_Fn is
        access function
          (SA, CT, P : N.Measured; R : N.Correlation_3 := N.Independent_3)
           return N.Measured_Result;
      type Arr3 is array (1 .. 3) of Long_Float;
      SA0 : constant Long_Float := 35.0;
      CT0 : constant Long_Float := 10.0;
      P0  : constant Long_Float := 1_000.0;

      procedure Check (Label : String; F : Plain_Fn; U : Unc_Fn);
      procedure Check (Label : String; F : Plain_Fn; U : Unc_Fn) is
         Plain : constant N.Result := F (SA0, CT0, P0);
         Unc   : constant N.Measured_Result :=
           U ((SA0, 0.01), (CT0, 0.01), (P0, 1.0));
         Corr  : constant N.Measured_Result :=
           U
             ((SA0, 0.01),
              (CT0, 0.01),
              (P0, 1.0),
              [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]]);
         Near  : constant N.Measured_Result :=
           U ((SA0, 0.01), (CT0, 0.01), (1.0, 1.0));
         Seam  : constant N.Measured_Result :=
           U ((0.0, 0.01), (CT0, 0.01), (P0, 1.0));
         Step  : constant Arr3 := [1.0E-3, 1.0E-3, 1.0];
         Base  : constant Arr3 := [SA0, CT0, P0];
         Sum   : Long_Float := 0.0;
      begin
         Assert (Plain.Kind = Good, Label & " plain");
         Assert (Unc.Kind = Good, Label & " kind");
         Assert (Unc.Number = Plain.Value, Label & " bits");
         Assert (Unc.Count = 3, Label & " count");
         for K in 1 .. 3 loop
            declare
               Hi : Arr3 := Base;
               Lo : Arr3 := Base;
            begin
               Hi (K) := Hi (K) + Step (K);
               Lo (K) := Lo (K) - Step (K);
               declare
                  A : constant N.Result := F (Hi (1), Hi (2), Hi (3));
                  B : constant N.Result := F (Lo (1), Lo (2), Lo (3));
                  D : constant Long_Float :=
                    (A.Value - B.Value) / (2.0 * Step (K));
               begin
                  Assert
                    (abs (D - Unc.Grad (K))
                     <= 1.0E-4 * abs (D) + 1.0E-9 * abs (Plain.Value),
                     Label
                     & Integer'Image (K)
                     & D'Image
                     & " vs"
                     & Unc.Grad (K)'Image);
               end;
            end;
         end loop;
         Sum :=
           (Unc.Grad (1) * 0.01)
           **2
           + (Unc.Grad (2) * 0.01)**2
           + Unc.Grad (3)**2
           + 2.0 * 0.5 * Unc.Grad (1) * 0.01 * Unc.Grad (2) * 0.01;
         Assert
           (abs (Corr.Std_Dev - N.Sqrt (Sum)) <= 1.0E-9 * Corr.Std_Dev,
            Label & " correlated variance");
         Assert
           (Near.Kind = Good and then Near.Note = "near_limit: p",
            Label & " near");
         Assert (Seam.Kind /= Good, Label & " seam");
      end Check;
   begin
      Check ("Rho", Cp.Rho'Access, Cp.Rho'Access);
      Check ("Specvol", Cp.Specvol'Access, Cp.Specvol'Access);
      Check ("Alpha", Cp.Alpha'Access, Cp.Alpha'Access);
      Check ("Beta", Cp.Beta'Access, Cp.Beta'Access);
      Check ("Sound_Speed", Cp.Sound_Speed'Access, Cp.Sound_Speed'Access);
      Check ("Enthalpy", Cp.Enthalpy'Access, Cp.Enthalpy'Access);
      Check
        ("Internal_Energy",
         Cp.Internal_Energy'Access,
         Cp.Internal_Energy'Access);
      Check ("Kappa", Cp.Kappa'Access, Cp.Kappa'Access);
      Check
        ("Alpha_On_Beta", Cp.Alpha_On_Beta'Access, Cp.Alpha_On_Beta'Access);
      Check
        ("Specvol_Anom_Standard",
         Cp.Specvol_Anom_Standard'Access,
         Cp.Specvol_Anom_Standard'Access);
      Check
        ("Dynamic_Enthalpy",
         Cp.Dynamic_Enthalpy'Access,
         Cp.Dynamic_Enthalpy'Access);
      declare
         Plain : constant N.Result := Cp.Sigma0 (35.0, 10.0);
         Unc   : constant N.Measured_Result :=
           Cp.Sigma0 ((35.0, 0.01), (10.0, 0.01), 0.5);
         Full  : constant N.Measured_Result :=
           Cp.Rho ((35.0, 0.01), (10.0, 0.01), (0.0, 0.0));
         Seam  : constant N.Measured_Result :=
           Cp.Sigma4 ((0.0, 0.01), (10.0, 0.01));
         Bad   : constant N.Measured_Result :=
           Cp.Sigma1 ((35.0, 0.01), (10.0, 0.01), 2.0);
      begin
         Assert (Unc.Kind = Good and then Unc.Number = Plain.Value, "sigma0");
         Assert (Unc.Count = 2, "sigma0 count");
         Assert (Unc.Grad (1) = Full.Grad (1), "sigma0 grad sa");
         Assert (Unc.Grad (2) = Full.Grad (2), "sigma0 grad ct");
         Assert (Seam.Kind /= Good, "sigma seam");
         Assert (Bad.Kind = Bad_Input, "sigma correlation");
      end;
   end Ct_Props_Overloads;

   --  Freezing overloads: value bits, gradient against central
   --  differences of the plain call, correlation, seam and near_limit.
   procedure Freezing_Overloads;
   procedure Freezing_Overloads is
      type Plain_Fn is access function (SA, P : Long_Float) return N.Result;
      type Unc_Fn is
        access function
          (SA, P : N.Measured; Rho : Long_Float := 0.0)
           return N.Measured_Result;

      procedure Check (Label : String; F : Plain_Fn; U : Unc_Fn);
      procedure Check (Label : String; F : Plain_Fn; U : Unc_Fn) is
         Plain : constant N.Result := F (35.0, 1_000.0);
         Unc   : constant N.Measured_Result :=
           U ((35.0, 0.01), (1_000.0, 1.0));
         Corr  : constant N.Measured_Result :=
           U ((35.0, 0.01), (1_000.0, 1.0), 0.5);
         Near  : constant N.Measured_Result := U ((35.0, 0.01), (1.0, 1.0));
         Seam  : constant N.Measured_Result := U ((0.0, 0.01), (1_000.0, 1.0));
         Exact : constant N.Measured_Result := U ((0.0, 0.0), (1_000.0, 1.0));
         Bad   : constant N.Measured_Result :=
           U ((35.0, 0.01), (1_000.0, 1.0), 2.0);
         Ds    : constant Long_Float := 1.0E-3;
         Dp    : constant Long_Float := 1.0;
         Gs    : constant Long_Float :=
           (F (35.0 + Ds, 1_000.0).Value - F (35.0 - Ds, 1_000.0).Value)
           / (2.0 * Ds);
         Gp    : constant Long_Float :=
           (F (35.0, 1_000.0 + Dp).Value - F (35.0, 1_000.0 - Dp).Value)
           / (2.0 * Dp);
         Sum   : constant Long_Float :=
           (Unc.Grad (1) * 0.01)
           **2
           + Unc.Grad (2)**2
           + 2.0 * 0.5 * Unc.Grad (1) * 0.01 * Unc.Grad (2);
      begin
         Assert (Unc.Kind = Good, Label & " kind");
         Assert (Unc.Number = Plain.Value, Label & " bits");
         Assert (Unc.Count = 2, Label & " count");
         Assert
           (abs (Gs - Unc.Grad (1)) <= 1.0E-5 * abs (Gs), Label & " d sa");
         Assert (abs (Gp - Unc.Grad (2)) <= 1.0E-4 * abs (Gp), Label & " d p");
         Assert
           (abs (Corr.Std_Dev - N.Sqrt (Sum)) <= 1.0E-9 * Corr.Std_Dev,
            Label & " correlated variance");
         Assert
           (Near.Kind = Good and then Near.Note = "near_limit: p",
            Label & " near");
         Assert (Seam.Kind /= Good, Label & " seam");
         Assert (Exact.Kind = Good, Label & " exact sa at 0");
         Assert (Bad.Kind = Bad_Input, Label & " correlation");
      end Check;
   begin
      Check ("T_Freezing", Fz.T_Freezing'Access, Fz.T_Freezing'Access);
      Check ("Ct_Freezing", Fz.Ct_Freezing'Access, Fz.Ct_Freezing'Access);
   end Freezing_Overloads;

   --  Potential and Conservative overloads of (SA, T, P): value bits,
   --  gradient against central differences, correlation, seam, near_limit.
   procedure Conversion_Overloads;
   procedure Conversion_Overloads is
      type Plain_Fn is access function (SA, T, P : Long_Float) return N.Result;
      type Unc_Fn is
        access function
          (SA, T, P : N.Measured; R : N.Correlation_3 := N.Independent_3)
           return N.Measured_Result;
      type Arr3 is array (1 .. 3) of Long_Float;

      procedure Check (Label : String; F : Plain_Fn; U : Unc_Fn);
      procedure Check (Label : String; F : Plain_Fn; U : Unc_Fn) is
         Base  : constant Arr3 := [35.0, 10.0, 1_000.0];
         Step  : constant Arr3 := [1.0E-3, 1.0E-3, 1.0];
         Plain : constant N.Result := F (35.0, 10.0, 1_000.0);
         Unc   : constant N.Measured_Result :=
           U ((35.0, 0.01), (10.0, 0.01), (1_000.0, 1.0));
         Corr  : constant N.Measured_Result :=
           U
             ((35.0, 0.01),
              (10.0, 0.01),
              (1_000.0, 1.0),
              [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]]);
         Near  : constant N.Measured_Result :=
           U ((35.0, 0.01), (10.0, 0.01), (1.0, 1.0));
         Seam  : constant N.Measured_Result :=
           U ((0.0, 0.01), (10.0, 0.01), (1_000.0, 1.0));
         Sum   : constant Long_Float :=
           (Unc.Grad (1) * 0.01)
           **2
           + (Unc.Grad (2) * 0.01)**2
           + Unc.Grad (3)**2
           + 2.0 * 0.5 * Unc.Grad (1) * 0.01 * Unc.Grad (2) * 0.01;
      begin
         Assert (Unc.Kind = Good, Label & " kind");
         Assert (Unc.Number = Plain.Value, Label & " bits");
         for K in 1 .. 3 loop
            declare
               Hi : Arr3 := Base;
               Lo : Arr3 := Base;
            begin
               Hi (K) := Hi (K) + Step (K);
               Lo (K) := Lo (K) - Step (K);
               declare
                  D : constant Long_Float :=
                    (F (Hi (1), Hi (2), Hi (3)).Value
                     - F (Lo (1), Lo (2), Lo (3)).Value)
                    / (2.0 * Step (K));
               begin
                  Assert
                    (abs (D - Unc.Grad (K)) <= 1.0E-4 * abs (D) + 1.0E-9,
                     Label & Integer'Image (K) & D'Image & Unc.Grad (K)'Image);
               end;
            end;
         end loop;
         Assert
           (abs (Corr.Std_Dev - N.Sqrt (Sum)) <= 1.0E-9 * Corr.Std_Dev,
            Label & " correlated variance");
         Assert
           (Near.Kind = Good and then Near.Note = "near_limit: p",
            Label & " near");
         Assert (Seam.Kind /= Good, Label & " seam");
      end Check;
   begin
      Check ("Pt0_From_T", Po.Pt0_From_T'Access, Po.Pt0_From_T'Access);
      Check ("Ct_From_T", Cv.Ct_From_T'Access, Cv.Ct_From_T'Access);
      Check ("T_From_Ct", Cv.T_From_Ct'Access, Cv.T_From_Ct'Access);
      Check
        ("Ct_From_Enthalpy",
         Cv.Ct_From_Enthalpy'Access,
         Cv.Ct_From_Enthalpy'Access);
   end Conversion_Overloads;

   --  Conservative overloads of (SA, X): value bits, gradient against
   --  central differences, correlation, seam and near_limit.
   procedure Pair_Overloads;
   procedure Pair_Overloads is
      type Plain_Fn is access function (SA, X : Long_Float) return N.Result;
      type Unc_Fn is
        access function
          (SA, X : N.Measured; Rho : Long_Float := 0.0)
           return N.Measured_Result;

      procedure Check (Label : String; F : Plain_Fn; U : Unc_Fn);
      procedure Check (Label : String; F : Plain_Fn; U : Unc_Fn) is
         Plain : constant N.Result := F (35.0, 10.0);
         Unc   : constant N.Measured_Result := U ((35.0, 0.01), (10.0, 0.01));
         Corr  : constant N.Measured_Result :=
           U ((35.0, 0.01), (10.0, 0.01), 0.5);
         Near  : constant N.Measured_Result := U ((0.01, 0.01), (10.0, 0.01));
         Seam  : constant N.Measured_Result := U ((0.0, 0.01), (10.0, 0.01));
         Exact : constant N.Measured_Result := U ((0.0, 0.0), (10.0, 0.01));
         Bad   : constant N.Measured_Result :=
           U ((35.0, 0.01), (10.0, 0.01), 2.0);
         Ds    : constant Long_Float := 1.0E-3;
         Dx    : constant Long_Float := 1.0E-3;
         Gs    : constant Long_Float :=
           (F (35.0 + Ds, 10.0).Value - F (35.0 - Ds, 10.0).Value)
           / (2.0 * Ds);
         Gx    : constant Long_Float :=
           (F (35.0, 10.0 + Dx).Value - F (35.0, 10.0 - Dx).Value)
           / (2.0 * Dx);
         Sum   : constant Long_Float :=
           (Unc.Grad (1) * 0.01)
           **2
           + (Unc.Grad (2) * 0.01)**2
           + 2.0 * 0.5 * Unc.Grad (1) * 0.01 * Unc.Grad (2) * 0.01;
      begin
         Assert (Unc.Kind = Good, Label & " kind");
         Assert (Unc.Number = Plain.Value, Label & " bits");
         Assert (Unc.Count = 2, Label & " count");
         Assert
           (abs (Gs - Unc.Grad (1)) <= 1.0E-4 * abs (Gs) + 1.0E-9,
            Label & " d sa");
         Assert
           (abs (Gx - Unc.Grad (2)) <= 1.0E-4 * abs (Gx) + 1.0E-9,
            Label & " d x");
         Assert
           (abs (Corr.Std_Dev - N.Sqrt (Sum)) <= 1.0E-9 * Corr.Std_Dev,
            Label & " correlated variance");
         Assert
           (Near.Kind = Good and then Near.Note = "near_limit: sa",
            Label & " near");
         Assert (Unc.Note = "", Label & " no note");
         Assert (Seam.Kind /= Good, Label & " seam");
         Assert (Exact.Kind = Good, Label & " exact sa at 0");
         Assert (Bad.Kind = Bad_Input, Label & " correlation");
      end Check;
   begin
      Check
        ("Pot_Enthalpy_From_Pt",
         Cv.Pot_Enthalpy_From_Pt'Access,
         Cv.Pot_Enthalpy_From_Pt'Access);
      Check ("Ct_From_Pt", Cv.Ct_From_Pt'Access, Cv.Ct_From_Pt'Access);
      Check
        ("Entropy_From_Pt",
         Cv.Entropy_From_Pt'Access,
         Cv.Entropy_From_Pt'Access);
      Check ("Pt_From_Ct", Cv.Pt_From_Ct'Access, Cv.Pt_From_Ct'Access);
      Check
        ("Entropy_From_Ct",
         Cv.Entropy_From_Ct'Access,
         Cv.Entropy_From_Ct'Access);
   end Pair_Overloads;

   --  Root overloads of the Conservative row: entropy inversions, and
   --  Sa_From_Rho and Ct_Maxdensity. Value bits, gradient against central
   --  differences, correlation, near_limit, seam and errors.
   procedure Root_Overloads;
   procedure Root_Overloads is
      Entropy : constant Long_Float := Cv.Entropy_From_Pt (35.0, 10.0).Value;
      Rho0    : constant Long_Float := Cp.Rho (35.0, 5.0, 1_000.0).Value;

      procedure Check_Entropy
        (Label : String;
         F     : access function (SA, X : Long_Float) return N.Result;
         U     :
           access function
             (SA, X : N.Measured; Rho : Long_Float := 0.0)
              return N.Measured_Result);
      procedure Check_Entropy
        (Label : String;
         F     : access function (SA, X : Long_Float) return N.Result;
         U     :
           access function
             (SA, X : N.Measured; Rho : Long_Float := 0.0)
              return N.Measured_Result)
      is
         Plain : constant N.Result := F (35.0, Entropy);
         Unc   : constant N.Measured_Result :=
           U ((35.0, 0.01), (Entropy, 0.1));
         Corr  : constant N.Measured_Result :=
           U ((35.0, 0.01), (Entropy, 0.1), 0.5);
         Near  : constant N.Measured_Result :=
           U ((0.01, 0.01), (Entropy, 0.1));
         Seam  : constant N.Measured_Result := U ((0.0, 0.01), (Entropy, 0.1));
         Gs    : constant Long_Float :=
           (F (35.0 + 1.0E-3, Entropy).Value
            - F (35.0 - 1.0E-3, Entropy).Value)
           / 2.0E-3;
         Gx    : constant Long_Float :=
           (F (35.0, Entropy + 1.0E-2).Value
            - F (35.0, Entropy - 1.0E-2).Value)
           / 2.0E-2;
         Sum   : constant Long_Float :=
           (Unc.Grad (1) * 0.01)
           **2
           + (Unc.Grad (2) * 0.1)**2
           + 2.0 * 0.5 * Unc.Grad (1) * 0.01 * Unc.Grad (2) * 0.1;
      begin
         Assert (Unc.Kind = Good, Label & " kind");
         Assert (Unc.Number = Plain.Value, Label & " bits");
         Assert
           (abs (Gs - Unc.Grad (1)) <= 1.0E-4 * abs (Gs) + 1.0E-9,
            Label & " d sa");
         Assert
           (abs (Gx - Unc.Grad (2)) <= 1.0E-4 * abs (Gx) + 1.0E-9,
            Label & " d entropy");
         Assert
           (abs (Corr.Std_Dev - N.Sqrt (Sum)) <= 1.0E-9 * Corr.Std_Dev,
            Label & " correlated variance");
         Assert
           (Near.Kind = Good and then Near.Note = "near_limit: sa",
            Label & " near");
         Assert (Seam.Kind /= Good, Label & " seam");
      end Check_Entropy;

      Rho_U   : constant N.Measured_Result :=
        Cp.Sa_From_Rho ((Rho0, 0.01), (5.0, 0.01), (1_000.0, 1.0));
      Rho_C   : constant N.Measured_Result :=
        Cp.Sa_From_Rho
          ((Rho0, 0.01),
           (5.0, 0.01),
           (1_000.0, 1.0),
           [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]]);
      Rho_Nr  : constant N.Measured_Result :=
        Cp.Sa_From_Rho ((Rho0, 600.0), (5.0, 0.01), (1_000.0, 1.0));
      Rho_Np  : constant N.Measured_Result :=
        Cp.Sa_From_Rho ((Rho0, 0.01), (5.0, 0.01), (1.0, 1.0));
      Rho_Bad : constant N.Measured_Result :=
        Cp.Sa_From_Rho ((Rho0, -1.0), (5.0, 0.01), (1_000.0, 1.0));
      Rho_Pl  : constant N.Result := Cp.Sa_From_Rho (Rho0, 5.0, 1_000.0);
      Dr      : constant Long_Float :=
        (Cp.Sa_From_Rho (Rho0 + 1.0E-3, 5.0, 1_000.0).Value
         - Cp.Sa_From_Rho (Rho0 - 1.0E-3, 5.0, 1_000.0).Value)
        / 2.0E-3;
      Dc      : constant Long_Float :=
        (Cp.Sa_From_Rho (Rho0, 5.0 + 1.0E-3, 1_000.0).Value
         - Cp.Sa_From_Rho (Rho0, 5.0 - 1.0E-3, 1_000.0).Value)
        / 2.0E-3;
      Dp      : constant Long_Float :=
        (Cp.Sa_From_Rho (Rho0, 5.0, 1_001.0).Value
         - Cp.Sa_From_Rho (Rho0, 5.0, 999.0).Value)
        / 2.0;
      Sum     : constant Long_Float :=
        (Rho_U.Grad (1) * 0.01)
        **2
        + (Rho_U.Grad (2) * 0.01)**2
        + Rho_U.Grad (3)**2
        + 2.0 * 0.5 * Rho_U.Grad (1) * 0.01 * Rho_U.Grad (2) * 0.01;

      Md_Pl   : constant N.Result := Cp.Ct_Maxdensity (5.0, 100.0);
      Md_U    : constant N.Measured_Result :=
        Cp.Ct_Maxdensity ((5.0, 0.01), (100.0, 1.0));
      Md_C    : constant N.Measured_Result :=
        Cp.Ct_Maxdensity ((5.0, 0.01), (100.0, 1.0), 0.5);
      Md_Near : constant N.Measured_Result :=
        Cp.Ct_Maxdensity ((5.0, 0.01), (1.0, 1.0));
      Md_Seam : constant N.Measured_Result :=
        Cp.Ct_Maxdensity ((0.0, 0.01), (100.0, 1.0));
      Md_Ex   : constant N.Measured_Result :=
        Cp.Ct_Maxdensity ((0.0, 0.0), (100.0, 1.0));
      Md_Bad  : constant N.Measured_Result :=
        Cp.Ct_Maxdensity ((5.0, 0.01), (100.0, 1.0), 2.0);
      Ms      : constant Long_Float :=
        (Cp.Ct_Maxdensity (5.0 + 1.0E-2, 100.0).Value
         - Cp.Ct_Maxdensity (5.0 - 1.0E-2, 100.0).Value)
        / 2.0E-2;
      Mp      : constant Long_Float :=
        (Cp.Ct_Maxdensity (5.0, 101.0).Value
         - Cp.Ct_Maxdensity (5.0, 99.0).Value)
        / 2.0;
      Msum    : constant Long_Float :=
        (Md_U.Grad (1) * 0.01)
        **2
        + Md_U.Grad (2)**2
        + 2.0 * 0.5 * Md_U.Grad (1) * 0.01 * Md_U.Grad (2);
   begin
      Check_Entropy
        ("Pt_From_Entropy",
         Cv.Pt_From_Entropy'Access,
         Cv.Pt_From_Entropy'Access);
      Check_Entropy
        ("Ct_From_Entropy",
         Cv.Ct_From_Entropy'Access,
         Cv.Ct_From_Entropy'Access);
      Assert (Rho_U.Kind = Good, "Sa_From_Rho kind");
      Assert (Rho_U.Number = Rho_Pl.Value, "Sa_From_Rho bits");
      Assert (Rho_U.Count = 3, "Sa_From_Rho count");
      Assert (abs (Dr - Rho_U.Grad (1)) <= 1.0E-4 * abs (Dr), "Sa rho");
      Assert (abs (Dc - Rho_U.Grad (2)) <= 1.0E-4 * abs (Dc), "Sa ct");
      Assert (abs (Dp - Rho_U.Grad (3)) <= 1.0E-4 * abs (Dp), "Sa p");
      Assert
        (abs (Rho_C.Std_Dev - N.Sqrt (Sum)) <= 1.0E-9 * Rho_C.Std_Dev,
         "Sa_From_Rho correlated variance");
      Assert
        (Rho_Nr.Kind = Good and then Rho_Nr.Note = "near_limit: rho",
         "Sa_From_Rho near rho");
      Assert
        (Rho_Np.Kind = Good and then Rho_Np.Note = "near_limit: p",
         "Sa_From_Rho near p");
      Assert (Rho_Bad.Kind = Bad_Input, "Sa_From_Rho bad std_dev");
      Assert (Md_Pl.Kind = Good, "Ct_Maxdensity plain");
      Assert (Md_U.Kind = Good, "Ct_Maxdensity kind");
      Assert (Md_U.Number = Md_Pl.Value, "Ct_Maxdensity bits");
      Assert
        (abs (Ms - Md_U.Grad (1)) <= 1.0E-3 * abs (Ms), "Ct_Maxdensity sa");
      Assert
        (abs (Mp - Md_U.Grad (2)) <= 1.0E-3 * abs (Mp) + 1.0E-9,
         "Ct_Maxdensity p");
      Assert
        (abs (Md_C.Std_Dev - N.Sqrt (Msum)) <= 1.0E-9 * Md_C.Std_Dev,
         "Ct_Maxdensity correlated variance");
      Assert
        (Md_Near.Kind = Good and then Md_Near.Note = "near_limit: p",
         "Ct_Maxdensity near");
      Assert (Md_Seam.Kind /= Good, "Ct_Maxdensity seam");
      Assert (Md_Ex.Kind = Good, "Ct_Maxdensity exact sa at 0");
      Assert (Md_Bad.Kind = Bad_Input, "Ct_Maxdensity correlation");
   end Root_Overloads;

   --  Overloads of the first-derivative functions: each output has value
   --  bits, a gradient against central differences of the plain call, the
   --  correlated variance, near_limit and the seam at SA = 0.
   procedure Derivative_Overloads;
   procedure Derivative_Overloads is
      function Close_To (D, G, Scale : Long_Float) return Boolean
      is (abs (D - G) <= 1.0E-3 * abs (D) + 1.0E-6 * Scale);

      procedure Pair_Check (Label : String; Pt : Boolean);
      procedure Pair_Check (Label : String; Pt : Boolean) is
         function F (S, X : Long_Float) return Cv.Pair_Result
         is (if Pt
             then Cv.Pt_First_Derivatives (S, X)
             else Cv.Ct_First_Derivatives (S, X));
         function U
           (S, X : N.Measured; Rho : Long_Float := 0.0) return Cv.Pair_Measured
         is (if Pt
             then Cv.Pt_First_Derivatives (S, X, Rho)
             else Cv.Ct_First_Derivatives (S, X, Rho));
         Plain : constant Cv.Pair_Result := F (35.0, 10.0);
         Unc   : constant Cv.Pair_Measured := U ((35.0, 0.01), (10.0, 0.01));
         Corr  : constant Cv.Pair_Measured :=
           U ((35.0, 0.01), (10.0, 0.01), 0.5);
         Near  : constant Cv.Pair_Measured := U ((0.01, 0.01), (10.0, 0.01));
         Seam  : constant Cv.Pair_Measured := U ((0.0, 0.01), (10.0, 0.01));
         Exact : constant Cv.Pair_Measured := U ((0.0, 0.0), (10.0, 0.01));
      begin
         for K in 1 .. 2 loop
            declare
               Ds  : constant Long_Float :=
                 (F (35.0 + 1.0E-3, 10.0).Values (K)
                  - F (35.0 - 1.0E-3, 10.0).Values (K))
                 / 2.0E-3;
               Dx  : constant Long_Float :=
                 (F (35.0, 10.0 + 1.0E-3).Values (K)
                  - F (35.0, 10.0 - 1.0E-3).Values (K))
                 / 2.0E-3;
               Sum : constant Long_Float :=
                 (Unc (K).Grad (1) * 0.01)
                 **2
                 + (Unc (K).Grad (2) * 0.01)**2
                 + 2.0
                   * 0.5
                   * Unc (K).Grad (1)
                   * 0.01
                   * Unc (K).Grad (2)
                   * 0.01;
            begin
               Assert (Unc (K).Kind = Good, Label & " kind");
               Assert (Unc (K).Number = Plain.Values (K), Label & " bits");
               Assert
                 (Close_To (Ds, Unc (K).Grad (1), 1.0E-6), Label & " d sa");
               Assert
                 (Close_To (Dx, Unc (K).Grad (2), 1.0E-6), Label & " d x");
               Assert
                 (abs (Corr (K).Std_Dev - N.Sqrt (Sum))
                  <= 1.0E-9 * Corr (K).Std_Dev,
                  Label & " correlated variance");
               Assert
                 (Near (K).Kind = Good
                  and then Near (K).Note = "near_limit: sa",
                  Label & " near");
               Assert (Seam (K).Kind /= Good, Label & " seam");
            end;
         end loop;
         Assert (Exact (1).Kind /= Good, Label & " first output at 0");
         Assert (Exact (2).Kind = Good, Label & " second output at 0");
      end Pair_Check;

      type Arr3 is array (1 .. 3) of Long_Float;
      Base  : constant Arr3 := [35.0, 10.0, 1_000.0];
      Step  : constant Arr3 := [1.0E-3, 1.0E-3, 1.0];
      Plain : constant Cv.Triple_Result :=
        Cv.Ct_First_Derivatives_Wrt_T (35.0, 10.0, 1_000.0);
      Unc   : constant Cv.Triple_Measured :=
        Cv.Ct_First_Derivatives_Wrt_T
          ((35.0, 0.01), (10.0, 0.01), (1_000.0, 1.0));
      Corr  : constant Cv.Triple_Measured :=
        Cv.Ct_First_Derivatives_Wrt_T
          ((35.0, 0.01),
           (10.0, 0.01),
           (1_000.0, 1.0),
           [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]]);
      Near  : constant Cv.Triple_Measured :=
        Cv.Ct_First_Derivatives_Wrt_T ((35.0, 0.01), (10.0, 0.01), (1.0, 1.0));
      Seam  : constant Cv.Triple_Measured :=
        Cv.Ct_First_Derivatives_Wrt_T
          ((0.0, 0.01), (10.0, 0.01), (1_000.0, 1.0));
      Exact : constant Cv.Triple_Measured :=
        Cv.Ct_First_Derivatives_Wrt_T
          ((0.0, 0.0), (10.0, 0.01), (1_000.0, 1.0));
   begin
      Pair_Check ("Ct_First_Derivatives", False);
      Pair_Check ("Pt_First_Derivatives", True);
      for O in 1 .. 3 loop
         declare
            Label : constant String := "Wrt_T output" & Integer'Image (O);
            Sum   : constant Long_Float :=
              (Unc (O).Grad (1) * 0.01)
              **2
              + (Unc (O).Grad (2) * 0.01)**2
              + Unc (O).Grad (3)**2
              + 2.0 * 0.5 * Unc (O).Grad (1) * 0.01 * Unc (O).Grad (2) * 0.01;
         begin
            Assert (Unc (O).Kind = Good, Label & " kind");
            Assert (Unc (O).Number = Plain.Values (O), Label & " bits");
            for K in 1 .. 3 loop
               declare
                  Hi : Arr3 := Base;
                  Lo : Arr3 := Base;
               begin
                  Hi (K) := Hi (K) + Step (K);
                  Lo (K) := Lo (K) - Step (K);
                  declare
                     D : constant Long_Float :=
                       (Cv.Ct_First_Derivatives_Wrt_T (Hi (1), Hi (2), Hi (3))
                          .Values (O)
                        - Cv.Ct_First_Derivatives_Wrt_T
                            (Lo (1), Lo (2), Lo (3))
                            .Values (O))
                       / (2.0 * Step (K));
                  begin
                     Assert
                       (Close_To
                          (D,
                           Unc (O).Grad (K),
                           abs (Plain.Values (O)) / Step (K) * 1.0E-3),
                        Label
                        & Integer'Image (K)
                        & D'Image
                        & Unc (O).Grad (K)'Image);
                  end;
               end;
            end loop;
            Assert
              (abs (Corr (O).Std_Dev - N.Sqrt (Sum))
               <= 1.0E-9 * Corr (O).Std_Dev,
               Label & " correlated variance");
            Assert
              (Near (O).Kind = Good and then Near (O).Note = "near_limit: p",
               Label & " near");
            Assert (Seam (O).Kind /= Good, Label & " seam");
         end;
      end loop;
      Assert (Exact (1).Kind /= Good, "Wrt_T first output at 0");
      Assert (Exact (2).Kind = Good, "Wrt_T second output at 0");
      Assert (Exact (3).Kind = Good, "Wrt_T third output at 0");
   end Derivative_Overloads;

   --  Row ice and freezing, part 2B: the root overloads of ice, Pt_From_T
   --  and the freezing group.
   procedure Ice_Root_Rows;
   procedure Ice_Root_Rows is
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Stop : Natural := 0;
            Cell : Cells;
         begin
            if Line'Length > 8
              and then Line (Line'First) /= '#'
              and then Line (Line'First .. Line'First + 7) /= "function"
            then
               Cell := Split (Line, Stop);
               declare
                  Name : constant String := Line (Line'First .. Stop);
               begin
                  if Name = "pt_from_t_ice" or else Name = "pt0_from_t_ice"
                  then
                     Seen := Seen + 1;
                     declare
                        Got   : constant N.Measured_Result :=
                          I.Pt_From_T_Ice
                            ((Cell (1), 0.0),
                             (Cell (2), 0.0),
                             (Cell (3), 0.0));
                        Same  : constant N.Result :=
                          I.Pt_From_T_Ice (Cell (1), Cell (2), Cell (3));
                        Two   : constant N.Measured_Result :=
                          I.Pt0_From_T_Ice ((Cell (1), 0.0), (Cell (2), 0.0));
                        Other : constant N.Result :=
                          I.Pt0_From_T_Ice (Cell (1), Cell (2));
                     begin
                        Assert (Got.Kind = Good, Name & ": error");
                        Assert (Got.Number = Same.Value, Name & ": bits");
                        Assert (Close (Got.Number, Cell (4), 1.0E-9), "value");
                        Assert (Close (Got.Grad (1), Cell (5), 1.0E-8), "d_t");
                        Assert (Close (Got.Grad (2), Cell (6), 1.0E-8), "d_p");
                        if Cell (3) /= 0.0 then
                           Assert
                             (Close (Got.Grad (3), Cell (7), 1.0E-8),
                              "d_p_ref");
                        end if;
                        Assert (Got.Std_Dev = 0.0, "exact input");
                        if Cell (3) = 0.0 then
                           Assert (Two.Number = Other.Value, "pt0 bits");
                           Assert (Two.Grad (1) = Got.Grad (1), "pt0 d_t");
                        end if;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 15, "expected 15 root reference rows");
   end Ice_Root_Rows;

   procedure Ice_Root_Cases;
   procedure Ice_Root_Cases is
      R3    : constant N.Correlation_3 :=
        [[1.0, 0.3, 0.2], [0.3, 1.0, -0.4], [0.2, -0.4, 1.0]];
      T     : constant N.Measured := (-10.0, 0.1);
      P     : constant N.Measured := (1000.0, 5.0);
      Pr    : constant N.Measured := (500.0, 2.0);
      Got   : constant N.Measured_Result := I.Pt_From_T_Ice (T, P, Pr, R3);
      Zero  : constant N.Measured_Result := I.Pt_From_T_Ice (T, P, Pr);
      U     : constant array (1 .. 3) of Long_Float := [0.1, 5.0, 2.0];
      Var   : Long_Float := 0.0;
      Near  : constant N.Measured_Result :=
        I.Pt0_From_T_Ice ((-10.0, 0.1), (1.0, 1.0));
      Back  : constant N.Measured_Result :=
        I.T_From_Pt0_Ice ((-10.0, 0.1), (1000.0, 5.0), 0.5);
      Plain : constant N.Result := I.T_From_Pt0_Ice (-10.0, 1000.0);
   begin
      Assert (Got.Kind = Good and then Zero.Kind = Good, "Pt_From_T_Ice");
      for A in 1 .. 3 loop
         for B in 1 .. 3 loop
            Var :=
              Var + Got.Grad (A) * Got.Grad (B) * U (A) * U (B) * R3 (A, B);
         end loop;
      end loop;
      Assert
        (abs (Got.Std_Dev - N.Sqrt (Var)) <= 1.0E-12 * Got.Std_Dev,
         "correlated variance");
      Assert (Got.Std_Dev /= Zero.Std_Dev, "correlation changes the sd");
      Assert (Got.Number = Zero.Number, "same value bits");
      Assert (Near.Kind = Good and then Near.Note = "near_limit: p", "near");
      Assert
        (Back.Kind = Good and then Back.Number = Plain.Value,
         "T_From_Pt0 bits");
      Assert
        (I.Pt_From_T_Ice ((-10.0, -1.0), P, Pr).Kind = Bad_Input,
         "bad std_dev");
      Assert
        (I.Pt_From_T_Ice ((-10.0, 0.1), (-1.0, 0.0), Pr).Kind = Bad_Input,
         "plain error passes");
   end Ice_Root_Cases;

   procedure Potential_Pt_From_T;
   procedure Potential_Pt_From_T is
      R3    : constant N.Correlation_3 :=
        [[1.0, 0.3, 0.0], [0.3, 1.0, 0.0], [0.0, 0.0, 1.0]];
      SA    : constant N.Measured := (35.0, 0.02);
      T     : constant N.Measured := (10.0, 0.05);
      P     : constant N.Measured := (1000.0, 3.0);
      Pr    : constant N.Measured := (200.0, 1.0);
      Got   : constant N.Measured_Result := Po.Pt_From_T (SA, T, P, Pr, R3);
      Plain : constant N.Result := Po.Pt_From_T (35.0, 10.0, 1000.0, 200.0);
      Wide  : constant N.Measured_Result :=
        Po.Pt_From_T (SA, T, P, (0.5, 1.0), R3);
      Seam  : constant N.Measured_Result :=
        Po.Pt_From_T ((0.0, 0.1), T, P, Pr);
      Zero  : constant N.Measured_Result := Po.Pt0_From_T (SA, T, P, R3);
      Step  : constant Long_Float := 1.0E-3;
      Up    : constant N.Result :=
        Po.Pt_From_T (35.0, 10.0, 1000.0, 200.0 + Step);
      Down  : constant N.Result :=
        Po.Pt_From_T (35.0, 10.0, 1000.0, 200.0 - Step);
   begin
      Assert (Got.Kind = Good and then Got.Count = 4, "Pt_From_T Measured");
      Assert (Got.Number = Plain.Value, "value bits");
      Assert
        (abs (Got.Grad (4) - (Up.Value - Down.Value) / (2.0 * Step))
         <= 1.0E-6 * abs Got.Grad (4),
         "d_p_ref");
      Assert (Got.Std_Dev > Zero.Std_Dev, "p_ref adds variance");
      Assert (Wide.Note = "near_limit: p_ref", "near_limit p_ref");
      Assert (Seam.Kind /= Good, "seam at SA = 0");
   end Potential_Pt_From_T;

   procedure Freezing_Group_Overloads;
   procedure Freezing_Group_Overloads is
      Sa   : constant N.Measured := (35.0, 0.02);
      P    : constant N.Measured := (100.0, 2.0);
      Edge : constant N.Measured := (0.0, 0.01);
      Near : constant N.Measured := (1.0, 1.0);

      procedure Check
        (Label : String;
         Plain : N.Result;
         Got   : N.Measured_Result;
         Corr  : N.Measured_Result;
         Seam  : N.Measured_Result;
         Low   : N.Measured_Result);
      procedure Check
        (Label : String;
         Plain : N.Result;
         Got   : N.Measured_Result;
         Corr  : N.Measured_Result;
         Seam  : N.Measured_Result;
         Low   : N.Measured_Result) is
      begin
         Assert (Plain.Kind = Good, Label & ": plain");
         Assert (Got.Kind = Good and then Got.Count = 2, Label & ": four");
         Assert (Got.Number = Plain.Value, Label & ": bits");
         Assert (Got.Std_Dev > 0.0, Label & ": std_dev");
         Assert (Corr.Kind = Good, Label & ": correlated");
         declare
            Var : constant Long_Float :=
              (Got.Grad (1) * 0.02)
              **2
              + (Got.Grad (2) * 2.0)**2
              + 2.0 * Got.Grad (1) * Got.Grad (2) * 0.02 * 2.0 * 0.5;
         begin
            Assert
              (abs (Corr.Std_Dev - N.Sqrt (Var)) <= 1.0E-9 * Corr.Std_Dev,
               Label & ": variance");
         end;
         Assert (Seam.Kind /= Good, Label & ": seam");
         Assert (Low.Note = "near_limit: sa", Label & ": near_limit");
      end Check;
   begin
      Check
        ("t_freezing_air",
         Fz.T_Freezing_Air (35.0, 100.0, 0.5),
         Fz.T_Freezing_Air (Sa, P, 0.5),
         Fz.T_Freezing_Air (Sa, P, 0.5, 0.5),
         Fz.T_Freezing_Air (Edge, P, 0.5),
         Fz.T_Freezing_Air (Near, P, 0.5));
      Check
        ("ct_freezing_air",
         Fz.Ct_Freezing_Air (35.0, 100.0, 0.5),
         Fz.Ct_Freezing_Air (Sa, P, 0.5),
         Fz.Ct_Freezing_Air (Sa, P, 0.5, 0.5),
         Fz.Ct_Freezing_Air (Edge, P, 0.5),
         Fz.Ct_Freezing_Air (Near, P, 0.5));
      Check
        ("t_freezing_dsa",
         Fz.T_Freezing_Dsa (35.0, 100.0),
         Fz.T_Freezing_Dsa (Sa, P),
         Fz.T_Freezing_Dsa (Sa, P, 0.5),
         Fz.T_Freezing_Dsa (Edge, P),
         Fz.T_Freezing_Dsa (Near, P));
      Check
        ("t_freezing_dp",
         Fz.T_Freezing_Dp (35.0, 100.0),
         Fz.T_Freezing_Dp (Sa, P),
         Fz.T_Freezing_Dp (Sa, P, 0.5),
         Fz.T_Freezing_Dp (Edge, P),
         Fz.T_Freezing_Dp (Near, P));
      Check
        ("latentheat_melting",
         Fz.Latentheat_Melting (35.0, 100.0),
         Fz.Latentheat_Melting (Sa, P),
         Fz.Latentheat_Melting (Sa, P, 0.5),
         Fz.Latentheat_Melting (Edge, P),
         Fz.Latentheat_Melting (Near, P));
      Check
        ("pot_enthalpy_ice_freezing",
         Fz.Pot_Enthalpy_Ice_Freezing (35.0, 100.0),
         Fz.Pot_Enthalpy_Ice_Freezing (Sa, P),
         Fz.Pot_Enthalpy_Ice_Freezing (Sa, P, 0.5),
         Fz.Pot_Enthalpy_Ice_Freezing (Edge, P),
         Fz.Pot_Enthalpy_Ice_Freezing (Near, P));
      declare
         Air  : constant N.Measured_Result := Fz.T_Freezing_Air (Sa, P, 0.5);
         Free : constant N.Measured_Result := Fz.T_Freezing (Sa, P);
         Want : constant Long_Float :=
           Free.Grad (1) - 0.5 * (-0.0005 / 35.16504);
      begin
         Assert
           (abs (Air.Grad (1) - Want) <= 1.0E-7 * abs Want,
            "air gradient against the analytic freezing gradient");
         Assert
           (abs (Air.Grad (2) - Free.Grad (2)) <= 1.0E-7 * abs Free.Grad (2),
            "air gradient in p");
      end;
      declare
         Tf  : constant N.Result := Fz.T_Freezing (35.0, 100.0);
         Ct  : constant N.Result := Fz.Ct_Freezing (35.0, 100.0);
         A   : constant N.Measured_Result :=
           Fz.Sa_Freezing_From_T ((Tf.Value, 0.01), P);
         B   : constant N.Measured_Result :=
           Fz.Sa_Freezing_From_Ct ((Ct.Value, 0.01), P);
         C   : constant N.Measured_Result :=
           Fz.Pressure_Freezing_Ct ((35.0, 0.02), (Ct.Value, 0.01));
         Low : constant N.Measured_Result :=
           Fz.Sa_Freezing_From_T ((Tf.Value, 0.01), (1.0, 1.0));
      begin
         Assert (A.Kind = Good and then B.Kind = Good, "inverse overloads");
         Assert
           (A.Number = Fz.Sa_Freezing_From_T (Tf.Value, 100.0).Value,
            "sa from t bits");
         Assert
           (B.Number = Fz.Sa_Freezing_From_Ct (Ct.Value, 100.0).Value,
            "sa from ct bits");
         Assert (C.Kind = Good, "pressure freezing");
         Assert
           (C.Number = Fz.Pressure_Freezing_Ct (35.0, Ct.Value).Value,
            "pressure bits");
         Assert (Low.Note = "near_limit: p", "inverse near_limit");
         Assert
           (Fz.Sa_Freezing_From_T ((10.0, 0.01), P).Kind /= Good,
            "above the freezing point");
      end;
   end Freezing_Group_Overloads;

   procedure Melting_Slope_Overloads;
   procedure Melting_Slope_Overloads is
      Sa  : constant N.Measured := (35.0, 0.02);
      Ct  : constant N.Measured := (-1.0, 0.01);
      P   : constant N.Measured := (100.0, 2.0);
      W   : constant N.Measured := (0.1, 0.01);
      Ti  : constant N.Measured := (-10.0, 0.5);
      Low : constant N.Measured := (1.0, 1.0);

      function Var2 (G : N.Gradient; Rho : Long_Float) return Long_Float
      is ((G (1) * 0.02)
          **2
          + (G (2) * 2.0)**2
          + 2.0 * G (1) * G (2) * 0.02 * 2.0 * Rho);
   begin
      --  Two-input scalar: melting equilibrium ratio.
      declare
         Plain : constant N.Result :=
           Fz.Melting_Ice_Equilibrium_Sa_Ct_Ratio (35.0, 100.0);
         Got   : constant N.Measured_Result :=
           Fz.Melting_Ice_Equilibrium_Sa_Ct_Ratio (Sa, P);
         Corr  : constant N.Measured_Result :=
           Fz.Melting_Ice_Equilibrium_Sa_Ct_Ratio (Sa, P, 0.5);
      begin
         Assert (Plain.Kind = Good and then Got.Kind = Good, "eq ratio ok");
         Assert (Got.Count = 2 and then Got.Std_Dev > 0.0, "eq ratio four");
         Assert (Got.Number = Plain.Value, "eq ratio bits");
         Assert
           (abs (Corr.Std_Dev - N.Sqrt (Var2 (Got.Grad, 0.5)))
            <= 1.0E-9 * Corr.Std_Dev,
            "eq ratio variance");
         Assert
           (Fz.Melting_Ice_Equilibrium_Sa_Ct_Ratio ((0.0, 0.01), P).Kind
            /= Good,
            "eq ratio seam");
         Assert
           (Fz.Melting_Ice_Equilibrium_Sa_Ct_Ratio (Low, P).Note
            = "near_limit: sa",
            "eq ratio near");
         Assert
           (Fz.Melting_Ice_Equilibrium_Sa_Ct_Ratio (Sa, P, 2.0).Kind /= Good,
            "eq ratio r");
      end;
      --  Freezing slopes: two outputs.
      declare
         Plain : constant Fz.Pair_Result :=
           Fz.Ct_Freezing_First_Derivatives (35.0, 100.0);
         Got   : constant Fz.Pair_Measured :=
           Fz.Ct_Freezing_First_Derivatives (Sa, P);
         Corr  : constant Fz.Pair_Measured :=
           Fz.Ct_Freezing_First_Derivatives (Sa, P, 0.5);
         Low_R : constant Fz.Pair_Measured :=
           Fz.Ct_Freezing_First_Derivatives (Low, P);
         Seam  : constant Fz.Pair_Measured :=
           Fz.Ct_Freezing_First_Derivatives ((0.0, 0.01), P);
      begin
         Assert (Plain.Kind = Good, "slopes plain");
         for K in 1 .. 2 loop
            Assert
              (Got (K).Kind = Good and then Got (K).Count = 2, "slope four");
            Assert (Got (K).Number = Plain.Values (K), "slope bits");
            Assert (Got (K).Std_Dev > 0.0, "slope std_dev");
            Assert
              (abs (Corr (K).Std_Dev - N.Sqrt (Var2 (Got (K).Grad, 0.5)))
               <= 1.0E-9 * Corr (K).Std_Dev,
               "slope variance");
            Assert (Seam (K).Kind /= Good, "slope seam");
            Assert (Low_R (K).Note = "near_limit: sa", "slope near");
         end loop;
      end;
      --  Four inputs: ratio.
      declare
         Plain : constant N.Result :=
           Fz.Melting_Ice_Sa_Ct_Ratio (35.0, -1.0, 100.0, -10.0);
         Got   : constant N.Measured_Result :=
           Fz.Melting_Ice_Sa_Ct_Ratio (Sa, Ct, P, Ti);
         R     : Fz.Correlation_4 := Fz.Independent_4;
      begin
         Assert (Plain.Kind = Good and then Got.Kind = Good, "ratio ok");
         Assert (Got.Count = 4 and then Got.Std_Dev > 0.0, "ratio four");
         Assert (Got.Number = Plain.Value, "ratio bits");
         declare
            Var : Long_Float := 0.0;
            U   : constant N.Gradient (1 .. 4) := [0.02, 0.01, 2.0, 0.5];
         begin
            for A in 1 .. 4 loop
               Var := Var + (Got.Grad (A) * U (A))**2;
            end loop;
            Assert
              (abs (Got.Std_Dev - N.Sqrt (Var)) <= 1.0E-9 * Got.Std_Dev,
               "ratio variance");
         end;
         R (1, 3) := 0.5;
         R (3, 1) := 0.5;
         declare
            Corr : constant N.Measured_Result :=
              Fz.Melting_Ice_Sa_Ct_Ratio (Sa, Ct, P, Ti, R);
            Var  : constant Long_Float :=
              (Got.Grad (1) * 0.02)
              **2
              + (Got.Grad (2) * 0.01)**2
              + (Got.Grad (3) * 2.0)**2
              + (Got.Grad (4) * 0.5)**2
              + 2.0 * Got.Grad (1) * Got.Grad (3) * 0.02 * 2.0 * 0.5;
         begin
            Assert
              (abs (Corr.Std_Dev - N.Sqrt (Var)) <= 1.0E-9 * Corr.Std_Dev,
               "ratio correlated");
         end;
         R (1, 3) := 2.0;
         Assert
           (Fz.Melting_Ice_Sa_Ct_Ratio (Sa, Ct, P, Ti, R).Kind /= Good,
            "ratio bad r");
         Assert
           (Fz.Melting_Ice_Sa_Ct_Ratio ((0.0, 0.01), Ct, P, Ti).Kind /= Good,
            "ratio seam");
         Assert
           (Fz.Melting_Ice_Sa_Ct_Ratio (Low, Ct, P, Ti).Note
            = "near_limit: sa",
            "ratio near");
      end;
      --  Five inputs: two outputs.
      declare
         Plain : constant Fz.Pair_Result :=
           Fz.Melting_Ice_Into_Seawater (35.0, -1.0, 100.0, 0.1, -10.0);
         Got   : constant Fz.Pair_Measured :=
           Fz.Melting_Ice_Into_Seawater (Sa, Ct, P, W, Ti);
         R     : Fz.Correlation_5 := Fz.Independent_5;
      begin
         Assert (Plain.Kind = Good, "into plain");
         for K in 1 .. 2 loop
            Assert
              (Got (K).Kind = Good and then Got (K).Count = 5, "into five");
            Assert (Got (K).Number = Plain.Values (K), "into bits");
            Assert (Got (K).Std_Dev > 0.0, "into std_dev");
         end loop;
         R (4, 5) := -0.3;
         R (5, 4) := -0.3;
         declare
            Corr : constant Fz.Pair_Measured :=
              Fz.Melting_Ice_Into_Seawater (Sa, Ct, P, W, Ti, R);
            G    : N.Gradient renames Got (1).Grad;
            U    : constant N.Gradient (1 .. 5) :=
              [0.02, 0.01, 2.0, 0.01, 0.5];
            Var  : Long_Float := 2.0 * G (4) * G (5) * U (4) * U (5) * (-0.3);
         begin
            for A in 1 .. 5 loop
               Var := Var + (G (A) * U (A))**2;
            end loop;
            Assert
              (abs (Corr (1).Std_Dev - N.Sqrt (Var))
               <= 1.0E-9 * Corr (1).Std_Dev,
               "into correlated");
         end;
         Assert
           (Fz.Melting_Ice_Into_Seawater (Low, Ct, P, W, Ti) (1).Note
            = "near_limit: sa",
            "into near");
         Assert
           (Fz.Melting_Ice_Into_Seawater ((0.0, 0.01), Ct, P, W, Ti) (1).Kind
            /= Good,
            "into seam");
         Assert
           (Fz.Melting_Ice_Into_Seawater (Sa, Ct, P, (1.5, 0.01), Ti) (1).Kind
            /= Good,
            "into w range");
      end;
   end Melting_Slope_Overloads;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Reference_Rows;
      Sw_Reference_Rows;
      Sw_Correlation_Seam_Near;
      Correlation_And_Exact;
      Near_Limit_And_Errors;
      Gibbs_Overload;
      Gibbs_Ice_Rows;
      Salinity_Overloads;
      Ct_Props_Overloads;
      Freezing_Overloads;
      Conversion_Overloads;
      Pair_Overloads;
      Root_Overloads;
      Derivative_Overloads;
      Ice_Root_Rows;
      Ice_Root_Cases;
      Potential_Pt_From_T;
      Freezing_Group_Overloads;
      Melting_Slope_Overloads;
   end Run_Test;
end Uncertain_Tests;
