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
   use type E64.Ct_Function;
   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package C is new N.Ct_Props;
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
            Func   : constant String :=
              Ada.Characters.Handling.To_Lower (F'Image);
            Source : constant String :=
              (if F <= E64.Sigma0
               then "values"
               elsif F <= E64.Alpha_On_Beta
               then "ct_props2"
               else "ct_props3");
            Count  : constant Natural :=
              (case F is
                 when E64.Beta                                            =>
                   55,
                 when E64.Sigma0                                          =>
                   20,
                 when E64.Rho | E64.Specvol | E64.Alpha | E64.Sound_Speed =>
                   70,
                 when E64.Sigma1 .. E64.Alpha_On_Beta                     =>
                   20,
                 when others                                              =>
                   13);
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
               Source => Source);
            Assert
              (Rows >= Count and Failures = 0, Func & Rows'Image & Report);
         end;
      end loop;
   end Replay_All;

   type Grid is array (Positive range <>) of Long_Float;
   generic
      type Real is digits <>;
   procedure Properties;
   procedure Properties is
      package Num is new Ricemath_Teos10.Numerics (Real);
      package P is new Num.Ct_Props;
      package Con is new Num.Conservative;
      package G is new Num.Gibbs;
      type Sigma_Call is access function (SA, CT : Real) return Num.Result;
      Sigmas                    : constant array (0 .. 4) of Sigma_Call :=
        [P.Sigma0'Access,
         P.Sigma1'Access,
         P.Sigma2'Access,
         P.Sigma3'Access,
         P.Sigma4'Access];
      SA, CT, Z, R, H, PV, U, T : Real;
   begin
      for S of Grid'[0.0, 1.0E-6, 10.0, 35.0, 35.165_04, 40.0, 42.0, 120.0]
      loop
         SA := Real (S);
         for C of Grid'[-1.5, -1.0, 3.0, 4.0, 5.0, 10.0, 15.0, 20.0, 30.0] loop
            CT := Real (C);
            for I in Sigmas'Range loop
               Assert
                 (Sigmas (I) (SA, CT).Value
                  = P.Rho (SA, CT, Real (Long_Float (I) * 1_000.0)).Value
                    - Real (Long_Float'(1_000.0)),
                  "sigma identity");
            end loop;
            Assert
              (abs P.Dynamic_Enthalpy (SA, CT, 0.0).Value
               < (if Real'Digits > 6 then 1.0E-8 else 0.1),
               "surface enthalpy");
            for Depth of Grid'[0.0, 1_000.0, 4_000.0, 10_000.0] loop
               Z := Real (Depth);
               R := P.Rho (SA, CT, Z).Value;
               T := Con.T_From_Ct (SA, CT, Z).Value;
               Assert (R = 1.0 / P.Specvol (SA, CT, Z).Value, "reciprocal");
               Assert
                 (abs (R - 1.0 / G.Gibbs (0, 0, 1, SA, T, Z).Value)
                  <= 8.0 * Real'Epsilon * abs R,
                  "Gibbs density");
               H := P.Enthalpy (SA, CT, Z).Value;
               PV :=
                 (Num.P0 + Num.Dbar_To_Pa * Z) * P.Specvol (SA, CT, Z).Value;
               U := P.Internal_Energy (SA, CT, Z).Value;
               Assert (P.Kappa (SA, CT, Z).Value > 0.0, "kappa positive");
               Assert
                 (P.Sound_Speed (SA, CT, Z).Value > 0.0, "sound positive");
               Assert
                 (abs (U - (H - PV))
                  <= 64.0 * Real'Epsilon * (abs H + abs PV + 1.0E5),
                  "energy");
               Assert
                 (P.Specvol_Anom_Standard (Num.SSO, 0.0, Z).Value = 0.0,
                  "standard anomaly");
            end loop;
         end loop;
      end loop;
   end Properties;
   procedure Properties64 is new Properties (Long_Float);
   procedure Properties32 is new Properties (Float);
   procedure Derivatives;
   procedure Derivatives is
      Step      : constant Long_Float := 1.0E-3;
      R, DA, DB : Long_Float;
   begin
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
            Assert
              (abs (C.Alpha (35.0, CT, P).Value + DA / R)
               <= 1.0E-6 * abs C.Alpha (35.0, CT, P).Value,
               "alpha derivative");
            Assert
              (abs (C.Beta (35.0, CT, P).Value - DB / R)
               <= 1.0E-6 * abs C.Beta (35.0, CT, P).Value,
               "beta derivative");
         end loop;
      end loop;
   end Derivatives;
   procedure Checks_And_Precision;
   procedure Checks_And_Precision is
      use Replay_Support;
      Nan      : constant Long_Float := Fixture_Reader.To_Float ("nan");
      Got, Ref : Outcome;
      function Invalid (R : N.Result; Name : String) return Boolean
      is (R.Kind = Invalid_Input and then R.Failure.Name = Name);
   begin
      Assert (Invalid (C.Beta (0.0, Nan, -1.0), "sa"), "beta first");
      Assert (Invalid (C.Rho (35.0, Nan, -1.0), "ct"), "ct first");
      Assert (Invalid (C.Sound_Speed (35.0, 1.0, -1.0), "p"), "p check");
      Assert (Invalid (C.Sigma0 (-1.0, Nan), "sa"), "sa first");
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
      for SA of Grid'[20.0, 35.0] loop
         for CT of Grid'[3.0, 10.0, 15.0] loop
            for P of Grid'[0.0, 4_000.0] loop
               for F in E64.Rho .. E64.Alpha_On_Beta loop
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
   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Replay_All (False);
      Replay_All (True);
      Properties64;
      Properties32;
      Derivatives;
      Checks_And_Precision;
   end Run_Test;
end Ct_Props_Tests;
