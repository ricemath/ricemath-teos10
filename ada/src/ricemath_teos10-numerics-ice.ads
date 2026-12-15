generic
package Ricemath_Teos10.Numerics.Ice with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Errors list input names in order: Invalid_Input for a bad input;
   --  No_Value for a nonfinite result.
   --  Inputs: T in degrees C, P in sea dbar. Derivatives are per K and Pa.
   --  g = g0(d) - s0 tt tau + tt Re(r1 F(t1,tau) + r2(d) F(t2,tau)).
   --  Units: J/kg/K^Nt/Pa^Np. Errors: Invalid_Input order, then t, p;
   --  No_Value for a nonfinite result.
   function Gibbs_Ice (Nt, Np : Natural; T, P : Real) return Result;
   --  Same formula without checks; orders and inputs must be valid.
   function Gibbs_Ice_Unchecked (Nt, Np : Natural; T, P : Real) return Real;
   --  1/g_p; kg/m^3; errors t/p, nonfinite.
   function Rho_Ice (T, P : Real) return Result;
   --  -g_t; J/(kg K); errors t/p, nonfinite.
   function Entropy_Ice (T, P : Real) return Result;
   --  g-(T0+t)g_t; J/kg; errors t/p, nonfinite.
   function Enthalpy_Ice (T, P : Real) return Result;
   --  h-(P0+10000p)g_p; J/kg; errors t/p, nonfinite.
   function Internal_Energy_Ice (T, P : Real) return Result;
   --  -(T0+t)g_tt; J/(kg K); errors t/p, nonfinite.
   function Cp_Ice (T, P : Real) return Result;
   --  g_p; m^3/kg; errors t/p, nonfinite.
   function Specvol_Ice (T, P : Real) return Result;
   --  g_tp/g_p; 1/K; errors t/p, nonfinite.
   function Alpha_Wrt_T_Ice (T, P : Real) return Result;
   --  -g_pp/g_p; 1/Pa; errors t/p, nonfinite.
   function Kappa_T_Ice (T, P : Real) return Result;
   --  (g_tp^2-g_tt*g_pp)/(g_p*g_tt); 1/Pa; errors t/p, nonfinite.
   function Kappa_Ice (T, P : Real) return Result;
   --  g_p sqrt(g_tt/(g_tp^2-g_tt*g_pp)); m/s; errors t/p, nonfinite.
   function Sound_Speed_Ice (T, P : Real) return Result;
   --  -g_tp/g_tt; K/Pa; errors t/p, nonfinite.
   function Adiabatic_Lapse_Rate_Ice (T, P : Real) return Result;
   --  -g_tp/g_pp; Pa/K; errors t/p, nonfinite.
   function Pressure_Coefficient_Ice (T, P : Real) return Result;
   --  g-(P0+10000p)g_p; J/kg; errors t/p, nonfinite.
   function Helmholtz_Energy_Ice (T, P : Real) return Result;
   --  g; J/kg; errors t/p, nonfinite.
   function Chem_Potential_Water_Ice (T, P : Real) return Result;
   --  Solve g_t(x, P_Ref) = g_t(t, p), in degrees C, by Newton steps.
   --  Errors: Invalid_Input for t, p, p_ref; No_Value if nonfinite;
   --  No_Convergence if the Newton stop rule fails in 50 steps.
   function Pt_From_T_Ice (T, P, P_Ref : Real) return Result;
   --  Both conversions below also return No_Convergence on failed iteration.
   --  Pt0 is checked with the input name t.
   --  Solve g_t(x, 0) = g_t(t, p); degrees C; errors t/p, nonfinite.
   function Pt0_From_T_Ice (T, P : Real) return Result;
   --  Solve g_t(x, p) = g_t(pt0, 0); degrees C; errors t/p, nonfinite.
   function T_From_Pt0_Ice (Pt0, P : Real) return Result;
end Ricemath_Teos10.Numerics.Ice;
