with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Float64;

package body Ricemath_Teos10.Numerics.Energy
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package G is new Ricemath_Teos10.Numerics.Gibbs;
   package Wide is new Ricemath_Teos10.Float64.Gibbs;

   function Entropy_T (SA, T, P : Real) return Result is
      Check : constant Result := Check_State (SA, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (-G.Gibbs_Unchecked (0, 1, 0, SA, T, P));
   end Entropy_T;

   function Energy (SA, T, P : Real; Internal : Boolean) return Result;
   function Energy (SA, T, P : Real; Internal : Boolean) return Result is
      Check : constant Result := Check_State (SA, T, P);
      A     : constant Long_Float := Long_Float (SA);
      B     : constant Long_Float := Long_Float (T);
      C     : constant Long_Float := Long_Float (P);
      H     : Long_Float;
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      H :=
        Wide.Gibbs_Unchecked (0, 0, 0, A, B, C)
        - (T0_C64 + B) * Wide.Gibbs_Unchecked (0, 1, 0, A, B, C);
      if Internal then
         H :=
           H
           - (P0_C64 + Dbar_To_Pa_C64 * C)
             * Wide.Gibbs_Unchecked (0, 0, 1, A, B, C);
      end if;
      return Value (Real (H));
   end Energy;
   function Enthalpy_T (SA, T, P : Real) return Result
   is (Energy (SA, T, P, False));
   function Internal_Energy_T (SA, T, P : Real) return Result
   is (Energy (SA, T, P, True));
   function Cp_T (SA, T, P : Real) return Result is
      Check : constant Result := Check_State (SA, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (-(T0 + T) * G.Gibbs_Unchecked (0, 2, 0, SA, T, P));
   end Cp_T;
end Ricemath_Teos10.Numerics.Energy;
