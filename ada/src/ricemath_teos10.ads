--  Copyright (c) 2026 Kevin J. Rice

package Ricemath_Teos10
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";

   type Status_Kind is (Ok, Invalid_Input, No_Value, No_Convergence);
   subtype Error_Kind is Status_Kind range Invalid_Input .. No_Convergence;
   subtype Text_Length is Natural range 0 .. 1_024;

   --  Text is stored in the value. No heap or exception is needed.
   type Status
     (Kind          : Error_Kind;
      Name_Length   : Text_Length;
      Reason_Length : Text_Length)
   is record
      Reason : String (1 .. Reason_Length);
      case Kind is
         when Invalid_Input =>
            Name : String (1 .. Name_Length);

         when No_Value | No_Convergence =>
            null;
      end case;
   end record;
   subtype Error is Status;

   function Display (Item : Status) return String;

   type Length is range 0 .. 2**64 - 1;
   type Batch_Error_Kind is (Length_Mismatch);
   type Batch_Error (Kind : Batch_Error_Kind := Length_Mismatch) is record
      Expected : Length;
      Found    : Length;
   end record;
   function Display (Item : Batch_Error) return String;
end Ricemath_Teos10;
