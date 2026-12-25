with Ricemath_Teos10.Float64;
with Ricemath_Teos10.Numerics.Energy;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Potential;
with Ricemath_Teos10.Numerics.Solve;

package body Ricemath_Teos10.Numerics.Conservative
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package G is new Ricemath_Teos10.Numerics.Gibbs;
   package Wide is new Ricemath_Teos10.Float64.Gibbs;
   package Pot is new Ricemath_Teos10.Numerics.Potential;
   package En is new Ricemath_Teos10.Numerics.Energy;

   function H0 (SA, X : Real) return Real
   is (G.Gibbs_Unchecked (0, 0, 0, SA, X, 0.0)
       - (T0 + X) * G.Gibbs_Unchecked (0, 1, 0, SA, X, 0.0));

   --  The checks of sa and a finite second input, in this order.
   function Check_Pair (Name : String; SA, X : Real) return Result;
   function Check_Pair (Name : String; SA, X : Real) return Result is
      Check : constant Result := Check_Non_Negative ("sa", SA);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Check_Finite (Name, X);
   end Check_Pair;

   function Fail (R : Result) return Pair_Result;
   function Fail (R : Result) return Pair_Result is
   begin
      case R.Kind is
         when Ok             =>
            return (Ok, 0, 0, [0.0, 0.0]);

         when Invalid_Input  =>
            return (Invalid_Input, R.Name_Length, R.Reason_Length, R.Failure);

         when No_Value       =>
            return (No_Value, R.Name_Length, R.Reason_Length, R.Failure);

         when No_Convergence =>
            return (No_Convergence, R.Name_Length, R.Reason_Length, R.Failure);
      end case;
   end Fail;

   function Fail (R : Result) return Triple_Result;
   function Fail (R : Result) return Triple_Result is
   begin
      case R.Kind is
         when Ok             =>
            return (Ok, 0, 0, [0.0, 0.0, 0.0]);

         when Invalid_Input  =>
            return (Invalid_Input, R.Name_Length, R.Reason_Length, R.Failure);

         when No_Value       =>
            return (No_Value, R.Name_Length, R.Reason_Length, R.Failure);

         when No_Convergence =>
            return (No_Convergence, R.Name_Length, R.Reason_Length, R.Failure);
      end case;
   end Fail;

   function Entropy_From_Pt (SA, PT : Real) return Result is
      Check : constant Result := Check_Pair ("pt", SA, PT);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (-G.Gibbs_Unchecked (0, 1, 0, SA, PT, 0.0));
   end Entropy_From_Pt;

   function Pt_From_Entropy (SA, Entropy : Real) return Result is
      Check : constant Result := Check_Pair ("entropy", SA, Entropy);

      function Step (X : Real; Residual, Slope : out Real) return Result;
      function Step (X : Real; Residual, Slope : out Real) return Result is
      begin
         Residual := -G.Gibbs_Unchecked (0, 1, 0, SA, X, 0.0) - Entropy;
         Slope := -G.Gibbs_Unchecked (0, 2, 0, SA, X, 0.0);
         return Value (0.0);
      end Step;

      package S is new Ricemath_Teos10.Numerics.Solve (Step);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return S.Newton (T0 * (Exp (Entropy / CP0) - 1.0));
   end Pt_From_Entropy;

   function Pot_Enthalpy_From_Pt (SA, PT : Real) return Result is
      Check : constant Result := Check_Pair ("pt", SA, PT);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (H0 (SA, PT));
   end Pot_Enthalpy_From_Pt;

   function Ct_From_Pt (SA, PT : Real) return Result is
      Check : constant Result := Check_Pair ("pt", SA, PT);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (H0 (SA, PT) / CP0);
   end Ct_From_Pt;

   function Pt_From_Ct (SA, CT : Real) return Result is
      Check : constant Result := Check_Pair ("ct", SA, CT);

      function Step (X : Real; Residual, Slope : out Real) return Result;
      function Step (X : Real; Residual, Slope : out Real) return Result is
      begin
         Residual := H0 (SA, X) / CP0 - CT;
         Slope := -(T0 + X) * G.Gibbs_Unchecked (0, 2, 0, SA, X, 0.0) / CP0;
         return Value (0.0);
      end Step;

      package S is new Ricemath_Teos10.Numerics.Solve (Step);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return S.Newton (CT);
   end Pt_From_Ct;

   function Entropy_From_Ct (SA, CT : Real) return Result is
      Check : Result := Check_Pair ("ct", SA, CT);
   begin
      if Check.Kind = Ok then
         Check := Pt_From_Ct (SA, CT);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Entropy_From_Pt (SA, Check.Value);
   end Entropy_From_Ct;

   function Ct_From_Entropy (SA, Entropy : Real) return Result is
      Check : constant Result := Pt_From_Entropy (SA, Entropy);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Ct_From_Pt (SA, Check.Value);
   end Ct_From_Entropy;

   function Ct_From_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is
      Plain : constant Result := Ct_From_T (SA.Value, T.Value, P.Value);
      Pt    : constant Measured_Result := Pot.Pt0_From_T (SA, T, P, R);
   begin
      if Pt.Kind /= Ok then
         return Pt;
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      declare
         S   : constant Real := SA.Value;
         Ptv : constant Real := Pt.Number;
         A   : constant Real := T0 + Ptv;
         Cs  : constant Real :=
           (if S > 0.0
            then
              G.Gibbs_Unchecked (1, 0, 0, S, Ptv, 0.0)
              - A * G.Gibbs_Unchecked (1, 1, 0, S, Ptv, 0.0)
            else 0.0);
         Cpt : constant Real :=
           -A * G.Gibbs_Unchecked (0, 2, 0, S, Ptv, 0.0) / CP0;
      begin
         return
           Propagate_Three
             (Plain,
              [Cs / CP0 + Cpt * Pt.Grad (1),
               Cpt * Pt.Grad (2),
               Cpt * Pt.Grad (3)],
              SA,
              T,
              P,
              R);
      end;
   end Ct_From_T;

   --  The error of a failed pair as a plain Result.
   function Fail_Result (R : Pair_Result) return Result;
   function Fail_Result (R : Pair_Result) return Result is
   begin
      case R.Kind is
         when Ok             =>
            return (Ok, 0, 0, 0.0);

         when Invalid_Input  =>
            return (Invalid_Input, R.Name_Length, R.Reason_Length, R.Failure);

         when No_Value       =>
            return (No_Value, R.Name_Length, R.Reason_Length, R.Failure);

         when No_Convergence =>
            return (No_Convergence, R.Name_Length, R.Reason_Length, R.Failure);
      end case;
   end Fail_Result;

   --  Uncertain forms of (SA, X). Only SA has a lower limit, so near_limit
   --  can name only sa: the second input goes to Propagate_Sa_P with a
   --  value that is never near a limit.
   function Early
     (Plain : Result; SA, X : Measured; Rho : Real; Stop : out Measured_Result)
      return Boolean;
   function Early
     (Plain : Result; SA, X : Measured; Rho : Real; Stop : out Measured_Result)
      return Boolean
   is
      C : Result := Check_Measured (SA);
   begin
      Stop := Seam_Error;
      if C.Kind = Ok then
         C := Check_Measured (X);
      end if;
      if C.Kind = Ok then
         C := Check_Correlation (Rho);
      end if;
      if C.Kind /= Ok then
         Stop := Failed (C);
         return True;
      elsif Plain.Kind /= Ok then
         Stop := Failed (Plain);
         return True;
      end if;
      return SA.Value = 0.0 and then SA.Std_Dev > 0.0;
   end Early;

   function Pair_Out
     (Plain : Result; Gs, Gx : Real; SA, X : Measured; Rho : Real)
      return Measured_Result;
   function Pair_Out
     (Plain : Result; Gs, Gx : Real; SA, X : Measured; Rho : Real)
      return Measured_Result
   is (Propagate_Sa_P
         (Plain, Gs, Gx, SA, (2.0 * X.Std_Dev + 1.0, X.Std_Dev), Rho));

   function Pot_Enthalpy_From_Pt
     (SA, PT : Measured; Rho : Real := 0.0) return Measured_Result
   is
      Plain : constant Result := Pot_Enthalpy_From_Pt (SA.Value, PT.Value);
      Stop  : Measured_Result;
   begin
      if Early (Plain, SA, PT, Rho, Stop) then
         return Stop;
      end if;
      declare
         S  : constant Real := SA.Value;
         X  : constant Real := PT.Value;
         A  : constant Real := T0 + X;
         Gs : constant Real :=
           (if S > 0.0
            then
              G.Gibbs_Unchecked (1, 0, 0, S, X, 0.0)
              - A * G.Gibbs_Unchecked (1, 1, 0, S, X, 0.0)
            else 0.0);
      begin
         return
           Pair_Out
             (Plain,
              Gs,
              -A * G.Gibbs_Unchecked (0, 2, 0, S, X, 0.0),
              SA,
              PT,
              Rho);
      end;
   end Pot_Enthalpy_From_Pt;

   function Ct_From_Pt
     (SA, PT : Measured; Rho : Real := 0.0) return Measured_Result
   is
      Plain : constant Result := Ct_From_Pt (SA.Value, PT.Value);
      H     : constant Measured_Result := Pot_Enthalpy_From_Pt (SA, PT, Rho);
   begin
      if H.Kind /= Ok then
         return H;
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      return Pair_Out (Plain, H.Grad (1) / CP0, H.Grad (2) / CP0, SA, PT, Rho);
   end Ct_From_Pt;

   function Entropy_From_Pt
     (SA, PT : Measured; Rho : Real := 0.0) return Measured_Result
   is
      Plain : constant Result := Entropy_From_Pt (SA.Value, PT.Value);
      Stop  : Measured_Result;
   begin
      if Early (Plain, SA, PT, Rho, Stop) then
         return Stop;
      end if;
      declare
         S  : constant Real := SA.Value;
         X  : constant Real := PT.Value;
         Gs : constant Real :=
           (if S > 0.0 then -G.Gibbs_Unchecked (1, 1, 0, S, X, 0.0) else 0.0);
      begin
         return
           Pair_Out
             (Plain, Gs, -G.Gibbs_Unchecked (0, 2, 0, S, X, 0.0), SA, PT, Rho);
      end;
   end Entropy_From_Pt;

   function Pt_From_Ct
     (SA, CT : Measured; Rho : Real := 0.0) return Measured_Result
   is
      Plain : constant Result := Pt_From_Ct (SA.Value, CT.Value);
      Stop  : Measured_Result;
   begin
      if Early (Plain, SA, CT, Rho, Stop) then
         return Stop;
      end if;
      declare
         D : constant Pair_Result := Pt_First_Derivatives (SA.Value, CT.Value);
      begin
         if D.Kind /= Ok then
            return Failed (Fail_Result (D));
         end if;
         return Pair_Out (Plain, D.Values (1), D.Values (2), SA, CT, Rho);
      end;
   end Pt_From_Ct;

   function Entropy_From_Ct
     (SA, CT : Measured; Rho : Real := 0.0) return Measured_Result
   is
      Plain : constant Result := Entropy_From_Ct (SA.Value, CT.Value);
      Stop  : Measured_Result;
      Pt    : constant Result := Pt_From_Ct (SA.Value, CT.Value);
   begin
      if Early (Plain, SA, CT, Rho, Stop) then
         return Stop;
      end if;
      declare
         D  : constant Pair_Result :=
           Pt_First_Derivatives (SA.Value, CT.Value);
         S  : constant Real := SA.Value;
         X  : constant Real := Pt.Value;
         Gt : constant Real := -G.Gibbs_Unchecked (0, 2, 0, S, X, 0.0);
         Gs : constant Real :=
           (if S > 0.0 then -G.Gibbs_Unchecked (1, 1, 0, S, X, 0.0) else 0.0);
      begin
         if D.Kind /= Ok then
            return Failed (Fail_Result (D));
         end if;
         return
           Pair_Out
             (Plain, Gs + Gt * D.Values (1), Gt * D.Values (2), SA, CT, Rho);
      end;
   end Entropy_From_Ct;

   function Ct_From_T (SA, T, P : Real) return Result is
      Check : Result := Check_State (SA, T, P);
   begin
      if Check.Kind = Ok then
         Check := Pot.Pt0_From_T (SA, T, P);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Ct_From_Pt (SA, Check.Value);
   end Ct_From_T;

   function T_From_Ct (SA, CT, P : Real) return Result is
      Check : Result := Check_Pair ("ct", SA, CT);
   begin
      if Check.Kind = Ok then
         Check := Check_Non_Negative ("p", P);
      end if;
      if Check.Kind = Ok then
         Check := Pt_From_Ct (SA, CT);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Pot.Pt_From_T (SA, Check.Value, 0.0, P);
   end T_From_Ct;

   function Ct_First_Derivatives_Wrt_T (SA, T, P : Real) return Triple_Result
   is
      Check    : Result := Check_State (SA, T, P);
      Pt       : Real;
      Salinity : Real;
      Factor   : Real;
      Item     : Result;
      Out_Item : Triple_Result;
   begin
      if Check.Kind = Ok then
         Check := Pot.Pt0_From_T (SA, T, P);
      end if;
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      Pt := Check.Value;
      if SA = 0.0 then
         declare
            A : constant Long_Float := T0_C64 + Long_Float (Pt);
         begin
            Salinity :=
              Real
                ((Wide.Gibbs_Unchecked (1, 0, 0, 1.0E-40, Long_Float (Pt), 0.0)
                  - A
                    * Wide.Gibbs_Unchecked
                        (1, 1, 0, 1.0E-40, Long_Float (T), Long_Float (P)))
                 / CP0_C64);
         end;
      else
         Salinity :=
           (G.Gibbs_Unchecked (1, 0, 0, SA, Pt, 0.0)
            - (T0 + Pt) * G.Gibbs_Unchecked (1, 1, 0, SA, T, P))
           / CP0;
      end if;
      Factor := -(T0 + Pt) / CP0;
      Out_Item.Values (1) := 0.0;
      Item := Value (Salinity);
      if Item.Kind /= Ok then
         return Fail (Item);
      end if;
      Out_Item.Values (1) := Item.Value;
      Item := Value (Factor * G.Gibbs_Unchecked (0, 2, 0, SA, T, P));
      if Item.Kind /= Ok then
         return Fail (Item);
      end if;
      Out_Item.Values (2) := Item.Value;
      Item := Value (Factor * G.Gibbs_Unchecked (0, 1, 1, SA, T, P));
      if Item.Kind /= Ok then
         return Fail (Item);
      end if;
      return
        (Ok, 0, 0, [Out_Item.Values (1), Out_Item.Values (2), Item.Value]);
   end Ct_First_Derivatives_Wrt_T;

   function Ct_First_Derivatives (SA, PT : Real) return Pair_Result is
      Check : constant Result := Check_Pair ("pt", SA, PT);
      Item  : Triple_Result;
   begin
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      Item := Ct_First_Derivatives_Wrt_T (SA, PT, 0.0);
      if Item.Kind /= Ok then
         case Item.Kind is
            when Ok             =>
               return (Ok, 0, 0, [0.0, 0.0]);

            when Invalid_Input  =>
               return
                 (Invalid_Input,
                  Item.Name_Length,
                  Item.Reason_Length,
                  Item.Failure);

            when No_Value       =>
               return
                 (No_Value,
                  Item.Name_Length,
                  Item.Reason_Length,
                  Item.Failure);

            when No_Convergence =>
               return
                 (No_Convergence,
                  Item.Name_Length,
                  Item.Reason_Length,
                  Item.Failure);
         end case;
      end if;
      return (Ok, 0, 0, [Item.Values (1), Item.Values (2)]);
   end Ct_First_Derivatives;

   function Pt_First_Derivatives (SA, CT : Real) return Pair_Result is
      Check : constant Result := Pt_From_Ct (SA, CT);
      Item  : Pair_Result;
      A, B  : Result;
   begin
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      Item := Ct_First_Derivatives (SA, Check.Value);
      if Item.Kind /= Ok then
         return Item;
      end if;
      A := Value (-Item.Values (1) / Item.Values (2));
      if A.Kind /= Ok then
         return Fail (A);
      end if;
      B := Value (1.0 / Item.Values (2));
      if B.Kind /= Ok then
         return Fail (B);
      end if;
      return (Ok, 0, 0, [A.Value, B.Value]);
   end Pt_First_Derivatives;

   function Ct_From_Enthalpy (SA, H, P : Real) return Result is
      Check : Result := Check_Pair ("h", SA, H);

      function Step (CT : Real; Residual, Slope : out Real) return Result;
      function Step (CT : Real; Residual, Slope : out Real) return Result is
         Temp : constant Result := T_From_Ct (SA, CT, P);
         Pt   : Result;
         Enth : Result;
      begin
         if Temp.Kind /= Ok then
            return Temp;
         end if;
         Enth := En.Enthalpy_T (SA, Temp.Value, P);
         if Enth.Kind /= Ok then
            return Enth;
         end if;
         Residual := Enth.Value - H;
         Pt := Pt_From_Ct (SA, CT);
         if Pt.Kind /= Ok then
            return Pt;
         end if;
         Slope := CP0 * (T0 + Temp.Value) / (T0 + Pt.Value);
         return Value (0.0);
      end Step;

      package S is new Ricemath_Teos10.Numerics.Solve (Step);
   begin
      if Check.Kind = Ok then
         Check := Check_Non_Negative ("p", P);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      return S.Newton (H / CP0);
   end Ct_From_Enthalpy;

   --  The checks of an uncertain form of three inputs, in this order:
   --  std_dev of each input, matrix, plain result. True when Stop is the
   --  output: an error, or the seam of an SA std_dev above 0 at SA = 0.
   function Early_3
     (Plain : Result;
      SA    : Measured;
      B, C  : Measured;
      R     : Correlation_3;
      Stop  : out Measured_Result) return Boolean;
   function Early_3
     (Plain : Result;
      SA    : Measured;
      B, C  : Measured;
      R     : Correlation_3;
      Stop  : out Measured_Result) return Boolean
   is
      Check : Result := Check_Measured (SA);
   begin
      Stop := Seam_Error;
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
      if Check.Kind /= Ok then
         Stop := Failed (Check);
         return True;
      end if;
      return SA.Value = 0.0 and then SA.Std_Dev > 0.0;
   end Early_3;

   --  Implicit derivative of the root pt of -g_t (sa, pt, 0) = entropy.
   function Pt_From_Entropy
     (SA, Entropy : Measured; Rho : Real := 0.0) return Measured_Result
   is
      Plain : constant Result := Pt_From_Entropy (SA.Value, Entropy.Value);
      Stop  : Measured_Result;
   begin
      if Early (Plain, SA, Entropy, Rho, Stop) then
         return Stop;
      end if;
      declare
         S   : constant Real := SA.Value;
         X   : constant Real := Plain.Value;
         Gtt : constant Real := G.Gibbs_Unchecked (0, 2, 0, S, X, 0.0);
         Gst : constant Real :=
           (if S > 0.0 then G.Gibbs_Unchecked (1, 1, 0, S, X, 0.0) else 0.0);
      begin
         return Pair_Out (Plain, -Gst / Gtt, -1.0 / Gtt, SA, Entropy, Rho);
      end;
   end Pt_From_Entropy;

   --  Ct_From_Pt at the pt of the entropy: chain through the root.
   function Ct_From_Entropy
     (SA, Entropy : Measured; Rho : Real := 0.0) return Measured_Result
   is
      Plain : constant Result := Ct_From_Entropy (SA.Value, Entropy.Value);
      Pt    : constant Measured_Result := Pt_From_Entropy (SA, Entropy, Rho);
   begin
      if Pt.Kind /= Ok then
         return Pt;
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      declare
         S  : constant Real := SA.Value;
         X  : constant Real := Pt.Number;
         A  : constant Real := T0 + X;
         Hx : constant Real := -A * G.Gibbs_Unchecked (0, 2, 0, S, X, 0.0);
         Hs : constant Real :=
           (if S > 0.0
            then
              G.Gibbs_Unchecked (1, 0, 0, S, X, 0.0)
              - A * G.Gibbs_Unchecked (1, 1, 0, S, X, 0.0)
            else 0.0);
      begin
         return
           Pair_Out
             (Plain,
              (Hs + Hx * Pt.Grad (1)) / CP0,
              Hx * Pt.Grad (2) / CP0,
              SA,
              Entropy,
              Rho);
      end;
   end Ct_From_Entropy;

   --  t of the pt of ct and p: equal entropy at (sa, pt, 0) and (sa, t, p),
   --  differentiated; g_tp and the p slopes are per dbar.
   function T_From_Ct
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is
      Plain : constant Result := T_From_Ct (SA.Value, CT.Value, P.Value);
      Stop  : Measured_Result;
   begin
      if Early_3 (Plain, SA, CT, P, R, Stop) then
         return Stop;
      end if;
      declare
         S    : constant Real := SA.Value;
         T    : constant Real := Plain.Value;
         Pv   : constant Real := P.Value;
         Ptv  : constant Result := Pt_From_Ct (S, CT.Value);
         D    : constant Pair_Result := Pt_First_Derivatives (S, CT.Value);
         Gtt0 : constant Real :=
           G.Gibbs_Unchecked (0, 2, 0, S, Ptv.Value, 0.0);
         Gtt  : constant Real := G.Gibbs_Unchecked (0, 2, 0, S, T, Pv);
         Gtp  : constant Real :=
           Dbar_To_Pa * G.Gibbs_Unchecked (0, 1, 1, S, T, Pv);
         Dsa  : constant Real :=
           (if S > 0.0
            then
              (G.Gibbs_Unchecked (1, 1, 0, S, Ptv.Value, 0.0)
               - G.Gibbs_Unchecked (1, 1, 0, S, T, Pv)
               + Gtt0 * D.Values (1))
              / Gtt
            else 0.0);
      begin
         if D.Kind /= Ok then
            return Failed (Fail_Result (D));
         end if;
         return
           Propagate_Three
             (Plain,
              [Dsa, Gtt0 * D.Values (2) / Gtt, -Gtp / Gtt],
              SA,
              CT,
              P,
              R);
      end;
   end T_From_Ct;

   --  h (sa, ct, p) = enthalpy_t (sa, t (sa, ct, p), p); invert for ct.
   function Ct_From_Enthalpy
     (SA, H, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is
      Plain : constant Result := Ct_From_Enthalpy (SA.Value, H.Value, P.Value);
      Stop  : Measured_Result;
   begin
      if Early_3 (Plain, SA, H, P, R, Stop) then
         return Stop;
      end if;
      declare
         S  : constant Real := SA.Value;
         Tm : constant Measured_Result :=
           T_From_Ct ((S, 0.0), (Plain.Value, 0.0), (P.Value, 0.0));
      begin
         if Tm.Kind /= Ok then
            return Tm;
         end if;
         declare
            E : constant Measured_Result :=
              En.Enthalpy_T ((S, 0.0), (Tm.Number, 0.0), (P.Value, 0.0));
         begin
            if E.Kind /= Ok then
               return E;
            end if;
            declare
               Ect : constant Real := E.Grad (2) * Tm.Grad (2);
               Esa : constant Real := E.Grad (1) + E.Grad (2) * Tm.Grad (1);
               Ep  : constant Real := E.Grad (3) + E.Grad (2) * Tm.Grad (3);
            begin
               return
                 Propagate_Three
                   (Plain, [-Esa / Ect, 1.0 / Ect, -Ep / Ect], SA, H, P, R);
            end;
         end;
      end;
   end Ct_From_Enthalpy;
end Ricemath_Teos10.Numerics.Conservative;
