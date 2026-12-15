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
end Ricemath_Teos10.Numerics.Ct_Props;
