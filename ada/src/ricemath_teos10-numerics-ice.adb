with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Teos10.Float64;
with Ricemath_Teos10.Numerics.Properties;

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
      return
        (case Nt is
           when 0      =>
             A
             * Log (A)
             + B * Log (B)
             - (Tk * Log (Tk)) * 2.0
             - Complex'(Tau * Tau, 0.0) / Tk,
           when 1      => Log (B) - Log (A) - Complex'(2.0 * Tau, 0.0) / Tk,
           when 2      => One / A + One / B - (One / Tk) * 2.0,
           when others => One / (A * A) - One / (B * B));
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
         Factor := 1.0;
         for J in 1 .. Np loop
            Factor := Factor * F (K - J + 1);
         end loop;
         Sum :=
           Sum + Coeff (K) * Factor * Ricemath_Teos10.Float64.Powu (D, K - Np);
      end loop;
      return Sum;
   end G0;
   function Gibbs_Ice_Unchecked (Nt, Np : Natural; T, P : Real) return Real is
      Tt  : constant F := 273.16;
      Pt  : constant F := 611.657;
      Tau : constant F := (T0_C64 + F (T)) / Tt;
      D   : constant F := Dbar_To_Pa_C64 * F (P) / Pt;
      R20 : constant Complex := (-72.597457432922, -78.100842711287);
      R21 : constant Complex := (-5.57107698030123E-5, 4.64578634580806E-5);
      R22 : constant Complex := (2.34801409215913E-11, -2.85651142904972E-11);
      R2  : constant Complex :=
        (case Np is
           when 0      => R20 + R21 * D + R22 * (D * D),
           when 1      => R21 + R22 * (2.0 * D),
           when 2      => R22 * 2.0,
           when others => (0.0, 0.0));
      Z   : Complex :=
        R2 * Basis ((0.337315741065416, 0.335449415919309), Tau, Nt);
      R   : F;
      S0  : constant F := -3327.33756492168;
   begin
      if Np = 0 then
         Z :=
           Complex'(44.7050716285388, 65.6876847463481)
           * Basis ((0.0368017112855051, 0.0510878114959572), Tau, Nt)
           + Z;
      end if;
      R :=
        (case Nt is
           when 0      => Tt * Z.Re,
           when 1      => Z.Re,
           when 2      => Z.Re / Tt,
           when others => Z.Re / (Tt * Tt));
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
   function D (Ns, Nt, Np : Natural; SA, T, P : Real) return Real;
   function D (Ns, Nt, Np : Natural; SA, T, P : Real) return Real is
      pragma Unreferenced (Ns, SA);
   begin
      return Gibbs_Ice_Unchecked (Nt, Np, T, P);
   end D;
   package K is new Properties (D);
   function Rho_Ice (T, P : Real) return Result
   is (K.Eval (K.Rho, 0.0, T, P));
   function Entropy_Ice (T, P : Real) return Result
   is (K.Eval (K.S, 0.0, T, P));
   function Enthalpy_Ice (T, P : Real) return Result
   is (K.Eval (K.H, 0.0, T, P));
   function Internal_Energy_Ice (T, P : Real) return Result
   is (K.Eval (K.U, 0.0, T, P));
   function Cp_Ice (T, P : Real) return Result
   is (K.Eval (K.Cp, 0.0, T, P));
   function Specvol_Ice (T, P : Real) return Result
   is (K.Eval (K.V, 0.0, T, P));
   function Alpha_Wrt_T_Ice (T, P : Real) return Result
   is (K.Eval (K.Alpha, 0.0, T, P));
   function Kappa_T_Ice (T, P : Real) return Result
   is (K.Eval (K.Kt, 0.0, T, P));
   function Kappa_Ice (T, P : Real) return Result
   is (K.Eval (K.Ks, 0.0, T, P));
   function Sound_Speed_Ice (T, P : Real) return Result
   is (K.Eval (K.C, 0.0, T, P));
   function Adiabatic_Lapse_Rate_Ice (T, P : Real) return Result
   is (K.Eval (K.Lapse, 0.0, T, P));
   function Pressure_Coefficient_Ice (T, P : Real) return Result
   is (K.Eval (K.Pc, 0.0, T, P));
   function Helmholtz_Energy_Ice (T, P : Real) return Result
   is (K.Eval (K.A, 0.0, T, P));
   function Chem_Potential_Water_Ice (T, P : Real) return Result
   is (K.Eval (K.Mu, 0.0, T, P));
   --  Uncertain overloads. Gradients use the Gibbs derivatives of order at
   --  most 2, per degree C and per dbar (1 dbar is Dbar_To_Pa Pa).
   function Pre_Check (T, P : Measured; Rho : Real) return Result;
   function Pre_Check (T, P : Measured; Rho : Real) return Result is
      Item : Result := Check_Measured (T);
   begin
      if Item.Kind = Ok then
         Item := Check_Measured (P);
      end if;
      if Item.Kind = Ok then
         Item := Check_Correlation (Rho);
      end if;
      return Item;
   end Pre_Check;
   --  Plain result Plain with gradient (Gt, Gp); the gradient is computed
   --  by Grad only when the plain call is Ok.
   type Gradient_Fn is access function (T, P : Real) return Gradient;
   function Uncertain
     (Plain : Result; Grad : Gradient_Fn; T, P : Measured; Rho : Real)
      return Measured_Result;
   function Uncertain
     (Plain : Result; Grad : Gradient_Fn; T, P : Measured; Rho : Real)
      return Measured_Result
   is
      Check : constant Result := Pre_Check (T, P, Rho);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      end if;
      if Plain.Kind /= Ok then
         return Propagate_Two (Plain, 0.0, 0.0, T, P, Rho);
      end if;
      declare
         G : constant Gradient := Grad (T.Value, P.Value);
      begin
         return Propagate_Two (Plain, G (1), G (2), T, P, Rho);
      end;
   end Uncertain;
   function G (Nt, Np : Natural; T, P : Real) return Real
   is (Gibbs_Ice_Unchecked (Nt, Np, T, P));
   function Grad_Rho (T, P : Real) return Gradient
   is ([-G (1, 1, T, P) / (G (0, 1, T, P)**2),
        -Dbar_To_Pa * G (0, 2, T, P) / (G (0, 1, T, P)**2)]);
   function Grad_V (T, P : Real) return Gradient
   is ([G (1, 1, T, P), Dbar_To_Pa * G (0, 2, T, P)]);
   function Grad_S (T, P : Real) return Gradient
   is ([-G (2, 0, T, P), -Dbar_To_Pa * G (1, 1, T, P)]);
   function Grad_H (T, P : Real) return Gradient
   is ([-(T0 + T) * G (2, 0, T, P),
        Dbar_To_Pa * (G (0, 1, T, P) - (T0 + T) * G (1, 1, T, P))]);
   function Grad_U (T, P : Real) return Gradient
   is ([-(T0 + T) * G (2, 0, T, P) - (P0 + Dbar_To_Pa * P) * G (1, 1, T, P),
        -Dbar_To_Pa
        * ((T0 + T)
           * G (1, 1, T, P)
           + (P0 + Dbar_To_Pa * P) * G (0, 2, T, P))]);
   function Grad_A (T, P : Real) return Gradient
   is ([G (1, 0, T, P) - (P0 + Dbar_To_Pa * P) * G (1, 1, T, P),
        -Dbar_To_Pa * (P0 + Dbar_To_Pa * P) * G (0, 2, T, P)]);
   function Grad_Mu (T, P : Real) return Gradient
   is ([G (1, 0, T, P), Dbar_To_Pa * G (0, 1, T, P)]);
   function Rho_Ice (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain (Rho_Ice (T.Value, P.Value), Grad_Rho'Access, T, P, Rho));
   function Specvol_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain (Specvol_Ice (T.Value, P.Value), Grad_V'Access, T, P, Rho));
   function Entropy_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain (Entropy_Ice (T.Value, P.Value), Grad_S'Access, T, P, Rho));
   function Enthalpy_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain (Enthalpy_Ice (T.Value, P.Value), Grad_H'Access, T, P, Rho));
   function Internal_Energy_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain
         (Internal_Energy_Ice (T.Value, P.Value), Grad_U'Access, T, P, Rho));
   function Helmholtz_Energy_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain
         (Helmholtz_Energy_Ice (T.Value, P.Value), Grad_A'Access, T, P, Rho));
   function Chem_Potential_Water_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain
         (Chem_Potential_Water_Ice (T.Value, P.Value),
          Grad_Mu'Access,
          T,
          P,
          Rho));
   --  Uncertain form of Gibbs_Ice: the gradient is the derivative of order
   --  Nt + Np + 1, per degree C and per dbar.
   function Gibbs_Ice
     (Nt, Np : Natural; T, P : Measured; Rho : Real := 0.0)
      return Measured_Result
   is
      Check : constant Result := Pre_Check (T, P, Rho);
      Plain : constant Result := Gibbs_Ice (Nt, Np, T.Value, P.Value);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      end if;
      if Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      return
        Propagate_Two
          (Plain,
           G (Nt + 1, Np, T.Value, P.Value),
           Dbar_To_Pa * G (Nt, Np + 1, T.Value, P.Value),
           T,
           P,
           Rho);
   end Gibbs_Ice;
   Why   : constant String :=
     "the Newton iteration did not meet its stop rule";
   Stuck : constant Result :=
     (No_Convergence, 0, Why'Length, (No_Convergence, 0, Why'Length, Why));
   --  Order 3 (nt + np <= 3) for the gradients of cp, alpha and the lapse
   --  rate, per degree C and per dbar.
   function Grad_Cp (T, P : Real) return Gradient
   is ([-G (2, 0, T, P) - (T0 + T) * G (3, 0, T, P),
        -Dbar_To_Pa * (T0 + T) * G (2, 1, T, P)]);
   function Grad_Alpha (T, P : Real) return Gradient
   is ([(G (2, 1, T, P) * G (0, 1, T, P) - G (1, 1, T, P) * G (1, 1, T, P))
        / (G (0, 1, T, P)**2),
        Dbar_To_Pa
        * (G (1, 2, T, P) * G (0, 1, T, P) - G (1, 1, T, P) * G (0, 2, T, P))
        / (G (0, 1, T, P)**2)]);
   function Grad_Lapse (T, P : Real) return Gradient
   is ([-(G (2, 1, T, P) * G (2, 0, T, P) - G (1, 1, T, P) * G (3, 0, T, P))
        / (G (2, 0, T, P)**2),
        -Dbar_To_Pa
        * (G (1, 2, T, P) * G (2, 0, T, P) - G (1, 1, T, P) * G (2, 1, T, P))
        / (G (2, 0, T, P)**2)]);
   function Cp_Ice (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain (Cp_Ice (T.Value, P.Value), Grad_Cp'Access, T, P, Rho));
   function Alpha_Wrt_T_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain
         (Alpha_Wrt_T_Ice (T.Value, P.Value), Grad_Alpha'Access, T, P, Rho));
   function Adiabatic_Lapse_Rate_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain
         (Adiabatic_Lapse_Rate_Ice (T.Value, P.Value),
          Grad_Lapse'Access,
          T,
          P,
          Rho));
   --  kappa_t = -g_pp / g_p, per degree C and per dbar.
   function Grad_Kt (T, P : Real) return Gradient
   is ([-(G (1, 2, T, P) * G (0, 1, T, P) - G (0, 2, T, P) * G (1, 1, T, P))
        / (G (0, 1, T, P)**2),
        -Dbar_To_Pa
        * (G (0, 3, T, P) * G (0, 1, T, P) - G (0, 2, T, P)**2)
        / (G (0, 1, T, P)**2)]);
   --  kappa = (g_tp^2 - g_tt g_pp) / (g_p g_tt), per degree C and per dbar.
   function Slope_Ks (Dt, Dp : Natural; T, P : Real) return Real;
   function Slope_Ks (Dt, Dp : Natural; T, P : Real) return Real is
      function H (Nt, Np : Natural) return Real
      is (G (Nt + Dt, Np + Dp, T, P));
      Num : constant Real :=
        G (1, 1, T, P)**2 - G (2, 0, T, P) * G (0, 2, T, P);
      Den : constant Real := G (0, 1, T, P) * G (2, 0, T, P);
      Dn  : constant Real :=
        2.0
        * G (1, 1, T, P)
        * H (1, 1)
        - H (2, 0) * G (0, 2, T, P)
        - G (2, 0, T, P) * H (0, 2);
      Dd  : constant Real :=
        H (0, 1) * G (2, 0, T, P) + G (0, 1, T, P) * H (2, 0);
   begin
      return (Dn * Den - Num * Dd) / (Den * Den);
   end Slope_Ks;
   function Grad_Ks (T, P : Real) return Gradient
   is ([Slope_Ks (1, 0, T, P), Dbar_To_Pa * Slope_Ks (0, 1, T, P)]);
   function Kappa_T_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain (Kappa_T_Ice (T.Value, P.Value), Grad_Kt'Access, T, P, Rho));
   function Kappa_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain (Kappa_Ice (T.Value, P.Value), Grad_Ks'Access, T, P, Rho));
   --  c = g_p sqrt (g_tt / (g_tp^2 - g_tt g_pp)), per degree C and per dbar.
   function Slope_C (Dt, Dp : Natural; T, P : Real) return Real;
   function Slope_C (Dt, Dp : Natural; T, P : Real) return Real is
      function H (Nt, Np : Natural) return Real
      is (G (Nt + Dt, Np + Dp, T, P));
      Nn : constant Real := G (2, 0, T, P);
      D  : constant Real := G (1, 1, T, P)**2 - Nn * G (0, 2, T, P);
      Dd : constant Real :=
        2.0
        * G (1, 1, T, P)
        * H (1, 1)
        - H (2, 0) * G (0, 2, T, P)
        - Nn * H (0, 2);
      Dq : constant Real := (H (2, 0) * D - Nn * Dd) / (D * D);
      Sq : constant Real := Sqrt (Nn / D);
   begin
      return H (0, 1) * Sq + G (0, 1, T, P) * Dq / (2.0 * Sq);
   end Slope_C;
   function Grad_C (T, P : Real) return Gradient
   is ([Slope_C (1, 0, T, P), Dbar_To_Pa * Slope_C (0, 1, T, P)]);
   --  pc = -g_tp / g_pp, per degree C and per dbar.
   function Grad_Pc (T, P : Real) return Gradient
   is ([-(G (2, 1, T, P) * G (0, 2, T, P) - G (1, 1, T, P) * G (1, 2, T, P))
        / (G (0, 2, T, P)**2),
        -Dbar_To_Pa
        * (G (1, 2, T, P) * G (0, 2, T, P) - G (1, 1, T, P) * G (0, 3, T, P))
        / (G (0, 2, T, P)**2)]);
   function Sound_Speed_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain
         (Sound_Speed_Ice (T.Value, P.Value), Grad_C'Access, T, P, Rho));
   function Pressure_Coefficient_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is (Uncertain
         (Pressure_Coefficient_Ice (T.Value, P.Value),
          Grad_Pc'Access,
          T,
          P,
          Rho));
   function Pt_From_T_Ice (T, P, P_Ref : Real) return Result is
      Check                                            : Result :=
        Check_State (0.0, T, P);
      Target, X, Last, Residual, Slope, Dx, Size, Unit : Real;
      Near                                             : constant Real :=
        Sqrt (Real'Model_Epsilon);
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
         if Size <= 2.0 * Real'Model_Epsilon * Unit
           or else (Size <= Near * Unit and then Size > Last * 0.5)
         then
            return Value (X);
         end if;
         Last := Size;
      end loop;
      return Stuck;
   end Pt_From_T_Ice;
   function Pt0_From_T_Ice (T, P : Real) return Result
   is (Pt_From_T_Ice (T, P, 0.0));
   function T_From_Pt0_Ice (Pt0, P : Real) return Result is
      Check : constant Result := Check_State (0.0, Pt0, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Pt_From_T_Ice (Pt0, 0.0, P);
   end T_From_Pt0_Ice;
   --  Uncertain forms of the root functions. The root x of
   --  g_t(x, p_ref) = g_t(t, p) is differentiated through that equation.
   function Root_Grad (X, T, P, P_Ref : Real) return Gradient;
   function Root_Grad (X, T, P, P_Ref : Real) return Gradient is
      Den : constant Real := Gibbs_Ice_Unchecked (2, 0, X, P_Ref);
   begin
      return
        [Gibbs_Ice_Unchecked (2, 0, T, P) / Den,
         Dbar_To_Pa * Gibbs_Ice_Unchecked (1, 1, T, P) / Den,
         -Dbar_To_Pa * Gibbs_Ice_Unchecked (1, 1, X, P_Ref) / Den];
   end Root_Grad;
   function Pt_From_T_Ice
     (T, P, P_Ref : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result
   is
      Plain : constant Result := Pt_From_T_Ice (T.Value, P.Value, P_Ref.Value);
      Check : Result := Check_Measured (T);
      Var   : Real := 0.0;
      Sd    : Real;
   begin
      if Check.Kind = Ok then
         Check := Check_Measured (P);
      end if;
      if Check.Kind = Ok then
         Check := Check_Measured (P_Ref);
      end if;
      if Check.Kind = Ok then
         Check := Check_Correlation_3 (R);
      end if;
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      declare
         Gr : constant Gradient :=
           Root_Grad (Plain.Value, T.Value, P.Value, P_Ref.Value);
         U  : constant Gradient (1 .. 3) :=
           [T.Std_Dev, P.Std_Dev, P_Ref.Std_Dev];
      begin
         for I in 1 .. 3 loop
            for J in 1 .. 3 loop
               Var := Var + Gr (I) * Gr (J) * U (I) * U (J) * R (I, J);
            end loop;
         end loop;
         Sd := (if Var > 0.0 then Sqrt (Var) else 0.0);
         if not Is_Finite (Sd) then
            return
              Failed
                (Invalid ("std_dev", "the propagated value is not finite"));
         end if;
         declare
            Text : constant String :=
              (if P.Value - 2.0 * P.Std_Dev < 0.0
               then "near_limit: p"
               elsif P_Ref.Value - 2.0 * P_Ref.Std_Dev < 0.0
               then "near_limit: p_ref"
               else "");
         begin
            return
              (Name_Length   => 0,
               Reason_Length => 0,
               Note_Length   => Text'Length,
               Count         => 3,
               Kind          => Ok,
               Number        => Plain.Value,
               Std_Dev       => Sd,
               Grad          => [Gr (1), Gr (2), Gr (3)],
               Note          => Text,
               Name          => "",
               Reason        => "");
         end;
      end;
   end Pt_From_T_Ice;
   function Pt0_From_T_Ice
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is
      Plain : constant Result := Pt0_From_T_Ice (T.Value, P.Value);
      Check : constant Result := Pre_Check (T, P, Rho);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      declare
         Gr : constant Gradient :=
           Root_Grad (Plain.Value, T.Value, P.Value, 0.0);
      begin
         return Propagate_Two (Plain, Gr (1), Gr (2), T, P, Rho);
      end;
   end Pt0_From_T_Ice;
   function T_From_Pt0_Ice
     (Pt0, P : Measured; Rho : Real := 0.0) return Measured_Result
   is
      Plain : constant Result := T_From_Pt0_Ice (Pt0.Value, P.Value);
      Check : constant Result := Pre_Check (Pt0, P, Rho);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      declare
         Gr : constant Gradient :=
           Root_Grad (Plain.Value, Pt0.Value, 0.0, P.Value);
      begin
         return Propagate_Two (Plain, Gr (1), Gr (3), Pt0, P, Rho);
      end;
   end T_From_Pt0_Ice;
end Ricemath_Teos10.Numerics.Ice;
