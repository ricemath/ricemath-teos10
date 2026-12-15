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
   type Property is (Density, Volume, Expansion, Contraction, Sound);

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
      case F is
         when Density =>
            return Value (1.0 / V);

         when Volume  =>
            return Value (V);

         when others  =>
            null;
      end case;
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

         when Sound       =>
            return
              Value
                (V
                 * Sqrt
                     (TT
                      / (M * M - TT * G.Gibbs_Unchecked (0, 0, 2, SA, T, P))));

         when others      =>
            return Value (V);
      end case;
   end Eval;

   function Rho (SA, CT, P : Real) return Result
   is (Eval (Density, SA, CT, P));
   function Specvol (SA, CT, P : Real) return Result
   is (Eval (Volume, SA, CT, P));
   function Alpha (SA, CT, P : Real) return Result
   is (Eval (Expansion, SA, CT, P));
   function Beta (SA, CT, P : Real) return Result
   is (Eval (Contraction, SA, CT, P));
   function Sound_Speed (SA, CT, P : Real) return Result
   is (Eval (Sound, SA, CT, P));
   function Sigma_At (SA, CT : Real; P : Long_Float) return Result;
   function Sigma_At (SA, CT : Real; P : Long_Float) return Result is
      R   : constant Result := Rho (SA, CT, Real (P));
      C64 : constant Long_Float := 1_000.0;
   begin
      if R.Kind /= Ok then
         return R;
      end if;
      return Value (R.Value - Real (C64));
   end Sigma_At;
   function Sigma0 (SA, CT : Real) return Result
   is (Sigma_At (SA, CT, 0.0));
   function Sigma1 (SA, CT : Real) return Result
   is (Sigma_At (SA, CT, 1_000.0));
   function Sigma2 (SA, CT : Real) return Result
   is (Sigma_At (SA, CT, 2_000.0));
   function Sigma3 (SA, CT : Real) return Result
   is (Sigma_At (SA, CT, 3_000.0));
   function Sigma4 (SA, CT : Real) return Result
   is (Sigma_At (SA, CT, 4_000.0));

   type State_Call is access function (SA, T, P : Real) return Result;
   function At_T (SA, CT, P : Real; F : State_Call) return Result;
   function At_T (SA, CT, P : Real; F : State_Call) return Result is
      R : Result := Check_Inputs (SA, CT, P);
   begin
      if R.Kind /= Ok then
         return R;
      end if;
      R := Con.T_From_Ct (SA, CT, P);
      if R.Kind /= Ok then
         return R;
      end if;
      R := F (SA, R.Value, P);
      if R.Kind /= Ok then
         return R;
      end if;
      return Value (R.Value);
   end At_T;
   function Enthalpy (SA, CT, P : Real) return Result
   is (At_T (SA, CT, P, E.Enthalpy_T'Access));
   function Internal_Energy (SA, CT, P : Real) return Result
   is (At_T (SA, CT, P, E.Internal_Energy_T'Access));
   function Kappa (SA, CT, P : Real) return Result
   is (At_T (SA, CT, P, D.Kappa_T'Access));

   function Alpha_On_Beta (SA, CT, P : Real) return Result is
      R : Result := Check_Inputs (SA, CT, P);
      A : Real;
   begin
      if R.Kind /= Ok then
         return R;
      end if;
      R := Alpha (SA, CT, P);
      if R.Kind /= Ok then
         return R;
      end if;
      A := R.Value;
      R := Beta (SA, CT, P);
      if R.Kind /= Ok then
         return R;
      end if;
      return Value (A / R.Value);
   end Alpha_On_Beta;
   function Specvol_Anom_Standard (SA, CT, P : Real) return Result is
      R : Result := Specvol (SA, CT, P);
      V : Real;
   begin
      if R.Kind /= Ok then
         return R;
      end if;
      V := R.Value;
      R := Specvol (SSO, 0.0, P);
      if R.Kind /= Ok then
         return R;
      end if;
      return Value (V - R.Value);
   end Specvol_Anom_Standard;
   function Dynamic_Enthalpy (SA, CT, P : Real) return Result is
      R : constant Result := Enthalpy (SA, CT, P);
   begin
      if R.Kind /= Ok then
         return R;
      end if;
      return Value (R.Value - CP0 * CT);
   end Dynamic_Enthalpy;
end Ricemath_Teos10.Numerics.Ct_Props;
