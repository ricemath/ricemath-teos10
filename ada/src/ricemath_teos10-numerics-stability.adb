with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Teos10.Numerics.Ct_Props;

package body Ricemath_Teos10.Numerics.Stability
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package Props is new Ricemath_Teos10.Numerics.Ct_Props;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Math64 is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   Pi64        : constant Long_Float := Ada.Numerics.Pi;
   Deg_C64     : constant Long_Float := 180.0 / Pi64;
   Rad_C64     : constant Long_Float := Pi64 / 180.0;
   Two         : constant Real := 2.0;
   Zero_Msg    : constant String := "the salinity difference is zero";
   Zero_Terms  : constant String := "both density terms are zero";
   Grav0_C64   : constant Long_Float := 9.780_327;
   Grav1_C64   : constant Long_Float := 5.2792E-3;
   Grav2_C64   : constant Long_Float := 2.32E-5;
   Grav3_C64   : constant Long_Float := 2.26E-7;
   Bottles_Msg : constant String := "must be greater than p1";

   function Failed (R : Result) return Boolean
   is (R.Kind /= Ok);

   --  Checks of the two bottles in signature order, then p2 > p1.
   function Check_Bottles (SA1, CT1, P1, SA2, CT2, P2 : Real) return Result;
   function Check_Bottles (SA1, CT1, P1, SA2, CT2, P2 : Real) return Result is
      Steps : constant array (1 .. 6) of Result :=
        [Check_Positive ("sa1", SA1),
         Check_Finite ("ct1", CT1),
         Check_Non_Negative ("p1", P1),
         Check_Positive ("sa2", SA2),
         Check_Finite ("ct2", CT2),
         Check_Non_Negative ("p2", P2)];
   begin
      for S of Steps loop
         if Failed (S) then
            return S;
         end if;
      end loop;
      return (if P2 <= P1 then Invalid ("p2", Bottles_Msg) else Value (0.0));
   end Check_Bottles;

   function N_Squared (SA1, CT1, P1, SA2, CT2, P2, Grav : Real) return Result
   is
      Check : constant Result := Check_Bottles (SA1, CT1, P1, SA2, CT2, P2);
      G     : constant Result := Check_Positive ("grav", Grav);
   begin
      if Failed (Check) then
         return Check;
      elsif Failed (G) then
         return G;
      end if;
      declare
         SA  : constant Real := (SA1 + SA2) / Two;
         CT  : constant Real := (CT1 + CT2) / Two;
         P   : constant Real := (P1 + P2) / Two;
         Rho : constant Result := Props.Rho (SA, CT, P);
         Al  : constant Result := Props.Alpha (SA, CT, P);
         Be  : constant Result := Props.Beta (SA, CT, P);
      begin
         if Failed (Rho) then
            return Rho;
         elsif Failed (Al) then
            return Al;
         elsif Failed (Be) then
            return Be;
         end if;
         return
           Value
             (Grav
              * Grav
              * Rho.Value
              * (Be.Value * (SA2 - SA1) - Al.Value * (CT2 - CT1))
              / ((P2 - P1) * Dbar_To_Pa));
      end;
   end N_Squared;

   --  Length checks shared by both profiles; Names are in check order.
   function Check_Lengths (SA, CT, P : Vector) return Result;
   function Check_Lengths (SA, CT, P : Vector) return Result is
   begin
      if SA'Length < 2 then
         return Invalid ("sa", "must contain at least two bottles");
      elsif CT'Length /= SA'Length then
         return Invalid ("ct", "length must equal sa length");
      elsif P'Length /= SA'Length then
         return Invalid ("p", "length must equal sa length");
      end if;
      return Value (0.0);
   end Check_Lengths;

   function N_Squared_Profile
     (SA, CT, P : Vector; Grav : Real; N2, P_Mid : in out Vector) return Result
   is
      Check : constant Result := Check_Lengths (SA, CT, P);
   begin
      if Failed (Check) then
         return Check;
      elsif N2'Length /= SA'Length - 1 then
         return Invalid ("n2", "length must equal sa length minus one");
      elsif P_Mid'Length /= SA'Length - 1 then
         return Invalid ("p_mid", "length must equal sa length minus one");
      end if;
      for I in 0 .. SA'Length - 2 loop
         declare
            A : constant Positive := SA'First + I;
            B : constant Positive := CT'First + I;
            C : constant Positive := P'First + I;
            R : constant Result :=
              N_Squared
                (SA (A),
                 CT (B),
                 P (C),
                 SA (A + 1),
                 CT (B + 1),
                 P (C + 1),
                 Grav);
         begin
            if Failed (R) then
               return R;
            end if;
            N2 (N2'First + I) := R.Value;
            P_Mid (P_Mid'First + I) := (P (C) + P (C + 1)) / Two;
         end;
      end loop;
      return Value (0.0);
   end N_Squared_Profile;

   --  Midpoint terms after the checks of N_Squared (no gravity).
   type Terms is record
      Status : Result;
      Al, Be : Real := 0.0;
      D_CT   : Real := 0.0;
      D_SA   : Real := 0.0;
   end record;

   function Pair_Terms (SA1, CT1, P1, SA2, CT2, P2 : Real) return Terms;
   function Pair_Terms (SA1, CT1, P1, SA2, CT2, P2 : Real) return Terms is
      Check : constant Result := Check_Bottles (SA1, CT1, P1, SA2, CT2, P2);
   begin
      if Failed (Check) then
         return (Status => Check, others => <>);
      end if;
      declare
         SA : constant Real := (SA1 + SA2) / Two;
         CT : constant Real := (CT1 + CT2) / Two;
         P  : constant Real := (P1 + P2) / Two;
         Al : constant Result := Props.Alpha (SA, CT, P);
         Be : constant Result := Props.Beta (SA, CT, P);
      begin
         if Failed (Al) then
            return (Status => Al, others => <>);
         elsif Failed (Be) then
            return (Status => Be, others => <>);
         end if;
         return (Value (0.0), Al.Value, Be.Value, CT1 - CT2, SA1 - SA2);
      end;
   end Pair_Terms;

   function Atan2 (Y, X : Real) return Real
   is (if Y = 0.0 and then X = 0.0 then 0.0 else Math.Arctan (Y, X));

   function Turner_Angle (SA1, CT1, P1, SA2, CT2, P2 : Real) return Result is
      T : constant Terms := Pair_Terms (SA1, CT1, P1, SA2, CT2, P2);
   begin
      if Failed (T.Status) then
         return T.Status;
      end if;
      return
        Value
          (Atan2 (T.Al * T.D_CT + T.Be * T.D_SA, T.Al * T.D_CT - T.Be * T.D_SA)
           * Real (Deg_C64));
   end Turner_Angle;

   function Stability_Ratio (SA1, CT1, P1, SA2, CT2, P2 : Real) return Result
   is
      T : constant Terms := Pair_Terms (SA1, CT1, P1, SA2, CT2, P2);
   begin
      if Failed (T.Status) then
         return T.Status;
      elsif T.D_SA = 0.0 then
         return
           (No_Value,
            0,
            Zero_Msg'Length,
            (No_Value, 0, Zero_Msg'Length, Zero_Msg));
      end if;
      return Value (T.Al * T.D_CT / (T.Be * T.D_SA));
   end Stability_Ratio;

   function Turner_Profile
     (SA, CT, P : Vector; Tu, Rsubrho, P_Mid : in out Vector) return Result
   is
      Check : constant Result := Check_Lengths (SA, CT, P);
      N     : constant Natural := SA'Length - 1;
   begin
      if Failed (Check) then
         return Check;
      elsif Tu'Length /= N then
         return Invalid ("tu", "length must equal sa length minus one");
      elsif Rsubrho'Length /= N then
         return Invalid ("rsubrho", "length must equal sa length minus one");
      elsif P_Mid'Length /= N then
         return Invalid ("p_mid", "length must equal sa length minus one");
      end if;
      for I in 0 .. N - 1 loop
         declare
            A : constant Positive := SA'First + I;
            B : constant Positive := CT'First + I;
            C : constant Positive := P'First + I;
            R : constant Result :=
              Turner_Angle
                (SA (A), CT (B), P (C), SA (A + 1), CT (B + 1), P (C + 1));
            Q : constant Result :=
              Stability_Ratio
                (SA (A), CT (B), P (C), SA (A + 1), CT (B + 1), P (C + 1));
         begin
            if Failed (R) then
               return R;
            end if;
            Tu (Tu'First + I) := R.Value;
            if Failed (Q) then
               return Q;
            end if;
            Rsubrho (Rsubrho'First + I) := Q.Value;
            P_Mid (P_Mid'First + I) := (P (C) + P (C + 1)) / Two;
         end;
      end loop;
      return Value (0.0);
   end Turner_Profile;

   function Grav (Lat, Z : Real) return Result is
   begin
      if not Is_Finite (Lat) or else abs Lat > 90.0 then
         return Invalid ("lat", "must be finite, absolute value at most 90");
      elsif not Is_Finite (Z) or else Z > 0.0 then
         return Invalid ("z", "must be finite and at most 0");
      end if;
      declare
         Sine : constant Long_Float := Math64.Sin (Long_Float (Lat) * Rad_C64);
         S    : constant Real := Real (Sine * Sine);
      begin
         return
           Value
             (Real (Grav0_C64)
              * (1.0 + (Real (Grav1_C64) + Real (Grav2_C64) * S) * S)
              * (1.0 - Real (Grav3_C64) * Z));
      end;
   end Grav;
   --  Derivatives of the midpoint alpha and beta, for the exact inputs.
   type Mid_Terms is record
      Status : Result;
      Rho    : Measured_Result;
      Al, Be : Measured_Result;
   end record;

   function Mid_Of (Items : Measured_List) return Mid_Terms;
   function Mid_Of (Items : Measured_List) return Mid_Terms is
      SA  : constant Measured :=
        ((Items (1).Value + Items (4).Value) / Two, 0.0);
      CT  : constant Measured :=
        ((Items (2).Value + Items (5).Value) / Two, 0.0);
      P   : constant Measured :=
        ((Items (3).Value + Items (6).Value) / Two, 0.0);
      Rho : constant Measured_Result := Props.Rho (SA, CT, P);
      Al  : constant Measured_Result := Props.Alpha (SA, CT, P);
      Be  : constant Measured_Result := Props.Beta (SA, CT, P);
   begin
      return (Value (0.0), Rho, Al, Be);
   end Mid_Of;

   function Failure_Of (T : Mid_Terms) return Measured_Result
   is (if T.Rho.Kind /= Ok
       then T.Rho
       elsif T.Al.Kind /= Ok
       then T.Al
       else T.Be);

   function Mid_Failed (T : Mid_Terms) return Boolean
   is (T.Rho.Kind /= Ok or else T.Al.Kind /= Ok or else T.Be.Kind /= Ok);

   function N_Squared
     (SA1, CT1, P1, SA2, CT2, P2, Grav : Measured;
      R                                : Correlation_7 := Independent_7)
      return Measured_Result
   is
      Items : constant Measured_List :=
        [SA1, CT1, P1, SA2, CT2, P2, Grav];
      Check : constant Result := Check_Inputs (Items, R);
      Plain : constant Result :=
        N_Squared
          (SA1.Value,
           CT1.Value,
           P1.Value,
           SA2.Value,
           CT2.Value,
           P2.Value,
           Grav.Value);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      declare
         T     : constant Mid_Terms := Mid_Of (Items);
      begin
         if Mid_Failed (T) then
            return Failure_Of (T);
         end if;
         declare
            Ro    : constant Real := T.Rho.Number;
            Al    : constant Real := T.Al.Number;
            Be    : constant Real := T.Be.Number;
            Ds    : constant Real := SA2.Value - SA1.Value;
            Dc    : constant Real := CT2.Value - CT1.Value;
            Dp    : constant Real := P2.Value - P1.Value;
            Inner : constant Real := Be * Ds - Al * Dc;
            X     : constant Real := Ro * Inner;
            C     : constant Real :=
              Grav.Value * Grav.Value / (Dp * Dbar_To_Pa);
            function Xm (I : Positive) return Real
            is (T.Rho.Grad (I) * Inner
                + Ro * (T.Be.Grad (I) * Ds - T.Al.Grad (I) * Dc));
         begin
            return
              Propagate_N
                (Plain,
                 [C * (0.5 * Xm (1) - Ro * Be),
                  C * (0.5 * Xm (2) + Ro * Al),
                  C * (0.5 * Xm (3) + X / Dp),
                  C * (0.5 * Xm (1) + Ro * Be),
                  C * (0.5 * Xm (2) - Ro * Al),
                  C * (0.5 * Xm (3) - X / Dp),
                  2.0 * Grav.Value * X / (Dp * Dbar_To_Pa)],
                 Items,
                 R,
                 "");
         end;
      end;
   end N_Squared;

   --  u = alpha d_ct and v = beta d_sa with their derivatives for the
   --  six inputs in argument order.
   type Pair_Data is record
      Status : Measured_Result;
      U, V   : Real := 0.0;
      Du, Dv : Gradient (1 .. 6) := [others => 0.0];
   end record;

   function Pair_Of (Items : Measured_List) return Pair_Data;
   function Pair_Of (Items : Measured_List) return Pair_Data is
      T   : constant Mid_Terms := Mid_Of (Items);
      Dct : constant Real := Items (2).Value - Items (5).Value;
      Dsa : constant Real := Items (1).Value - Items (4).Value;
   begin
      if Mid_Failed (T) then
         return (Status => Failure_Of (T), others => <>);
      end if;
      declare
         Ag : Gradient renames T.Al.Grad;
         Bg : Gradient renames T.Be.Grad;
         Al : constant Real := T.Al.Number;
         Be : constant Real := T.Be.Number;
         Du : constant Gradient (1 .. 6) :=
           [0.5 * Ag (1) * Dct,
            0.5 * Ag (2) * Dct + Al,
            0.5 * Ag (3) * Dct,
            0.5 * Ag (1) * Dct,
            0.5 * Ag (2) * Dct - Al,
            0.5 * Ag (3) * Dct];
         Dv : constant Gradient (1 .. 6) :=
           [0.5 * Bg (1) * Dsa + Be,
            0.5 * Bg (2) * Dsa,
            0.5 * Bg (3) * Dsa,
            0.5 * Bg (1) * Dsa - Be,
            0.5 * Bg (2) * Dsa,
            0.5 * Bg (3) * Dsa];
      begin
         return
           (Status => T.Rho,
            U      => Al * Dct,
            V      => Be * Dsa,
            Du     => Du,
            Dv     => Dv);
      end;
   end Pair_Of;

   function Turner_Angle
     (SA1, CT1, P1, SA2, CT2, P2 : Measured;
      R                          : Correlation_6 := Independent_6)
      return Measured_Result
   is
      Items : constant Measured_List := [SA1, CT1, P1, SA2, CT2, P2];
      Check : constant Result := Check_Inputs (Items, R);
      Plain : constant Result :=
        Turner_Angle
          (SA1.Value, CT1.Value, P1.Value, SA2.Value, CT2.Value, P2.Value);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      declare
         D   : constant Pair_Data := Pair_Of (Items);
         Den : constant Real := D.U * D.U + D.V * D.V;
         G   : Gradient (1 .. 6);
      begin
         if D.Status.Kind /= Ok then
            return D.Status;
         elsif Den = 0.0 then
            return
              Failed
                ((No_Value,
                  0,
                  Zero_Terms'Length,
                  (No_Value, 0, Zero_Terms'Length, Zero_Terms)));
         end if;
         for I in G'Range loop
            G (I) :=
              Real (Deg_C64) * (D.U * D.Dv (I) - D.V * D.Du (I)) / Den;
         end loop;
         return Propagate_N (Plain, G, Items, R, "");
      end;
   end Turner_Angle;

   function Stability_Ratio
     (SA1, CT1, P1, SA2, CT2, P2 : Measured;
      R                          : Correlation_6 := Independent_6)
      return Measured_Result
   is
      Items : constant Measured_List := [SA1, CT1, P1, SA2, CT2, P2];
      Check : constant Result := Check_Inputs (Items, R);
      Plain : constant Result :=
        Stability_Ratio
          (SA1.Value, CT1.Value, P1.Value, SA2.Value, CT2.Value, P2.Value);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      declare
         D : constant Pair_Data := Pair_Of (Items);
         G : Gradient (1 .. 6);
      begin
         if D.Status.Kind /= Ok then
            return D.Status;
         end if;
         for I in G'Range loop
            G (I) := (D.Du (I) * D.V - D.U * D.Dv (I)) / (D.V * D.V);
         end loop;
         return Propagate_N (Plain, G, Items, R, "");
      end;
   end Stability_Ratio;

   function Grav (Lat, Z : Measured; R : Correlation_2 := Independent_2)
      return Measured_Result
   is
      Items : constant Measured_List := [Lat, Z];
      Check : constant Result := Check_Inputs (Items, R);
      Plain : constant Result := Grav (Lat.Value, Z.Value);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      declare
         Sine   : constant Long_Float :=
           Math64.Sin (Long_Float (Lat.Value) * Rad_C64);
         Cosine : constant Long_Float :=
           Math64.Cos (Long_Float (Lat.Value) * Rad_C64);
         S      : constant Real := Real (Sine * Sine);
         Ds     : constant Real := Real (2.0 * Sine * Cosine * Rad_C64);
         G0     : constant Real := Real (Grav0_C64);
         G1     : constant Real := Real (Grav1_C64);
         G2     : constant Real := Real (Grav2_C64);
         G3     : constant Real := Real (Grav3_C64);
         Text   : constant String :=
           (if Lat.Std_Dev > 0.0
              and then abs Lat.Value + 2.0 * Lat.Std_Dev > 90.0
            then "near_limit: lat"
            elsif Z.Std_Dev > 0.0 and then Z.Value + 2.0 * Z.Std_Dev > 0.0
            then "near_limit: z"
            else "");
      begin
         return
           Propagate_N
             (Plain,
              [G0 * (1.0 - G3 * Z.Value) * (G1 + 2.0 * G2 * S) * Ds,
               -G0 * G3 * (1.0 + (G1 + G2 * S) * S)],
              Items,
              R,
              Text);
      end;
   end Grav;
end Ricemath_Teos10.Numerics.Stability;
