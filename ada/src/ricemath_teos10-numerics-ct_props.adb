with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Density;
with Ricemath_Teos10.Numerics.Energy;
with Ricemath_Teos10.Numerics.Potential;
with Ricemath_Teos10.Numerics.Solve;
with Ricemath_Teos10.Numerics.Ct_Uncertain;

package body Ricemath_Teos10.Numerics.Ct_Props
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package Con is new Ricemath_Teos10.Numerics.Conservative;
   package D is new Ricemath_Teos10.Numerics.Density;
   package E is new Ricemath_Teos10.Numerics.Energy;
   package G is new Ricemath_Teos10.Numerics.Gibbs;
   package Pot is new Ricemath_Teos10.Numerics.Potential;
   function Pt_To_T (SA, PT, P : Real) return Result
   is (Pot.Pt_From_T (SA, PT, 0.0, P));
   package U is new
     Ricemath_Teos10.Numerics.Ct_Uncertain
       (G.Gibbs_Unchecked,
        Con.Pt_From_Ct,
        Pt_To_T);
   type Property is (Expansion, Contraction);

   function Check_Inputs (SA, CT, P : Real) return Result
   is (if not Is_Finite (SA) or else SA < 0.0
       then Check_Non_Negative ("sa", SA)
       elsif not Is_Finite (CT)
       then Check_Finite ("ct", CT)
       else Check_Non_Negative ("p", P));
   function Eval (F : Property; SA, CT, P : Real) return Result;
   function Eval (F : Property; SA, CT, P : Real) return Result is
      R                               : Result :=
        Check_Non_Negative ("sa", SA);
      PT, T, V, M, TT, SP, ST, S0, DT : Real;
   begin
      if R.Kind = Ok and then F = Contraction then
         R := Check_Positive ("sa", SA);
      end if;
      if R.Kind = Ok then
         R := Check_Inputs (SA, CT, P);
      end if;
      if R.Kind /= Ok then
         return R;
      end if;
      R := Con.Pt_From_Ct (SA, CT);
      if R.Kind /= Ok then
         return R;
      end if;
      PT := R.Value;
      R := Pot.Pt_From_T (SA, PT, 0.0, P);
      if R.Kind /= Ok then
         return R;
      end if;
      T := R.Value;
      V := G.Gibbs_Unchecked (0, 0, 1, SA, T, P);
      M := G.Gibbs_Unchecked (0, 1, 1, SA, T, P);
      TT := G.Gibbs_Unchecked (0, 2, 0, SA, T, P);
      case F is
         when Expansion   =>
            return Value (-M * CP0 / (V * (T0 + PT) * TT));

         when Contraction =>
            SP := G.Gibbs_Unchecked (1, 0, 1, SA, T, P);
            ST := G.Gibbs_Unchecked (1, 1, 0, SA, T, P);
            S0 := G.Gibbs_Unchecked (1, 0, 0, SA, PT, 0.0);
            DT := (S0 / (T0 + PT) - ST) / TT;
            return Value (-(SP + M * DT) / V);

      end case;
   end Eval;

   function Alpha (SA, CT, P : Real) return Result
   is (Eval (Expansion, SA, CT, P));
   function Beta (SA, CT, P : Real) return Result
   is (Eval (Contraction, SA, CT, P));
   type State_Call is access function (SA, T, P : Real) return Result;
   function At_T (SA, CT, P : Real; F : State_Call) return Result;
   function At_T (SA, CT, P : Real; F : State_Call) return Result is
      R : constant Result := Con.T_From_Ct (SA, CT, P);
   begin
      if R.Kind /= Ok then
         return R;
      end if;
      return F (SA, R.Value, P);
   end At_T;
   function Rho (SA, CT, P : Real) return Result
   is (At_T (SA, CT, P, D.Rho_T'Access));
   function Specvol (SA, CT, P : Real) return Result
   is (At_T (SA, CT, P, D.Specvol_T'Access));
   function Sound_Speed (SA, CT, P : Real) return Result
   is (At_T (SA, CT, P, D.Sound_Speed_T'Access));
   function Enthalpy (SA, CT, P : Real) return Result
   is (At_T (SA, CT, P, E.Enthalpy_T'Access));
   function Internal_Energy (SA, CT, P : Real) return Result
   is (At_T (SA, CT, P, E.Internal_Energy_T'Access));
   function Kappa (SA, CT, P : Real) return Result
   is (At_T (SA, CT, P, D.Kappa_T'Access));

   type Transform is (Sigma, Ratio, Anomaly, Dynamic);
   function Apply (F : Transform; SA, CT, P : Real) return Result;
   function Apply (F : Transform; SA, CT, P : Real) return Result is
      R : Result :=
        (case F is
           when Sigma   => Rho (SA, CT, P),
           when Ratio   => Alpha (SA, CT, P),
           when Anomaly => Specvol (SA, CT, P),
           when Dynamic => Enthalpy (SA, CT, P));
      X : Real;
   begin
      if R.Kind /= Ok then
         return R;
      end if;
      X := R.Value;
      if F = Sigma then
         return Value (X - Real (Long_Float'(1_000.0)));
      elsif F = Dynamic then
         return Value (X - CP0 * CT);
      end if;
      R := (if F = Ratio then Beta (SA, CT, P) else Specvol (SSO, 0.0, P));
      if R.Kind /= Ok then
         return R;
      end if;
      return Value ((if F = Ratio then X / R.Value else X - R.Value));
   end Apply;
   function Sigma0 (SA, CT : Real) return Result
   is (Apply (Sigma, SA, CT, 0.0));
   function Sigma1 (SA, CT : Real) return Result
   is (Apply (Sigma, SA, CT, Real (Long_Float'(1_000.0))));
   function Sigma2 (SA, CT : Real) return Result
   is (Apply (Sigma, SA, CT, Real (Long_Float'(2_000.0))));
   function Sigma3 (SA, CT : Real) return Result
   is (Apply (Sigma, SA, CT, Real (Long_Float'(3_000.0))));
   function Sigma4 (SA, CT : Real) return Result
   is (Apply (Sigma, SA, CT, Real (Long_Float'(4_000.0))));
   function Alpha_On_Beta (SA, CT, P : Real) return Result
   is (Apply (Ratio, SA, CT, P));
   function Specvol_Anom_Standard (SA, CT, P : Real) return Result
   is (Apply (Anomaly, SA, CT, P));
   function Dynamic_Enthalpy (SA, CT, P : Real) return Result
   is (Apply (Dynamic, SA, CT, P));

   Negative_Why : constant String := "the salinity root is negative";
   function Negative return Result
   is (No_Value,
       0,
       Negative_Why'Length,
       (No_Value, 0, Negative_Why'Length, Negative_Why));
   function Sa_From_Rho (Rho_In, CT, P : Real) return Result is
      Check : Result := Check_Positive ("rho", Rho_In);
      Pure  : Result;
      Full  : Result;

      function Step (SA : Real; Residual, Slope : out Real) return Result;
      function Step (SA : Real; Residual, Slope : out Real) return Result is
         Dens   : Result;
         Beta_R : Result;
      begin
         Residual := 0.0;
         Slope := 0.0;
         if SA < 0.0 then
            return Negative;
         end if;
         Dens := Rho (SA, CT, P);
         if Dens.Kind /= Ok then
            return Dens;
         end if;
         Beta_R := Beta (SA, CT, P);
         if Beta_R.Kind /= Ok then
            return Beta_R;
         end if;
         Residual := Dens.Value - Rho_In;
         Slope := Dens.Value * Beta_R.Value;
         return Value (0.0);
      end Step;

      package S is new Ricemath_Teos10.Numerics.Solve (Step);
      Root : Result;
   begin
      if Check.Kind = Ok then
         Check := Check_Finite ("ct", CT);
      end if;
      if Check.Kind = Ok then
         Check := Check_Non_Negative ("p", P);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      Pure := Rho (0.0, CT, P);
      if Pure.Kind /= Ok then
         return Pure;
      elsif Rho_In < Pure.Value then
         return Negative;
      elsif Rho_In = Pure.Value then
         return Value (0.0);
      end if;
      Root := S.Newton (SSO);
      if Root.Kind = No_Value then
         Full := Rho (SSO, CT, P);
         if Full.Kind /= Ok then
            return Full;
         end if;
         Root :=
           S.Newton (SSO * (Rho_In - Pure.Value) / (Full.Value - Pure.Value));
      end if;
      if Root.Kind /= Ok then
         return Root;
      elsif Root.Value < 0.0 then
         return Negative;
      end if;
      return Root;
   end Sa_From_Rho;

   function Ct_Maxdensity (SA, P : Real) return Result is
      Check       : Result := Check_Non_Negative ("sa", SA);
      Lo          : Real := -5.0;
      Hi          : Real := 10.0;
      Left, Right : Result;
      Mid         : Real;
      At_Mid      : Result;
      Unbracketed : constant String :=
        "maximum density is not bracketed in [-5, 10]";
      Stuck       : constant String :=
        "maximum density bisection did not converge";
   begin
      if Check.Kind = Ok then
         Check := Check_Non_Negative ("p", P);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      Left := Alpha (SA, Lo, P);
      if Left.Kind /= Ok then
         return Left;
      end if;
      Right := Alpha (SA, Hi, P);
      if Right.Kind /= Ok then
         return Right;
      end if;
      if Left.Value = 0.0 then
         return Value (Lo);
      elsif Right.Value = 0.0 then
         return Value (Hi);
      elsif (Left.Value > 0.0) = (Right.Value > 0.0) then
         return
           (No_Value,
            0,
            Unbracketed'Length,
            (No_Value, 0, Unbracketed'Length, Unbracketed));
      end if;
      for Unused in 1 .. 64 loop
         Mid := Lo + (Hi - Lo) * 0.5;
         At_Mid := Alpha (SA, Mid, P);
         if At_Mid.Kind /= Ok then
            return At_Mid;
         end if;
         if At_Mid.Value = 0.0 or else Mid = Lo or else Mid = Hi then
            return Value (Mid);
         end if;
         if (At_Mid.Value > 0.0) = (Left.Value > 0.0) then
            Lo := Mid;
            Left := At_Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return
        (No_Convergence,
         0,
         Stuck'Length,
         (No_Convergence, 0, Stuck'Length, Stuck));
   end Ct_Maxdensity;
   function Rho
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (U.Eval (U.Rho, Rho (SA.Value, CT.Value, P.Value), SA, CT, P, R));
   function Specvol
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (U.Eval
         (U.Specvol, Specvol (SA.Value, CT.Value, P.Value), SA, CT, P, R));
   function Alpha
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (U.Eval (U.Alpha, Alpha (SA.Value, CT.Value, P.Value), SA, CT, P, R));
   function Beta
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (U.Eval (U.Beta, Beta (SA.Value, CT.Value, P.Value), SA, CT, P, R));
   function Sound_Speed
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (U.Eval
         (U.Sound_Speed,
          Sound_Speed (SA.Value, CT.Value, P.Value),
          SA,
          CT,
          P,
          R));
   function Enthalpy
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (U.Eval
         (U.Enthalpy, Enthalpy (SA.Value, CT.Value, P.Value), SA, CT, P, R));
   function Internal_Energy
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (U.Eval
         (U.Internal_Energy,
          Internal_Energy (SA.Value, CT.Value, P.Value),
          SA,
          CT,
          P,
          R));
   function Kappa
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (U.Eval (U.Kappa, Kappa (SA.Value, CT.Value, P.Value), SA, CT, P, R));
   function Alpha_On_Beta
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (U.Eval
         (U.Alpha_On_Beta,
          Alpha_On_Beta (SA.Value, CT.Value, P.Value),
          SA,
          CT,
          P,
          R));
   function Specvol_Anom_Standard
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (U.Eval
         (U.Specvol_Anom,
          Specvol_Anom_Standard (SA.Value, CT.Value, P.Value),
          SA,
          CT,
          P,
          R));
   function Dynamic_Enthalpy
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (U.Eval
         (U.Dynamic_Enthalpy,
          Dynamic_Enthalpy (SA.Value, CT.Value, P.Value),
          SA,
          CT,
          P,
          R));
   --  Density anomaly at the fixed reference pressure P_Ref: two inputs.
   function Sigma_At
     (Plain : Result; P_Ref : Real; SA, CT : Measured; R : Real)
      return Measured_Result;
   function Sigma_At
     (Plain : Result; P_Ref : Real; SA, CT : Measured; R : Real)
      return Measured_Result
   is
      Check : constant Result := Check_Correlation (R);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      end if;
      declare
         Full : constant Measured_Result :=
           U.Eval
             (U.Rho,
              Plain,
              SA,
              CT,
              (P_Ref, 0.0),
              [[1.0, R, 0.0], [R, 1.0, 0.0], [0.0, 0.0, 1.0]]);
      begin
         if Full.Kind /= Ok then
            return Full;
         end if;
         return
           (Name_Length   => 0,
            Reason_Length => 0,
            Note_Length   => Full.Note_Length,
            Count         => 2,
            Kind          => Ok,
            Number        => Full.Number,
            Std_Dev       => Full.Std_Dev,
            Grad          => [Full.Grad (1), Full.Grad (2)],
            Note          => Full.Note,
            Name          => "",
            Reason        => "");
      end;
   end Sigma_At;
   function Sigma0 (SA, CT : Measured; R : Real := 0.0) return Measured_Result
   is (Sigma_At (Sigma0 (SA.Value, CT.Value), 0.0, SA, CT, R));
   function Sigma1 (SA, CT : Measured; R : Real := 0.0) return Measured_Result
   is (Sigma_At
         (Sigma1 (SA.Value, CT.Value),
          Real (Long_Float'(1_000.0)),
          SA,
          CT,
          R));
   function Sigma2 (SA, CT : Measured; R : Real := 0.0) return Measured_Result
   is (Sigma_At
         (Sigma2 (SA.Value, CT.Value),
          Real (Long_Float'(2_000.0)),
          SA,
          CT,
          R));
   function Sigma3 (SA, CT : Measured; R : Real := 0.0) return Measured_Result
   is (Sigma_At
         (Sigma3 (SA.Value, CT.Value),
          Real (Long_Float'(3_000.0)),
          SA,
          CT,
          R));
   function Sigma4 (SA, CT : Measured; R : Real := 0.0) return Measured_Result
   is (Sigma_At
         (Sigma4 (SA.Value, CT.Value),
          Real (Long_Float'(4_000.0)),
          SA,
          CT,
          R));

   --  The checks that every uncertain form of this package makes first.
   function Check_Inputs_U
     (A, B, C : Measured; R : Correlation_3; Plain : Result) return Result;
   function Check_Inputs_U
     (A, B, C : Measured; R : Correlation_3; Plain : Result) return Result
   is
      Check : Result := Check_Measured (A);
   begin
      if Check.Kind = Ok then
         Check := Check_Measured (B);
      end if;
      if Check.Kind = Ok then
         Check := Check_Measured (C);
      end if;
      if Check.Kind = Ok then
         Check := Check_Correlation_3 (R);
      end if;
      if Check.Kind = Ok then
         Check := Plain;
      end if;
      return Check;
   end Check_Inputs_U;

   --  Implicit derivative of the root sa of rho (sa, ct, p) = rho0, with
   --  the slope of rho taken from the uncertain form of Rho.
   function Sa_From_Rho
     (Rho_In, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is
      Plain : constant Result := Sa_From_Rho (Rho_In.Value, CT.Value, P.Value);
      Check : constant Result := Check_Inputs_U (Rho_In, CT, P, R, Plain);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      end if;
      declare
         Sa   : constant Real := Plain.Value;
         Full : constant Measured_Result :=
           Rho ((Sa, 0.0), (CT.Value, 0.0), (P.Value, 0.0));
         G1   : constant Real := (if Sa = 0.0 then 1.0 else Full.Grad (1));
      begin
         if Full.Kind /= Ok then
            return Full;
         end if;
         declare
            Out_R : constant Measured_Result :=
              Propagate_Three
                (Plain,
                 (if Sa = 0.0
                  then [0.0, 0.0, 0.0]
                  else [1.0 / G1, -Full.Grad (2) / G1, -Full.Grad (3) / G1]),
                 Rho_In,
                 CT,
                 P,
                 R);
         begin
            if Out_R.Kind = Ok and then Out_R.Note = "near_limit: sa" then
               --  The first input is the density, not the salinity.
               return
                 (Name_Length   => 0,
                  Reason_Length => 0,
                  Note_Length   => 15,
                  Count         => 3,
                  Kind          => Ok,
                  Number        => Out_R.Number,
                  Std_Dev       => Out_R.Std_Dev,
                  Grad          => Out_R.Grad,
                  Note          => "near_limit: rho",
                  Name          => "",
                  Reason        => "");
            end if;
            return Out_R;
         end;
      end;
   end Sa_From_Rho;

   --  Implicit derivative of the root ct of alpha (sa, ct, p) = 0.
   function Ct_Maxdensity
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result
   is
      Plain : constant Result := Ct_Maxdensity (SA.Value, P.Value);
      Check : Result := Check_Measured (SA);
   begin
      if Check.Kind = Ok then
         Check := Check_Measured (P);
      end if;
      if Check.Kind = Ok then
         Check := Check_Correlation (Rho);
      end if;
      if Check.Kind = Ok then
         Check := Plain;
      end if;
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif SA.Value = 0.0 and then SA.Std_Dev > 0.0 then
         return Seam_Error;
      end if;
      declare
         A : constant Measured_Result :=
           Alpha ((SA.Value, 0.0), (Plain.Value, 0.0), (P.Value, 0.0));
      begin
         if A.Kind /= Ok then
            return A;
         end if;
         return
           Propagate_Sa_P
             (Plain,
              -A.Grad (1) / A.Grad (2),
              -A.Grad (3) / A.Grad (2),
              SA,
              P,
              Rho);
      end;
   end Ct_Maxdensity;
end Ricemath_Teos10.Numerics.Ct_Props;
