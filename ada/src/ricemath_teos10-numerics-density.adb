with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Properties;

package body Ricemath_Teos10.Numerics.Density
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package G is new Ricemath_Teos10.Numerics.Gibbs;
   package K is new Properties (G.Gibbs_Unchecked);
   function Rho_T (SA, T, P : Real) return Result
   is (K.Eval (K.Density, SA, T, P));
   function Specvol_T (SA, T, P : Real) return Result
   is (K.Eval (K.Volume, SA, T, P));
   function Alpha_Wrt_T (SA, T, P : Real) return Result
   is (K.Eval (K.Expansion, SA, T, P));
   function Beta_Const_T (SA, T, P : Real) return Result
   is (K.Eval (K.Contraction, SA, T, P));
   function Kappa_T (SA, T, P : Real) return Result
   is (K.Eval (K.Isentropic, SA, T, P));
   function Kappa_Const_T (SA, T, P : Real) return Result
   is (K.Eval (K.Isothermal, SA, T, P));
   function Sound_Speed_T (SA, T, P : Real) return Result
   is (K.Eval (K.Sound, SA, T, P));
end Ricemath_Teos10.Numerics.Density;
