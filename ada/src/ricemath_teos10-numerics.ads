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
end Ricemath_Teos10.Numerics;
