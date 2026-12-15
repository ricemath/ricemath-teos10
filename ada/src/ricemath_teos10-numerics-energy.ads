generic
package Ricemath_Teos10.Numerics.Energy with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Inputs: SA in g/kg, T in degrees C, P in sea dbar.
   --  -g_t, in J/(kg K).
   --  Errors: Invalid_Input for sa, t, p in order; No_Value if nonfinite.
   function Entropy_T (SA, T, P : Real) return Result;
   --  g - (T0+t) g_t, in J/kg.
   --  Errors: Invalid_Input for sa, t, p in order; No_Value if nonfinite.
   function Enthalpy_T (SA, T, P : Real) return Result;
   --  g - (T0+t) g_t - (P0+10000p) g_p, in J/kg.
   --  Errors: Invalid_Input for sa, t, p in order; No_Value if nonfinite.
   function Internal_Energy_T (SA, T, P : Real) return Result;
   --  -(T0+t) g_tt, in J/(kg K).
   --  Errors: Invalid_Input for sa, t, p in order; No_Value if nonfinite.
   function Cp_T (SA, T, P : Real) return Result;
end Ricemath_Teos10.Numerics.Energy;
