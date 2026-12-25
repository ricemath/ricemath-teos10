generic
package Ricemath_Teos10.Numerics.Ct_Props with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  SA g/kg, CT degrees C, P dbar; checks sa >= 0, finite ct, p >= 0.
   --  Invalid_Input names the first failed input; Beta checks sa > 0 first.
   --  Conversion: No_Convergence or No_Value; nonfinite result: No_Value.
   --  pt = Pt_From_Ct; t = Pt_From_T (sa, pt, 0, p); g at (sa,t,p).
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
   --  Salinity g/kg with Rho (sa, ct, p) = Rho_In; Newton from SSO (restart
   --  from a density secant start when the first run gives No_Value).
   --  Errors: rho (positive), ct, p; No_Value for a negative root or rho
   --  below the pure-water density; rho equal to it gives 0.
   function Sa_From_Rho (Rho_In, CT, P : Real) return Result;
   --  Conservative Temperature of maximum density in [-5, 10] degrees C by
   --  bisection on Alpha = 0. Errors: sa, p; No_Value if not bracketed.
   function Ct_Maxdensity (SA, P : Real) return Result;
   --  Uncertain forms: one Measured for each input and an optional
   --  correlation matrix of (SA, CT, P). The value is the plain result.
   function Rho
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Specvol
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Alpha
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Beta
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Sound_Speed
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Enthalpy
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Internal_Energy
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Kappa
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Alpha_On_Beta
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Specvol_Anom_Standard
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Dynamic_Enthalpy
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   --  Two inputs (SA, CT) with correlation R; the gradient has 2 entries.
   function Sigma0 (SA, CT : Measured; R : Real := 0.0) return Measured_Result;
   function Sigma1 (SA, CT : Measured; R : Real := 0.0) return Measured_Result;
   function Sigma2 (SA, CT : Measured; R : Real := 0.0) return Measured_Result;
   function Sigma3 (SA, CT : Measured; R : Real := 0.0) return Measured_Result;
   function Sigma4 (SA, CT : Measured; R : Real := 0.0) return Measured_Result;
   --  Uncertain forms of Sa_From_Rho (density, CT, P; matrix R) and of
   --  Ct_Maxdensity (SA, P; correlation Rho). Value bits as the plain call;
   --  the gradient is the implicit derivative of the root. Sa_From_Rho
   --  near_limit can name rho or p. Ct_Maxdensity at SA = 0 with an SA
   --  std_dev above 0 gives the seam error.
   function Sa_From_Rho
     (Rho_In, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Ct_Maxdensity
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result;
end Ricemath_Teos10.Numerics.Ct_Props;
