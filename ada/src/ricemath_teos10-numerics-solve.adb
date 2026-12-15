package body Ricemath_Teos10.Numerics.Solve
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   Why   : constant String :=
     "the Newton iteration did not meet its stop rule";
   Stuck : constant Result :=
     (No_Convergence, 0, Why'Length, (No_Convergence, 0, Why'Length, Why));

   function Newton (X0 : Real) return Result is
      X                                    : Real := X0;
      Last                                 : Real := Real'Last;
      Residual, Slope, Dx, Size, Unit      : Real;
      Near                                 : constant Real :=
        Sqrt (Real'Epsilon);
      Item                                 : Result;
   begin
      for Unused in 1 .. 50 loop
         Item := Eval (X, Residual, Slope);
         if Item.Kind /= Ok then
            return Item;
         end if;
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
   end Newton;
end Ricemath_Teos10.Numerics.Solve;
