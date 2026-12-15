with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Teos10.Float64;

package body Ricemath_Teos10.Numerics.Ice
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   subtype F is Long_Float;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (F);
   type Complex is record
      Re, Im : F;
   end record;
   function "+" (A, B : Complex) return Complex
   is ((A.Re + B.Re, A.Im + B.Im));
   function "-" (A, B : Complex) return Complex
   is ((A.Re - B.Re, A.Im - B.Im));
   function "*" (A, B : Complex) return Complex
   is ((A.Re * B.Re - A.Im * B.Im, A.Re * B.Im + A.Im * B.Re));
   function "*" (A : Complex; B : F) return Complex
   is ((A.Re * B, A.Im * B));
   function "/" (A, B : Complex) return Complex;
   function "/" (A, B : Complex) return Complex is
      Norm : constant F := B.Re * B.Re + B.Im * B.Im;
   begin
      return
        ((A.Re * B.Re + A.Im * B.Im) / Norm,
         (A.Im * B.Re - A.Re * B.Im) / Norm);
   end "/";
   function Log (A : Complex) return Complex
   is ((Math.Log (Math.Sqrt (A.Re * A.Re + A.Im * A.Im)),
        Math.Arctan (A.Im, A.Re)));
   function Basis (Tk : Complex; Tau : F; Nt : Natural) return Complex;
   function Basis (Tk : Complex; Tau : F; Nt : Natural) return Complex is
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
   function G0 (D : F; Np : Natural) return F;
   function G0 (D : F; Np : Natural) return F is
      Coeff  : constant array (0 .. 4) of Long_Float :=
        [-632020.233335886,
         0.655022213658955,
         -1.89369929326131E-8,
         3.39746123271053E-15,
         -5.56464869058991E-22];
      Sum    : F := 0.0;
      Factor : F;
   begin
      for K in Np .. 4 loop
         Factor :=
           (case Np is
              when 0      => 1.0,
              when 1      => F (K),
              when others => F (K * (K - 1)));
         Sum :=
           Sum + Coeff (K) * Factor * Ricemath_Teos10.Float64.Powu (D, K - Np);
      end loop;
      return Sum;
   end G0;
   function Gibbs_Ice_Unchecked (Nt, Np : Natural; T, P : Real) return Real is
      Tt      : constant F := 273.16;
      Pt      : constant F := 611.657;
      Tau     : constant F := (T0C64 + F (T)) / Tt;
      D       : constant F := Dbar_To_Pa_C64 * F (P) / Pt;
      R20     : constant Complex := (-72.597457432922, -78.100842711287);
      R21     : constant Complex :=
        (-5.57107698030123E-5, 4.64578634580806E-5);
      R22     : constant Complex :=
        (2.34801409215913E-11, -2.85651142904972E-11);
      R2      : constant Complex :=
        (case Np is
           when 0      => R20 + R21 * D + R22 * (D * D),
           when 1      => R21 + R22 * (2.0 * D),
           when others => R22 * 2.0);
      Thermal : Complex :=
        R2 * Basis ((0.337315741065416, 0.335449415919309), Tau, Nt);
      R       : F;
      S0      : constant F := -3327.33756492168;
   begin
      if Np = 0 then
         Thermal :=
           Complex'(44.7050716285388, 65.6876847463481)
           * Basis ((0.0368017112855051, 0.0510878114959572), Tau, Nt)
           + Thermal;
      end if;
      R :=
        (case Nt is
           when 0      => Tt * Thermal.Re,
           when 1      => Thermal.Re,
           when others => Thermal.Re / Tt);
      if Nt = 0 then
         R := G0 (D, Np) + R;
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
      return Real (R / Ricemath_Teos10.Float64.Powu (Pt, Np));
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
   function Eval (T, P : Real; Item : Positive) return Result;
   function Eval (T, P : Real; Item : Positive) return Result is
      Check : constant Result := Check_State (0.0, T, P);
      function G (Nt, Np : Natural) return Real
      is (Gibbs_Ice_Unchecked (Nt, Np, T, P));
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return
        Value
          (case Item is
             when 1      => 1.0 / G (0, 1),
             when 2      => -G (1, 0),
             when 3      => Enthalpy_Unchecked (T, P),
             when 4      =>
               Enthalpy_Unchecked (T, P) - (P0 + Dbar_To_Pa * P) * G (0, 1),
             when 5      => -(T0 + T) * G (2, 0),
             when 6      => G (0, 1),
             when 7      => G (1, 1) / G (0, 1),
             when 8      => -G (0, 2) / G (0, 1),
             when 9      =>
               (G (1, 1) * G (1, 1) - G (2, 0) * G (0, 2))
               / (G (0, 1) * G (2, 0)),
             when 10     =>
               G (0, 1)
               * Sqrt (G (2, 0) / (G (1, 1) * G (1, 1) - G (2, 0) * G (0, 2))),
             when 11     => -G (1, 1) / G (2, 0),
             when 12     => -G (1, 1) / G (0, 2),
             when 13     => G (0, 0) - (P0 + Dbar_To_Pa * P) * G (0, 1),
             when others => G (0, 0));
   end Eval;
   function Rho_Ice (T, P : Real) return Result
   is (Eval (T, P, 1));
   function Entropy_Ice (T, P : Real) return Result
   is (Eval (T, P, 2));
   function Enthalpy_Ice (T, P : Real) return Result
   is (Eval (T, P, 3));
   function Internal_Energy_Ice (T, P : Real) return Result
   is (Eval (T, P, 4));
   function Cp_Ice (T, P : Real) return Result
   is (Eval (T, P, 5));
   function Specvol_Ice (T, P : Real) return Result
   is (Eval (T, P, 6));
   function Alpha_Wrt_T_Ice (T, P : Real) return Result
   is (Eval (T, P, 7));
   function Kappa_T_Ice (T, P : Real) return Result
   is (Eval (T, P, 8));
   function Kappa_Ice (T, P : Real) return Result
   is (Eval (T, P, 9));
   function Sound_Speed_Ice (T, P : Real) return Result
   is (Eval (T, P, 10));
   function Adiabatic_Lapse_Rate_Ice (T, P : Real) return Result
   is (Eval (T, P, 11));
   function Pressure_Coefficient_Ice (T, P : Real) return Result
   is (Eval (T, P, 12));
   function Helmholtz_Energy_Ice (T, P : Real) return Result
   is (Eval (T, P, 13));
   function Chem_Potential_Water_Ice (T, P : Real) return Result
   is (Eval (T, P, 14));
   function Stuck return Result;
   function Stuck return Result is
      Text : constant String :=
        "the Newton iteration did not meet its stop rule";
   begin
      return
        (No_Convergence,
         0,
         Text'Length,
         (No_Convergence, 0, Text'Length, Text));
   end Stuck;
   function Pt_From_T_Ice (T, P, P_Ref : Real) return Result is
      Check                                            : Result :=
        Check_State (0.0, T, P);
      Target, X, Last, Residual, Slope, Dx, Size, Unit : Real;
      Near                                             : constant Real :=
        Sqrt (Real'Epsilon);
      function G (Nt : Natural; X : Real) return Real
      is (Gibbs_Ice_Unchecked (Nt, 0, X, P_Ref));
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
         Residual := G (1, X) - Target;
         Slope := G (2, X);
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
   function Pt0From_T_Ice (T, P : Real) return Result is
   begin
      return Pt_From_T_Ice (T, P, 0.0);
   end Pt0From_T_Ice;
   function T_From_Pt0Ice (Pt0, P : Real) return Result is
      Check : constant Result := Check_State (0.0, Pt0, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Pt_From_T_Ice (Pt0, 0.0, P);
   end T_From_Pt0Ice;
end Ricemath_Teos10.Numerics.Ice;
