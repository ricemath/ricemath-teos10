with Ada.Characters.Handling;
with Ricemath_Teos10.Numerics.Ct_Props;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Chemical;
with Ricemath_Teos10.Numerics.Density;
with Ricemath_Teos10.Numerics.Energy;
with Ricemath_Teos10.Numerics.Ice;
with Ricemath_Teos10.Numerics.Potential;
with Ricemath_Teos10.Numerics.Salinity;
with Ricemath_Teos10.Numerics.Conservative;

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
   package Pt is new N.Potential;
   package Sal is new N.Salinity;
   package Con is new N.Conservative;
   package Ct is new N.Ct_Props;
   function Convert (R : N.Result) return Outcome;
   function Convert (R : N.Result) return Outcome is
   begin
      case R.Kind is
         when Ok            =>
            return (Ok, 0, Long_Float (R.Value), "");

         when Invalid_Input =>
            return (Invalid_Input, R.Failure.Name'Length, 0.0, R.Failure.Name);

         when others        =>
            return (R.Kind, 0, 0.0, "");
      end case;
   end Convert;
   function Digit (Variant : String; Pos : Positive) return Natural
   is (Character'Pos (Variant (Variant'First + Pos - 1))
       - Character'Pos ('0'));
   type State_Call is access function (SA, T, P : Real) return N.Result;
   type Ice_Call is access function (T, P : Real) return N.Result;
   States    : constant array (State_Function) of State_Call :=
     [C.Chem_Potential_Water_T'Access,
      C.Chem_Potential_Relative_T'Access,
      C.Dilution_Coefficient_T'Access,
      D.Rho_T'Access,
      D.Specvol_T'Access,
      D.Alpha_Wrt_T'Access,
      D.Beta_Const_T'Access,
      D.Kappa_T'Access,
      D.Kappa_Const_T'Access,
      D.Sound_Speed_T'Access,
      E.Entropy_T'Access,
      E.Enthalpy_T'Access,
      E.Internal_Energy_T'Access,
      E.Cp_T'Access];
   Ices      : constant array (Ice_Function) of Ice_Call :=
     [I.Rho_Ice'Access,
      I.Entropy_Ice'Access,
      I.Enthalpy_Ice'Access,
      I.Internal_Energy_Ice'Access,
      I.Cp_Ice'Access,
      I.Specvol_Ice'Access,
      I.Alpha_Wrt_T_Ice'Access,
      I.Kappa_T_Ice'Access,
      I.Pt0_From_T_Ice'Access,
      I.Kappa_Ice'Access,
      I.Sound_Speed_Ice'Access,
      I.Adiabatic_Lapse_Rate_Ice'Access,
      I.Pressure_Coefficient_Ice'Access,
      I.Helmholtz_Energy_Ice'Access,
      I.Chem_Potential_Water_Ice'Access,
      I.T_From_Pt0_Ice'Access];
   Ct_States :
     constant array (Ct_Function range Rho .. Sound_Speed) of State_Call :=
       [Ct.Rho'Access,
        Ct.Specvol'Access,
        Ct.Alpha'Access,
        Ct.Beta'Access,
        Ct.Sound_Speed'Access];
   type Sigma_Call is access function (SA, CT : Real) return N.Result;
   Sigmas    :
     constant array (Ct_Function range Sigma0 .. Sigma4) of Sigma_Call :=
       [Ct.Sigma0'Access,
        Ct.Sigma1'Access,
        Ct.Sigma2'Access,
        Ct.Sigma3'Access,
        Ct.Sigma4'Access];
   Ct_Extras :
     constant array (Ct_Function range Enthalpy .. Dynamic_Enthalpy)
     of State_Call :=
       [Ct.Enthalpy'Access,
        Ct.Internal_Energy'Access,
        Ct.Kappa'Access,
        Ct.Alpha_On_Beta'Access,
        Ct.Specvol_Anom_Standard'Access,
        Ct.Dynamic_Enthalpy'Access];
   function Eval
     (Func : String; Variant : String; Args : Arg_Array) return Outcome
   is
      A : constant Real := Real (Args (1));
      B : constant Real := Real (Args (2));
      C : constant Real := Real (Args (3));
      function O (Pos : Positive) return Natural
      is (Digit (Variant, Pos));
   begin
      for F in Ct_Function loop
         if F'Image = Ada.Characters.Handling.To_Upper (Func) then
            case F is
               when Rho .. Sound_Speed =>
                  return Convert (Ct_States (F) (A, B, C));

               when Sigma0 .. Sigma4   =>
                  return Convert (Sigmas (F) (A, B));

               when others             =>
                  return Convert (Ct_Extras (F) (A, B, C));
            end case;
         end if;
      end loop;
      if Func = "pt_from_t" then
         return Convert (Pt.Pt_From_T (A, B, C, Real (Args (4))));
      elsif Func = "pt0_from_t" then
         return Convert (Pt.Pt0_From_T (A, B, C));
      elsif Func = "sr_from_sp" then
         return Convert (Sal.Sr_From_Sp (A));
      elsif Func = "sp_from_sr" then
         return Convert (Sal.Sp_From_Sr (A));
      elsif Func = "sa_from_sp" then
         return Convert (Sal.Sa_From_Sp (A, B));
      elsif Func = "sp_from_sa" then
         return Convert (Sal.Sp_From_Sa (A, B));
      elsif Func = "ct_from_pt" then
         return Convert (Con.Ct_From_Pt (A, B));
      elsif Func = "pot_enthalpy_from_pt" then
         return Convert (Con.Pot_Enthalpy_From_Pt (A, B));
      elsif Func = "pt_from_ct" then
         return Convert (Con.Pt_From_Ct (A, B));
      elsif Func = "ct_from_t" then
         return Convert (Con.Ct_From_T (A, B, C));
      elsif Func = "t_from_ct" then
         return Convert (Con.T_From_Ct (A, B, C));
      elsif Func = "gibbs" then
         return Convert (G.Gibbs (O (1), O (3), O (5), A, B, C));
      elsif Func = "gibbs_ice" then
         return Convert (I.Gibbs_Ice (O (1), O (3), A, B));
      elsif Func = "pt_from_t_ice" then
         return Convert (I.Pt_From_T_Ice (A, B, C));
      elsif Func'Length >= 4
        and then Func (Func'Last - 3 .. Func'Last) = "_ice"
      then
         return Convert (Ices (Ice_Function'Value (Func)) (A, B));
      end if;
      return Convert (States (State_Function'Value (Func)) (A, B, C));
   end Eval;
end Replay_Evals;
