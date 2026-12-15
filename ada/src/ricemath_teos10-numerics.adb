with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Teos10.Libm64;

package body Ricemath_Teos10.Numerics
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package Functions is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Is_Finite (X : Real) return Boolean
   is (X in -Real'Last .. Real'Last);
   function Invalid (Name : String; Reason : String) return Result is
   begin
      return
        (Invalid_Input,
         Name'Length,
         Reason'Length,
         (Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   end Invalid;
   function Passed return Result;
   function Passed return Result
   is ((Ok, 0, 0, 0.0));
   function Checked
     (Name : String; Good : Boolean; Why : String) return Result;
   function Checked (Name : String; Good : Boolean; Why : String) return Result
   is
   begin
      if Good then
         return Passed;
      end if;
      return Invalid (Name, Why);
   end Checked;
   function Check_Finite (Name : String; X : Real) return Result
   is (Checked (Name, Is_Finite (X), "must be finite"));
   function Check_Non_Negative (Name : String; X : Real) return Result
   is (Checked
         (Name,
          Is_Finite (X) and then X >= 0.0,
          "must be finite and at least 0"));
   function Check_Positive (Name : String; X : Real) return Result
   is (Checked
         (Name,
          Is_Finite (X) and then X > 0.0,
          "must be finite and greater than 0"));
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
      return (No_Value, 0, Text'Length, (No_Value, 0, Text'Length, Text));
   end Value;
   function Powu (X : Real; M : Natural) return Real is
      R : Real := 1.0;
   begin
      for Unused in 1 .. M loop
         R := R * X;
      end loop;
      return R;
   end Powu;
   function From_Natural (N : Natural) return Real
   is (Real (Long_Float (N)));
   function Sqrt (X : Real) return Real
   is (Functions.Sqrt (X));
   function Ln (X : Real) return Real
   is (Real (Libm64.Log (Long_Float (X))));
end Ricemath_Teos10.Numerics;
