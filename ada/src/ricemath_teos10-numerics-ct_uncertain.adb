package body Ricemath_Teos10.Numerics.Ct_Uncertain
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   --  A value with its partial derivatives with respect to (SA, CT, P).
   type Vec is array (1 .. 3) of Real;
   type Dual is record
      V : Real;
      D : Vec;
   end record;

   function K (X : Real) return Dual
   is (V => X, D => [0.0, 0.0, 0.0]);

   function "+" (A, B : Dual) return Dual
   is (A.V + B.V, [A.D (1) + B.D (1), A.D (2) + B.D (2), A.D (3) + B.D (3)]);
   function "-" (A, B : Dual) return Dual
   is (A.V - B.V, [A.D (1) - B.D (1), A.D (2) - B.D (2), A.D (3) - B.D (3)]);
   function "-" (A : Dual) return Dual
   is (-A.V, [-A.D (1), -A.D (2), -A.D (3)]);
   function "*" (A, B : Dual) return Dual
   is (A.V * B.V,
       [A.D (1) * B.V + A.V * B.D (1),
        A.D (2) * B.V + A.V * B.D (2),
        A.D (3) * B.V + A.V * B.D (3)]);
   function "/" (A, B : Dual) return Dual
   is (A.V / B.V,
       [(A.D (1) * B.V - A.V * B.D (1)) / (B.V * B.V),
        (A.D (2) * B.V - A.V * B.D (2)) / (B.V * B.V),
        (A.D (3) * B.V - A.V * B.D (3)) / (B.V * B.V)]);
   function Root (A : Dual) return Dual
   is (Sqrt (A.V),
       [A.D (1) / (2.0 * Sqrt (A.V)),
        A.D (2) / (2.0 * Sqrt (A.V)),
        A.D (3) / (2.0 * Sqrt (A.V))]);

   --  The state: SA, T and PT with their partial derivatives, and P.
   type State is record
      SA      : Real;
      P       : Real;
      T       : Dual;
      PT      : Dual;
      Need_SA : Boolean;
   end record;

   function Der (Ns, Nt, Np : Natural; SA, T, P : Real) return Real
   renames Derivative;

   --  Gibbs derivative (Ns, Nt, Np) at (SA, T, P) with its partials.
   function G (S : State; Ns, Nt, Np : Natural) return Dual;
   function G (S : State; Ns, Nt, Np : Natural) return Dual is
      Dt : constant Real := Der (Ns, Nt + 1, Np, S.SA, S.T.V, S.P);
      Ds : constant Real :=
        (if S.Need_SA then Der (Ns + 1, Nt, Np, S.SA, S.T.V, S.P) else 0.0);
      Dp : constant Real :=
        Dbar_To_Pa * Der (Ns, Nt, Np + 1, S.SA, S.T.V, S.P);
   begin
      return
        (V => Der (Ns, Nt, Np, S.SA, S.T.V, S.P),
         D => [Ds + Dt * S.T.D (1), Dt * S.T.D (2), Dp + Dt * S.T.D (3)]);
   end G;

   --  g_s (SA, PT, 0) with its partials.
   function G_Surface_S (S : State) return Dual;
   function G_Surface_S (S : State) return Dual is
      Dx : constant Real := Der (1, 1, 0, S.SA, S.PT.V, 0.0);
      Ds : constant Real :=
        (if S.Need_SA then Der (2, 0, 0, S.SA, S.PT.V, 0.0) else 0.0);
   begin
      return
        (V => Der (1, 0, 0, S.SA, S.PT.V, 0.0),
         D => [Ds + Dx * S.PT.D (1), Dx * S.PT.D (2), Dx * S.PT.D (3)]);
   end G_Surface_S;

   function Abs_Pt (S : State) return Dual
   is (T0 + S.PT.V, S.PT.D);
   function Abs_T (S : State) return Dual
   is (T0 + S.T.V, S.T.D);

   --  Builds the state of (SA, CT, P). The plain errors are returned.
   function Make
     (SA, CT, P : Real; Need_SA : Boolean; S : out State) return Result;
   function Make
     (SA, CT, P : Real; Need_SA : Boolean; S : out State) return Result
   is
      PT, T : Real;
      R     : Result := Pt_From_Ct (SA, CT);
   begin
      S := (SA => SA, P => P, T => K (0.0), PT => K (0.0), Need_SA => Need_SA);
      if R.Kind /= Ok then
         return R;
      end if;
      PT := R.Value;
      R := Pt_To_T (SA, PT, P);
      if R.Kind /= Ok then
         return R;
      end if;
      T := R.Value;
      declare
         Hx   : constant Real := -(T0 + PT) * Der (0, 2, 0, SA, PT, 0.0);
         Hsa  : constant Real :=
           (if Need_SA
            then
              Der (1, 0, 0, SA, PT, 0.0)
              - (T0 + PT) * Der (1, 1, 0, SA, PT, 0.0)
            else 0.0);
         Dps  : constant Real := (if Need_SA then -Hsa / Hx else 0.0);
         Dpc  : constant Real := CP0 / Hx;
         Gtt  : constant Real := Der (0, 2, 0, SA, T, P);
         Gtt0 : constant Real := Der (0, 2, 0, SA, PT, 0.0);
         Dts  : constant Real :=
           (if Need_SA
            then (Der (1, 1, 0, SA, PT, 0.0) - Der (1, 1, 0, SA, T, P)) / Gtt
            else 0.0);
         Dtp  : constant Real := Der (0, 1, 1, SA, T, P);
      begin
         --  t = t (SA, pt, P): g_t (SA, t, P) = g_t (SA, pt, 0).
         S.PT := (PT, [Dps, Dpc, 0.0]);
         S.T :=
           (T,
            [Dts + Gtt0 / Gtt * Dps,
             Gtt0 / Gtt * Dpc,
             -Dbar_To_Pa * Dtp / Gtt]);
      end;
      return Value (0.0);
   end Make;

   function Enthalpy_D (S : State) return Dual
   is (G (S, 0, 0, 0) - Abs_T (S) * G (S, 0, 1, 0));

   function Alpha_D (S : State) return Dual
   is (-G (S, 0, 1, 1)
       * K (CP0)
       / (G (S, 0, 0, 1) * Abs_Pt (S) * G (S, 0, 2, 0)));

   function Beta_D (S : State) return Dual
   is (-(G (S, 1, 0, 1)
         + G (S, 0, 1, 1)
           * ((G_Surface_S (S) / Abs_Pt (S) - G (S, 1, 1, 0))
              / G (S, 0, 2, 0)))
       / G (S, 0, 0, 1));

   function Eval
     (Item : Form; Plain : Result; SA, CT, P : Measured; R : Correlation_3)
      return Measured_Result
   is
      Check : Result := Check_Measured (SA);
      S     : State;
      Fixed : State;
      Out_D : Dual;
   begin
      if Check.Kind = Ok then
         Check := Check_Measured (CT);
      end if;
      if Check.Kind = Ok then
         Check := Check_Measured (P);
      end if;
      if Check.Kind = Ok then
         Check := Check_Correlation_3 (R);
      end if;
      if Check.Kind /= Ok then
         return Failed (Check);
      end if;
      if Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      if SA.Value = 0.0 and then SA.Std_Dev > 0.0 then
         return Seam_Error;
      end if;
      Check := Make (SA.Value, CT.Value, P.Value, SA.Value /= 0.0, S);
      if Check.Kind /= Ok then
         return Failed (Check);
      end if;
      case Item is
         when Rho              =>
            Out_D := K (1.0) / G (S, 0, 0, 1);

         when Specvol          =>
            Out_D := G (S, 0, 0, 1);

         when Alpha            =>
            Out_D := Alpha_D (S);

         when Beta             =>
            Out_D := Beta_D (S);

         when Sound_Speed      =>
            Out_D :=
              G (S, 0, 0, 1)
              * Root
                  (G (S, 0, 2, 0)
                   / (G (S, 0, 1, 1)
                      * G (S, 0, 1, 1)
                      - G (S, 0, 2, 0) * G (S, 0, 0, 2)));

         when Enthalpy         =>
            Out_D := Enthalpy_D (S);

         when Internal_Energy  =>
            Out_D :=
              Enthalpy_D (S)
              - Dual'(P0 + Dbar_To_Pa * S.P, [0.0, 0.0, Dbar_To_Pa])
                * G (S, 0, 0, 1);

         when Kappa            =>
            Out_D :=
              (G (S, 0, 1, 1)
               * G (S, 0, 1, 1)
               - G (S, 0, 2, 0) * G (S, 0, 0, 2))
              / (G (S, 0, 0, 1) * G (S, 0, 2, 0));

         when Alpha_On_Beta    =>
            Out_D := Alpha_D (S) / Beta_D (S);

         when Specvol_Anom     =>
            Check := Make (SSO, 0.0, P.Value, False, Fixed);
            if Check.Kind /= Ok then
               return Failed (Check);
            end if;
            Out_D := G (S, 0, 0, 1);
            Out_D.D (3) := Out_D.D (3) - G (Fixed, 0, 0, 1).D (3);

         when Dynamic_Enthalpy =>
            Out_D := Enthalpy_D (S);
            Out_D.D (2) := Out_D.D (2) - CP0;
      end case;
      return
        Propagate_Three
          (Plain, [Out_D.D (1), Out_D.D (2), Out_D.D (3)], SA, CT, P, R);
   end Eval;
end Ricemath_Teos10.Numerics.Ct_Uncertain;
