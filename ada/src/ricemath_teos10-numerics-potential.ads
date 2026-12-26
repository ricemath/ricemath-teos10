generic
package Ricemath_Teos10.Numerics.Potential with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Solve g_t(SA, x, P_Ref) = g_t(SA, T, P) for x by Newton from x = T.
   --  Units: SA g/kg, T degrees C, P and P_Ref sea dbar; result degrees C.
   --  Invalid_Input checks sa, t, p, p_ref in order; No_Value if the
   --  result is not finite; No_Convergence after a failed Newton solve.
   function Pt_From_T (SA, T, P, P_Ref : Real) return Result;
   --  Pt_From_T at reference pressure 0; degrees C; errors sa, t, p.
   function Pt0_From_T (SA, T, P : Real) return Result;
   --  Uncertain form: one Measured for each input and an optional
   --  correlation matrix. Value bits as Pt0_From_T; the gradient is per
   --  g/kg, per degree C and per dbar (entropy conservation). SA = 0 with
   --  an SA std_dev above 0 gives the seam error.
   function Pt0_From_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   --  Uncertain form with a Measured P_Ref, not correlated with the
   --  others; R is the matrix of SA, T and P. Value bits as Pt_From_T; the
   --  gradient (SA, T, P, P_Ref) is per g/kg, degree C and dbar. SA = 0 with
   --  an SA std_dev above 0 gives the seam error.
   function Pt_From_T
     (SA, T, P, P_Ref : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
end Ricemath_Teos10.Numerics.Potential;
