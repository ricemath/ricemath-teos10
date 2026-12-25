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
   function Pt_From_T
     (SA, T, P, P_Ref : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is
      Plain : constant Result :=
        Pt_From_T (SA.Value, T.Value, P.Value, P_Ref.Value);
      Check : Result := Check_Measured (P_Ref);
      Three : Measured_Result := Failed (Plain);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      end if;
      if Plain.Kind /= Ok then
         Three := Pt0_From_T (SA, T, P, R);
         if Three.Kind /= Ok then
            return Three;
         end if;
         return Failed (Plain);
      end if;
      if SA.Value = 0.0 and then SA.Std_Dev > 0.0 then
         Check := Check_Measured (SA);
         return (if Check.Kind = Ok then Seam_Error else Failed (Check));
      end if;
      declare
         S    : constant Real := SA.Value;
         X    : constant Real := Plain.Value;
         Gtt  : constant Real :=
           G.Gibbs_Unchecked (0, 2, 0, S, X, P_Ref.Value);
         Gs   : constant Real :=
           (if S > 0.0
            then
              (G.Gibbs_Unchecked (1, 1, 0, S, T.Value, P.Value)
               - G.Gibbs_Unchecked (1, 1, 0, S, X, P_Ref.Value))
              / Gtt
            else 0.0);
         Gt   : constant Real :=
           G.Gibbs_Unchecked (0, 2, 0, S, T.Value, P.Value) / Gtt;
         Gp   : constant Real :=
           G.Gibbs_Unchecked (0, 1, 1, S, T.Value, P.Value) * Dbar_To_Pa / Gtt;
         Gr   : constant Real :=
           -G.Gibbs_Unchecked (0, 1, 1, S, X, P_Ref.Value) * Dbar_To_Pa / Gtt;
         Part : constant Measured_Result :=
           Propagate_Three (Plain, [Gs, Gt, Gp], SA, T, P, R);
      begin
         if Part.Kind /= Ok then
            return Part;
         end if;
         declare
            Sd   : constant Real :=
              Sqrt (Part.Std_Dev**2 + (Gr * P_Ref.Std_Dev)**2);
            Text : constant String :=
              (if Part.Note'Length > 0
               then Part.Note
               elsif P_Ref.Value - 2.0 * P_Ref.Std_Dev < 0.0
               then "near_limit: p_ref"
               else "");
         begin
            if not Is_Finite (Sd) then
               return
                 Failed
                   (Invalid
                      ("std_dev", "the propagated value is not finite"));
            end if;
            return
              (Name_Length   => 0,
               Reason_Length => 0,
               Note_Length   => Text'Length,
               Count         => 4,
               Kind          => Ok,
               Number        => Plain.Value,
               Std_Dev       => Sd,
               Grad          => [Gs, Gt, Gp, Gr],
               Note          => Text,
               Name          => "",
               Reason        => "");
         end;
      end;
   end Pt_From_T;
end Ricemath_Teos10.Numerics.Potential;
