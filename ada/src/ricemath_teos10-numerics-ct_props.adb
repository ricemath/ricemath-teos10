with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Density;
with Ricemath_Teos10.Numerics.Energy;
with Ricemath_Teos10.Numerics.Potential;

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

   function Check_Inputs (SA, CT, P : Real) return Result;
   function Check_Inputs (SA, CT, P : Real) return Result is
      R : Result := Check_Non_Negative ("sa", SA);
   begin
      if R.Kind /= Ok then
         return R;
      end if;
      R := Check_Finite ("ct", CT);
      if R.Kind /= Ok then
         return R;
      end if;
      return Check_Non_Negative ("p", P);
   end Check_Inputs;

   function Eval (F : Property; SA, CT, P : Real) return Result;
   function Eval (F : Property; SA, CT, P : Real) return Result is
      R                               : Result :=
        Check_Non_Negative ("sa", SA);
      PT, T, V, M, TT, SP, ST, S0, DT : Real;
   begin
      if R.Kind /= Ok then
         return R;
      end if;
      if F = Contraction then
         R := Check_Positive ("sa", SA);
         if R.Kind /= Ok then
            return R;
         end if;
      end if;
      R := Check_Inputs (SA, CT, P);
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
      R : Result;
      X : Real;
   begin
      case F is
         when Sigma   =>
            R := Rho (SA, CT, P);

         when Ratio   =>
            R := Alpha (SA, CT, P);

         when Anomaly =>
            R := Specvol (SA, CT, P);

         when Dynamic =>
            R := Enthalpy (SA, CT, P);
      end case;
      if R.Kind /= Ok then
         return R;
      end if;
      X := R.Value;
      case F is
         when Sigma   =>
            return Value (X - Real (Long_Float'(1_000.0)));

         when Dynamic =>
            return Value (X - CP0 * CT);

         when Ratio   =>
            R := Beta (SA, CT, P);

         when Anomaly =>
            R := Specvol (SSO, 0.0, P);
      end case;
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
end Ricemath_Teos10.Numerics.Ct_Props;
