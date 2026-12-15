with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Chemical;
with Ricemath_Teos10.Numerics.Density;
with Ricemath_Teos10.Numerics.Energy;
with Ricemath_Teos10.Numerics.Ice;

package body Replay_Evals
  with SPARK_Mode => Off
is
   use Replay_Support;
   use Ricemath_Teos10;

   package N is new Ricemath_Teos10.Numerics (Real);
   package G is new N.Gibbs;
   package C is new N.Chemical;
   package D is new N.Density;
   package E is new N.Energy;
   package I is new N.Ice;

   function Convert (R : N.Result) return Outcome;
   function Convert (R : N.Result) return Outcome is
   begin
      case R.Kind is
         when Ok                        =>
            return
              (Kind        => Ok,
               Name_Length => 0,
               Value       => Long_Float (R.Value),
               Name        => "");

         when Invalid_Input             =>
            return
              (Kind        => Invalid_Input,
               Name_Length => R.Failure.Name'Length,
               Value       => 0.0,
               Name        => R.Failure.Name);

         when No_Value | No_Convergence =>
            return
              (Kind => R.Kind, Name_Length => 0, Value => 0.0, Name => "");
      end case;
   end Convert;

   function Digit (Variant : String; Pos : Positive) return Natural
   is (Character'Pos (Variant (Variant'First + Pos - 1))
       - Character'Pos ('0'));

   function Ice_Eval
     (Func, Variant : String; T, P, P_Ref : Real) return Outcome;
   function Ice_Eval
     (Func, Variant : String; T, P, P_Ref : Real) return Outcome is
   begin
      if Func = "gibbs_ice" then
         return
           Convert
             (I.Gibbs_Ice (Digit (Variant, 1), Digit (Variant, 3), T, P));
      elsif Func = "rho_ice" then
         return Convert (I.Rho_Ice (T, P));
      elsif Func = "entropy_ice" then
         return Convert (I.Entropy_Ice (T, P));
      elsif Func = "enthalpy_ice" then
         return Convert (I.Enthalpy_Ice (T, P));
      elsif Func = "internal_energy_ice" then
         return Convert (I.Internal_Energy_Ice (T, P));
      elsif Func = "cp_ice" then
         return Convert (I.Cp_Ice (T, P));
      elsif Func = "specvol_ice" then
         return Convert (I.Specvol_Ice (T, P));
      elsif Func = "alpha_wrt_t_ice" then
         return Convert (I.Alpha_Wrt_T_Ice (T, P));
      elsif Func = "kappa_t_ice" then
         return Convert (I.Kappa_T_Ice (T, P));
      elsif Func = "pt0_from_t_ice" then
         return Convert (I.Pt0_From_T_Ice (T, P));
      elsif Func = "kappa_ice" then
         return Convert (I.Kappa_Ice (T, P));
      elsif Func = "sound_speed_ice" then
         return Convert (I.Sound_Speed_Ice (T, P));
      elsif Func = "adiabatic_lapse_rate_ice" then
         return Convert (I.Adiabatic_Lapse_Rate_Ice (T, P));
      elsif Func = "pressure_coefficient_ice" then
         return Convert (I.Pressure_Coefficient_Ice (T, P));
      elsif Func = "helmholtz_energy_ice" then
         return Convert (I.Helmholtz_Energy_Ice (T, P));
      elsif Func = "chem_potential_water_ice" then
         return Convert (I.Chem_Potential_Water_Ice (T, P));
      elsif Func = "t_from_pt0_ice" then
         return Convert (I.T_From_Pt0_Ice (T, P));
      elsif Func = "pt_from_t_ice" then
         return Convert (I.Pt_From_T_Ice (T, P, P_Ref));
      end if;
      raise Program_Error with "unknown ice function " & Func;
   end Ice_Eval;

   function Eval
     (Func : String; Variant : String; Args : Arg_Array) return Outcome
   is
      SA : constant Real := Real (Args (1));
      T  : constant Real := Real (Args (2));
      P  : constant Real := Real (Args (3));
   begin
      if Func = "gibbs" then
         return
           Convert
             (G.Gibbs
                (Digit (Variant, 1),
                 Digit (Variant, 3),
                 Digit (Variant, 5),
                 SA,
                 T,
                 P));
      elsif Func = "chem_potential_water_t" then
         return Convert (C.Chem_Potential_Water_T (SA, T, P));
      elsif Func = "chem_potential_relative_t" then
         return Convert (C.Chem_Potential_Relative_T (SA, T, P));
      elsif Func = "dilution_coefficient_t" then
         return Convert (C.Dilution_Coefficient_T (SA, T, P));
      elsif Func = "entropy_t" then
         return Convert (E.Entropy_T (SA, T, P));
      elsif Func = "enthalpy_t" then
         return Convert (E.Enthalpy_T (SA, T, P));
      elsif Func = "internal_energy_t" then
         return Convert (E.Internal_Energy_T (SA, T, P));
      elsif Func = "cp_t" then
         return Convert (E.Cp_T (SA, T, P));
      elsif Func'Length >= 4
        and then Func (Func'Last - 3 .. Func'Last) = "_ice"
      then
         return Ice_Eval (Func, Variant, SA, T, P);
      elsif Func = "rho_t" then
         return Convert (D.Rho_T (SA, T, P));
      elsif Func = "specvol_t" then
         return Convert (D.Specvol_T (SA, T, P));
      elsif Func = "alpha_wrt_t" then
         return Convert (D.Alpha_Wrt_T (SA, T, P));
      elsif Func = "beta_const_t" then
         return Convert (D.Beta_Const_T (SA, T, P));
      elsif Func = "kappa_t" then
         return Convert (D.Kappa_T (SA, T, P));
      elsif Func = "kappa_const_t" then
         return Convert (D.Kappa_Const_T (SA, T, P));
      end if;
      return Convert (D.Sound_Speed_T (SA, T, P));
   end Eval;
end Replay_Evals;
