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
end Ricemath_Teos10.Numerics.Salinity;
