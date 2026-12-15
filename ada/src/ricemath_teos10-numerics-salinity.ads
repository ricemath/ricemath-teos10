generic
package Ricemath_Teos10.Numerics.Salinity with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Invalid_Input names the first bad input; No_Value means nonfinite or
   --  a negative salinity. Salinities are in g/kg; SP has no unit.
   --  SR = UPS * SP; sp >= 0.
   function Sr_From_Sp (SP : Real) return Result;
   --  SP = SR / UPS; sr >= 0.
   function Sp_From_Sr (SR : Real) return Result;
   --  SA = UPS * SP + delta_sa; checks sp, delta_sa; No_Value if SA < 0.
   function Sa_From_Sp (SP, Delta_SA : Real) return Result;
   --  SP = (SA - delta_sa) / UPS; checks sa, delta_sa; No_Value if < 0.
   function Sp_From_Sa (SA, Delta_SA : Real) return Result;
end Ricemath_Teos10.Numerics.Salinity;
