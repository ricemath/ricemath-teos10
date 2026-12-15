generic
package Ricemath_Teos10.Numerics.Ct_Props with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Inputs: SA g/kg, CT degrees C, P sea dbar. Checks: sa >= 0,
   --  finite ct, p >= 0, in that order (Invalid_Input with input name).
   --  Beta requires positive sa before ct and p checks. Temperature
   --  conversion can return No_Convergence or No_Value; all functions
   --  return No_Value for a nonfinite result. Derivatives use in-situ t
   --  from pt = Pt_From_Ct and t = Pt_From_T (sa, pt, 0, p).
   --  1 / g_p; kg/m^3; errors as above.
   function Rho (SA, CT, P : Real) return Result;
   --  g_p; m^3/kg; errors as above.
   function Specvol (SA, CT, P : Real) return Result;
   --  -g_tp CP0 / (g_p (T0+pt) g_tt); 1/K; errors as above.
   function Alpha (SA, CT, P : Real) return Result;
   --  -(g_sp + g_tp dt) / g_p; kg/g; errors as above, sa > 0.
   --  dt = (g_s(sa,pt,0)/(T0+pt) - g_st) / g_tt.
   function Beta (SA, CT, P : Real) return Result;
   --  g_p sqrt (g_tt / (g_tp*g_tp - g_tt*g_pp)); m/s; errors as above.
   function Sound_Speed (SA, CT, P : Real) return Result;
   --  Rho (sa, ct, 0) - 1000; kg/m^3; errors sa, ct and solve/result.
   function Sigma0 (SA, CT : Real) return Result;
   --  Rho (sa, ct, 1000) - 1000; kg/m^3. Errors as Sigma0.
   function Sigma1 (SA, CT : Real) return Result;
   --  Rho (sa, ct, 2000) - 1000; kg/m^3. Errors as Sigma0.
   function Sigma2 (SA, CT : Real) return Result;
   --  Rho (sa, ct, 3000) - 1000; kg/m^3. Errors as Sigma0.
   function Sigma3 (SA, CT : Real) return Result;
   --  Rho (sa, ct, 4000) - 1000; kg/m^3. Errors as Sigma0.
   function Sigma4 (SA, CT : Real) return Result;
   --  g - (T0+t) g_t at t = T_From_Ct; J/kg; errors as Rho.
   function Enthalpy (SA, CT, P : Real) return Result;
   --  Enthalpy - (P0 + Dbar_To_Pa*p) g_p; J/kg; errors as Rho.
   function Internal_Energy (SA, CT, P : Real) return Result;
   --  (g_tp*g_tp - g_tt*g_pp) / (g_p*g_tt); 1/Pa; errors as Rho.
   function Kappa (SA, CT, P : Real) return Result;
   --  Alpha / Beta; (g/kg)/K. Checks sa, ct, p before positive sa.
   --  Other errors as Rho; zero sa gives Invalid_Input "sa".
   function Alpha_On_Beta (SA, CT, P : Real) return Result;
   --  Specvol (sa,ct,p) - Specvol (SSO,0,p); m^3/kg; errors as Rho.
   function Specvol_Anom_Standard (SA, CT, P : Real) return Result;
   --  Enthalpy - CP0*ct; J/kg; errors as Rho.
   function Dynamic_Enthalpy (SA, CT, P : Real) return Result;
end Ricemath_Teos10.Numerics.Ct_Props;
