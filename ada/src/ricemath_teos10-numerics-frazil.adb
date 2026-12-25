with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Ct_Props;
with Ricemath_Teos10.Numerics.Freezing;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Ice;
with Ricemath_Teos10.Numerics.Solve;

package body Ricemath_Teos10.Numerics.Frazil
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package Con is new Ricemath_Teos10.Numerics.Conservative;
   package CP is new Ricemath_Teos10.Numerics.Ct_Props;
   package F is new Ricemath_Teos10.Numerics.Freezing;
   package G is new Ricemath_Teos10.Numerics.Gibbs;
   package I is new Ricemath_Teos10.Numerics.Ice;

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

   --  The error of a failed pair result as a Result.
   function Failed (D : F.Pair_Result) return Result;
   function Failed (D : F.Pair_Result) return Result is
   begin
      case D.Kind is
         when Ok             =>
            return Value (0.0);

         when Invalid_Input  =>
            return (Invalid_Input, D.Name_Length, D.Reason_Length, D.Failure);

         when No_Value       =>
            return (No_Value, D.Name_Length, D.Reason_Length, D.Failure);

         when No_Convergence =>
            return (No_Convergence, D.Name_Length, D.Reason_Length, D.Failure);
      end case;
   end Failed;

   function Frazil_Ratios_Adiabatic (SA, P, W_Ih : Real) return Triple_Result
   is
      Check : Result := Check_Positive ("sa", SA);
   begin
      if Check.Kind = Ok then
         Check := Check_Non_Negative ("p", P);
      end if;
      if Check.Kind = Ok
        and then not
          (Is_Finite (W_Ih) and then W_Ih >= 0.0 and then W_Ih < 1.0)
      then
         Check := Invalid ("w_ih", "must be at least 0 and below 1");
      end if;
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      declare
         Tr  : constant Result := F.T_Freezing (SA, P);
         Ts  : constant Result := F.T_Freezing_Dsa (SA, P);
         Tp  : constant Result := F.T_Freezing_Dp (SA, P);
         Der : constant F.Pair_Result :=
           F.Ct_Freezing_First_Derivatives (SA, P);
      begin
         if Tr.Kind /= Ok then
            return Fail (Tr);
         elsif Ts.Kind /= Ok then
            return Fail (Ts);
         elsif Tp.Kind /= Ok then
            return Fail (Tp);
         end if;
         if Der.Kind /= Ok then
            return Fail (Failed (Der));
         end if;
         declare
            T      : constant Real := Tr.Value;
            T_S    : constant Real := Ts.Value;
            T_P    : constant Real := Tp.Value;
            Keep   : constant Real := 1.0 - W_Ih;
            Eta    : constant Real := -G.Gibbs_Unchecked (0, 1, 0, SA, T, P);
            Eta_S  : constant Real := -G.Gibbs_Unchecked (1, 1, 0, SA, T, P);
            Eta_T  : constant Real := -G.Gibbs_Unchecked (0, 2, 0, SA, T, P);
            Eta_P  : constant Real := -G.Gibbs_Unchecked (0, 1, 1, SA, T, P);
            Ice    : constant Real := -I.Gibbs_Ice_Unchecked (1, 0, T, P);
            Ice_T  : constant Real := -I.Gibbs_Ice_Unchecked (2, 0, T, P);
            Ice_P  : constant Real := -I.Gibbs_Ice_Unchecked (1, 1, T, P);
            Per_SA : constant Real :=
              (Ice - Eta) * Keep / SA
              + Keep * (Eta_S + Eta_T * T_S)
              + W_Ih * Ice_T * T_S;
            Per_P  : constant Real :=
              Keep * (Eta_P + Eta_T * T_P)
              + W_Ih * (Ice_P + Ice_T * T_P);
            Dsa_Dp : constant Real := -Per_P / Per_SA;
            Dct_Dp : constant Real :=
              Der.Values (1) * Dsa_Dp + Der.Values (2);
            Out_1  : constant Result := Value (Dsa_Dp / Dct_Dp);
            Out_2  : constant Result := Value (Dsa_Dp);
            Out_3  : constant Result := Value (Dct_Dp);
         begin
            if Out_1.Kind /= Ok then
               return Fail (Out_1);
            elsif Out_2.Kind /= Ok then
               return Fail (Out_2);
            elsif Out_3.Kind /= Ok then
               return Fail (Out_3);
            end if;
            return (Ok, 0, 0, [Out_1.Value, Out_2.Value, Out_3.Value]);
         end;
      end;
   end Frazil_Ratios_Adiabatic;

   --  Enthalpy of the freezing seawater, of the ice, and the salinity
   --  slopes of both, at salinity SA (same terms as the Rust crate).
   function Parts
     (Potential : Boolean; SA, P : Real; H, H_Ih, H_S, Ih_S : out Real)
      return Result;
   function Parts
     (Potential : Boolean; SA, P : Real; H, H_Ih, H_S, Ih_S : out Real)
      return Result
   is
      Tf    : constant Result := F.T_Freezing (SA, P);
      Ts    : Result;
      Cf    : Result;
      Other : Result;
   begin
      H := 0.0;
      H_Ih := 0.0;
      H_S := 0.0;
      Ih_S := 0.0;
      if Tf.Kind /= Ok then
         return Tf;
      end if;
      Ts := F.T_Freezing_Dsa (SA, P);
      if Ts.Kind /= Ok then
         return Ts;
      end if;
      Cf := F.Ct_Freezing (SA, P);
      if Cf.Kind /= Ok then
         return Cf;
      end if;
      declare
         T : constant Real := Tf.Value;
         A : Real := T0 + T;
      begin
         if Potential then
            Other := I.Pt0_From_T_Ice (T, P);
            if Other.Kind /= Ok then
               return Other;
            end if;
            declare
               Der : constant F.Pair_Result :=
                 F.Ct_Freezing_First_Derivatives (SA, P);
            begin
               if Der.Kind /= Ok then
                  return Failed (Der);
               end if;
               A := T0 + Other.Value;
               H := CP0 * Cf.Value;
               H_S := CP0 * Der.Values (1);
            end;
            Other := F.Pot_Enthalpy_Ice_Freezing (SA, P);
         else
            Other := CP.Enthalpy (SA, Cf.Value, P);
            if Other.Kind /= Ok then
               return Other;
            end if;
            H := Other.Value;
            H_S :=
              G.Gibbs_Unchecked (1, 0, 0, SA, T, P)
              - A
                * (G.Gibbs_Unchecked (1, 1, 0, SA, T, P)
                   + G.Gibbs_Unchecked (0, 2, 0, SA, T, P) * Ts.Value);
            Other := I.Enthalpy_Ice (T, P);
         end if;
         if Other.Kind /= Ok then
            return Other;
         end if;
         H_Ih := Other.Value;
         Ih_S := -A * I.Gibbs_Ice_Unchecked (2, 0, T, P) * Ts.Value;
         return Value (0.0);
      end;
   end Parts;

   function Solve_Ice
     (Potential : Boolean; SA_Bulk, Target, W0, P : Real) return Triple_Result;
   function Solve_Ice
     (Potential : Boolean; SA_Bulk, Target, W0, P : Real) return Triple_Result
   is
      function Step (W : Real; Residual, Slope : out Real) return Result;
      function Step (W : Real; Residual, Slope : out Real) return Result is
         Keep             : constant Real := 1.0 - W;
         SA               : constant Real := SA_Bulk / Keep;
         H, H_Ih, H_S, Ih : Real;
         R                : constant Result :=
           Parts (Potential, SA, P, H, H_Ih, H_S, Ih);
      begin
         Residual := 0.0;
         Slope := 0.0;
         if R.Kind = Ok then
            Slope := H_Ih - H + SA * H_S + W * SA / Keep * Ih;
            Residual := Keep * H + W * H_Ih - Target;
         end if;
         return R;
      end Step;

      package S is new Ricemath_Teos10.Numerics.Solve (Step);
      W   : constant Result := S.Newton (W0);
      Why : constant String :=
        "no ice mass fraction in [0, 1) has this enthalpy";
   begin
      if W.Kind /= Ok then
         return Fail (W);
      elsif not (W.Value >= 0.0 and then W.Value < 1.0) then
         return
           (No_Value, 0, Why'Length, (No_Value, 0, Why'Length, Why));
      end if;
      declare
         Sa : constant Result := Value (SA_Bulk / (1.0 - W.Value));
         Cf : Result;
      begin
         if Sa.Kind /= Ok then
            return Fail (Sa);
         end if;
         Cf := F.Ct_Freezing (Sa.Value, P);
         if Cf.Kind /= Ok then
            return Fail (Cf);
         end if;
         return (Ok, 0, 0, [Sa.Value, Cf.Value, W.Value]);
      end;
   end Solve_Ice;

   function Guess (Deficit : Real) return Real
   is (Real'Max (Real'Min (Deficit / Real (Long_Float'(3.34E5)), 0.9), 0.0));

   function Frazil_Properties (SA_Bulk, H_Bulk, P : Real) return Triple_Result
   is
      Check : Result := Check_Positive ("sa_bulk", SA_Bulk);
   begin
      if Check.Kind = Ok then
         Check := Check_Finite ("h_bulk", H_Bulk);
      end if;
      if Check.Kind = Ok then
         Check := Check_Non_Negative ("p", P);
      end if;
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      declare
         Cf : constant Result := F.Ct_Freezing (SA_Bulk, P);
         Hf : Result;
      begin
         if Cf.Kind /= Ok then
            return Fail (Cf);
         end if;
         Hf := CP.Enthalpy (SA_Bulk, Cf.Value, P);
         if Hf.Kind /= Ok then
            return Fail (Hf);
         end if;
         if H_Bulk >= Hf.Value then
            Check := Con.Ct_From_Enthalpy (SA_Bulk, H_Bulk, P);
            if Check.Kind /= Ok then
               return Fail (Check);
            end if;
            return (Ok, 0, 0, [SA_Bulk, Check.Value, 0.0]);
         end if;
         return
           Solve_Ice
             (False, SA_Bulk, H_Bulk, Guess (Hf.Value - H_Bulk), P);
      end;
   end Frazil_Properties;

   function Frazil_Properties_Potential
     (SA_Bulk, H_Pot_Bulk, P : Real) return Triple_Result
   is
      Check : Result := Check_Positive ("sa_bulk", SA_Bulk);
   begin
      if Check.Kind = Ok then
         Check := Check_Finite ("h_pot_bulk", H_Pot_Bulk);
      end if;
      if Check.Kind = Ok then
         Check := Check_Non_Negative ("p", P);
      end if;
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      declare
         Cf : constant Result := F.Ct_Freezing (SA_Bulk, P);
         Hf : Real;
      begin
         if Cf.Kind /= Ok then
            return Fail (Cf);
         end if;
         Hf := CP0 * Cf.Value;
         if H_Pot_Bulk >= Hf then
            Check := Value (H_Pot_Bulk / CP0);
            if Check.Kind /= Ok then
               return Fail (Check);
            end if;
            return (Ok, 0, 0, [SA_Bulk, Check.Value, 0.0]);
         end if;
         return
           Solve_Ice
             (True, SA_Bulk, H_Pot_Bulk, Guess (Hf - H_Pot_Bulk), P);
      end;
   end Frazil_Properties_Potential;
end Ricemath_Teos10.Numerics.Frazil;
