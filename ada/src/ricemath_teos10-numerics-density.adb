with Ricemath_Teos10.Numerics.Sw_Uncertain;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Properties;

package body Ricemath_Teos10.Numerics.Density
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package G is new Ricemath_Teos10.Numerics.Gibbs;
   package W is new Sw_Uncertain (G.Gibbs_Unchecked);
   package K is new Properties (G.Gibbs_Unchecked);
   function Rho_T (SA, T, P : Real) return Result
   is (K.Eval (K.Rho, SA, T, P));
   function Specvol_T (SA, T, P : Real) return Result
   is (K.Eval (K.V, SA, T, P));
   function Alpha_Wrt_T (SA, T, P : Real) return Result
   is (K.Eval (K.Alpha, SA, T, P));
   function Beta_Const_T (SA, T, P : Real) return Result
   is (K.Eval (K.Beta, SA, T, P));
   function Kappa_T (SA, T, P : Real) return Result
   is (K.Eval (K.Ks, SA, T, P));
   function Kappa_Const_T (SA, T, P : Real) return Result
   is (K.Eval (K.Kt, SA, T, P));
   function Sound_Speed_T (SA, T, P : Real) return Result
   is (K.Eval (K.C, SA, T, P));
   function Alpha_Wrt_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (W.Eval
         (W.Alpha, Alpha_Wrt_T (SA.Value, T.Value, P.Value), SA, T, P, R));
   function Beta_Const_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (W.Eval
         (W.Beta_Const,
          Beta_Const_T (SA.Value, T.Value, P.Value),
          SA,
          T,
          P,
          R));
   function Kappa_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (W.Eval (W.Kappa, Kappa_T (SA.Value, T.Value, P.Value), SA, T, P, R));
   function Kappa_Const_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (W.Eval
         (W.Kappa_Const,
          Kappa_Const_T (SA.Value, T.Value, P.Value),
          SA,
          T,
          P,
          R));
   function Rho_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (W.Eval (W.Rho, Rho_T (SA.Value, T.Value, P.Value), SA, T, P, R));
   function Specvol_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (W.Eval
         (W.Specvol, Specvol_T (SA.Value, T.Value, P.Value), SA, T, P, R));
   function Sound_Speed_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (W.Eval
         (W.Sound_Speed,
          Sound_Speed_T (SA.Value, T.Value, P.Value),
          SA,
          T,
          P,
          R));
end Ricemath_Teos10.Numerics.Density;
