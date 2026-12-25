generic
package Ricemath_Teos10.Numerics.Density with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Every function checks the state first. Errors: Invalid_Input "sa",
   --  "t", "p"; No_Value if the result is not finite. SA in g/kg, T in
   --  degrees C, P in dbar (sea pressure). g_xy are Gibbs derivatives
   --  (per Pa for p).

   --  rho = 1 / g_p. Units: kg/m^3.
   function Rho_T (SA, T, P : Real) return Result;
   --  v = g_p. Units: m^3/kg.
   function Specvol_T (SA, T, P : Real) return Result;
   --  alpha = g_tp / g_p. Units: 1/K.
   function Alpha_Wrt_T (SA, T, P : Real) return Result;
   --  beta = -g_sp / g_p. Units: kg/g. Needs SA > 0 (Invalid_Input "sa").
   function Beta_Const_T (SA, T, P : Real) return Result;
   --  kappa = (g_tp^2 - g_tt g_pp) / (g_p g_tt). Units: 1/Pa.
   function Kappa_T (SA, T, P : Real) return Result;
   --  kappa_t = -g_pp / g_p. Units: 1/Pa.
   function Kappa_Const_T (SA, T, P : Real) return Result;
   --  c = g_p sqrt (g_tt / (g_tp^2 - g_tt g_pp)). Units: m/s.
   function Sound_Speed_T (SA, T, P : Real) return Result;
   --  Uncertain forms: one Measured for each input and an optional
   --  correlation matrix of (SA, T, P). The value is the plain result.
   function Alpha_Wrt_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Beta_Const_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Kappa_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Kappa_Const_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Rho_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Specvol_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Sound_Speed_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
end Ricemath_Teos10.Numerics.Density;
