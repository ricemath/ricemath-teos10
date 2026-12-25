generic
package Ricemath_Teos10.Numerics.Ice with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  T is degrees C; P is sea dbar. Invalid_Input checks t then p;
   --  No_Value means a nonfinite result. Derivatives are per K and Pa.
   --  g = g0(d) - s0 tt tau + tt Re(r1 F(t1,tau) + r2(d) F(t2,tau)).
   --  J/kg/K^Nt/Pa^Np; Invalid_Input checks order before t and p.
   function Gibbs_Ice (Nt, Np : Natural; T, P : Real) return Result;
   --  Uncertain form: one Measured for T and P, correlation Rho of the two.
   --  The gradient uses the derivative of order Nt + Np + 1 (at most 3).
   function Gibbs_Ice
     (Nt, Np : Natural; T, P : Measured; Rho : Real := 0.0)
      return Measured_Result;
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
   --  Solve g_t(x,p_ref)=g_t(t,p); degrees C; checks t, p, p_ref.
   --  No_Value if nonfinite; No_Convergence after 50 failed Newton steps.
   function Pt_From_T_Ice (T, P, P_Ref : Real) return Result;
   --  Solve g_t(x, 0) = g_t(t, p); degrees C; errors t/p, nonfinite.
   function Pt0_From_T_Ice (T, P : Real) return Result;
   --  Solve g_t(x, p) = g_t(pt0, 0); degrees C; errors t/p, nonfinite.
   function T_From_Pt0_Ice (Pt0, P : Real) return Result;
   --  Uncertain overloads. Inputs T and P with std_dev; Rho is the
   --  correlation of T and P (0.0 when none). The gradient is per degree C
   --  and per dbar. The value has the bits of the plain call.
   --  Errors: "std_dev", "r", then the errors of the plain call.
   function Rho_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Specvol_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Entropy_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Enthalpy_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Internal_Energy_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Helmholtz_Energy_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Chem_Potential_Water_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Cp_Ice (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Alpha_Wrt_T_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Adiabatic_Lapse_Rate_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Kappa_T_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Kappa_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Sound_Speed_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Pressure_Coefficient_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   --  Uncertain forms of the root functions. Pt_From_T_Ice has one Measured
   --  for T, P and P_Ref and a correlation matrix; the others have a
   --  correlation Rho of the two inputs. The gradient is per degree C and
   --  per dbar, by the implicit derivative of g_t(x, p_ref) = g_t(t, p).
   function Pt_From_T_Ice
     (T, P, P_Ref : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Pt0_From_T_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function T_From_Pt0_Ice
     (Pt0, P : Measured; Rho : Real := 0.0) return Measured_Result;
end Ricemath_Teos10.Numerics.Ice;
