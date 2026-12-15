generic
package Ricemath_Teos10.Numerics.Ice with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Inputs: T in degrees C, P in sea dbar. Derivatives are per K and Pa.
   --  g = g0(d) - s0 tt tau + tt Re(r1 F(t1,tau) + r2(d) F(t2,tau)).
   --  Units: J/kg/K^Nt/Pa^Np. Errors: Invalid_Input order, then t, p;
   --  No_Value for a nonfinite result.
   function Gibbs_Ice (Nt, Np : Natural; T, P : Real) return Result;
   --  Same formula without checks; orders and inputs must be valid.
   function Gibbs_Ice_Unchecked (Nt, Np : Natural; T, P : Real) return Real;
   --  1/g_p, in kg/m^3.
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Rho_Ice (T, P : Real) return Result;
   --  -g_t, in J/(kg K).
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Entropy_Ice (T, P : Real) return Result;
   --  g-(T0+t)g_t, in J/kg.
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Enthalpy_Ice (T, P : Real) return Result;
   --  h-(P0+10000p)g_p, in J/kg.
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Internal_Energy_Ice (T, P : Real) return Result;
   --  -(T0+t)g_tt, in J/(kg K).
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Cp_Ice (T, P : Real) return Result;
   --  g_p, in m^3/kg.
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Specvol_Ice (T, P : Real) return Result;
   --  g_tp/g_p, in 1/K.
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Alpha_Wrt_T_Ice (T, P : Real) return Result;
   --  -g_pp/g_p, in 1/Pa.
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Kappa_T_Ice (T, P : Real) return Result;
   --  (g_tp^2-g_tt*g_pp)/(g_p*g_tt), in 1/Pa.
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Kappa_Ice (T, P : Real) return Result;
   --  g_p sqrt(g_tt/(g_tp^2-g_tt*g_pp)), in m/s.
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Sound_Speed_Ice (T, P : Real) return Result;
   --  -g_tp/g_tt, in K/Pa.
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Adiabatic_Lapse_Rate_Ice (T, P : Real) return Result;
   --  -g_tp/g_pp, in Pa/K.
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Pressure_Coefficient_Ice (T, P : Real) return Result;
   --  g-(P0+10000p)g_p, in J/kg.
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Helmholtz_Energy_Ice (T, P : Real) return Result;
   --  g, in J/kg.
   --  Errors: Invalid_Input for t then p; No_Value if nonfinite.
   function Chem_Potential_Water_Ice (T, P : Real) return Result;
   --  Solve g_t(x, P_Ref) = g_t(t, p), in degrees C, by Newton steps.
   --  Errors: Invalid_Input for t, p, p_ref; No_Value if nonfinite;
   --  No_Convergence if the Newton stop rule fails in 50 steps.
   function Pt_From_T_Ice (T, P, P_Ref : Real) return Result;
   --  Solve g_t(x, 0) = g_t(t, p), in degrees C.
   --  Errors: Invalid_Input for t, p; No_Value; No_Convergence.
   function Pt0_From_T_Ice (T, P : Real) return Result;
   --  Solve g_t(x, p) = g_t(pt0, 0), in degrees C.
   --  Errors: Invalid_Input for t (Pt0), p; No_Value; No_Convergence.
   function T_From_Pt0_Ice (Pt0, P : Real) return Result;
end Ricemath_Teos10.Numerics.Ice;
