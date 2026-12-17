with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Float64;
with Ricemath_Teos10.Numerics.Properties;

package body Ricemath_Teos10.Numerics.Energy
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package G is new Ricemath_Teos10.Numerics.Gibbs;
   package Wide is new Ricemath_Teos10.Float64.Gibbs;
   package K is new Properties (G.Gibbs_Unchecked);
   function Entropy_T (SA, T, P : Real) return Result
   is (K.Eval (K.S, SA, T, P));
   function Energy (SA, T, P : Real; Internal : Boolean) return Result;
   function Energy (SA, T, P : Real; Internal : Boolean) return Result is
      Check : constant Result := Check_State (SA, T, P);
      function D (Nt, Np : Natural) return Long_Float
      is (Wide.Gibbs_Unchecked
            (0, Nt, Np, Long_Float (SA), Long_Float (T), Long_Float (P)));
      H     : Long_Float;
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      H := D (0, 0) - (T0_C64 + Long_Float (T)) * D (1, 0);
      if Internal then
         H := H - (P0_C64 + Dbar_To_Pa_C64 * Long_Float (P)) * D (0, 1);
      end if;
      return Value (Real (H));
   end Energy;
   function Enthalpy_T (SA, T, P : Real) return Result
   is (Energy (SA, T, P, False));
   function Internal_Energy_T (SA, T, P : Real) return Result
   is (Energy (SA, T, P, True));
   function Cp_T (SA, T, P : Real) return Result
   is (K.Eval (K.Cp, SA, T, P));
end Ricemath_Teos10.Numerics.Energy;
