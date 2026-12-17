generic
   type Real is digits <>;
package Ricemath_Teos10.Numerics with SPARK_Mode => Off is
   --  Float constants must round from binary64 before conversion to Real.
   SSO_C64        : constant Long_Float := 35.165_04;
   UPS_C64        : constant Long_Float := 1.004_715_428_571_428_6;
   CP0_C64        : constant Long_Float := 3_991.867_957_119_63;
   T0_C64         : constant Long_Float := 273.15;
   P0_C64         : constant Long_Float := 101_325.0;
   Dbar_To_Pa_C64 : constant Long_Float := 1.0E4;

   SSO        : constant Real := Real (SSO_C64);
   UPS        : constant Real := Real (UPS_C64);
   CP0        : constant Real := Real (CP0_C64);
   T0         : constant Real := Real (T0_C64);
   P0         : constant Real := Real (P0_C64);
   Dbar_To_Pa : constant Real := Real (Dbar_To_Pa_C64);

   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      case Kind is
         when Ok =>
            Value : Real;

         when others =>
            Failure : Status (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   --  Result helpers. A passing check returns Kind Ok with Value 0.0.
   function Is_Finite (X : Real) return Boolean;
   function Invalid (Name : String; Reason : String) return Result
   with Pre => Name'Length <= 1_024 and then Reason'Length <= 1_024;
   function Check_Finite (Name : String; X : Real) return Result
   with Pre => Name'Length <= 1_024;
   function Check_Non_Negative (Name : String; X : Real) return Result
   with Pre => Name'Length <= 1_024;
   function Check_Positive (Name : String; X : Real) return Result
   with Pre => Name'Length <= 1_024;
   --  Checks sa, t and p in this order (names "sa", "t", "p").
   function Check_State (SA, T, P : Real) return Result;
   --  X when it is finite, else the No_Value error.
   function Value (X : Real) return Result;
   --  X raised to the power M by M multiplications.
   function Powu (X : Real; M : Natural) return Real;
   function From_Natural (N : Natural) return Real;
   function Sqrt (X : Real) return Real;
   --  The natural logarithm of the libm port in binary64.
   function Ln (X : Real) return Real;
   --  The exponential of the libm port in binary64.
   function Exp (X : Real) return Real;
end Ricemath_Teos10.Numerics;
