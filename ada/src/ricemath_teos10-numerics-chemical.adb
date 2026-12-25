with Ricemath_Teos10.Numerics.Sw_Uncertain;
with Ricemath_Teos10.Numerics.Gibbs;

package body Ricemath_Teos10.Numerics.Chemical
  with SPARK_Mode => Off
is
   package G is new Ricemath_Teos10.Numerics.Gibbs;
   package W is new Sw_Uncertain (G.Gibbs_Unchecked);

   Thousand : constant Real := Real (Long_Float'(1000.0));

   function Chem_Potential_Water_T (SA, T, P : Real) return Result is
      Check : constant Result := Check_State (SA, T, P);
      Gv    : Real;
      Mu    : Real;
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      Gv := G.Gibbs_Unchecked (0, 0, 0, SA, T, P);
      if SA = 0.0 then
         Mu := Gv;
      else
         Mu := Gv - SA * G.Gibbs_Unchecked (1, 0, 0, SA, T, P);
      end if;
      return Value (Mu / Thousand);
   end Chem_Potential_Water_T;

   function Chem_Potential_Relative_T (SA, T, P : Real) return Result is
      Check : Result := Check_State (SA, T, P);
   begin
      if Check.Kind = Ok then
         Check := Check_Positive ("sa", SA);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (G.Gibbs_Unchecked (1, 0, 0, SA, T, P));
   end Chem_Potential_Relative_T;

   function Dilution_Coefficient_T (SA, T, P : Real) return Result is
      Check : Result := Check_State (SA, T, P);
   begin
      if Check.Kind = Ok then
         Check := Check_Positive ("sa", SA);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (SA * G.Gibbs_Unchecked (2, 0, 0, SA, T, P));
   end Dilution_Coefficient_T;
   function Chem_Potential_Water_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (W.Eval
         (W.Mu_Water,
          Chem_Potential_Water_T (SA.Value, T.Value, P.Value),
          SA,
          T,
          P,
          R));
   function Chem_Potential_Relative_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (W.Eval
         (W.Mu_Relative,
          Chem_Potential_Relative_T (SA.Value, T.Value, P.Value),
          SA,
          T,
          P,
          R));
   function Dilution_Coefficient_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is (W.Eval
         (W.Dilution,
          Dilution_Coefficient_T (SA.Value, T.Value, P.Value),
          SA,
          T,
          P,
          R));
end Ricemath_Teos10.Numerics.Chemical;
