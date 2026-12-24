with Ada.Characters.Handling;
with Ricemath_Teos10.Numerics.Ct_Props;
with Ricemath_Teos10.Numerics.Gibbs;
with AUnit.Assertions;
with Fixture_Reader;
with Replay_Evals;
with Replay_Support;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Potential;
with Ricemath_Teos10.Numerics.Salinity;

package body Conservative_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;
   package E64 is new Replay_Evals (Long_Float);
   package E32 is new Replay_Evals (Float);
   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package P is new N.Potential;
   package S is new N.Salinity;
   package C is new N.Conservative;
   package Props is new N.Ct_Props;
   package N32 is new Ricemath_Teos10.Numerics (Float);
   package S32 is new N32.Salinity;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given potential, salinity and conservative functions, "
           & "when replayed, then rows pass");
   end Name;

   type Names is array (Positive range <>) of access constant String;
   Pt_From_T            : aliased constant String := "pt_from_t";
   Pt0_From_T           : aliased constant String := "pt0_from_t";
   Sr_From_Sp           : aliased constant String := "sr_from_sp";
   Sp_From_Sr           : aliased constant String := "sp_from_sr";
   Sa_From_Sp           : aliased constant String := "sa_from_sp";
   Sp_From_Sa           : aliased constant String := "sp_from_sa";
   Ct_From_Pt           : aliased constant String := "ct_from_pt";
   Pot_Enthalpy_From_Pt : aliased constant String := "pot_enthalpy_from_pt";
   Pt_From_Ct           : aliased constant String := "pt_from_ct";
   Ct_From_T            : aliased constant String := "ct_from_t";
   T_From_Ct            : aliased constant String := "t_from_ct";
   All_Names            : constant Names :=
     [Pt_From_T'Access,
      Pt0_From_T'Access,
      Sr_From_Sp'Access,
      Sp_From_Sr'Access,
      Sa_From_Sp'Access,
      Sp_From_Sa'Access,
      Ct_From_Pt'Access,
      Pot_Enthalpy_From_Pt'Access,
      Pt_From_Ct'Access,
      Ct_From_T'Access,
      T_From_Ct'Access];

   procedure Replay_All (Single : Boolean);
   procedure Replay_All (Single : Boolean) is
      Failures : Natural;
      Rows     : Natural;
      Report   : String (1 .. 2_000);
   begin
      for Item of All_Names loop
         Replay_Support.Replay
           (Item.all,
            Single,
            (if Single
             then Long_Float (Float'Model_Epsilon)
             else Long_Float'Model_Epsilon),
            (if Single then E32.Eval'Access else E64.Eval'Access),
            Failures,
            Rows,
            Report);
         Assert
           (Rows > 0 and Failures = 0,
            Item.all & Rows'Image & Report (1 .. 600));
      end loop;
   end Replay_All;

   function Is_Invalid (R : N.Result; Name : String) return Boolean
   is (R.Kind = Invalid_Input and then R.Failure.Name = Name);

   procedure Check (Passed : Boolean; Why : String := "CT property");
   procedure Check (Passed : Boolean; Why : String := "CT property") is
   begin
      Assert (Passed, Why);
   end Check;

   procedure Check_Potential;
   procedure Check_Potential is
      Nan  : constant Long_Float := Fixture_Reader.To_Float ("nan");
      Same : constant array (1 .. 4) of Long_Float := [-1.5, 0.0, 12.5, 35.0];
      Pt   : N.Result;
      Back : N.Result;
   begin
      for T of Same loop
         Pt := P.Pt_From_T (35.0, T, 2_000.0, 2_000.0);
         Check
           (Pt.Kind = Ok
            and then abs (Pt.Value - T)
                     <= 4.0
                        * Long_Float'Model_Epsilon
                        * Long_Float'Max (abs T, 1.0),
            "same pressure gives the same temperature");
      end loop;
      Pt := P.Pt0_From_T (35.0, 3.0, 5_000.0);
      Back := P.Pt_From_T (35.0, Pt.Value, 0.0, 5_000.0);
      Check (abs (Back.Value - 3.0) <= 1.0E-13, "round trip");
      Check (Is_Invalid (P.Pt_From_T (35.0, 1.0, 1.0, -1.0), "p_ref"), "pref");
      Check
        (Is_Invalid (P.Pt_From_T (-1.0, Nan, -1.0, -1.0), "sa"), "order sa");
      Check (Is_Invalid (P.Pt_From_T (1.0, Nan, -1.0, -1.0), "t"), "order t");
      Check (Is_Invalid (P.Pt_From_T (1.0, 1.0, -1.0, -1.0), "p"), "order p");
      Check
        (P.Pt0_From_T (35.0, 10.0, 1_000.0).Value
         = P.Pt_From_T (35.0, 10.0, 1_000.0, 0.0).Value,
         "pt0 is pt at p_ref 0");
   end Check_Potential;

   procedure Check_Salinity;
   procedure Check_Salinity is
      Nan : constant Long_Float := Fixture_Reader.To_Float ("nan");
      R   : N.Result;
      R32 : N32.Result;
   begin
      R := S.Sr_From_Sp (35.0);
      Check
        (abs (R.Value - 35.165_04)
         <= 2.0 * Long_Float'Model_Epsilon * 35.165_04,
         "reference salinity of standard seawater");
      R := S.Sp_From_Sr (S.Sr_From_Sp (20.0).Value);
      Check
        (abs (R.Value - 20.0) <= 4.0 * Long_Float'Model_Epsilon * 20.0,
         "trip");
      Check (S.Sa_From_Sp (0.0, -1.0).Kind = No_Value, "negative sa");
      Check (S.Sp_From_Sa (1.0, 2.0).Kind = No_Value, "negative sr");
      Check (Is_Invalid (S.Sr_From_Sp (-1.0), "sp"), "sp");
      Check (Is_Invalid (S.Sp_From_Sr (Nan), "sr"), "sr");
      Check (Is_Invalid (S.Sa_From_Sp (1.0, Nan), "delta_sa"), "delta_sa");
      Check (Is_Invalid (S.Sa_From_Sp (-1.0, Nan), "sp"), "order sp");
      Check (Is_Invalid (S.Sp_From_Sa (Nan, 0.0), "sa"), "sa");
      R32 := S32.Sr_From_Sp (35.0);
      Check
        (abs (Long_Float (R32.Value) - S.Sr_From_Sp (35.0).Value) <= 1.0E-4,
         "f32 agrees with f64");
   end Check_Salinity;

   procedure Check_Conservative;
   procedure Check_Conservative is
      Nan : constant Long_Float := Fixture_Reader.To_Float ("nan");
      R   : N.Result;
      D   : C.Pair_Result;
      W   : C.Triple_Result;
   begin
      for T in -1 .. 3 loop
         R := C.Ct_From_T (35.0, Long_Float (T) * 10.0, 0.0);
         Check (abs (R.Value - Long_Float (T) * 10.0) <= 1.0E-1, "ct near t");
         R := C.Pt_From_Ct (35.0, R.Value);
         Check
           (abs (R.Value - Long_Float (T) * 10.0) <= 1.0E-12, "pt round trip");
      end loop;
      R := C.Ct_From_T (35.0, 12.0, 3_000.0);
      R := C.T_From_Ct (35.0, R.Value, 3_000.0);
      Check (abs (R.Value - 12.0) <= 1.0E-11, "t round trip");
      Check (Is_Invalid (C.Ct_From_Pt (-1.0, Nan), "sa"), "checks first");
      Check (Is_Invalid (C.Ct_From_Pt (1.0, Nan), "pt"), "pt");
      Check (Is_Invalid (C.Pt_From_Ct (1.0, Nan), "ct"), "ct");
      Check (Is_Invalid (C.Pt_From_Entropy (1.0, Nan), "entropy"), "entropy");
      Check (Is_Invalid (C.T_From_Ct (1.0, 1.0, -1.0), "p"), "p");
      Check (Is_Invalid (C.Ct_From_Enthalpy (1.0, Nan, 1.0), "h"), "h");
      Check (Is_Invalid (C.Ct_From_T (35.0, Nan, 0.0), "t"), "t");
      R := C.Entropy_From_Pt (35.0, 10.0);
      Check (R.Kind = Ok and then R.Value > 0.0, "entropy");
      R := C.Pt_From_Entropy (35.0, R.Value);
      Check (abs (R.Value - 10.0) <= 1.0E-10, "pt from entropy");
      R := C.Ct_From_Entropy (35.0, C.Entropy_From_Ct (35.0, 9.0).Value);
      Check (abs (R.Value - 9.0) <= 1.0E-10, "ct from entropy");
      D := C.Ct_First_Derivatives (35.0, 10.0);
      Check (D.Kind = Ok and then D.Values (2) > 0.0, "derivatives");
      D := C.Pt_First_Derivatives (35.0, 10.0);
      Check (D.Kind = Ok and then D.Values (2) > 0.0, "pt derivatives");
      W := C.Ct_First_Derivatives_Wrt_T (0.0, 10.0, 100.0);
      Check (W.Kind = Ok, "zero salinity branch");
      Check
        (C.Ct_First_Derivatives_Wrt_T (-1.0, 1.0, 1.0).Kind = Invalid_Input,
         "derivative checks");
      R := C.Pot_Enthalpy_From_Pt (35.0, 10.0);
      Check
        (abs (R.Value / N.CP0 - C.Ct_From_Pt (35.0, 10.0).Value)
         <= 4.0 * Long_Float'Model_Epsilon * 10.0,
         "enthalpy identity");
      R := C.Ct_From_Enthalpy (35.0, 40_000.0, 1_000.0);
      Check (R.Kind = Ok, "ct from enthalpy");
   end Check_Conservative;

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
               Check
                 (Sigmas (I) (SA, CT).Value
                  = P.Rho (SA, CT, Real (Long_Float (I) * 1_000.0)).Value
                    - Real (Long_Float'(1_000.0)));
            end loop;
            Check
              (abs P.Dynamic_Enthalpy (SA, CT, 0.0).Value
               < (if Real'Digits > 6 then 1.0E-8 else 0.1));
            for Depth of Grid'[0.0, 1_000.0, 4_000.0, 10_000.0] loop
               Z := Real (Depth);
               R := P.Rho (SA, CT, Z).Value;
               T := Con.T_From_Ct (SA, CT, Z).Value;
               Check (R = 1.0 / P.Specvol (SA, CT, Z).Value);
               Check
                 (abs (R - 1.0 / G.Gibbs (0, 0, 1, SA, T, Z).Value)
                  <= 8.0 * Real'Model_Epsilon * abs R);
               H := P.Enthalpy (SA, CT, Z).Value;
               PV :=
                 (Num.P0 + Num.Dbar_To_Pa * Z) * P.Specvol (SA, CT, Z).Value;
               U := P.Internal_Energy (SA, CT, Z).Value;
               Check (P.Kappa (SA, CT, Z).Value > 0.0);
               Check (P.Sound_Speed (SA, CT, Z).Value > 0.0);
               Check
                 (abs (U - (H - PV))
                  <= 64.0 * Real'Model_Epsilon * (abs H + abs PV + 1.0E5));
               Check (P.Specvol_Anom_Standard (Num.SSO, 0.0, Z).Value = 0.0);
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
            R := Props.Rho (35.0, CT, P).Value;
            DA :=
              (Props.Rho (35.0, CT + Step, P).Value
               - Props.Rho (35.0, CT - Step, P).Value)
              / (2.0 * Step);
            DB :=
              (Props.Rho (35.0 + Step, CT, P).Value
               - Props.Rho (35.0 - Step, CT, P).Value)
              / (2.0 * Step);
            Check
              (abs (Props.Alpha (35.0, CT, P).Value + DA / R)
               <= 1.0E-6 * abs Props.Alpha (35.0, CT, P).Value);
            Check
              (abs (Props.Beta (35.0, CT, P).Value - DB / R)
               <= 1.0E-6 * abs Props.Beta (35.0, CT, P).Value);
         end loop;
      end loop;
   end Derivatives;
   procedure Checks_And_Precision;
   procedure Checks_And_Precision is
      use Replay_Support;
      Nan      : constant Long_Float := Fixture_Reader.To_Float ("nan");
      Got, Ref : Outcome;
   begin
      Check (Is_Invalid (Props.Beta (0.0, Nan, -1.0), "sa"));
      Check (Is_Invalid (Props.Rho (35.0, Nan, -1.0), "ct"));
      Check (Is_Invalid (Props.Sound_Speed (35.0, 1.0, -1.0), "p"));
      Check (Is_Invalid (Props.Sigma0 (-1.0, Nan), "sa"));
      Check (Is_Invalid (Props.Enthalpy (-1.0, Nan, -1.0), "sa"));
      Check (Is_Invalid (Props.Internal_Energy (35.0, Nan, -1.0), "ct"));
      Check
        (Is_Invalid
           (Props.Kappa (35.0, 1.0, Fixture_Reader.To_Float ("inf")), "p"));
      Check (Is_Invalid (Props.Sigma4 (-1.0, Nan), "sa"));
      Check (Is_Invalid (Props.Alpha_On_Beta (0.0, 10.0, 0.0), "sa"));
      Check (Is_Invalid (Props.Alpha_On_Beta (0.0, Nan, -1.0), "ct"));
      Check (Is_Invalid (Props.Alpha_On_Beta (0.0, 10.0, -1.0), "p"));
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
                     Check (Got.Kind = Ok and Ref.Kind = Ok);
                     Check
                       (abs (Got.Value - Ref.Value) <= 1.0E-4 * abs Ref.Value);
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
      Replay_All (Single => False);
      Replay_All (Single => True);
      Check_Potential;
      Check_Salinity;
      Check_Conservative;
      Properties64;
      Properties32;
      Derivatives;
      Checks_And_Precision;
   end Run_Test;
end Conservative_Tests;
