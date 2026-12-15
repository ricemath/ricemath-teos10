generic
package Ricemath_Teos10.Numerics.Energy with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Errors list input names in order: Invalid_Input for a bad input;
   --  No_Value for a nonfinite result.
   --  Inputs: SA in g/kg, T in degrees C, P in sea dbar.
   --  -g_t; J/(kg K); errors sa/t/p, nonfinite.
   function Entropy_T (SA, T, P : Real) return Result;
   --  g - (T0+t) g_t; J/kg; errors sa/t/p, nonfinite.
   function Enthalpy_T (SA, T, P : Real) return Result;
   --  g - (T0+t) g_t - (P0+10000p) g_p; J/kg; errors sa/t/p, nonfinite.
   function Internal_Energy_T (SA, T, P : Real) return Result;
   --  -(T0+t) g_tt; J/(kg K); errors sa/t/p, nonfinite.
   function Cp_T (SA, T, P : Real) return Result;
end Ricemath_Teos10.Numerics.Energy;
