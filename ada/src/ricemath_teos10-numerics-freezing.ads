generic
package Ricemath_Teos10.Numerics.Freezing with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Root of g - sa g_s - gi = 0 (Newton from 0); degrees C (ITS-90).
   --  SA g/kg, P dbar. Invalid_Input checks sa then p.
   --  No_Convergence: zero or nonfinite step, or no stop in 50 steps.
   --  No_Value: nonfinite result. Air-free water.
   function T_Freezing (SA, P : Real) return Result;
   --  Ct_From_T (sa, T_Freezing (sa, p), p); degrees C.
   --  Errors as T_Freezing; conversion errors pass through.
   function Ct_Freezing (SA, P : Real) return Result;
end Ricemath_Teos10.Numerics.Freezing;
