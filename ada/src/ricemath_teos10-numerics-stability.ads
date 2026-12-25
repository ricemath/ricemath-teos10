generic
package Ricemath_Teos10.Numerics.Stability with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   type Vector is array (Positive range <>) of Real;

   --  grav^2 rho (beta (sa2 - sa1) - alpha (ct2 - ct1))
   --    / (Dbar_To_Pa (p2 - p1)), with rho, alpha, beta at the midpoint.
   --  SA g/kg, CT degrees C, P sea dbar, Grav m/s^2; result 1/s^2.
   --  Invalid_Input: sa1, ct1, p1, sa2, ct2, p2, "p2" when p2 <= p1,
   --  then grav. Midpoint errors pass through. No_Value: nonfinite result.
   function N_Squared (SA1, CT1, P1, SA2, CT2, P2, Grav : Real) return Result;

   --  N_Squared for each neighbour pair; p_mid = (p[i] + p[i+1]) / 2 dbar.
   --  Invalid_Input: "sa" (fewer than two), "ct", "p", "n2", "p_mid".
   --  The first pair error stops it; earlier pairs stay written.
   function N_Squared_Profile
     (SA, CT, P : Vector; Grav : Real; N2, P_Mid : in out Vector)
      return Result;

   --  atan2 (alpha d_ct + beta d_sa, alpha d_ct - beta d_sa), degrees,
   --  d_ct = ct1 - ct2, d_sa = sa1 - sa2, alpha and beta at the midpoint.
   --  Invalid_Input as N_Squared without grav; No_Value: nonfinite result.
   function Turner_Angle (SA1, CT1, P1, SA2, CT2, P2 : Real) return Result;

   --  alpha d_ct / (beta d_sa), no unit. Errors as Turner_Angle;
   --  No_Value also when d_sa is zero.
   function Stability_Ratio (SA1, CT1, P1, SA2, CT2, P2 : Real) return Result;

   --  Turner angle (degrees) and ratio for each neighbour pair.
   --  Invalid_Input: "sa", "ct", "p", "tu", "rsubrho", "p_mid".
   function Turner_Profile
     (SA, CT, P : Vector; Tu, Rsubrho, P_Mid : in out Vector) return Result;

   --  9.780327 (1 + (5.2792e-3 + 2.32e-5 s) s) (1 - 2.26e-7 z), with
   --  s = sin^2 (lat) computed in binary64. Lat degrees, |lat| <= 90;
   --  Z m, finite and <= 0; result m/s^2. Invalid_Input: "lat", "z".
   --  No_Value: nonfinite result.
   function Grav (Lat, Z : Real) return Result;

   --  Uncertain forms: one Measured for each input and an optional
   --  correlation matrix of the inputs in argument order. The value is the
   --  plain result. The gradient holds one derivative for each input (per
   --  g/kg, per degree C and per dbar, per m/s^2 for grav). The variance
   --  uses the full gradient and the matrix. Turner_Angle gives No_Value
   --  where both density terms are zero (no single slope).
   subtype Correlation_2 is Correlation (1 .. 2, 1 .. 2);
   subtype Correlation_6 is Correlation (1 .. 6, 1 .. 6);
   subtype Correlation_7 is Correlation (1 .. 7, 1 .. 7);
   Independent_2 : constant Correlation_2 := Identity (2);
   Independent_6 : constant Correlation_6 := Identity (6);
   Independent_7 : constant Correlation_7 := Identity (7);
   function N_Squared
     (SA1, CT1, P1, SA2, CT2, P2, Grav : Measured;
      R                                : Correlation_7 := Independent_7)
      return Measured_Result;
   function Turner_Angle
     (SA1, CT1, P1, SA2, CT2, P2 : Measured;
      R                          : Correlation_6 := Independent_6)
      return Measured_Result;
   function Stability_Ratio
     (SA1, CT1, P1, SA2, CT2, P2 : Measured;
      R                          : Correlation_6 := Independent_6)
      return Measured_Result;
   --  The note near_limit: lat when |lat| + 2 std_dev passes 90, and
   --  near_limit: z when z + 2 std_dev passes 0.
   function Grav
     (Lat, Z : Measured; R : Correlation_2 := Independent_2)
      return Measured_Result;
end Ricemath_Teos10.Numerics.Stability;
