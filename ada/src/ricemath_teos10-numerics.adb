with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Teos10.Libm64;

package body Ricemath_Teos10.Numerics
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package Functions is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Is_Finite (X : Real) return Boolean is
   begin
      return X in -Real'Last .. Real'Last;
   end Is_Finite;

   function Invalid (Name : String; Reason : String) return Result is
   begin
      return
        (Kind          => Invalid_Input,
         Name_Length   => Name'Length,
         Reason_Length => Reason'Length,
         Failure       =>
           (Kind          => Invalid_Input,
            Name_Length   => Name'Length,
            Reason_Length => Reason'Length,
            Reason        => Reason,
            Name          => Name));
   end Invalid;

   function Passed return Result;
   function Passed return Result is
   begin
      return (Kind => Ok, Name_Length => 0, Reason_Length => 0, Value => 0.0);
   end Passed;

   function Check_Finite (Name : String; X : Real) return Result is
   begin
      if Is_Finite (X) then
         return Passed;
      end if;
      return Invalid (Name, "must be finite");
   end Check_Finite;

   function Check_Non_Negative (Name : String; X : Real) return Result is
   begin
      if Is_Finite (X) and then X >= 0.0 then
         return Passed;
      end if;
      return Invalid (Name, "must be finite and at least 0");
   end Check_Non_Negative;

   function Check_Positive (Name : String; X : Real) return Result is
   begin
      if Is_Finite (X) and then X > 0.0 then
         return Passed;
      end if;
      return Invalid (Name, "must be finite and greater than 0");
   end Check_Positive;

   function Check_State (SA, T, P : Real) return Result is
      Item : Result := Check_Non_Negative ("sa", SA);
   begin
      if Item.Kind = Ok then
         Item := Check_Finite ("t", T);
      end if;
      if Item.Kind = Ok then
         Item := Check_Non_Negative ("p", P);
      end if;
      return Item;
   end Check_State;

   function Value (X : Real) return Result is
      Text : constant String := "the result is not a finite value of the type";
   begin
      if Is_Finite (X) then
         return (Kind => Ok, Name_Length => 0, Reason_Length => 0, Value => X);
      end if;
      return
        (Kind          => No_Value,
         Name_Length   => 0,
         Reason_Length => Text'Length,
         Failure       =>
           (Kind          => No_Value,
            Name_Length   => 0,
            Reason_Length => Text'Length,
            Reason        => Text));
   end Value;

   function Powu (X : Real; M : Natural) return Real is
      R : Real := 1.0;
   begin
      for Unused in 1 .. M loop
         R := R * X;
      end loop;
      return R;
   end Powu;

   function From_Natural (N : Natural) return Real is
   begin
      return Real (Long_Float (N));
   end From_Natural;

   function Sqrt (X : Real) return Real is
   begin
      return Functions.Sqrt (X);
   end Sqrt;

   function Ln (X : Real) return Real is
   begin
      return Real (Libm64.Log (Long_Float (X)));
   end Ln;
end Ricemath_Teos10.Numerics;
