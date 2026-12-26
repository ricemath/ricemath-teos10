with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Teos10.Coefficients;
with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Ct_Props;
with Ricemath_Teos10.Numerics.Potential;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Ice;
with Ricemath_Teos10.Numerics.Solve;

package body Ricemath_Teos10.Numerics.Freezing
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package Con is new Ricemath_Teos10.Numerics.Conservative;
   package G is new Ricemath_Teos10.Numerics.Gibbs;
   package I is new Ricemath_Teos10.Numerics.Ice;
   package CP is new Ricemath_Teos10.Numerics.Ct_Props;
   package Pot is new Ricemath_Teos10.Numerics.Potential;

   function Check_Inputs (SA, P : Real) return Result
   is (if not Is_Finite (SA) or else SA < 0.0
       then Check_Non_Negative ("sa", SA)
       else Check_Non_Negative ("p", P));

   --  Two-component arithmetic for the ice energy. Its large pressure,
   --  thermal and entropy terms cancel near freezing, so each sum keeps its
   --  rounding remainder until the end. Same method as the Rust crate.
   subtype F64 is Long_Float;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (F64);
   type Sum is record
      Hi, Lo : F64;
   end record;
   function Whole (Hi : F64) return Sum
   is ((Hi, 0.0));
   function "-" (A : Sum) return Sum
   is ((-A.Hi, -A.Lo));

   function "+" (A, B : Sum) return Sum;
   function "+" (A, B : Sum) return Sum is
      S     : constant F64 := A.Hi + B.Hi;
      Part  : constant F64 := S - A.Hi;
      Error : constant F64 :=
        ((A.Hi - (S - Part)) + (B.Hi - Part)) + A.Lo + B.Lo;
      Hi    : constant F64 := S + Error;
   begin
      return (Hi, Error - (Hi - S));
   end "+";
   function "-" (A, B : Sum) return Sum
   is (A + (-B));

   --  The exact rounding error of the product X * Y = Product. Each factor
   --  is split in two halves of at most 26 bits (Veltkamp and Dekker).
   function Product_Error (X, Y, Product : F64) return F64;
   function Product_Error (X, Y, Product : F64) return F64 is
      Splitter : constant F64 := 134_217_729.0;  --  2**27 + 1
      Cx       : constant F64 := Splitter * X;
      Cy       : constant F64 := Splitter * Y;
      Xh       : constant F64 := Cx - (Cx - X);
      Yh       : constant F64 := Cy - (Cy - Y);
      Xl       : constant F64 := X - Xh;
      Yl       : constant F64 := Y - Yh;
   begin
      return ((Xh * Yh - Product) + Xh * Yl + Xl * Yh) + Xl * Yl;
   end Product_Error;

   function "*" (A, B : Sum) return Sum;
   function "*" (A, B : Sum) return Sum is
      Product : constant F64 := A.Hi * B.Hi;
      Error   : constant F64 :=
        Product_Error (A.Hi, B.Hi, Product)
        + A.Hi * B.Lo
        + A.Lo * B.Hi
        + A.Lo * B.Lo;
   begin
      return Whole (Product) + Whole (Error);
   end "*";

   function "/" (A, B : Sum) return Sum;
   function "/" (A, B : Sum) return Sum is
      Quotient  : constant Sum := Whole (A.Hi / B.Hi);
      Remainder : constant Sum := A - Quotient * B;
   begin
      return Quotient + Whole ((Remainder.Hi + Remainder.Lo) / B.Hi);
   end "/";

   type Pair_Sum is record
      Re, Im : Sum;
   end record;
   function Pair_Of (Re, Im : F64) return Pair_Sum
   is ((Whole (Re), Whole (Im)));
   function "+" (A, B : Pair_Sum) return Pair_Sum
   is ((A.Re + B.Re, A.Im + B.Im));
   function "-" (A, B : Pair_Sum) return Pair_Sum
   is ((A.Re - B.Re, A.Im - B.Im));
   function "*" (A, B : Pair_Sum) return Pair_Sum
   is ((A.Re * B.Re - A.Im * B.Im, A.Re * B.Im + A.Im * B.Re));
   function "*" (A : Pair_Sum; B : Sum) return Pair_Sum
   is ((A.Re * B, A.Im * B));

   --  Ln (Z + Dz) = Ln (Z) + Dz / Z to first order in the low parts.
   function Ln (A : Pair_Sum) return Pair_Sum;
   function Ln (A : Pair_Sum) return Pair_Sum is
      Re   : Sum renames A.Re;
      Im   : Sum renames A.Im;
      Norm : constant F64 := Re.Hi * Re.Hi + Im.Hi * Im.Hi;
   begin
      return
        (Whole (Math.Log (Math.Sqrt (Norm)))
         + Whole ((Re.Hi * Re.Lo + Im.Hi * Im.Lo) / Norm),
         Whole (Math.Arctan (Im.Hi, Re.Hi))
         + Whole ((Re.Hi * Im.Lo - Im.Hi * Re.Lo) / Norm));
   end Ln;

   function Ice_Basis (Tk : Pair_Sum; Tau : Sum) return Pair_Sum;
   function Ice_Basis (Tk : Pair_Sum; Tau : Sum) return Pair_Sum is
      Minus    : constant Pair_Sum := (Tk.Re - Tau, Tk.Im);
      Plus     : constant Pair_Sum := (Tk.Re + Tau, Tk.Im);
      Norm     : constant Sum := Tk.Re * Tk.Re + Tk.Im * Tk.Im;
      Square   : constant Sum := Tau * Tau;
      Quotient : constant Pair_Sum :=
        (Square * Tk.Re / Norm, -(Square * Tk.Im / Norm));
   begin
      return
        Minus
        * Ln (Minus)
        + Plus * Ln (Plus)
        - Tk * Ln (Tk) * Whole (2.0)
        - Quotient;
   end Ice_Basis;

   --  The Gibbs energy of ice for the freezing residual, J/kg. The slope
   --  comes from the shared ice unit.
   function Ice_Value (T, P : Real) return Real;
   function Ice_Value (T, P : Real) return Real is
      G0          : constant array (0 .. 4) of F64 :=
        [-632020.233335886,
         0.655022213658955,
         -1.89369929326131E-8,
         3.39746123271053E-15,
         -5.56464869058991E-22];
      S0          : constant Sum := Whole (-3327.33756492168);
      Tt          : constant Sum := Whole (273.16);
      Temperature : constant Sum := Whole (T0_C64) + Whole (F64 (T));
      Tau         : constant Sum := Temperature / Tt;
      D           : constant Sum :=
        Whole (F64 (P)) * Whole (Dbar_To_Pa_C64) / Whole (611.657);
      R2          : constant Pair_Sum :=
        (Pair_Of (2.34801409215913E-11, -2.85651142904972E-11)
         * D
         + Pair_Of (-5.57107698030123E-5, 4.64578634580806E-5))
        * D
        + Pair_Of (-72.597457432922, -78.100842711287);
      Thermal     : constant Pair_Sum :=
        Pair_Of (44.7050716285388, 65.6876847463481)
        * Ice_Basis (Pair_Of (0.0368017112855051, 0.0510878114959572), Tau)
        + R2 * Ice_Basis (Pair_Of (0.337315741065416, 0.335449415919309), Tau);
      Pressure    : Sum := Whole (0.0);
      Total       : Sum;
   begin
      for Coefficient of reverse G0 loop
         Pressure := Pressure * D + Whole (Coefficient);
      end loop;
      Total := Pressure + Tt * Thermal.Re - S0 * Temperature;
      return Real (Total.Hi + Total.Lo);
   end Ice_Value;

   function T_Freezing (SA, P : Real) return Result is
      Check : constant Result := Check_Inputs (SA, P);

      function Step (X : Real; Residual, Slope : out Real) return Result;
      function Step (X : Real; Residual, Slope : out Real) return Result is
      begin
         Residual := G.Gibbs_Unchecked (0, 0, 0, SA, X, P);
         Slope := G.Gibbs_Unchecked (0, 1, 0, SA, X, P);
         if SA /= 0.0 then
            Residual := Residual - SA * G.Gibbs_Unchecked (1, 0, 0, SA, X, P);
            Slope := Slope - SA * G.Gibbs_Unchecked (1, 1, 0, SA, X, P);
         end if;
         Residual := Residual - Ice_Value (X, P);
         Slope := Slope - I.Gibbs_Ice_Unchecked (1, 0, X, P);
         return Value (0.0);
      end Step;

      package S is new Ricemath_Teos10.Numerics.Solve (Step);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return S.Newton (0.0);
   end T_Freezing;

   function Ct_Freezing (SA, P : Real) return Result is
      R : constant Result := T_Freezing (SA, P);
   begin
      if R.Kind /= Ok then
         return R;
      end if;
      declare
         C : constant Result := Con.Ct_From_T (SA, R.Value, P);
      begin
         return (if C.Kind = Ok then Value (C.Value) else C);
      end;
   end Ct_Freezing;

   function T_Freezing_Air (SA, P, Saturation_Fraction : Real) return Result is
      Pure     : constant Real := Real (Long_Float'(2.4E-3));
      Standard : constant Real := Real (Long_Float'(1.9E-3));
      Sa_Std   : constant Real := Real (Long_Float'(35.16504));
      Check    : constant Result := Check_Inputs (SA, P);
   begin
      if Check.Kind /= Ok then
         return Check;
      elsif not Is_Finite (Saturation_Fraction) then
         return Invalid ("saturation_fraction", "must be finite");
      elsif Saturation_Fraction < 0.0 or else Saturation_Fraction > 1.0 then
         return Invalid ("saturation_fraction", "must be from 0 to 1");
      end if;
      declare
         Free : constant Result := T_Freezing (SA, P);
      begin
         if Free.Kind /= Ok or else Saturation_Fraction = 0.0 then
            return Free;
         end if;
         return
           Value
             (Free.Value
              - Saturation_Fraction
                * (Pure + (Standard - Pure) * (SA / Sa_Std)));
      end;
   end T_Freezing_Air;

   function Ct_Freezing_Air (SA, P, Saturation_Fraction : Real) return Result
   is
   begin
      if Saturation_Fraction = 0.0 then
         return Ct_Freezing (SA, P);
      end if;
      declare
         T : constant Result := T_Freezing_Air (SA, P, Saturation_Fraction);
      begin
         if T.Kind /= Ok then
            return T;
         end if;
         declare
            C : constant Result := Con.Ct_From_T (SA, T.Value, P);
         begin
            return (if C.Kind = Ok then Value (C.Value) else C);
         end;
      end;
   end Ct_Freezing_Air;

   function Fail (R : Result) return Pair_Result;
   function Fail (R : Result) return Pair_Result is
   begin
      case R.Kind is
         when Ok             =>
            return (Ok, 0, 0, [0.0, 0.0]);

         when Invalid_Input  =>
            return (Invalid_Input, R.Name_Length, R.Reason_Length, R.Failure);

         when No_Value       =>
            return (No_Value, R.Name_Length, R.Reason_Length, R.Failure);

         when No_Convergence =>
            return (No_Convergence, R.Name_Length, R.Reason_Length, R.Failure);
      end case;
   end Fail;

   function No_Val (Reason : String) return Result;
   function No_Val (Reason : String) return Result
   is (No_Value, 0, Reason'Length, (No_Value, 0, Reason'Length, Reason));

   --  Freezing temperature, D = g_t - sa g_st - gi_t and the pressure
   --  analogue Dp at the freezing state.
   function Terms (SA, P : Real; Tf, D, Dp : out Real) return Result;
   function Terms (SA, P : Real; Tf, D, Dp : out Real) return Result is
      R : constant Result := T_Freezing (SA, P);
   begin
      Tf := 0.0;
      D := 0.0;
      Dp := 0.0;
      if R.Kind /= Ok then
         return R;
      end if;
      Tf := R.Value;
      D :=
        G.Gibbs_Unchecked (0, 1, 0, SA, Tf, P)
        - I.Gibbs_Ice_Unchecked (1, 0, Tf, P);
      Dp :=
        G.Gibbs_Unchecked (0, 0, 1, SA, Tf, P)
        - I.Gibbs_Ice_Unchecked (0, 1, Tf, P);
      if SA /= 0.0 then
         D := D - SA * G.Gibbs_Unchecked (1, 1, 0, SA, Tf, P);
         Dp := Dp - SA * G.Gibbs_Unchecked (1, 0, 1, SA, Tf, P);
      end if;
      return Value (0.0);
   end Terms;

   function Scalar (SA, P : Real; Kind : Natural) return Result;
   function Scalar (SA, P : Real; Kind : Natural) return Result is
      Tf, D, Dp : Real;
      Check     : Result := Value (0.0);
   begin
      if Kind = 0 then
         Check := Check_Positive ("sa", SA);
         if Check.Kind /= Ok then
            return Check;
         end if;
      end if;
      Check := Terms (SA, P, Tf, D, Dp);
      if Check.Kind /= Ok then
         return Check;
      end if;
      case Kind is
         when 0      =>
            return Value (SA * G.Gibbs_Unchecked (2, 0, 0, SA, Tf, P) / D);

         when 1      =>
            return Value (-Dp / D);

         when others =>
            return Value ((T0 + Tf) * (-D));
      end case;
   end Scalar;

   function T_Freezing_Dsa (SA, P : Real) return Result
   is (Scalar (SA, P, 0));
   function T_Freezing_Dp (SA, P : Real) return Result
   is (Scalar (SA, P, 1));
   function Latentheat_Melting (SA, P : Real) return Result
   is (Scalar (SA, P, 2));

   --  Uncertain forms. State is the freezing point and its gradient.
   function Check_Pair (SA, P : Measured; Rho : Real) return Result;
   function Check_Pair (SA, P : Measured; Rho : Real) return Result is
      C : Result := Check_Measured (SA);
   begin
      if C.Kind = Ok then
         C := Check_Measured (P);
      end if;
      if C.Kind = Ok then
         C := Check_Correlation (Rho);
      end if;
      return C;
   end Check_Pair;

   function T_Freezing
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result
   is
      Plain       : constant Result := T_Freezing (SA.Value, P.Value);
      Check       : constant Result := Check_Pair (SA, P, Rho);
      Tf, D, Dp   : Real;
      Terms_Check : Result;
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      Terms_Check := Terms (SA.Value, P.Value, Tf, D, Dp);
      if Terms_Check.Kind /= Ok then
         return Failed (Terms_Check);
      end if;
      if SA.Value = 0.0 and then SA.Std_Dev > 0.0 then
         return Seam_Error;
      end if;
      declare
         Gs : constant Real :=
           (if SA.Value > 0.0
            then
              SA.Value * G.Gibbs_Unchecked (2, 0, 0, SA.Value, Tf, P.Value) / D
            else 0.0);
      begin
         return Propagate_Sa_P (Plain, Gs, -Dp * Dbar_To_Pa / D, SA, P, Rho);
      end;
   end T_Freezing;

   function Ct_Freezing
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result
   is
      Plain       : constant Result := Ct_Freezing (SA.Value, P.Value);
      Check       : constant Result := Check_Pair (SA, P, Rho);
      Tf, D, Dp   : Real;
      Terms_Check : Result;
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      Terms_Check := Terms (SA.Value, P.Value, Tf, D, Dp);
      if Terms_Check.Kind /= Ok then
         return Failed (Terms_Check);
      end if;
      if SA.Value = 0.0 and then SA.Std_Dev > 0.0 then
         return Seam_Error;
      end if;
      declare
         S  : constant Real := SA.Value;
         Pp : constant Real := P.Value;
         Pt : constant Result := Pot.Pt0_From_T (S, Tf, Pp);
         Ts : constant Real :=
           (if S > 0.0
            then S * G.Gibbs_Unchecked (2, 0, 0, S, Tf, Pp) / D
            else 0.0);
         Tp : constant Real := -Dp * Dbar_To_Pa / D;
      begin
         if Pt.Kind /= Ok then
            return Failed (Pt);
         end if;
         declare
            Ptv  : constant Real := Pt.Value;
            A    : constant Real := T0 + Ptv;
            Gtt0 : constant Real := G.Gibbs_Unchecked (0, 2, 0, S, Ptv, 0.0);
            Gtt  : constant Real := G.Gibbs_Unchecked (0, 2, 0, S, Tf, Pp);
            Gtp  : constant Real :=
              G.Gibbs_Unchecked (0, 1, 1, S, Tf, Pp) * Dbar_To_Pa;
            --  d pt / d sa at fixed t, p, and d pt / d p at fixed sa, t.
            Pts  : constant Real :=
              (if S > 0.0
               then
                 (G.Gibbs_Unchecked (1, 1, 0, S, Tf, Pp)
                  - G.Gibbs_Unchecked (1, 1, 0, S, Ptv, 0.0))
                 / Gtt0
               else 0.0);
            Ptp  : constant Real := Gtp / Gtt0;
            Ptt  : constant Real := Gtt / Gtt0;
            Cs   : constant Real :=
              (if S > 0.0
               then
                 G.Gibbs_Unchecked (1, 0, 0, S, Ptv, 0.0)
                 - A * G.Gibbs_Unchecked (1, 1, 0, S, Ptv, 0.0)
               else 0.0);
            Cpt  : constant Real := -A * Gtt0 / CP0;
         begin
            return
              Propagate_Sa_P
                (Plain,
                 Cs / CP0 + Cpt * (Pts + Ptt * Ts),
                 Cpt * (Ptp + Ptt * Tp),
                 SA,
                 P,
                 Rho);
         end;
      end;
   end Ct_Freezing;

   function Freezing_Root
     (Root : Result; Floor : Real; Reason : String) return Result;
   function Freezing_Root
     (Root : Result; Floor : Real; Reason : String) return Result is
   begin
      if Root.Kind = Ok and then Root.Value < Floor then
         return No_Val (Reason);
      end if;
      return (if Root.Kind = Ok then Value (Root.Value) else Root);
   end Freezing_Root;

   function Sa_Freezing_From_T (T, P : Real) return Result is
      Check : Result := Check_Finite ("t", T);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      Check := Check_Non_Negative ("p", P);
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         Limit : constant Result := T_Freezing (0.0, P);

         function Step (X : Real; Residual, Slope : out Real) return Result;
         function Step (X : Real; Residual, Slope : out Real) return Result is
         begin
            Residual :=
              G.Gibbs_Unchecked (0, 0, 0, X, T, P)
              - X * G.Gibbs_Unchecked (1, 0, 0, X, T, P)
              - I.Gibbs_Ice_Unchecked (0, 0, T, P);
            Slope := -X * G.Gibbs_Unchecked (2, 0, 0, X, T, P);
            return Value (0.0);
         end Step;

         package S is new Ricemath_Teos10.Numerics.Solve (Step);
      begin
         if Limit.Kind /= Ok then
            return Limit;
         elsif T > Limit.Value then
            return No_Val ("t is above the freezing point of pure water");
         end if;
         return
           Freezing_Root
             (S.Newton (Real (Long_Float'(35.16504))),
              0.0,
              "no salinity at least zero freezes at this temperature");
      end;
   end Sa_Freezing_From_T;

   function Enthalpy_Parts
     (SA, CT, P : Real; H, Hc, Hs : out Real) return Result;
   function Enthalpy_Parts
     (SA, CT, P : Real; H, Hc, Hs : out Real) return Result
   is
      T  : constant Result := Con.T_From_Ct (SA, CT, P);
      Pt : constant Result := Con.Pt_From_Ct (SA, CT);
      E  : Result;
   begin
      H := 0.0;
      Hc := 0.0;
      Hs := 0.0;
      if T.Kind /= Ok then
         return T;
      elsif Pt.Kind /= Ok then
         return Pt;
      end if;
      E := CP.Enthalpy (SA, CT, P);
      if E.Kind /= Ok then
         return E;
      end if;
      declare
         Ta : constant Real := T0 + T.Value;
         Pa : constant Real := T0 + Pt.Value;
      begin
         H := E.Value;
         Hc := CP0 * Ta / Pa;
         Hs :=
           G.Gibbs_Unchecked (1, 0, 0, SA, T.Value, P)
           - Ta * G.Gibbs_Unchecked (1, 0, 0, SA, Pt.Value, 0.0) / Pa;
      end;
      return Value (0.0);
   end Enthalpy_Parts;

   function Check_Melting (SA, CT, P : Real) return Result;
   function Check_Melting (SA, CT, P : Real) return Result is
      Check : Result := Check_Positive ("sa", SA);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      Check := Check_Finite ("ct", CT);
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Check_Non_Negative ("p", P);
   end Check_Melting;

   function Melting_Ice_Sa_Ct_Ratio (SA, CT, P, T_Ih : Real) return Result is
      Check     : Result := Check_Melting (SA, CT, P);
      H, Hc, Hs : Real;
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      Check := Check_Finite ("t_ih", T_Ih);
      if Check.Kind /= Ok then
         return Check;
      end if;
      Check := Enthalpy_Parts (SA, CT, P, H, Hc, Hs);
      if Check.Kind /= Ok then
         return Check;
      end if;
      Check := I.Enthalpy_Ice (T_Ih, P);
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (SA * Hc / (H - Check.Value - SA * Hs));
   end Melting_Ice_Sa_Ct_Ratio;

   function Melting_Ice_Equilibrium_Sa_Ct_Ratio (SA, P : Real) return Result is
      Check : Result := Check_Positive ("sa", SA);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      declare
         Tf : constant Result := T_Freezing (SA, P);
      begin
         if Tf.Kind /= Ok then
            return Tf;
         end if;
         Check := Con.Ct_From_T (SA, Tf.Value, P);
         if Check.Kind /= Ok then
            return Check;
         end if;
         return Melting_Ice_Sa_Ct_Ratio (SA, Check.Value, P, Tf.Value);
      end;
   end Melting_Ice_Equilibrium_Sa_Ct_Ratio;

   function Melting_Ice_Into_Seawater
     (SA, CT, P, W_Ih, T_Ih : Real) return Pair_Result
   is
      Check : Result := Check_Melting (SA, CT, P);
   begin
      if Check.Kind /= Ok then
         return Fail (Check);
      elsif not Is_Finite (W_Ih) or else W_Ih < 0.0 or else W_Ih >= 1.0 then
         return Fail (Invalid ("w_ih", "must be at least 0 and below 1"));
      end if;
      Check := Check_Finite ("t_ih", T_Ih);
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      declare
         Keep : constant Real := 1.0 - W_Ih;
         Sf   : constant Real := Keep * SA;
         H    : constant Result := CP.Enthalpy (SA, CT, P);
         Hi   : constant Result := I.Enthalpy_Ice (T_Ih, P);
      begin
         if H.Kind /= Ok then
            return Fail (H);
         elsif Hi.Kind /= Ok then
            return Fail (Hi);
         end if;
         declare
            Hf : constant Real := Keep * H.Value + W_Ih * Hi.Value;

            function Step (X : Real; Residual, Slope : out Real) return Result;
            function Step (X : Real; Residual, Slope : out Real) return Result
            is
               Hx, Hc, Hs : Real;
               E          : constant Result :=
                 Enthalpy_Parts (Sf, X, P, Hx, Hc, Hs);
            begin
               Residual := Hx - Hf;
               Slope := Hc;
               return E;
            end Step;

            package S is new Ricemath_Teos10.Numerics.Solve (Step);
            Cf : constant Result := S.Newton (CT);
         begin
            if Cf.Kind /= Ok then
               return Fail (Cf);
            end if;
            Check := Value (Sf);
            if Check.Kind /= Ok then
               return Fail (Check);
            end if;
            return (Ok, 0, 0, [Sf, Cf.Value]);
         end;
      end;
   end Melting_Ice_Into_Seawater;

   function Ct_Freezing_First_Derivatives (SA, P : Real) return Pair_Result is
      use Ricemath_Teos10.Coefficients;
      Tf, D, Mu_P : Real;
      Check       : Result := Terms (SA, P, Tf, D, Mu_P);
   begin
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      Check := Pot.Pt0_From_T (SA, Tf, P);
      if Check.Kind /= Ok then
         return Fail (Check);
      end if;
      declare
         Pt      : constant Real := Check.Value;
         A       : constant Real := T0 + Pt;
         Thermal : constant Real := G.Gibbs_Unchecked (0, 2, 0, SA, Tf, P);
         Dt      : Real;
         Solute  : Real;
         Sfc     : constant Long_Float := SFAC;
      begin
         if SA = 0.0 then
            declare
               Dilution : Real := 0.0;
               Regular  : Real := 0.0;
            begin
               for C of Saline loop
                  if C.I = 1 then
                     Dilution :=
                       Dilution
                       + Real (C.C * Sfc * 0.5)
                         * Powu (Tf * 0.025, C.J)
                         * Powu (P * 1.0E-4, C.K);
                  elsif C.I = 2 then
                     Regular :=
                       Regular
                       + Real (C.C * Sfc)
                         * Powu (Pt * 0.025, C.J)
                         * (if C.K = 0 then 1.0 else 0.0);
                     if C.J > 0 then
                        Regular :=
                          Regular
                          - A
                            * Real (C.C * Sfc * 0.025 * Long_Float (C.J))
                            * Powu (Tf * 0.025, C.J - 1)
                            * Powu (P * 1.0E-4, C.K);
                     end if;
                  end if;
               end loop;
               Dt := Dilution / D;
               Solute := Regular;
            end;
         else
            Dt := SA * G.Gibbs_Unchecked (2, 0, 0, SA, Tf, P) / D;
            Solute :=
              G.Gibbs_Unchecked (1, 0, 0, SA, Pt, 0.0)
              - A * G.Gibbs_Unchecked (1, 1, 0, SA, Tf, P);
         end if;
         declare
            Ds       : constant Real := (Solute - A * Thermal * Dt) / CP0;
            Pressure : constant Real := -Mu_P / D;
            Dp       : constant Real :=
              -A
              * (G.Gibbs_Unchecked (0, 1, 1, SA, Tf, P) + Thermal * Pressure)
              / CP0;
         begin
            Check := Value (Ds);
            if Check.Kind /= Ok then
               return Fail (Check);
            end if;
            Check := Value (Dp);
            if Check.Kind /= Ok then
               return Fail (Check);
            end if;
            return (Ok, 0, 0, [Ds, Dp]);
         end;
      end;
   end Ct_Freezing_First_Derivatives;

   --  Root of CtFreezing = CT in the salinity or, if Pressure, the
   --  pressure (x / 1e4 in the solve).
   function Freezing_Inverse
     (CT, Fixed : Real; Pressure : Boolean) return Result;
   function Freezing_Inverse
     (CT, Fixed : Real; Pressure : Boolean) return Result
   is
      Start : constant Real :=
        (if Pressure then 0.0 else Real (Long_Float'(35.16504)));
      Scale : constant Real := (if Pressure then 1.0E4 else 1.0);
      Floor : constant Real := (if Pressure then -1.0E-6 else 0.0);
      Above : constant String :=
        (if Pressure
         then "ct is above surface freezing"
         else "ct is above pure-water freezing");
      Below : constant String :=
        (if Pressure
         then "negative freezing pressure"
         else "negative freezing salinity");

      function Sa_Of (X : Real) return Real
      is (if Pressure then Fixed else X);
      function P_Of (X : Real) return Real
      is (if Pressure then X else Fixed);

      Limit : constant Result := Ct_Freezing (Sa_Of (0.0), P_Of (0.0));

      function Step (X : Real; Residual, Slope : out Real) return Result;
      function Step (X : Real; Residual, Slope : out Real) return Result is
         Q  : constant Real := Real'Max (X, 0.0);
         Sa : constant Real := Sa_Of (Q * Scale);
         Pr : constant Real := P_Of (Q * Scale);
         Dr : constant Pair_Result := Ct_Freezing_First_Derivatives (Sa, Pr);
      begin
         Residual := 0.0;
         Slope := 0.0;
         if Dr.Kind /= Ok then
            return
              (case Dr.Kind is
                 when Invalid_Input =>
                   (Invalid_Input,
                    Dr.Name_Length,
                    Dr.Reason_Length,
                    Dr.Failure),
                 when No_Value      =>
                   (No_Value, Dr.Name_Length, Dr.Reason_Length, Dr.Failure),
                 when others        =>
                   (No_Convergence,
                    Dr.Name_Length,
                    Dr.Reason_Length,
                    Dr.Failure));
         end if;
         Slope :=
           (if Pressure then Dr.Values (2) * Scale * Scale else Dr.Values (1));
         declare
            C : constant Result := Ct_Freezing (Sa, Pr);
         begin
            if C.Kind /= Ok then
               return C;
            end if;
            Residual := C.Value - CT + (X - Q) * Slope;
         end;
         return Value (0.0);
      end Step;

      package S is new Ricemath_Teos10.Numerics.Solve (Step);
   begin
      if Limit.Kind /= Ok then
         return Limit;
      end if;
      declare
         Slack : constant Real :=
           64.0 * Real'Model_Epsilon * (T0 + abs Limit.Value);
      begin
         if CT > Limit.Value + Slack then
            return No_Val (Above);
         elsif CT >= Limit.Value - Slack then
            return Value (0.0);
         end if;
         declare
            Root : constant Result := S.Newton (Start);
            Fr   : constant Result :=
              Freezing_Root
                ((if Root.Kind = Ok then Value (Root.Value * Scale) else Root),
                 Floor,
                 Below);
         begin
            return
              (if Fr.Kind = Ok then Value (Real'Max (Fr.Value, 0.0)) else Fr);
         end;
      end;
   end Freezing_Inverse;

   function Sa_Freezing_From_Ct (CT, P : Real) return Result is
      Check : Result := Check_Finite ("ct", CT);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      Check := Check_Non_Negative ("p", P);
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Freezing_Inverse (CT, P, False);
   end Sa_Freezing_From_Ct;

   function Pressure_Freezing_Ct (SA, CT : Real) return Result is
      Check : Result := Check_Non_Negative ("sa", SA);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      Check := Check_Finite ("ct", CT);
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Freezing_Inverse (CT, SA, True);
   end Pressure_Freezing_Ct;

   function Pot_Enthalpy_Ice_Freezing (SA, P : Real) return Result is
      Tf : constant Result := T_Freezing (SA, P);
   begin
      if Tf.Kind /= Ok then
         return Tf;
      end if;
      declare
         Pt : constant Result := I.Pt0_From_T_Ice (Tf.Value, P);
      begin
         return (if Pt.Kind = Ok then I.Enthalpy_Ice (Pt.Value, 0.0) else Pt);
      end;
   end Pot_Enthalpy_Ice_Freezing;
   --  Uncertain forms of the scalar functions of two inputs. The gradient is
   --  a 5-point finite difference of the plain call (step 1.0E-3 times the
   --  larger of |x| and 1); near a lower limit of 0 the stencil moves to the
   --  right. An SA input of value 0 with std_dev above 0 gives the seam error.
   generic
      with function F (A, B : Real) return Result;
      Name_A, Name_B : String;
      Lo_A, Lo_B : Real;
      A_Is_Sa : Boolean;
   package Two_Inputs is
      function Eval
        (Plain : Result; A, B : Measured; Rho : Real) return Measured_Result;
   end Two_Inputs;

   package body Two_Inputs is
      function Slope
        (X : Real; Low : Real; At_A : Boolean; A, B : Real; Bad : out Result)
         return Real;
      function Slope
        (X : Real; Low : Real; At_A : Boolean; A, B : Real; Bad : out Result)
         return Real
      is
         H   : constant Real := 1.0E-3 * Real'Max (abs X, 1.0);
         Fwd : constant Boolean := X - 2.0 * H < Low;
         Y   : array (0 .. 4) of Real := [others => 0.0];
         Off : Real;
         R   : Result;
      begin
         Bad := Value (0.0);
         for K in 0 .. 4 loop
            Off := (if Fwd then Real (K) * H else Real (K - 2) * H);
            R := (if At_A then F (X + Off, B) else F (A, X + Off));
            if R.Kind /= Ok then
               Bad := R;
               return 0.0;
            end if;
            Y (K) := R.Value;
         end loop;
         if Fwd then
            return
              (-25.0 * Y (0)
               + 48.0 * Y (1)
               - 36.0 * Y (2)
               + 16.0 * Y (3)
               - 3.0 * Y (4))
              / (12.0 * H);
         end if;
         return (Y (0) - 8.0 * Y (1) + 8.0 * Y (3) - Y (4)) / (12.0 * H);
      end Slope;

      function Eval
        (Plain : Result; A, B : Measured; Rho : Real) return Measured_Result
      is
         Check : Result := Check_Measured (A);
         Bad   : Result;
      begin
         if Check.Kind = Ok then
            Check := Check_Measured (B);
         end if;
         if Check.Kind = Ok then
            Check := Check_Correlation (Rho);
         end if;
         if Check.Kind /= Ok then
            return Failed (Check);
         elsif Plain.Kind /= Ok then
            return Failed (Plain);
         elsif A_Is_Sa and then A.Value = 0.0 and then A.Std_Dev > 0.0 then
            return Seam_Error;
         end if;
         declare
            Ga  : constant Real :=
              Slope (A.Value, Lo_A, True, A.Value, B.Value, Bad);
            Gb  : Real := 0.0;
            Var : Real;
            Sd  : Real;
         begin
            if Bad.Kind /= Ok then
               return Failed (Bad);
            end if;
            Gb := Slope (B.Value, Lo_B, False, A.Value, B.Value, Bad);
            if Bad.Kind /= Ok then
               return Failed (Bad);
            end if;
            Var :=
              (Ga * A.Std_Dev)
              **2
              + (Gb * B.Std_Dev)**2
              + 2.0 * Ga * Gb * A.Std_Dev * B.Std_Dev * Rho;
            Sd := (if Var > 0.0 then Sqrt (Var) else 0.0);
            if not Is_Finite (Sd) then
               return
                 Failed
                   (Invalid ("std_dev", "the propagated value is not finite"));
            end if;
            declare
               Text : constant String :=
                 (if Lo_A = 0.0 and then A.Value - 2.0 * A.Std_Dev < 0.0
                  then "near_limit: " & Name_A
                  elsif Lo_B = 0.0 and then B.Value - 2.0 * B.Std_Dev < 0.0
                  then "near_limit: " & Name_B
                  else "");
            begin
               return
                 (Name_Length   => 0,
                  Reason_Length => 0,
                  Note_Length   => Text'Length,
                  Count         => 2,
                  Kind          => Ok,
                  Number        => Plain.Value,
                  Std_Dev       => Sd,
                  Grad          => [Ga, Gb],
                  Note          => Text,
                  Name          => "",
                  Reason        => "");
            end;
         end;
      end Eval;
   end Two_Inputs;

   No_Limit : constant Real := -Real'Last;

   function T_Freezing_Air
     (SA, P : Measured; Saturation_Fraction : Real; Rho : Real := 0.0)
      return Measured_Result
   is
      function F (A, B : Real) return Result
      is (T_Freezing_Air (A, B, Saturation_Fraction));
      package U is new Two_Inputs (F, "sa", "p", 0.0, 0.0, True);
   begin
      return
        U.Eval
          (T_Freezing_Air (SA.Value, P.Value, Saturation_Fraction),
           SA,
           P,
           Rho);
   end T_Freezing_Air;

   function Ct_Freezing_Air
     (SA, P : Measured; Saturation_Fraction : Real; Rho : Real := 0.0)
      return Measured_Result
   is
      function F (A, B : Real) return Result
      is (Ct_Freezing_Air (A, B, Saturation_Fraction));
      package U is new Two_Inputs (F, "sa", "p", 0.0, 0.0, True);
   begin
      return
        U.Eval
          (Ct_Freezing_Air (SA.Value, P.Value, Saturation_Fraction),
           SA,
           P,
           Rho);
   end Ct_Freezing_Air;

   function T_Freezing_Dsa
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result
   is
      package U is new Two_Inputs (T_Freezing_Dsa, "sa", "p", 0.0, 0.0, True);
   begin
      return U.Eval (T_Freezing_Dsa (SA.Value, P.Value), SA, P, Rho);
   end T_Freezing_Dsa;

   function T_Freezing_Dp
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result
   is
      package U is new Two_Inputs (T_Freezing_Dp, "sa", "p", 0.0, 0.0, True);
   begin
      return U.Eval (T_Freezing_Dp (SA.Value, P.Value), SA, P, Rho);
   end T_Freezing_Dp;

   function Latentheat_Melting
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result
   is
      package U is new
        Two_Inputs (Latentheat_Melting, "sa", "p", 0.0, 0.0, True);
   begin
      return U.Eval (Latentheat_Melting (SA.Value, P.Value), SA, P, Rho);
   end Latentheat_Melting;

   function Pot_Enthalpy_Ice_Freezing
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result
   is
      package U is new
        Two_Inputs (Pot_Enthalpy_Ice_Freezing, "sa", "p", 0.0, 0.0, True);
   begin
      return
        U.Eval (Pot_Enthalpy_Ice_Freezing (SA.Value, P.Value), SA, P, Rho);
   end Pot_Enthalpy_Ice_Freezing;

   function Sa_Freezing_From_T
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result
   is
      package U is new
        Two_Inputs (Sa_Freezing_From_T, "t", "p", No_Limit, 0.0, False);
   begin
      return U.Eval (Sa_Freezing_From_T (T.Value, P.Value), T, P, Rho);
   end Sa_Freezing_From_T;

   function Sa_Freezing_From_Ct
     (CT, P : Measured; Rho : Real := 0.0) return Measured_Result
   is
      package U is new
        Two_Inputs (Sa_Freezing_From_Ct, "ct", "p", No_Limit, 0.0, False);
   begin
      return U.Eval (Sa_Freezing_From_Ct (CT.Value, P.Value), CT, P, Rho);
   end Sa_Freezing_From_Ct;

   function Pressure_Freezing_Ct
     (SA, CT : Measured; Rho : Real := 0.0) return Measured_Result
   is
      package U is new
        Two_Inputs (Pressure_Freezing_Ct, "sa", "ct", 0.0, No_Limit, True);
   begin
      return U.Eval (Pressure_Freezing_Ct (SA.Value, CT.Value), SA, CT, Rho);
   end Pressure_Freezing_Ct;
   --  N-input form: 5-point finite difference of F for each input and the
   --  full quadratic form with the correlation matrix R.
   type Measured_List is array (Positive range <>) of Measured;
   type Name_List is array (Positive range <>) of String (1 .. 4);

   function Check_Matrix (R : Correlation_Matrix) return Result;
   function Check_Matrix (R : Correlation_Matrix) return Result is
      N   : constant Natural := R'Length (1);
      Tol : constant Real := 1.0E-10;
      L   : Correlation_Matrix (1 .. N, 1 .. N) := [others => [others => 0.0]];
      D   : Real;
      S   : Real;
      Pv  : Real;
      Bad : constant String := "must be symmetric, with diagonal 1 and PSD";
   begin
      for I in 1 .. N loop
         if not Is_Finite (R (I, I)) or else abs (R (I, I) - 1.0) > 1.0E-12
         then
            return Invalid ("r", Bad);
         end if;
         for J in 1 .. I - 1 loop
            if not Is_Finite (R (I, J))
              or else not Is_Finite (R (J, I))
              or else abs (R (I, J) - R (J, I)) > 1.0E-12
            then
               return Invalid ("r", Bad);
            end if;
         end loop;
      end loop;
      for J in 1 .. N loop
         D := R (J, J);
         for K in 1 .. J - 1 loop
            D := D - L (J, K) * L (J, K);
         end loop;
         if D < -Tol then
            return Invalid ("r", Bad);
         end if;
         Pv := (if D > Tol then Sqrt (D) else 0.0);
         L (J, J) := Pv;
         for I in J + 1 .. N loop
            S := R (I, J);
            for K in 1 .. J - 1 loop
               S := S - L (I, K) * L (J, K);
            end loop;
            if Pv = 0.0 then
               if abs S > Tol then
                  return Invalid ("r", Bad);
               end if;
            else
               L (I, J) := S / Pv;
            end if;
         end loop;
      end loop;
      return Value (0.0);
   end Check_Matrix;

   generic
      N : Positive;
      with function F (X : Gradient) return Result;
   package N_Inputs is
      function Eval
        (Plain : Result;
         M     : Measured_List;
         R     : Correlation_Matrix;
         Lo    : Gradient;
         Names : Name_List) return Measured_Result;
   end N_Inputs;

   package body N_Inputs is
      function Eval
        (Plain : Result;
         M     : Measured_List;
         R     : Correlation_Matrix;
         Lo    : Gradient;
         Names : Name_List) return Measured_Result
      is
         Check : Result := Value (0.0);
         G     : Gradient (1 .. N) := [others => 0.0];
         Var   : Real := 0.0;
         Sd    : Real;
         Base  : Gradient (1 .. N);
      begin
         for I in 1 .. N loop
            Base (I) := M (I).Value;
            if Check.Kind = Ok then
               Check := Check_Measured (M (I));
            end if;
         end loop;
         if Check.Kind = Ok then
            Check := Check_Matrix (R);
         end if;
         if Check.Kind /= Ok then
            return Failed (Check);
         elsif Plain.Kind /= Ok then
            return Failed (Plain);
         end if;
         for I in 1 .. N loop
            declare
               X   : constant Real := M (I).Value;
               H   : constant Real := 1.0E-3 * Real'Max (abs X, 1.0);
               Fwd : constant Boolean := X - 2.0 * H < Lo (I);
               Y   : array (0 .. 4) of Real := [others => 0.0];
               Arg : Gradient (1 .. N) := Base;
               Rs  : Result;
            begin
               for K in 0 .. 4 loop
                  Arg (I) :=
                    X + (if Fwd then Real (K) * H else Real (K - 2) * H);
                  Rs := F (Arg);
                  if Rs.Kind /= Ok then
                     return Failed (Rs);
                  end if;
                  Y (K) := Rs.Value;
               end loop;
               G (I) :=
                 (if Fwd
                  then
                    (-25.0 * Y (0)
                     + 48.0 * Y (1)
                     - 36.0 * Y (2)
                     + 16.0 * Y (3)
                     - 3.0 * Y (4))
                    / (12.0 * H)
                  else
                    (Y (0) - 8.0 * Y (1) + 8.0 * Y (3) - Y (4)) / (12.0 * H));
            end;
         end loop;
         for I in 1 .. N loop
            for J in 1 .. N loop
               Var :=
                 Var
                 + G (I) * G (J) * M (I).Std_Dev * M (J).Std_Dev * R (I, J);
            end loop;
         end loop;
         Sd := (if Var > 0.0 then Sqrt (Var) else 0.0);
         if not Is_Finite (Sd) then
            return
              Failed
                (Invalid ("std_dev", "the propagated value is not finite"));
         end if;
         declare
            Text : String (1 .. 16) := [others => ' '];
            Last : Natural := 0;
         begin
            for I in 1 .. N loop
               if Lo (I) = 0.0 and then M (I).Value - 2.0 * M (I).Std_Dev < 0.0
               then
                  declare
                     Nm : constant String :=
                       (if Names (I) (3) = ' '
                        then Names (I) (1 .. 2)
                        elsif Names (I) (4) = ' '
                        then Names (I) (1 .. 3)
                        else Names (I));
                  begin
                     Last := 12 + Nm'Length;
                     Text (1 .. Last) := "near_limit: " & Nm;
                  end;
                  exit;
               end if;
            end loop;
            return
              (Name_Length   => 0,
               Reason_Length => 0,
               Note_Length   => Last,
               Count         => N,
               Kind          => Ok,
               Number        => Plain.Value,
               Std_Dev       => Sd,
               Grad          => G,
               Note          => Text (1 .. Last),
               Name          => "",
               Reason        => "");
         end;
      end Eval;
   end N_Inputs;

   function Comp (Item : Pair_Result; K : Positive) return Result;
   function Comp (Item : Pair_Result; K : Positive) return Result is
   begin
      case Item.Kind is
         when Ok             =>
            return Value (Item.Values (K));

         when Invalid_Input  =>
            return
              (Invalid_Input,
               Item.Name_Length,
               Item.Reason_Length,
               Item.Failure);

         when No_Value       =>
            return
              (No_Value, Item.Name_Length, Item.Reason_Length, Item.Failure);

         when No_Convergence =>
            return
              (No_Convergence,
               Item.Name_Length,
               Item.Reason_Length,
               Item.Failure);
      end case;
   end Comp;

   function Melting_Ice_Equilibrium_Sa_Ct_Ratio
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result
   is
      package U is new
        Two_Inputs
          (Melting_Ice_Equilibrium_Sa_Ct_Ratio,
           "sa",
           "p",
           0.0,
           0.0,
           True);
   begin
      return
        U.Eval
          (Melting_Ice_Equilibrium_Sa_Ct_Ratio (SA.Value, P.Value),
           SA,
           P,
           Rho);
   end Melting_Ice_Equilibrium_Sa_Ct_Ratio;

   function Ct_Freezing_First_Derivatives
     (SA, P : Measured; Rho : Real := 0.0) return Pair_Measured
   is
      Plain : constant Pair_Result :=
        Ct_Freezing_First_Derivatives (SA.Value, P.Value);
      function F1 (A, B : Real) return Result
      is (Comp (Ct_Freezing_First_Derivatives (A, B), 1));
      function F2 (A, B : Real) return Result
      is (Comp (Ct_Freezing_First_Derivatives (A, B), 2));
      package U1 is new Two_Inputs (F1, "sa", "p", 0.0, 0.0, True);
      package U2 is new Two_Inputs (F2, "sa", "p", 0.0, 0.0, True);
   begin
      return
        [1 => U1.Eval (Comp (Plain, 1), SA, P, Rho),
         2 => U2.Eval (Comp (Plain, 2), SA, P, Rho)];
   end Ct_Freezing_First_Derivatives;

   function Melting_Ice_Sa_Ct_Ratio
     (SA, CT, P, T_Ih : Measured; R : Correlation_4 := Independent_4)
      return Measured_Result
   is
      function F (X : Gradient) return Result
      is (Melting_Ice_Sa_Ct_Ratio (X (1), X (2), X (3), X (4)));
      package U is new N_Inputs (4, F);
   begin
      return
        U.Eval
          (Melting_Ice_Sa_Ct_Ratio (SA.Value, CT.Value, P.Value, T_Ih.Value),
           [SA, CT, P, T_Ih],
           R,
           [0.0, No_Limit, 0.0, No_Limit],
           ["sa  ", "ct  ", "p   ", "t_ih"]);
   end Melting_Ice_Sa_Ct_Ratio;

   function Melting_Ice_Into_Seawater
     (SA, CT, P, W_Ih, T_Ih : Measured; R : Correlation_5 := Independent_5)
      return Pair_Measured
   is
      Plain : constant Pair_Result :=
        Melting_Ice_Into_Seawater
          (SA.Value, CT.Value, P.Value, W_Ih.Value, T_Ih.Value);
      function F1 (X : Gradient) return Result
      is (Comp
            (Melting_Ice_Into_Seawater (X (1), X (2), X (3), X (4), X (5)),
             1));
      function F2 (X : Gradient) return Result
      is (Comp
            (Melting_Ice_Into_Seawater (X (1), X (2), X (3), X (4), X (5)),
             2));
      package U1 is new N_Inputs (5, F1);
      package U2 is new N_Inputs (5, F2);
      Lo    : constant Gradient (1 .. 5) :=
        [0.0, No_Limit, 0.0, 0.0, No_Limit];
      Names : constant Name_List (1 .. 5) :=
        ["sa  ", "ct  ", "p   ", "w_ih", "t_ih"];
      M     : constant Measured_List (1 .. 5) := [SA, CT, P, W_Ih, T_Ih];
   begin
      return
        [1 => U1.Eval (Comp (Plain, 1), M, R, Lo, Names),
         2 => U2.Eval (Comp (Plain, 2), M, R, Lo, Names)];
   end Melting_Ice_Into_Seawater;
end Ricemath_Teos10.Numerics.Freezing;
