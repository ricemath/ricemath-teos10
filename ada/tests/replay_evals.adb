with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Chemical;
with Ricemath_Teos10.Numerics.Density;

package body Replay_Evals
  with SPARK_Mode => Off
is
   use Replay_Support;
   use Ricemath_Teos10;

   package N is new Ricemath_Teos10.Numerics (Real);
   package G is new N.Gibbs;
   package C is new N.Chemical;
   package D is new N.Density;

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
