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
   --  Freezing temperature of air-saturated seawater, degrees C. The
   --  air lowering is the line through 2.4 mK at SA 0 and 1.9 mK at SA
   --  35.16504 g/kg (TEOS-10 manual 3.33), times Saturation_Fraction (0 to
   --  1). Invalid_Input checks sa, p, saturation_fraction in this order.
   --  Fraction 0 gives T_Freezing.
   function T_Freezing_Air (SA, P, Saturation_Fraction : Real) return Result;
   --  Ct_From_T (sa, T_Freezing_Air (sa, p, f), p); degrees C.
   --  Fraction 0 gives Ct_Freezing. Errors as T_Freezing_Air.
   function Ct_Freezing_Air
     (SA, P, Saturation_Fraction : Real) return Result;
end Ricemath_Teos10.Numerics.Freezing;
