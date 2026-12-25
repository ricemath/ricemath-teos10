with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Density;
with Ricemath_Teos10.Numerics.Energy;
with Ricemath_Teos10.Numerics.Potential;
with Ricemath_Teos10.Numerics.Solve;

package body Ricemath_Teos10.Numerics.Ct_Props
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package Con is new Ricemath_Teos10.Numerics.Conservative;
   package D is new Ricemath_Teos10.Numerics.Density;
   package E is new Ricemath_Teos10.Numerics.Energy;
   package G is new Ricemath_Teos10.Numerics.Gibbs;
   package Pot is new Ricemath_Teos10.Numerics.Potential;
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
         Dens : Result;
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
      Root  : Result;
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
         return (No_Value,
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
      return (No_Convergence,
              0,
              Stuck'Length,
              (No_Convergence, 0, Stuck'Length, Stuck));
   end Ct_Maxdensity;
end Ricemath_Teos10.Numerics.Ct_Props;
