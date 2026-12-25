generic
package Ricemath_Teos10.Numerics.Chemical with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Every function checks the state first. Errors: Invalid_Input "sa",
   --  "t", "p"; No_Value if the result is not finite. SA in g/kg, T in
   --  degrees C, P in dbar (sea pressure).

   --  mu_w = (g - SA g_s) / 1000 (SA = 0: g / 1000). Units: J/g.
   function Chem_Potential_Water_T (SA, T, P : Real) return Result;

   --  mu_rel = g_s. Units: J/g. Needs SA > 0 (Invalid_Input "sa").
   function Chem_Potential_Relative_T (SA, T, P : Real) return Result;

   --  Dilution coefficient = SA g_ss. Units: J/g. Needs SA > 0.
   function Dilution_Coefficient_T (SA, T, P : Real) return Result;
   --  Uncertain forms: one Measured for each input and an optional
   --  correlation matrix of (SA, T, P). The value is the plain result.
   function Chem_Potential_Water_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Chem_Potential_Relative_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Dilution_Coefficient_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
end Ricemath_Teos10.Numerics.Chemical;
