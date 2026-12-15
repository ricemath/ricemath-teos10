with Ricemath_Teos10.Numerics.Gibbs;

package body Ricemath_Teos10.Numerics.Density with SPARK_Mode => Off is
   package G is new Ricemath_Teos10.Numerics.Gibbs;

   function Rho_T (SA, T, P : Real) return Result is
      Check : constant Result := Check_State (SA, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (1.0 / G.Gibbs_Unchecked (0, 0, 1, SA, T, P));
   end Rho_T;

   function Specvol_T (SA, T, P : Real) return Result is
      Check : constant Result := Check_State (SA, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (G.Gibbs_Unchecked (0, 0, 1, SA, T, P));
   end Specvol_T;

   function Alpha_Wrt_T (SA, T, P : Real) return Result is
      Check : constant Result := Check_State (SA, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         Volume : constant Real := G.Gibbs_Unchecked (0, 0, 1, SA, T, P);
         Mixed  : constant Real := G.Gibbs_Unchecked (0, 1, 1, SA, T, P);
      begin
         return Value (Mixed / Volume);
      end;
   end Alpha_Wrt_T;

   function Beta_Const_T (SA, T, P : Real) return Result is
      Check : Result := Check_State (SA, T, P);
   begin
      if Check.Kind = Ok then
         Check := Check_Positive ("sa", SA);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         Volume : constant Real := G.Gibbs_Unchecked (0, 0, 1, SA, T, P);
         Saline : constant Real := G.Gibbs_Unchecked (1, 0, 1, SA, T, P);
      begin
         return Value (-Saline / Volume);
      end;
   end Beta_Const_T;

   function Kappa_T (SA, T, P : Real) return Result is
      Check : constant Result := Check_State (SA, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         Volume   : constant Real := G.Gibbs_Unchecked (0, 0, 1, SA, T, P);
         Thermal  : constant Real := G.Gibbs_Unchecked (0, 2, 0, SA, T, P);
         Mixed    : constant Real := G.Gibbs_Unchecked (0, 1, 1, SA, T, P);
         Pressure : constant Real := G.Gibbs_Unchecked (0, 0, 2, SA, T, P);
      begin
         return
           Value
             ((Mixed * Mixed - Thermal * Pressure) / (Volume * Thermal));
      end;
   end Kappa_T;

   function Kappa_Const_T (SA, T, P : Real) return Result is
      Check : constant Result := Check_State (SA, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         Volume   : constant Real := G.Gibbs_Unchecked (0, 0, 1, SA, T, P);
         Pressure : constant Real := G.Gibbs_Unchecked (0, 0, 2, SA, T, P);
      begin
         return Value (-Pressure / Volume);
      end;
   end Kappa_Const_T;

   function Sound_Speed_T (SA, T, P : Real) return Result is
      Check : constant Result := Check_State (SA, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         Volume   : constant Real := G.Gibbs_Unchecked (0, 0, 1, SA, T, P);
         Thermal  : constant Real := G.Gibbs_Unchecked (0, 2, 0, SA, T, P);
         Mixed    : constant Real := G.Gibbs_Unchecked (0, 1, 1, SA, T, P);
         Pressure : constant Real := G.Gibbs_Unchecked (0, 0, 2, SA, T, P);
      begin
         return
           Value
             (Volume
              * Sqrt (Thermal / (Mixed * Mixed - Thermal * Pressure)));
      end;
   end Sound_Speed_T;
end Ricemath_Teos10.Numerics.Density;
