with Replay_Support;

generic
   type Real is digits <>;
package Replay_Evals with SPARK_Mode => Off is
   --  These registries also enumerate every function for fixture replay.
   type State_Function is
     (Chem_Potential_Water_T,
      Chem_Potential_Relative_T,
      Dilution_Coefficient_T,
      Rho_T,
      Specvol_T,
      Alpha_Wrt_T,
      Beta_Const_T,
      Kappa_T,
      Kappa_Const_T,
      Sound_Speed_T,
      Entropy_T,
      Enthalpy_T,
      Internal_Energy_T,
      Cp_T);
   type Ct_Function is (Rho, Specvol, Alpha, Beta, Sound_Speed, Sigma0);
   type Ct_Extra_Function is
     (Sigma1,
      Sigma2,
      Sigma3,
      Sigma4,
      Enthalpy,
      Internal_Energy,
      Kappa,
      Alpha_On_Beta);
   type Ct_Difference_Function is (Specvol_Anom_Standard, Dynamic_Enthalpy);
   type Ice_Function is
     (Rho_Ice,
      Entropy_Ice,
      Enthalpy_Ice,
      Internal_Energy_Ice,
      Cp_Ice,
      Specvol_Ice,
      Alpha_Wrt_T_Ice,
      Kappa_T_Ice,
      Pt0_From_T_Ice,
      Kappa_Ice,
      Sound_Speed_Ice,
      Adiabatic_Lapse_Rate_Ice,
      Pressure_Coefficient_Ice,
      Helmholtz_Energy_Ice,
      Chem_Potential_Water_Ice,
      T_From_Pt0_Ice);
   --  Test code: it calls the functions by name and converts results.
   function Eval
     (Func : String; Variant : String; Args : Replay_Support.Arg_Array)
      return Replay_Support.Outcome;
end Replay_Evals;
