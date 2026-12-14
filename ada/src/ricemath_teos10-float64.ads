pragma SPARK_Mode (Off);
with Ricemath_Teos10.Numerics;

--  Floating-point constants use binary64 conversion, outside SPARK.

package Ricemath_Teos10.Float64 is new Ricemath_Teos10.Numerics (Long_Float);
