with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Teos10.Numerics.Ct_Props;

package body Ricemath_Teos10.Numerics.Geostrophy
  with SPARK_Mode => Off
is
   package Props is new Ricemath_Teos10.Numerics.Ct_Props;
   package Math64 is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   Omega_C64 : constant Long_Float := 7.292_115E-5;
   Rad_C64   : constant Long_Float := Ada.Numerics.Pi / 180.0;

   function Failed (R : Result) return Boolean
   is (R.Kind /= Ok);

   function First_Failed (A, B, C : Result) return Result
   is (if Failed (A)
       then A
       elsif Failed (B)
       then B
       elsif Failed (C)
       then C
       else Value (0.0));

   function Coriolis (Lat : Real) return Result is
   begin
      if not (Lat >= -90.0 and then Lat <= 90.0) then
         return Invalid ("lat", "must be in [-90, 90]");
      end if;
      return
        Value
          (Real (2.0 * Omega_C64 * Math64.Sin (Long_Float (Lat) * Rad_C64)));
   end Coriolis;

   function Coriolis (Lat : Measured) return Measured_Result is
      Check : constant Result := Check_Measured (Lat);
      Plain : constant Result := Coriolis (Lat.Value);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      declare
         Slope : constant Real :=
           Real
             (2.0
              * Omega_C64
              * Math64.Cos (Long_Float (Lat.Value) * Rad_C64)
              * Rad_C64);
         Sd    : constant Real := abs (Slope) * Lat.Std_Dev;
         Near  : constant Boolean :=
           Lat.Std_Dev > 0.0
           and then abs (Lat.Value) + 2.0 * Lat.Std_Dev > 90.0;
         Text  : constant String := (if Near then "near_limit: lat" else "");
      begin
         if not Is_Finite (Sd) then
            return
              Failed
                (Invalid ("std_dev", "the propagated value is not finite"));
         end if;
         return
           (Name_Length   => 0,
            Reason_Length => 0,
            Note_Length   => Text'Length,
            Count         => 1,
            Kind          => Ok,
            Number        => Plain.Value,
            Std_Dev       => Sd,
            Grad          => [Slope],
            Note          => Text,
            Name          => "",
            Reason        => "");
      end;
   end Coriolis;

   function Check_Lengths
     (SA, CT, P : Vector; Strf : Vector; P_Ref : Real) return Result;
   function Check_Lengths
     (SA, CT, P : Vector; Strf : Vector; P_Ref : Real) return Result
   is
      Ref : constant Result := Check_Non_Negative ("p_ref", P_Ref);
   begin
      if SA'Length < 2 then
         return Invalid ("sa", "needs at least two levels");
      elsif CT'Length /= SA'Length then
         return Invalid ("ct", "length must equal the length of sa");
      elsif P'Length /= SA'Length then
         return Invalid ("p", "length must equal the length of sa");
      elsif Ref.Kind /= Ok then
         return Ref;
      elsif Strf'Length /= SA'Length then
         return Invalid ("out", "length must equal the length of sa");
      end if;
      return Value (0.0);
   end Check_Lengths;

   function Integrate
     (SA, CT, P : Vector; P_Ref : Real; Strf : in out Vector) return Result;
   function Integrate
     (SA, CT, P : Vector; P_Ref : Real; Strf : in out Vector) return Result
   is
      Check  : constant Result := Check_Lengths (SA, CT, P, Strf, P_Ref);
      Sum    : Real := 0.0;
      P0, D0 : Real := 0.0;
      At_Ref : Real := 0.0;
      Found  : Boolean := False;
   begin
      if Failed (Check) then
         return Check;
      end if;
      for I in 0 .. SA'Length - 1 loop
         declare
            Pi   : constant Real := P (P'First + I);
            Step : constant Result :=
              First_Failed
                (Check_Non_Negative ("sa", SA (SA'First + I)),
                 Check_Finite ("ct", CT (CT'First + I)),
                 Check_Non_Negative ("p", Pi));
            D    : constant Result :=
              (if Failed (Step)
               then Step
               else
                 Props.Specvol_Anom_Standard
                   (SA (SA'First + I), CT (CT'First + I), Pi));
         begin
            if Failed (D) then
               return D;
            end if;
            if I > 0 then
               if Pi <= P0 then
                  return Invalid ("p", "must be strictly increasing");
               end if;
               if P_Ref >= P0 and then P_Ref <= Pi then
                  At_Ref :=
                    Sum
                    - (D0 + 0.5 * (D.Value - D0) * (P_Ref - P0) / (Pi - P0))
                      * (P_Ref - P0)
                      * Dbar_To_Pa;
                  Found := True;
               end if;
               Sum := Sum - 0.5 * (D0 + D.Value) * (Pi - P0) * Dbar_To_Pa;
            end if;
            Strf (Strf'First + I) := Sum;
            P0 := Pi;
            D0 := D.Value;
         end;
      end loop;
      if not Found then
         return Invalid ("p_ref", "must be inside the pressure range");
      end if;
      return Value (At_Ref);
   end Integrate;

   function Geo_Strf_Dyn_Height_Trapz
     (SA, CT, P : Vector; P_Ref : Real; Strf : in out Vector) return Result
   is
      Ref : constant Result := Integrate (SA, CT, P, P_Ref, Strf);
   begin
      if Failed (Ref) then
         return Ref;
      end if;
      for X of Strf loop
         X := X - Ref.Value;
         if not Is_Finite (X) then
            return Value (X);
         end if;
      end loop;
      return Value (0.0);
   end Geo_Strf_Dyn_Height_Trapz;

   function Geo_Strf_Montgomery_Trapz
     (SA, CT, P : Vector; P_Ref : Real; Strf : in out Vector) return Result
   is
      Dyn : constant Result :=
        Geo_Strf_Dyn_Height_Trapz (SA, CT, P, P_Ref, Strf);
   begin
      if Failed (Dyn) then
         return Dyn;
      end if;
      for I in 0 .. SA'Length - 1 loop
         declare
            Pi : constant Real := P (P'First + I);
            D  : constant Result :=
              Props.Specvol_Anom_Standard
                (SA (SA'First + I), CT (CT'First + I), Pi);
         begin
            if Failed (D) then
               return D;
            end if;
            Strf (Strf'First + I) :=
              Strf (Strf'First + I) + Pi * Dbar_To_Pa * D.Value;
         end;
      end loop;
      return Value (0.0);
   end Geo_Strf_Montgomery_Trapz;

   function Geostrophic_Velocity
     (Strf_A, Strf_B, Distance, Lat : Real) return Result
   is
      Step : constant Result :=
        First_Failed
          (Check_Finite ("strf_a", Strf_A),
           Check_Finite ("strf_b", Strf_B),
           Check_Positive ("distance", Distance));
   begin
      if Failed (Step) then
         return Step;
      end if;
      declare
         F : constant Result := Coriolis (Lat);
      begin
         if Failed (F) then
            return F;
         elsif F.Value = 0.0 then
            return Invalid ("lat", "must not be 0");
         end if;
         return Value ((Strf_B - Strf_A) / (F.Value * Distance));
      end;
   end Geostrophic_Velocity;
   function Geostrophic_Velocity
     (Strf_A, Strf_B, Distance, Lat : Measured;
      R                             : Correlation_4 := Independent_4)
      return Measured_Result
   is
      Items : constant Measured_List := [Strf_A, Strf_B, Distance, Lat];
      Check : constant Result := Check_Inputs (Items, R);
      Plain : constant Result :=
        Geostrophic_Velocity
          (Strf_A.Value, Strf_B.Value, Distance.Value, Lat.Value);
   begin
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      declare
         F    : constant Result := Coriolis (Lat.Value);
         Fp   : constant Real :=
           Real
             (2.0
              * Omega_C64
              * Math64.Cos (Long_Float (Lat.Value) * Rad_C64)
              * Rad_C64);
         V    : constant Real := Plain.Value;
         Fd   : constant Real := F.Value * Distance.Value;
         Text : constant String :=
           (if Lat.Std_Dev > 0.0
              and then abs Lat.Value + 2.0 * Lat.Std_Dev > 90.0
            then "near_limit: lat"
            elsif Distance.Std_Dev > 0.0
              and then Distance.Value - 2.0 * Distance.Std_Dev < 0.0
            then "near_limit: distance"
            else "");
      begin
         return
           Propagate_N
             (Plain,
              [-1.0 / Fd,
               1.0 / Fd,
               -V / Distance.Value,
               -V * Fp / F.Value],
              Items,
              R,
              Text);
      end;
   end Geostrophic_Velocity;
end Ricemath_Teos10.Numerics.Geostrophy;
