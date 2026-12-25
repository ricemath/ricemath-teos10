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

   function Pt0_From_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is
      Plain : constant Result := Pt0_From_T (SA.Value, T.Value, P.Value);
      Check : Result := Check_Measured (SA);
   begin
      if Check.Kind = Ok then
         Check := Check_Measured (T);
      end if;
      if Check.Kind = Ok then
         Check := Check_Measured (P);
      end if;
      if Check.Kind = Ok then
         Check := Check_Correlation_3 (R);
      end if;
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      elsif SA.Value = 0.0 and then SA.Std_Dev > 0.0 then
         return Seam_Error;
      end if;
      declare
         S    : constant Real := SA.Value;
         Pt   : constant Real := Plain.Value;
         Gtt0 : constant Real := G.Gibbs_Unchecked (0, 2, 0, S, Pt, 0.0);
         Gs   : constant Real :=
           (if S > 0.0
            then
              (G.Gibbs_Unchecked (1, 1, 0, S, T.Value, P.Value)
               - G.Gibbs_Unchecked (1, 1, 0, S, Pt, 0.0))
              / Gtt0
            else 0.0);
         Gt   : constant Real :=
           G.Gibbs_Unchecked (0, 2, 0, S, T.Value, P.Value) / Gtt0;
         Gp   : constant Real :=
           G.Gibbs_Unchecked (0, 1, 1, S, T.Value, P.Value)
           * Dbar_To_Pa
           / Gtt0;
      begin
         return Propagate_Three (Plain, [Gs, Gt, Gp], SA, T, P, R);
      end;
   end Pt0_From_T;
end Ricemath_Teos10.Numerics.Potential;
