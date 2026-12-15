with AUnit.Assertions;
with Fixture_Reader;
with Replay_Evals;
with Replay_Support;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Energy;
with Ricemath_Teos10.Numerics.Ice;

package body Energy_Ice_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;

   package E64 is new Replay_Evals (Long_Float);
   package E32 is new Replay_Evals (Float);

   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package G is new N.Gibbs;
   package E is new N.Energy;
   package I is new N.Ice;
   package N32 is new Ricemath_Teos10.Numerics (Float);
   package E32_N is new N32.Energy;
   package I32 is new N32.Ice;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given energy and ice fixture rows, when replayed,"
           & " then every row passes in f64 and f32");
   end Name;

   function Func_Name (Index : Positive) return String
   is (case Index is
         when 1      => "entropy_t",
         when 2      => "enthalpy_t",
         when 3      => "internal_energy_t",
         when 4      => "cp_t",
         when 5      => "gibbs_ice",
         when 6      => "rho_ice",
         when 7      => "entropy_ice",
         when 8      => "enthalpy_ice",
         when 9      => "internal_energy_ice",
         when 10     => "cp_ice",
         when 11     => "specvol_ice",
         when 12     => "alpha_wrt_t_ice",
         when 13     => "kappa_t_ice",
         when 14     => "pt0_from_t_ice",
         when 15     => "kappa_ice",
         when 16     => "sound_speed_ice",
         when 17     => "adiabatic_lapse_rate_ice",
         when 18     => "pressure_coefficient_ice",
         when 19     => "helmholtz_energy_ice",
         when 20     => "chem_potential_water_ice",
         when 21     => "pt_from_t_ice",
         when others => "t_from_pt0_ice");

   procedure Replay_All (Single : Boolean);
   procedure Replay_All (Single : Boolean) is
      Failures : Natural;
      Rows     : Natural;
      Report   : String (1 .. 2_000);
   begin
      for Index in 1 .. 22 loop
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
                 (if Index <= 6
                  then "values"
                  elsif Index <= 14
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

   procedure Energy_Properties;
   procedure Energy_Properties is
      type Samples is array (Positive range <>) of Long_Float;
      Salinities                : constant Samples := [0.0, 35.0, 42.0];
      Pressures                 : constant Samples := [0.0, 6000.0];
      Previous, Eta, H, U, Work : Long_Float;
   begin
      for SA of Salinities loop
         for P of Pressures loop
            Previous := Long_Float'First;
            for Step in 0 .. 7 loop
               declare
                  T : constant Long_Float := -2.0 + Long_Float (Step) * 6.0;
               begin
                  Assert (E.Cp_T (SA, T, P).Value > 0.0, "cp positive");
                  Eta := E.Entropy_T (SA, T, P).Value;
                  Assert (Eta > Previous, "entropy rises");
                  Previous := Eta;
                  H := E.Enthalpy_T (SA, T, P).Value;
                  U := E.Internal_Energy_T (SA, T, P).Value;
                  Work :=
                    (N.P0 + N.Dbar_To_Pa * P)
                    * G.Gibbs_Unchecked (0, 0, 1, SA, T, P);
                  Assert
                    (abs (H - U - Work) <= 1.0E-12 * abs Work,
                     "energy pressure work");
               end;
            end loop;
         end loop;
      end loop;
      Assert
        (abs E.Entropy_T (N.SSO, 0.0, 0.0).Value < 1.0E-5,
         "reference entropy");
      Assert
        (abs E.Enthalpy_T (N.SSO, 0.0, 0.0).Value < 1.0E-3,
         "reference enthalpy");
   end Energy_Properties;

   procedure Ice_Properties;
   procedure Ice_Properties is
      type Samples is array (Positive range <>) of Long_Float;
      Temps                 : constant Samples :=
        [-40.0, -30.0, -20.0, -10.0, -2.0, 0.0];
      Pressures             : constant Samples :=
        [0.0, 1000.0, 5000.0, 10000.0];
      K, C, C2, Pt, V, H, U : Long_Float;
   begin
      for T of Temps loop
         for P of Pressures loop
            Assert (I.Gibbs_Ice (2, 0, T, P).Value < 0.0, "ice gtt");
            Assert (I.Gibbs_Ice (0, 2, T, P).Value < 0.0, "ice gpp");
            K := I.Kappa_Ice (T, P).Value;
            Assert
              (K > 0.0 and then K < I.Kappa_T_Ice (T, P).Value,
               "ice compressibility");
            C := I.Sound_Speed_Ice (T, P).Value;
            C2 := 1.0 / (I.Rho_Ice (T, P).Value * K);
            Assert
              (abs (C * C - C2) <= 16.0 * Long_Float'Epsilon * C2,
               "ice sound speed");
            V := I.Specvol_Ice (T, P).Value;
            Assert
              (abs (V * I.Rho_Ice (T, P).Value - 1.0) < 3.0E-16,
               "ice reciprocal density");
            H := I.Enthalpy_Ice (T, P).Value;
            U := I.Internal_Energy_Ice (T, P).Value;
            Assert
              (abs (H - U - (N.P0 + N.Dbar_To_Pa * P) * V) < 1.0E-9,
               "ice pressure work");
            Assert (I.Cp_Ice (T, P).Value > 0.0, "ice cp positive");
            Assert (I.Pt_From_T_Ice (T, P, P).Value = T, "identity pressure");
            Pt := I.Pt0_From_T_Ice (T, P).Value;
            Assert
              (abs (I.T_From_Pt0_Ice (Pt, P).Value - T) < 2.0E-12,
               "ice round trip");
         end loop;
      end loop;
      Assert (I.Rho_Ice (0.0, 0.0).Value in 916.0 .. 918.0, "ice density");
   end Ice_Properties;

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
      H, Dt, Dp, Unit, Diff, Exact : Long_Float;
   begin
      for Item of Items loop
         H := (if Item (5) = 0 then 0.01 else 1.0);
         Dt := (if Item (5) = 0 then H else 0.0);
         Dp := (if Item (5) = 1 then H else 0.0);
         Unit := (if Item (5) = 0 then 1.0 else 1.0E4);
         Diff :=
           (I.Gibbs_Ice (Item (3), Item (4), -5.0 + Dt, 2000.0 + Dp).Value
            - I.Gibbs_Ice (Item (3), Item (4), -5.0 - Dt, 2000.0 - Dp).Value)
           / (2.0 * H * Unit);
         Exact := I.Gibbs_Ice (Item (1), Item (2), -5.0, 2000.0).Value;
         Assert (abs (Diff - Exact) <= 1.0E-5 * abs Exact, "ice derivative");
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
         A := E32.Eval (Func_Name (Index), "0,0", Args);
         B := E64.Eval (Func_Name (Index), "0,0", Args);
         Assert
           (A.Kind = Ok
            and then B.Kind = Ok
            and then abs (A.Value - B.Value) <= 1.0E-4 * abs B.Value + 1.0E-4,
            Func_Name (Index) & " f32 near f64");
      end loop;
   end Compare_Precisions;
   procedure Precision_And_Checks;
   procedure Precision_And_Checks is
      Nan        : constant Long_Float := Fixture_Reader.To_Float ("nan");
      type Samples is array (Positive range <>) of Float;
      Salinities : constant Samples := [0.0, 0.01, Float (N.SSO), 42.0];
      Temps      : constant Samples := [-2.0, 0.0, 3.5, 40.0];
      Pressures  : constant Samples := [0.0, 2000.0, 8000.0, 10000.0];
   begin
      for SA of Salinities loop
         for T of Temps loop
            for P of Pressures loop
               Assert
                 (E32_N.Enthalpy_T (SA, T, P).Value
                  = Float
                      (E.Enthalpy_T
                         (Long_Float (SA), Long_Float (T), Long_Float (P))
                         .Value),
                  "h rounds once");
               Assert
                 (E32_N.Internal_Energy_T (SA, T, P).Value
                  = Float
                      (E.Internal_Energy_T
                         (Long_Float (SA), Long_Float (T), Long_Float (P))
                         .Value),
                  "u rounds once");
            end loop;
         end loop;
      end loop;
      Assert
        (abs (Long_Float (I32.Rho_Ice (-10.0, 5000.0).Value)
              - I.Rho_Ice (-10.0, 5000.0).Value)
         < 0.1,
         "ice f32");
      Assert (Is_Invalid (E.Cp_T (-1.0, Nan, -1.0), "sa"), "sa first");
      Assert (Is_Invalid (E.Entropy_T (35.0, Nan, -1.0), "t"), "t first");
      Assert (Is_Invalid (E.Enthalpy_T (35.0, 10.0, -1.0), "p"), "p check");
      Assert
        (Is_Invalid (I.Gibbs_Ice (Natural'Last, 1, Nan, -1.0), "order"),
         "order first, no overflow");
      Assert (Is_Invalid (I.Rho_Ice (Nan, -1.0), "t"), "ice t first");
      Assert
        (Is_Invalid (I.Pt_From_T_Ice (0.0, 0.0, -1.0), "p_ref"),
         "reference pressure check");
      Assert (Is_Invalid (I.T_From_Pt0_Ice (Nan, -1.0), "t"), "pt0 named t");
   end Precision_And_Checks;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Compare_Precisions;
      Energy_Properties;
      Ice_Properties;
      Derivatives;
      Precision_And_Checks;
      Replay_All (Single => False);
      Replay_All (Single => True);
   end Run_Test;
end Energy_Ice_Tests;
