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
         return Convert (E.entropy_t (SA, T, P));
      elsif Func = "enthalpy_t" then
         return Convert (E.enthalpy_t (SA, T, P));
      elsif Func = "internal_energy_t" then
         return Convert (E.internal_energy_t (SA, T, P));
      elsif Func = "cp_t" then
         return Convert (E.cp_t (SA, T, P));
      elsif Func = "gibbs_ice" then
         return
           Convert
             (I.Gibbs_Ice (Digit (Variant, 1), Digit (Variant, 3), SA, T));
      elsif Func = "rho_ice" then
         return Convert (I.rho_ice (SA, T));
      elsif Func = "entropy_ice" then
         return Convert (I.entropy_ice (SA, T));
      elsif Func = "enthalpy_ice" then
         return Convert (I.enthalpy_ice (SA, T));
      elsif Func = "internal_energy_ice" then
         return Convert (I.internal_energy_ice (SA, T));
      elsif Func = "cp_ice" then
         return Convert (I.cp_ice (SA, T));
      elsif Func = "specvol_ice" then
         return Convert (I.specvol_ice (SA, T));
      elsif Func = "alpha_wrt_t_ice" then
         return Convert (I.alpha_wrt_t_ice (SA, T));
      elsif Func = "kappa_t_ice" then
         return Convert (I.kappa_t_ice (SA, T));
      elsif Func = "pt0_from_t_ice" then
         return Convert (I.pt0_from_t_ice (SA, T));
      elsif Func = "kappa_ice" then
         return Convert (I.kappa_ice (SA, T));
      elsif Func = "sound_speed_ice" then
         return Convert (I.sound_speed_ice (SA, T));
      elsif Func = "adiabatic_lapse_rate_ice" then
         return Convert (I.adiabatic_lapse_rate_ice (SA, T));
      elsif Func = "pressure_coefficient_ice" then
         return Convert (I.pressure_coefficient_ice (SA, T));
      elsif Func = "helmholtz_energy_ice" then
         return Convert (I.helmholtz_energy_ice (SA, T));
      elsif Func = "chem_potential_water_ice" then
         return Convert (I.chem_potential_water_ice (SA, T));
      elsif Func = "t_from_pt0_ice" then
         return Convert (I.t_from_pt0_ice (SA, T));
      elsif Func = "pt_from_t_ice" then
         return Convert (I.pt_from_t_ice (SA, T, P));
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
