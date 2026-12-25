generic
package Ricemath_Teos10.Numerics.Geostrophy with SPARK_Mode => Off is
   type Vector is array (Positive range <>) of Real;

   --  2 omega sin (lat), omega = 7.292115e-5 1/s; lat in [-90, 90] degrees.
   function Coriolis (Lat : Real) return Result;

   --  Uncertain form: Lat as Measured (degrees). The gradient holds one
   --  value, 2 omega cos (lat) pi / 180. The note near_limit: lat is set
   --  when |lat| + 2 std_dev passes 90. The value is the plain result.
   function Coriolis (Lat : Measured) return Measured_Result;

   --  Dynamic height anomaly by the trapezoid rule on Specvol_Anom_Standard,
   --  zero at P_Ref (linear in between); m^2/s^2. P in dbar, increasing.
   function Geo_Strf_Dyn_Height_Trapz
     (SA, CT, P : Vector; P_Ref : Real; Strf : in out Vector) return Result;

   --  Dyn_Height + Dbar_To_Pa P Specvol_Anom_Standard; m^2/s^2.
   function Geo_Strf_Montgomery_Trapz
     (SA, CT, P : Vector; P_Ref : Real; Strf : in out Vector) return Result;

   --  (strf_b - strf_a) / (f distance); m/s, f = Coriolis (lat).
   function Geostrophic_Velocity
     (Strf_A, Strf_B, Distance, Lat : Real) return Result;
   --  Uncertain form: one Measured for each input and an optional
   --  correlation matrix of the four inputs in argument order. The
   --  gradient holds four derivatives. The note near_limit names lat when
   --  |lat| + 2 std_dev passes 90, else distance when distance - 2 std_dev
   --  is below 0. The value is the plain result.
   subtype Correlation_4 is Correlation (1 .. 4, 1 .. 4);
   Independent_4 : constant Correlation_4 := Identity (4);
   function Geostrophic_Velocity
     (Strf_A, Strf_B, Distance, Lat : Measured;
      R                             : Correlation_4 := Independent_4)
      return Measured_Result;
end Ricemath_Teos10.Numerics.Geostrophy;
