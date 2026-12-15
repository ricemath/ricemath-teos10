with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Ice;
with Ricemath_Teos10.Numerics.Solve;

package body Ricemath_Teos10.Numerics.Freezing
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package Con is new Ricemath_Teos10.Numerics.Conservative;
   package G is new Ricemath_Teos10.Numerics.Gibbs;
   package I is new Ricemath_Teos10.Numerics.Ice;

   function Check_Inputs (SA, P : Real) return Result
   is (if not Is_Finite (SA) or else SA < 0.0
       then Check_Non_Negative ("sa", SA)
       else Check_Non_Negative ("p", P));

   function T_Freezing (SA, P : Real) return Result is
      Check : constant Result := Check_Inputs (SA, P);

      function Step (X : Real; Residual, Slope : out Real) return Result;
      function Step (X : Real; Residual, Slope : out Real) return Result is
      begin
         Residual := G.Gibbs_Unchecked (0, 0, 0, SA, X, P);
         Slope := G.Gibbs_Unchecked (0, 1, 0, SA, X, P);
         if SA /= 0.0 then
            Residual := Residual - SA * G.Gibbs_Unchecked (1, 0, 0, SA, X, P);
            Slope := Slope - SA * G.Gibbs_Unchecked (1, 1, 0, SA, X, P);
         end if;
         Residual := Residual - I.Gibbs_Ice_Unchecked (0, 0, X, P);
         Slope := Slope - I.Gibbs_Ice_Unchecked (1, 0, X, P);
         return Value (0.0);
      end Step;

      package S is new Ricemath_Teos10.Numerics.Solve (Step);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return S.Newton (0.0);
   end T_Freezing;

   function Ct_Freezing (SA, P : Real) return Result is
      R : constant Result := T_Freezing (SA, P);
   begin
      if R.Kind /= Ok then
         return R;
      end if;
      declare
         C : constant Result := Con.Ct_From_T (SA, R.Value, P);
      begin
         return (if C.Kind = Ok then Value (C.Value) else C);
      end;
   end Ct_Freezing;
end Ricemath_Teos10.Numerics.Freezing;
