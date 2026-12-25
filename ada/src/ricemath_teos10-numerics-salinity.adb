package body Ricemath_Teos10.Numerics.Salinity
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   function Below (Text : String) return Result
   is ((No_Value, 0, Text'Length, (No_Value, 0, Text'Length, Text)));

   function Sr_From_Sp (SP : Real) return Result is
      Check : constant Result := Check_Non_Negative ("sp", SP);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (UPS * SP);
   end Sr_From_Sp;

   function Sp_From_Sr (SR : Real) return Result is
      Check : constant Result := Check_Non_Negative ("sr", SR);
   begin
      if Check.Kind /= Ok then
         return Check;
      end if;
      return Value (SR / UPS);
   end Sp_From_Sr;

   function Sa_From_Sp (SP, Delta_SA : Real) return Result is
      Check : Result := Check_Non_Negative ("sp", SP);
      SA    : Real;
   begin
      if Check.Kind = Ok then
         Check := Check_Finite ("delta_sa", Delta_SA);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      SA := UPS * SP + Delta_SA;
      if SA < 0.0 then
         return Below ("the Absolute Salinity is below 0");
      end if;
      return Value (SA);
   end Sa_From_Sp;

   function Sp_From_Sa (SA, Delta_SA : Real) return Result is
      Check : Result := Check_Non_Negative ("sa", SA);
      SR    : Real;
   begin
      if Check.Kind = Ok then
         Check := Check_Finite ("delta_sa", Delta_SA);
      end if;
      if Check.Kind /= Ok then
         return Check;
      end if;
      SR := SA - Delta_SA;
      if SR < 0.0 then
         return Below ("sa minus delta_sa is below 0");
      end if;
      return Value (SR / UPS);
   end Sp_From_Sa;

   --  Linear forms: gradient G1, G2 (G2 = 0.0 and B exact for one input).
   function Linear
     (Plain  : Result;
      G1, G2 : Real;
      A, B   : Measured;
      Rho    : Real;
      Name_A : String;
      Two    : Boolean) return Measured_Result;
   function Linear
     (Plain  : Result;
      G1, G2 : Real;
      A, B   : Measured;
      Rho    : Real;
      Name_A : String;
      Two    : Boolean) return Measured_Result
   is
      Check : Result := Check_Measured (A);
   begin
      if Check.Kind = Ok and then Two then
         Check := Check_Measured (B);
      end if;
      if Check.Kind = Ok and then Two then
         Check := Check_Correlation (Rho);
      end if;
      if Check.Kind /= Ok then
         return Failed (Check);
      elsif Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      declare
         Ua   : constant Real := G1 * A.Std_Dev;
         Ub   : constant Real := (if Two then G2 * B.Std_Dev else 0.0);
         Var  : constant Real :=
           (if Two then Ua * Ua + Ub * Ub + 2.0 * Rho * Ua * Ub else Ua * Ua);
         Sd   : constant Real := Sqrt (if Var < 0.0 then 0.0 else Var);
         Near : constant Boolean :=
           A.Std_Dev > 0.0 and then A.Value - 2.0 * A.Std_Dev < 0.0;
         Text : constant String :=
           (if Near then "near_limit: " & Name_A else "");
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
            Count         => (if Two then 2 else 1),
            Kind          => Ok,
            Number        => Plain.Value,
            Std_Dev       => Sd,
            Grad          => (if Two then [G1, G2] else [1 => G1]),
            Note          => Text,
            Name          => "",
            Reason        => "");
      end;
   end Linear;

   function Sr_From_Sp (SP : Measured) return Measured_Result
   is (Linear (Sr_From_Sp (SP.Value), UPS, 0.0, SP, SP, 0.0, "sp", False));

   function Sp_From_Sr (SR : Measured) return Measured_Result
   is (Linear
         (Sp_From_Sr (SR.Value), 1.0 / UPS, 0.0, SR, SR, 0.0, "sr", False));

   function Sa_From_Sp
     (SP, Delta_SA : Measured; Rho : Real := 0.0) return Measured_Result
   is (Linear
         (Sa_From_Sp (SP.Value, Delta_SA.Value),
          UPS,
          1.0,
          SP,
          Delta_SA,
          Rho,
          "sp",
          True));

   function Sp_From_Sa
     (SA, Delta_SA : Measured; Rho : Real := 0.0) return Measured_Result
   is (Linear
         (Sp_From_Sa (SA.Value, Delta_SA.Value),
          1.0 / UPS,
          -1.0 / UPS,
          SA,
          Delta_SA,
          Rho,
          "sa",
          True));
end Ricemath_Teos10.Numerics.Salinity;
