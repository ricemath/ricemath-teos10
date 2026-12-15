with Ada.Characters.Handling;
with AUnit.Assertions;
with Fixture_Reader;
with Replay_Evals;
with Replay_Support;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Ct_Props;
with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Gibbs;

package body Ct_Props_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;
   package E64 is new Replay_Evals (Long_Float);
   package E32 is new Replay_Evals (Float);
   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package C is new N.Ct_Props;
   package Con is new N.Conservative;
   package G is new N.Gibbs;
   package N32 is new Ricemath_Teos10.Numerics (Float);
   package C32 is new N32.Ct_Props;
   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given CT properties, when replayed, "
           & "then fixtures and identities pass");
   end Name;

   procedure Replay_All (Single : Boolean);
   procedure Replay_All (Single : Boolean) is
      Failures, Rows : Natural;
      Report         : String (1 .. 2_000);
   begin
      for F in E64.Ct_Function loop
         declare
            Func  : constant String :=
              Ada.Characters.Handling.To_Lower (F'Image);
            Count : constant Natural :=
              (case F is
                 when E64.Beta   => 55,
                 when E64.Sigma0 => 20,
                 when others     => 70);
         begin
            Replay_Support.Replay
              (Func,
               Single,
               (if Single
                then Long_Float (Float'Epsilon)
                else Long_Float'Epsilon),
               (if Single then E32.Eval'Access else E64.Eval'Access),
               Failures,
               Rows,
               Report);
            Assert
              (Rows = Count and Failures = 0,
               Func & " rows" & Rows'Image & Report);
         end;
      end loop;
   end Replay_All;

   procedure Replay_Extra (Single : Boolean);
   procedure Replay_Extra (Single : Boolean) is
      Failures, Rows : Natural;
      Report         : String (1 .. 2_000);
   begin
      for F in E64.Ct_Extra_Function loop
         declare
            Func : constant String :=
              Ada.Characters.Handling.To_Lower (F'Image);
         begin
            Replay_Support.Replay
              (Func,
               Single,
               (if Single
                then Long_Float (Float'Epsilon)
                else Long_Float'Epsilon),
               (if Single then E32.Eval'Access else E64.Eval'Access),
               Failures,
               Rows,
               Report,
               Source => "ct_props2");
            Assert (Rows >= 20 and Failures = 0, Func & Report);
         end;
      end loop;
   end Replay_Extra;

   procedure Identities;
   procedure Identities is
      type Grid is array (Positive range <>) of Long_Float;
      Step               : constant Long_Float := 1.0E-3;
      T, R, DA, DB, A, B : Long_Float;
   begin
      for SA of Grid'[0.0, 10.0, 35.0, 35.165_04, 42.0] loop
         for CT of Grid'[3.0, 4.0, 15.0, 30.0] loop
            for P of Grid'[0.0, 1_000.0, 4_000.0, 10_000.0] loop
               T := Con.T_From_Ct (SA, CT, P).Value;
               R := C.Rho (SA, CT, P).Value;
               Assert (R = 1.0 / C.Specvol (SA, CT, P).Value, "reciprocal");
               Assert
                 (abs (R - 1.0 / G.Gibbs (0, 0, 1, SA, T, P).Value)
                  <= 8.0 * Long_Float'Epsilon * abs R,
                  "Gibbs density");
               Assert (C.Sound_Speed (SA, CT, P).Value > 0.0, "sound speed");
            end loop;
            Assert
              (C.Sigma0 (SA, CT).Value = C.Rho (SA, CT, 0.0).Value - 1_000.0,
               "sigma0");
         end loop;
      end loop;
      for CT of Grid'[3.0, 15.0] loop
         for P of Grid'[0.0, 4_000.0] loop
            R := C.Rho (35.0, CT, P).Value;
            DA :=
              (C.Rho (35.0, CT + Step, P).Value
               - C.Rho (35.0, CT - Step, P).Value)
              / (2.0 * Step);
            DB :=
              (C.Rho (35.0 + Step, CT, P).Value
               - C.Rho (35.0 - Step, CT, P).Value)
              / (2.0 * Step);
            A := C.Alpha (35.0, CT, P).Value;
            B := C.Beta (35.0, CT, P).Value;
            Assert (abs (A + DA / R) <= 1.0E-6 * abs A, "alpha derivative");
            Assert (abs (B - DB / R) <= 1.0E-6 * abs B, "beta derivative");
         end loop;
      end loop;
   end Identities;

   procedure Checks_And_Precision;
   procedure Checks_And_Precision is
      use Replay_Support;
      type Grid is array (Positive range <>) of Long_Float;
      Nan      : constant Long_Float := Fixture_Reader.To_Float ("nan");
      Got, Ref : Outcome;
      function Invalid (R : N.Result; Name : String) return Boolean
      is (R.Kind = Invalid_Input and then R.Failure.Name = Name);
   begin
      Assert (Invalid (C.Beta (0.0, Nan, -1.0), "sa"), "beta checks first");
      Assert (Invalid (C.Rho (35.0, Nan, -1.0), "ct"), "ct checks first");
      Assert (Invalid (C.Sound_Speed (35.0, 1.0, -1.0), "p"), "p check");
      Assert (Invalid (C.Sigma0 (-1.0, Nan), "sa"), "sa checks first");
      Assert
        (C32.Sigma0 (0.0, 4.0).Value = C32.Rho (0.0, 4.0, 0.0).Value - 1_000.0,
         "f32 sigma0");
      Assert
        (C32.Sigma0 (35.0, 15.0).Value
         = C32.Rho (35.0, 15.0, 0.0).Value - 1_000.0,
         "f32 sigma0");
      for SA of Grid'[20.0, 35.0] loop
         for CT of Grid'[3.0, 15.0] loop
            for P of Grid'[0.0, 4_000.0] loop
               for F in E64.Ct_Function loop
                  declare
                     Func : constant String :=
                       Ada.Characters.Handling.To_Lower (F'Image);
                  begin
                     Got := E32.Eval (Func, "-", [SA, CT, P, others => 0.0]);
                     Ref := E64.Eval (Func, "-", [SA, CT, P, others => 0.0]);
                     Assert (Got.Kind = Ok and Ref.Kind = Ok, Func);
                     Assert
                       (abs (Got.Value - Ref.Value) <= 1.0E-4 * abs Ref.Value,
                        Func & " f32");
                  end;
               end loop;
            end loop;
         end loop;
      end loop;
   end Checks_And_Precision;

   generic
      type Real is digits <>;
   procedure Sigma_Identity;
   procedure Sigma_Identity is
      package Num is new Ricemath_Teos10.Numerics (Real);
      package Props is new Num.Ct_Props;
      type Sigma_Call is access function (SA, CT : Real) return Num.Result;
      All_Sigma : constant array (1 .. 4) of Sigma_Call :=
        [Props.Sigma1'Access,
         Props.Sigma2'Access,
         Props.Sigma3'Access,
         Props.Sigma4'Access];
      type Grid is array (Positive range <>) of Long_Float;
      SA, CT    : Real;
   begin
      for Pair in 1 .. 4 loop
         SA := Real (Grid'[0.0, 35.0, 35.165_04, 42.0] (Pair));
         CT := Real (Grid'[4.0, 3.0, 15.0, 30.0] (Pair));
         for I in All_Sigma'Range loop
            Assert
              (All_Sigma (I) (SA, CT).Value
               = Props.Rho (SA, CT, Real (Long_Float (I) * 1_000.0)).Value
                 - Real (Long_Float'(1_000.0)),
               "sigma density identity");
         end loop;
      end loop;
   end Sigma_Identity;
   procedure Sigma64 is new Sigma_Identity (Long_Float);
   procedure Sigma32 is new Sigma_Identity (Float);

   procedure Extra_Properties;
   procedure Extra_Properties is
      type Grid is array (Positive range <>) of Long_Float;
      H, PV, U : Long_Float;
      Nan      : constant Long_Float := Fixture_Reader.To_Float ("nan");
      function Invalid (R : N.Result; Name : String) return Boolean
      is (R.Kind = Invalid_Input and then R.Failure.Name = Name);
   begin
      for SA of Grid'[0.0, 1.0E-6, 35.165_04, 120.0] loop
         for CT of Grid'[-1.5, 10.0, 30.0] loop
            for P of Grid'[0.0, 1_000.0, 10_000.0] loop
               Assert (C.Kappa (SA, CT, P).Value > 0.0, "positive kappa");
               H := C.Enthalpy (SA, CT, P).Value;
               PV := (N.P0 + N.Dbar_To_Pa * P) * C.Specvol (SA, CT, P).Value;
               U := C.Internal_Energy (SA, CT, P).Value;
               Assert
                 (abs (U - (H - PV))
                  <= 64.0 * Long_Float'Epsilon * (abs H + abs PV + 1.0E5),
                  "internal energy identity");
            end loop;
         end loop;
      end loop;
      Assert (Invalid (C.Enthalpy (-1.0, Nan, -1.0), "sa"), "enthalpy sa");
      Assert
        (Invalid (C.Internal_Energy (35.0, Nan, -1.0), "ct"), "energy ct");
      Assert
        (Invalid (C.Kappa (35.0, 1.0, Fixture_Reader.To_Float ("inf")), "p"),
         "kappa p");
      Assert (Invalid (C.Sigma4 (-1.0, Nan), "sa"), "sigma sa");
      Assert (Invalid (C.Alpha_On_Beta (0.0, 10.0, 0.0), "sa"), "ratio sa");
      Assert (Invalid (C.Alpha_On_Beta (0.0, Nan, -1.0), "ct"), "ratio ct");
      Assert (Invalid (C.Alpha_On_Beta (0.0, 10.0, -1.0), "p"), "ratio p");
   end Extra_Properties;

   procedure Extra_Precision;
   procedure Extra_Precision is
      type Grid is array (Positive range <>) of Long_Float;
      Got, Ref : Replay_Support.Outcome;
   begin
      for SA of Grid'[20.0, 35.0] loop
         for CT of Grid'[10.0, 15.0] loop
            for P of Grid'[0.0, 4_000.0] loop
               for F in E64.Ct_Extra_Function loop
                  declare
                     Func : constant String :=
                       Ada.Characters.Handling.To_Lower (F'Image);
                  begin
                     Got := E32.Eval (Func, "-", [SA, CT, P, others => 0.0]);
                     Ref := E64.Eval (Func, "-", [SA, CT, P, others => 0.0]);
                     Assert (Got.Kind = Ok and Ref.Kind = Ok, Func);
                     Assert
                       (abs (Got.Value - Ref.Value) <= 1.0E-4 * abs Ref.Value,
                        Func & " f32");
                  end;
               end loop;
            end loop;
         end loop;
      end loop;
   end Extra_Precision;

   procedure Difference_Properties;
   procedure Difference_Properties is
      type Grid is array (Positive range <>) of Long_Float;
      Failures, Rows : Natural;
      Report         : String (1 .. 2_000);
   begin
      for Single in Boolean loop
         for F in E64.Ct_Difference_Function loop
            Replay_Support.Replay
              (Ada.Characters.Handling.To_Lower (F'Image),
               Single,
               (if Single
                then Long_Float (Float'Epsilon)
                else Long_Float'Epsilon),
               (if Single then E32.Eval'Access else E64.Eval'Access),
               Failures,
               Rows,
               Report,
               Source => "ct_props3");
            Assert (Rows >= 13 and Failures = 0, F'Image & Report);
         end loop;
      end loop;
      for P of Grid'[0.0, 1_000.0, 4_000.0] loop
         Assert
           (C.Specvol_Anom_Standard (N.SSO, 0.0, P).Value = 0.0,
            "standard volume anomaly");
         Assert
           (C32.Specvol_Anom_Standard (N32.SSO, 0.0, Float (P)).Value = 0.0,
            "f32 standard volume anomaly");
      end loop;
      for SA of Grid'[0.0, 10.0, 35.165_04, 40.0] loop
         for CT of Grid'[-1.0, 5.0, 20.0] loop
            Assert
              (abs C.Dynamic_Enthalpy (SA, CT, 0.0).Value < 1.0E-8,
               "surface dynamic enthalpy");
            Assert
              (abs C32.Dynamic_Enthalpy (Float (SA), Float (CT), 0.0).Value
               < 0.1,
               "f32 surface dynamic enthalpy");
         end loop;
      end loop;
   end Difference_Properties;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Replay_All (False);
      Replay_All (True);
      Replay_Extra (False);
      Replay_Extra (True);
      Identities;
      Checks_And_Precision;
      Sigma64;
      Sigma32;
      Extra_Properties;
      Extra_Precision;
      Difference_Properties;
   end Run_Test;
end Ct_Props_Tests;
