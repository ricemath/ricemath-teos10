generic
package Ricemath_Teos10.Numerics.Geostrophy with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   type Vector is array (Positive range <>) of Real;

   --  2 omega sin (lat), omega = 7.292115e-5 1/s; sine in binary64.
   --  Lat degrees, in [-90, 90]; result 1/s.
   --  Invalid_Input: "lat". No_Value: nonfinite result.
   function Coriolis (Lat : Real) return Result;

   --  Dynamic height anomaly of a profile by the trapezoid rule on
   --  Specvol_Anom_Standard, zero at P_Ref (linear in between); m^2/s^2.
   --  SA g/kg, CT degrees C, P and P_Ref dbar, P strictly increasing.
   --  Invalid_Input: "sa" (fewer than two), "ct", "p", "p_ref", "out"
   --  (lengths), then each level (sa, ct, p), "p" when not increasing,
   --  "p_ref" when outside the range. No_Value: nonfinite result.
   function Geo_Strf_Dyn_Height_Trapz
     (SA, CT, P : Vector; P_Ref : Real; Strf : in out Vector) return Result;

   --  Dyn_Height + Dbar_To_Pa P Specvol_Anom_Standard; m^2/s^2.
   --  Errors as Geo_Strf_Dyn_Height_Trapz.
   function Geo_Strf_Montgomery_Trapz
     (SA, CT, P : Vector; P_Ref : Real; Strf : in out Vector) return Result;

   --  (strf_b - strf_a) / (f distance); m/s, f = Coriolis (lat).
   --  Invalid_Input: "strf_a", "strf_b", "distance" (not positive), then
   --  "lat" (also when f is 0). No_Value: nonfinite result.
   function Geostrophic_Velocity
     (Strf_A, Strf_B, Distance, Lat : Real) return Result;
end Ricemath_Teos10.Numerics.Geostrophy;
