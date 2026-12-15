with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Solve;

package body Ricemath_Teos10.Numerics.Potential
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package G is new Ricemath_Teos10.Numerics.Gibbs;

   function Pt_From_T (SA, T, P, P_Ref : Real) return Result is
      Check  : Result := Check_State (SA, T, P);
      Target : Real;

      function Step (X : Real; Residual, Slope : out Real) return Result;
      function Step (X : Real; Residual, Slope : out Real) return Result is
      begin
         Residual := G.Gibbs_Unchecked (0, 1, 0, SA, X, P_Ref) - Target;
         Slope := G.Gibbs_Unchecked (0, 2, 0, SA, X, P_Ref);
         return Value (0.0);
      end Step;

      package S is new Ricemath_Teos10.Numerics.Solve (Step);
   begin
      if Check.Kind = Ok then
         Check := Check_Non_Negative ("p_ref", P_Ref);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      Target := G.Gibbs_Unchecked (0, 1, 0, SA, T, P);
      return S.Newton (T);
   end Pt_From_T;

   function Pt0_From_T (SA, T, P : Real) return Result
   is (Pt_From_T (SA, T, P, 0.0));
end Ricemath_Teos10.Numerics.Potential;
