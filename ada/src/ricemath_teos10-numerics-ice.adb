with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Teos10.Numerics.Ice
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   type Complex is record
      Re, Im : Long_Float;
   end record;
   function "+" (A, B : Complex) return Complex
   is ((A.Re + B.Re, A.Im + B.Im));
   function "-" (A, B : Complex) return Complex
   is ((A.Re - B.Re, A.Im - B.Im));
   function "*" (A, B : Complex) return Complex
   is ((A.Re * B.Re - A.Im * B.Im, A.Re * B.Im + A.Im * B.Re));
   function "*" (A : Complex; B : Long_Float) return Complex
   is ((A.Re * B, A.Im * B));
   function "/" (A, B : Complex) return Complex is
      Norm : constant Long_Float := B.Re * B.Re + B.Im * B.Im;
   begin
      return
        ((A.Re * B.Re + A.Im * B.Im) / Norm,
         (A.Im * B.Re - A.Re * B.Im) / Norm);
   end "/";
   function Log (A : Complex) return Complex
   is ((Math.Log (Math.Sqrt (A.Re * A.Re + A.Im * A.Im)),
        Math.Arctan (A.Im, A.Re)));
   function Basis (Tk : Complex; Tau : Long_Float; Nt : Natural) return Complex
   is
      A   : constant Complex := Tk - Complex'(Tau, 0.0);
      B   : constant Complex := Tk + Complex'(Tau, 0.0);
      One : constant Complex := (1.0, 0.0);
   begin
      case Nt is
         when 0      =>
            return
              A
              * Log (A)
              + B * Log (B)
              - (Tk * Log (Tk)) * 2.0
              - Complex'(Tau * Tau, 0.0) / Tk;

         when 1      =>
            return Log (B) - Log (A) - Complex'(2.0 * Tau, 0.0) / Tk;

         when others =>
            return One / A + One / B - (One / Tk) * 2.0;
      end case;
   end Basis;
   function Power (X : Long_Float; N : Natural) return Long_Float is
      R : Long_Float := 1.0;
   begin
      for Unused in 1 .. N loop
         R := R * X;
      end loop;
      return R;
   end Power;
   function Polynomial (D : Long_Float; Np : Natural) return Long_Float is
      Coeff  : constant array (0 .. 4) of Long_Float :=
        (-632_020.233_335_886,
         0.655_022_213_658_955,
         -1.893_699_293_261_31E-8,
         3.397_461_232_710_53E-15,
         -5.564_648_690_589_91E-22);
      Sum    : Long_Float := 0.0;
      Factor : Long_Float;
   begin
      for K in Np .. 4 loop
         Factor :=
           (case Np is
              when 0      => 1.0,
              when 1      => Long_Float (K),
              when others => Long_Float (K * (K - 1)));
         Sum := Sum + Coeff (K) * Factor * Power (D, K - Np);
      end loop;
      return Sum;
   end Polynomial;
   function Gibbs_Ice_Unchecked (Nt, Np : Natural; T, P : Real) return Real is
      Tt      : constant Long_Float := 273.16;
      Pt      : constant Long_Float := 611.657;
      Tau     : constant Long_Float := (T0_C64 + Long_Float (T)) / Tt;
      D       : constant Long_Float := Dbar_To_Pa_C64 * Long_Float (P) / Pt;
      R20     : constant Complex := (-72.597_457_432_922, -78.100_842_711_287);
      R21     : constant Complex :=
        (-5.571_076_980_301_23E-5, 4.645_786_345_808_06E-5);
      R22     : constant Complex :=
        (2.348_014_092_159_13E-11, -2.856_511_429_049_72E-11);
      R2      : constant Complex :=
        (case Np is
           when 0      => R20 + R21 * D + R22 * (D * D),
           when 1      => R21 + R22 * (2.0 * D),
           when others => R22 * 2.0);
      Thermal : Complex :=
        R2 * Basis ((0.337_315_741_065_416, 0.335_449_415_919_309), Tau, Nt);
      R       : Long_Float;
      S0      : constant Long_Float := -3_327.337_564_921_68;
   begin
      if Np = 0 then
         Thermal :=
           Complex'(44.705_071_628_538_8, 65.687_684_746_348_1)
           * Basis
               ((0.036_801_711_285_505_1, 0.051_087_811_495_957_2), Tau, Nt)
           + Thermal;
      end if;
      R :=
        (case Nt is
           when 0      => Tt * Thermal.Re,
           when 1      => Thermal.Re,
           when others => Thermal.Re / Tt);
      if Nt = 0 then
         R := Polynomial (D, Np) + R;
      end if;
      if Np = 0 then
         case Nt is
            when 0      =>
               R := R - S0 * Tt * Tau;

            when 1      =>
               R := R - S0;

            when others =>
               null;
         end case;
      end if;
      return Real (R / Power (Pt, Np));
   end Gibbs_Ice_Unchecked;
   function Gibbs_Ice (Nt, Np : Natural; T, P : Real) return Result is
      Check : Result;
   begin
      if Nt > 2 or else Np > 2 or else Nt + Np > 2 then
         return Invalid ("order", "nt + np must be at most 2");
      end if;
      Check := Check_State (0.0, T, P);
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (Gibbs_Ice_Unchecked (Nt, Np, T, P));
   end Gibbs_Ice;
   function Enthalpy_Unchecked (T, P : Real) return Real
   is (Gibbs_Ice_Unchecked (0, 0, T, P)
       - (T0 + T) * Gibbs_Ice_Unchecked (1, 0, T, P));
   function Rho_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         V : constant Real := Gibbs_Ice_Unchecked (0, 1, T, P);
      begin
         return Value (1.0 / V);
      end;
   end Rho_Ice;
   function Entropy_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (-Gibbs_Ice_Unchecked (1, 0, T, P));
   end Entropy_Ice;
   function Enthalpy_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (Enthalpy_Unchecked (T, P));
   end Enthalpy_Ice;
   function Internal_Energy_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         V : constant Real := Gibbs_Ice_Unchecked (0, 1, T, P);
      begin
         return Value (Enthalpy_Unchecked (T, P) - (P0 + Dbar_To_Pa * P) * V);
      end;
   end Internal_Energy_Ice;
   function Cp_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (-(T0 + T) * Gibbs_Ice_Unchecked (2, 0, T, P));
   end Cp_Ice;
   function Specvol_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         V : constant Real := Gibbs_Ice_Unchecked (0, 1, T, P);
      begin
         return Value (V);
      end;
   end Specvol_Ice;
   function Alpha_Wrt_T_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         V : constant Real := Gibbs_Ice_Unchecked (0, 1, T, P);
      begin
         return Value (Gibbs_Ice_Unchecked (1, 1, T, P) / V);
      end;
   end Alpha_Wrt_T_Ice;
   function Kappa_T_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         V : constant Real := Gibbs_Ice_Unchecked (0, 1, T, P);
      begin
         return Value (-Gibbs_Ice_Unchecked (0, 2, T, P) / V);
      end;
   end Kappa_T_Ice;
   function Kappa_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         V        : constant Real := Gibbs_Ice_Unchecked (0, 1, T, P);
         Thermal  : constant Real := Gibbs_Ice_Unchecked (2, 0, T, P);
         Mixed    : constant Real := Gibbs_Ice_Unchecked (1, 1, T, P);
         Pressure : constant Real := Gibbs_Ice_Unchecked (0, 2, T, P);
      begin
         return Value ((Mixed * Mixed - Thermal * Pressure) / (V * Thermal));
      end;
   end Kappa_Ice;
   function Sound_Speed_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         V        : constant Real := Gibbs_Ice_Unchecked (0, 1, T, P);
         Thermal  : constant Real := Gibbs_Ice_Unchecked (2, 0, T, P);
         Mixed    : constant Real := Gibbs_Ice_Unchecked (1, 1, T, P);
         Pressure : constant Real := Gibbs_Ice_Unchecked (0, 2, T, P);
      begin
         return
           Value (V * Sqrt (Thermal / (Mixed * Mixed - Thermal * Pressure)));
      end;
   end Sound_Speed_Ice;
   function Adiabatic_Lapse_Rate_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return
        Value
          (-Gibbs_Ice_Unchecked (1, 1, T, P)
           / Gibbs_Ice_Unchecked (2, 0, T, P));
   end Adiabatic_Lapse_Rate_Ice;
   function Pressure_Coefficient_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return
        Value
          (-Gibbs_Ice_Unchecked (1, 1, T, P)
           / Gibbs_Ice_Unchecked (0, 2, T, P));
   end Pressure_Coefficient_Ice;
   function Helmholtz_Energy_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         V : constant Real := Gibbs_Ice_Unchecked (0, 1, T, P);
      begin
         return
           Value
             (Gibbs_Ice_Unchecked (0, 0, T, P) - (P0 + Dbar_To_Pa * P) * V);
      end;
   end Helmholtz_Energy_Ice;
   function Chem_Potential_Water_Ice (T, P : Real) return Result is
      Check : constant Result := Check_State (0.0, T, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (Gibbs_Ice_Unchecked (0, 0, T, P));
   end Chem_Potential_Water_Ice;
   function Stuck return Result is
      Text : constant String :=
        "the Newton iteration did not meet its stop rule";
   begin
      return
        (Kind          => No_Convergence,
         Name_Length   => 0,
         Reason_Length => Text'Length,
         Failure       =>
           (Kind          => No_Convergence,
            Name_Length   => 0,
            Reason_Length => Text'Length,
            Reason        => Text));
   end Stuck;
   function Pt_From_T_Ice (T, P, P_Ref : Real) return Result is
      Check                                            : Result :=
        Check_State (0.0, T, P);
      Target, X, Last, Residual, Slope, Dx, Size, Unit : Real;
      Near                                             : constant Real :=
        Sqrt (Real'Epsilon);
   begin
      if Check.Kind = Ok then
         Check := Check_Non_Negative ("p_ref", P_Ref);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      Target := Gibbs_Ice_Unchecked (1, 0, T, P);
      X := T;
      Last := Real'Last;
      for Unused in 1 .. 50 loop
         Residual := Gibbs_Ice_Unchecked (1, 0, X, P_Ref) - Target;
         Slope := Gibbs_Ice_Unchecked (2, 0, X, P_Ref);
         if Residual = 0.0 then
            return Value (X);
         end if;
         if Slope = 0.0 then
            return Stuck;
         end if;
         Dx := Residual / Slope;
         if not Is_Finite (Dx) then
            return Stuck;
         end if;
         X := X - Dx;
         Size := abs Dx;
         Unit := Real'Max (abs X, 1.0);
         if Size <= 2.0 * Real'Epsilon * Unit
           or else (Size <= Near * Unit and then Size > Last * 0.5)
         then
            return Value (X);
         end if;
         Last := Size;
      end loop;
      return Stuck;
   end Pt_From_T_Ice;
   function Pt0_From_T_Ice (T, P : Real) return Result is
   begin
      return Pt_From_T_Ice (T, P, 0.0);
   end Pt0_From_T_Ice;
   function T_From_Pt0_Ice (Pt0, P : Real) return Result is
      Check : constant Result := Check_State (0.0, Pt0, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Pt_From_T_Ice (Pt0, 0.0, P);
   end T_From_Pt0_Ice;
end Ricemath_Teos10.Numerics.Ice;
