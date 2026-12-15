with AUnit.Assertions;
with Fixture_Reader;
with Replay_Evals;
with Replay_Support;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Chemical;
with Ricemath_Teos10.Numerics.Density;
with Ricemath_Teos10.Numerics.Energy;
with Ricemath_Teos10.Numerics.Ice;

package body Gibbs_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;

   package E64 is new Replay_Evals (Long_Float);
   package E32 is new Replay_Evals (Float);

   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package G is new N.Gibbs;
   package C is new N.Chemical;
   package D is new N.Density;
   package N32 is new Ricemath_Teos10.Numerics (Float);
   package G32 is new N32.Gibbs;
   package E is new N.Energy;
   package I is new N.Ice;
   package F is new N32.Energy;
   subtype Double is Long_Float;
   function IG (Nt, Np : Natural; T, P : Double) return N.Result
   renames I.Gibbs_Ice;
   function SG (Ns, Nt, Np : Natural; SA, T, P : Double) return Double
   renames G.Gibbs_Unchecked;
   procedure Check (Passed : Boolean);
   procedure Check (Passed : Boolean) is
   begin
      Assert (Passed, "thermodynamic property failed");
   end Check;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given thermodynamic fixture rows, when replayed,"
           & " then every row passes in f64 and f32");
   end Name;

   function Func_Name (Index : Positive) return String
   is (case Index is
         when 1      => "gibbs",
         when 2      => "chem_potential_water_t",
         when 3      => "chem_potential_relative_t",
         when 4      => "dilution_coefficient_t",
         when 5      => "rho_t",
         when 6      => "specvol_t",
         when 7      => "alpha_wrt_t",
         when 8      => "beta_const_t",
         when 9      => "kappa_t",
         when 10     => "kappa_const_t",
         when 11     => "sound_speed_t",
         when 12     => "entropy_t",
         when 13     => "enthalpy_t",
         when 14     => "internal_energy_t",
         when 15     => "cp_t",
         when 16     => "gibbs_ice",
         when 17     => "rho_ice",
         when 18     => "entropy_ice",
         when 19     => "enthalpy_ice",
         when 20     => "internal_energy_ice",
         when 21     => "cp_ice",
         when 22     => "specvol_ice",
         when 23     => "alpha_wrt_t_ice",
         when 24     => "kappa_t_ice",
         when 25     => "pt0_from_t_ice",
         when 26     => "kappa_ice",
         when 27     => "sound_speed_ice",
         when 28     => "adiabatic_lapse_rate_ice",
         when 29     => "pressure_coefficient_ice",
         when 30     => "helmholtz_energy_ice",
         when 31     => "chem_potential_water_ice",
         when 32     => "pt_from_t_ice",
         when others => "t_from_pt0_ice");

   procedure Replay_All (Single : Boolean);
   procedure Replay_All (Single : Boolean) is
      Failures : Natural;
      Rows     : Natural;
      Report   : String (1 .. 2_000);
   begin
      for Index in 1 .. 33 loop
         declare
            Name : constant String := Func_Name (Index);
         begin
            Replay_Support.Replay
              (Func     => Name,
               Single   => Single,
               Eps      =>
                 (if Single
                  then Long_Float (Float'Epsilon)
                  else Long_Float'Epsilon),
               Eval     =>
                 (if Single then E32.Eval'Access else E64.Eval'Access),
               Failures => Failures,
               Rows     => Rows,
               Report   => Report,
               Source   =>
                 (if Index <= 17
                  then "values"
                  elsif Index <= 25
                  then "ice_props"
                  else "ice_props2"));
            Assert (Rows > 0, Name & ": no rows");
            Assert
              (Failures = 0,
               Name & Failures'Image & " failed: " & Report (1 .. 600));
         end;
      end loop;
   end Replay_All;

   function Is_Invalid (R : N.Result; Name : String) return Boolean
   is (R.Kind = Invalid_Input and then R.Failure.Name = Name);

   procedure Check_Helpers;
   procedure Check_Helpers is
   begin
      Assert (G.Dpow (2.0, 3, 0) = 8.0, "dpow 3 0");
      Assert (G.Dpow (2.0, 3, 2) = 12.0, "dpow 3 2");
      Assert (G.Dpow (2.0, 1, 2) = 0.0, "dpow 1 2");
      Assert (G.Dbasis (1, 0.0, 0.0, 0) = 0.0, "dbasis 1");
      Assert (G.Dbasis (2, 4.0, 2.0, 2) = 0.0, "dbasis 2");
      Assert (G.Dbasis (3, 4.0, 2.0, 2) = 0.375, "dbasis 3");
      Assert (G.Dbasis (5, 4.0, 2.0, 1) = 20.0, "dbasis 5");
   end Check_Helpers;

   procedure Check_Orders_And_Errors;
   procedure Check_Orders_And_Errors is
      Nan : constant Long_Float := Fixture_Reader.To_Float ("nan");
      R   : N.Result;
   begin
      R := G.Gibbs (0, 0, 0, 0.0, 0.0, 0.0);
      Assert (R.Kind = Ok, "pure water ok");
      Assert (R.Value = 101.342_743_139_674, "pure water at 0");
      Assert
        (Is_Invalid (G.Gibbs (1, 1, 1, 35.0, 1.0, 1.0), "order"), "order 111");
      Assert
        (Is_Invalid (G.Gibbs (3, 0, 0, 35.0, 1.0, 1.0), "order"), "order 3");
      Assert
        (Is_Invalid (G.Gibbs (1, 0, 0, 0.0, 1.0, 1.0), "sa"),
         "sa zero with ns");
      Assert
        (Is_Invalid (G.Gibbs (0, 0, 0, -1.0, 1.0, 1.0), "sa"), "sa negative");
      Assert (Is_Invalid (G.Gibbs (0, 0, 0, 1.0, Nan, 1.0), "t"), "t nan");
      Assert
        (Is_Invalid (G.Gibbs (0, 0, 0, 1.0, 1.0, -1.0), "p"), "p negative");
      R := G.Gibbs (0, 2, 0, 35.0, 10.0, 1000.0);
      Assert (R.Kind = Ok and then R.Value < 0.0, "g_tt negative");
      Assert
        (R.Value = G.Gibbs_Unchecked (0, 2, 0, 35.0, 10.0, 1000.0),
         "checked equals unchecked");
   end Check_Orders_And_Errors;

   procedure Check_Chemical_Density;
   procedure Check_Chemical_Density is
      V  : constant N.Result := D.Specvol_T (35.0, 10.0, 1000.0);
      Rh : constant N.Result := D.Rho_T (35.0, 10.0, 1000.0);
      Gp : constant N.Result := G.Gibbs (0, 0, 1, 35.0, 10.0, 1000.0);
   begin
      Assert (V.Value = Gp.Value, "specvol is g_p");
      Assert (abs (Rh.Value * V.Value - 1.0) < 1.0E-15, "rho times v");
      Assert
        (Is_Invalid (C.Chem_Potential_Relative_T (0.0, 1.0, 1.0), "sa"),
         "relative needs sa");
      Assert
        (Is_Invalid (C.Dilution_Coefficient_T (0.0, 1.0, 1.0), "sa"),
         "dilution needs sa");
      Assert
        (C.Chem_Potential_Water_T (0.0, 1.0, 1.0).Kind = Ok, "water at sa 0");
      Assert
        (Is_Invalid (D.Beta_Const_T (0.0, 1.0, 1.0), "sa"), "beta needs sa");
      Assert (Is_Invalid (D.Rho_T (-1.0, 1.0, 1.0), "sa"), "rho sa");
      Assert (Is_Invalid (D.Sound_Speed_T (1.0, 1.0, -1.0), "p"), "sound p");
   end Check_Chemical_Density;

   procedure Check_F32;
   procedure Check_F32 is
      A : constant N32.Result := G32.Gibbs (0, 0, 1, 35.0, 10.0, 1000.0);
      B : constant N.Result := G.Gibbs (0, 0, 1, 35.0, 10.0, 1000.0);
   begin
      Assert
        (abs (Long_Float (A.Value) - B.Value) <= 1.0E-6 * B.Value,
         "f32 near f64");
   end Check_F32;

   procedure Energy;
   procedure Energy is
      type Samples is array (Positive range <>) of Double;
      Salts                 : constant Samples := [0.0, 35.0, 42.0];
      Ps                    : constant Samples := [0.0, 6000.0];
      Prev, Eta, H, U, Work : Double;
   begin
      for SA of Salts loop
         for P of Ps loop
            Prev := Double'First;
            for Step in 0 .. 7 loop
               declare
                  T : constant Double := -2.0 + Double (Step) * 6.0;
               begin
                  Check (E.Cp_T (SA, T, P).Value > 0.0);
                  Eta := E.Entropy_T (SA, T, P).Value;
                  Check (Eta > Prev);
                  Prev := Eta;
                  H := E.Enthalpy_T (SA, T, P).Value;
                  U := E.Internal_Energy_T (SA, T, P).Value;
                  Work := (N.P0 + N.Dbar_To_Pa * P) * SG (0, 0, 1, SA, T, P);
                  Check (abs (H - U - Work) <= 1.0E-12 * abs Work);
               end;
            end loop;
         end loop;
      end loop;
      Check (abs E.Entropy_T (N.SSO, 0.0, 0.0).Value < 1.0E-5);
      Check (abs E.Enthalpy_T (N.SSO, 0.0, 0.0).Value < 1.0E-3);
   end Energy;
   procedure Ice;
   procedure Ice is
      type Samples is array (Positive range <>) of Double;
      Temps                 : constant Samples :=
        [-40.0, -30.0, -20.0, -10.0, -2.0, 0.0];
      Ps                    : constant Samples :=
        [0.0, 1000.0, 5000.0, 10000.0];
      K, C, C2, Pt, V, H, U : Double;
   begin
      for T of Temps loop
         for P of Ps loop
            Check (IG (2, 0, T, P).Value < 0.0);
            Check (IG (0, 2, T, P).Value < 0.0);
            K := I.Kappa_Ice (T, P).Value;
            Check (K > 0.0 and then K < I.Kappa_T_Ice (T, P).Value);
            C := I.Sound_Speed_Ice (T, P).Value;
            C2 := 1.0 / (I.Rho_Ice (T, P).Value * K);
            Check (abs (C * C - C2) <= 16.0 * Double'Epsilon * C2);
            V := I.Specvol_Ice (T, P).Value;
            Check (abs (V * I.Rho_Ice (T, P).Value - 1.0) < 3.0E-16);
            H := I.Enthalpy_Ice (T, P).Value;
            U := I.Internal_Energy_Ice (T, P).Value;
            Check (abs (H - U - (N.P0 + N.Dbar_To_Pa * P) * V) < 1.0E-9);
            Check (I.Cp_Ice (T, P).Value > 0.0);
            Check (I.Pt_From_T_Ice (T, P, P).Value = T);
            Pt := I.Pt0_From_T_Ice (T, P).Value;
            Check (abs (I.T_From_Pt0_Ice (Pt, P).Value - T) < 2.0E-12);
         end loop;
      end loop;
      Check (I.Rho_Ice (0.0, 0.0).Value in 916.0 .. 918.0);
   end Ice;
   procedure Derivatives;
   procedure Derivatives is
      type Orders is array (1 .. 5) of Natural;
      type Cases is array (Positive range <>) of Orders;
      Items                        : constant Cases :=
        [[1, 0, 0, 0, 0],
         [0, 1, 0, 0, 1],
         [2, 0, 1, 0, 0],
         [1, 1, 1, 0, 1],
         [1, 1, 0, 1, 0],
         [0, 2, 0, 1, 1]];
      H, Dt, Dp, Unit, Diff, Exact : Double;
   begin
      for Item of Items loop
         H := (if Item (5) = 0 then 0.01 else 1.0);
         Dt := (if Item (5) = 0 then H else 0.0);
         Dp := (if Item (5) = 1 then H else 0.0);
         Unit := (if Item (5) = 0 then 1.0 else 1.0E4);
         Diff :=
           (IG (Item (3), Item (4), -5.0 + Dt, 2000.0 + Dp).Value
            - IG (Item (3), Item (4), -5.0 - Dt, 2000.0 - Dp).Value)
           / (2.0 * H * Unit);
         Exact := IG (Item (1), Item (2), -5.0, 2000.0).Value;
         Check (abs (Diff - Exact) <= 1.0E-5 * abs Exact);
      end loop;
   end Derivatives;
   procedure Compare_Precisions;
   procedure Compare_Precisions is
      A, B : Replay_Support.Outcome;
      Args : Replay_Support.Arg_Array := [35.0, 10.0, 1000.0, others => 0.0];
   begin
      for Index in 1 .. 22 loop
         if Index = 5 then
            Args := [-10.0, 5000.0, 2000.0, others => 0.0];
         end if;
         A := E32.Eval (Func_Name (Index + 11), "0,0", Args);
         B := E64.Eval (Func_Name (Index + 11), "0,0", Args);
         Check
           (A.Kind = Ok
            and then B.Kind = Ok
            and then abs (A.Value - B.Value) <= 1.0E-4 * abs B.Value + 1.0E-4);
      end loop;
   end Compare_Precisions;
   procedure Precision;
   procedure Precision is
      Nan   : constant Double := Fixture_Reader.To_Float ("nan");
      type Samples is array (Positive range <>) of Float;
      Salts : constant Samples := [0.0, 0.01, Float (N.SSO), 42.0];
      Temps : constant Samples := [-2.0, 0.0, 3.5, 40.0];
      Ps    : constant Samples := [0.0, 2000.0, 8000.0, 10000.0];
   begin
      for SA of Salts loop
         for T of Temps loop
            for P of Ps loop
               Check
                 (F.Enthalpy_T (SA, T, P).Value
                  = Float
                      (E.Enthalpy_T (Double (SA), Double (T), Double (P))
                         .Value));
               Check
                 (F.Internal_Energy_T (SA, T, P).Value
                  = Float
                      (E.Internal_Energy_T
                         (Double (SA), Double (T), Double (P))
                         .Value));
            end loop;
         end loop;
      end loop;
      Check (Is_Invalid (E.Cp_T (-1.0, Nan, -1.0), "sa"));
      Check (Is_Invalid (E.Entropy_T (35.0, Nan, -1.0), "t"));
      Check (Is_Invalid (E.Enthalpy_T (35.0, 10.0, -1.0), "p"));
      Check (Is_Invalid (IG (Natural'Last, 1, Nan, -1.0), "order"));
      Check (Is_Invalid (I.Rho_Ice (Nan, -1.0), "t"));
      Check (Is_Invalid (I.Pt_From_T_Ice (0.0, 0.0, -1.0), "p_ref"));
      Check (Is_Invalid (I.T_From_Pt0_Ice (Nan, -1.0), "t"));
   end Precision;
   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Energy;
      Ice;
      Derivatives;
      Compare_Precisions;
      Precision;
      Check_Helpers;
      Check_Orders_And_Errors;
      Check_Chemical_Density;
      Check_F32;
      Replay_All (Single => False);
      Replay_All (Single => True);
   end Run_Test;
end Gibbs_Tests;
