package body Ricemath_Teos10.Numerics.Properties
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   function Eval (Item : Property; SA, T, P : Real) return Result is
      Check : Result := Check_State (SA, T, P);
      function G (Nt, Np : Natural) return Real
      is (Derivative (0, Nt, Np, SA, T, P));
      function H return Real
      is (G (0, 0) - (T0 + T) * G (1, 0));
   begin
      if Check.Kind = Ok and then Item = Contraction then
         Check := Check_Positive ("sa", SA);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      return
        Value
          (case Item is
             when Density     => 1.0 / G (0, 1),
             when Volume      => G (0, 1),
             when Expansion   => G (1, 1) / G (0, 1),
             when Contraction => -Derivative (1, 0, 1, SA, T, P) / G (0, 1),
             when Isothermal  => -G (0, 2) / G (0, 1),
             when Isentropic  =>
               (G (1, 1) * G (1, 1) - G (2, 0) * G (0, 2))
               / (G (0, 1) * G (2, 0)),
             when Sound       =>
               G (0, 1)
               * Sqrt (G (2, 0) / (G (1, 1) * G (1, 1) - G (2, 0) * G (0, 2))),
             when Entropy     => -G (1, 0),
             when Enthalpy    => H,
             when Internal    => H - (P0 + Dbar_To_Pa * P) * G (0, 1),
             when Heat        => -(T0 + T) * G (2, 0),
             when Lapse       => -G (1, 1) / G (2, 0),
             when Pressure    => -G (1, 1) / G (0, 2),
             when Helmholtz   => G (0, 0) - (P0 + Dbar_To_Pa * P) * G (0, 1),
             when Chemical    => G (0, 0));
   end Eval;
end Ricemath_Teos10.Numerics.Properties;
