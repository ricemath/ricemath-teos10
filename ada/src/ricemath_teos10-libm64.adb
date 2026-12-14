with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Teos10.Libm64
  with SPARK_Mode => Off
is
   use type Interfaces.Unsigned_64;
   use type Interfaces.Unsigned_32;

   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function High (X : Long_Float) return Interfaces.Unsigned_32
   is (Interfaces.Unsigned_32 (Interfaces.Shift_Right (To_Bits (X), 32)));

   function Pow2 (E : Integer) return Long_Float
   is (From_Bits (Interfaces.Unsigned_64 (1023 + E) * 2**52));

   function Scalbn (X : Long_Float; N : Integer) return Long_Float is
      Y : Long_Float := X;
      M : Integer := N;
   begin
      if M > 1_023 then
         Y := Y * Pow2 (1_023);
         M := M - 1_023;
         if M > 1_023 then
            Y := Y * Pow2 (1_023);
            M := M - 1_023;
            M := Integer'Min (M, 1_023);
         end if;
      elsif M < -1_022 then
         Y := Y * (Pow2 (-1_022) * Pow2 (53));
         M := M + 1_022 - 53;
         if M < -1_022 then
            Y := Y * (Pow2 (-1_022) * Pow2 (53));
            M := M + 1_022 - 53;
            M := Integer'Max (M, -1_022);
         end if;
      end if;
      return Y * Pow2 (M);
   end Scalbn;

   Ln2_Hi  : constant Long_Float := 6.931_471_803_691_238_164_90E-01;
   Ln2_Lo  : constant Long_Float := 1.908_214_929_270_587_700_02E-10;
   Inv_Ln2 : constant Long_Float := 1.442_695_040_888_963_387_00;
   P1      : constant Long_Float := 1.666_666_666_666_660_190_37E-01;
   P2      : constant Long_Float := -2.777_777_777_701_559_338_42E-03;
   P3      : constant Long_Float := 6.613_756_321_437_934_361_17E-05;
   P4      : constant Long_Float := -1.653_390_220_546_525_153_90E-06;
   P5      : constant Long_Float := 4.138_136_797_057_238_460_39E-08;

   function Exp (X : Long_Float) return Long_Float is
      Arg      : Long_Float := X;
      Hx       : Interfaces.Unsigned_32 := High (X);
      Sign     : constant Boolean := Hx >= 16#8000_0000#;
      K        : Integer := 0;
      Hi       : Long_Float;
      Lo       : Long_Float := 0.0;
      Xx, C, Y : Long_Float;
   begin
      Hx := Hx and 16#7FFF_FFFF#;
      if Hx >= 16#4086_232B# then
         if Arg /= Arg then
            return Arg;
         end if;
         if Arg > 709.782_712_893_383_973_096 then
            return Arg * Pow2 (1_023);
         end if;
         if Arg < -745.133_219_101_941_108_42 then
            return 0.0;
         end if;
      end if;
      if Hx > 16#3FD6_2E42# then
         if Hx >= 16#3FF0_A2B2# then
            declare
               Half : constant Long_Float := (if Sign then -0.5 else 0.5);
            begin
               K := Integer (Long_Float'Truncation (Inv_Ln2 * Arg + Half));
            end;
         else
            K := (if Sign then -1 else 1);
         end if;
         Hi := Arg - Long_Float (K) * Ln2_Hi;
         Lo := Long_Float (K) * Ln2_Lo;
         Arg := Hi - Lo;
      elsif Hx > 16#3E30_0000# then
         Hi := Arg;
      else
         return 1.0 + Arg;
      end if;
      Xx := Arg * Arg;
      C := Arg - Xx * (P1 + Xx * (P2 + Xx * (P3 + Xx * (P4 + Xx * P5))));
      Y := 1.0 + (Arg * C / (2.0 - C) - Lo + Hi);
      return (if K = 0 then Y else Scalbn (Y, K));
   end Exp;

   Lg1 : constant Long_Float := 6.666_666_666_666_735_130E-01;
   Lg2 : constant Long_Float := 3.999_999_999_940_941_908E-01;
   Lg3 : constant Long_Float := 2.857_142_874_366_239_149E-01;
   Lg4 : constant Long_Float := 2.222_219_843_214_978_396E-01;
   Lg5 : constant Long_Float := 1.818_357_216_161_805_012E-01;
   Lg6 : constant Long_Float := 1.531_383_769_920_937_332E-01;
   Lg7 : constant Long_Float := 1.479_819_860_511_658_591E-01;

   function Log (X : Long_Float) return Long_Float is
      Arg : Long_Float := X;
      Ui  : Interfaces.Unsigned_64 := To_Bits (X);
      Hx  : Interfaces.Unsigned_32 := High (X);
      K   : Integer := 0;
   begin
      if Hx < 16#0010_0000# or else Hx >= 16#8000_0000# then
         if Interfaces.Shift_Left (Ui, 1) = 0 then
            return -1.0 / (Arg * Arg);
         end if;
         if Hx >= 16#8000_0000# then
            return From_Bits (16#7FF8_0000_0000_0000#);
         end if;
         K := K - 54;
         Arg := Arg * Pow2 (54);
         Ui := To_Bits (Arg);
         Hx := High (Arg);
      elsif Hx >= 16#7FF0_0000# then
         return Arg;
      elsif Hx = 16#3FF0_0000# and then Interfaces.Shift_Left (Ui, 32) = 0
      then
         return 0.0;
      end if;
      Hx := Hx + (16#3FF0_0000# - 16#3FE6_A09E#);
      K := K + Integer (Interfaces.Shift_Right (Hx, 20)) - 16#3FF#;
      Hx := (Hx and 16#000F_FFFF#) + 16#3FE6_A09E#;
      Ui :=
        Interfaces.Shift_Left (Interfaces.Unsigned_64 (Hx), 32)
        or (Ui and 16#FFFF_FFFF#);
      Arg := From_Bits (Ui);
      declare
         F    : constant Long_Float := Arg - 1.0;
         Hfsq : constant Long_Float := 0.5 * F * F;
         S    : constant Long_Float := F / (2.0 + F);
         Z    : constant Long_Float := S * S;
         W    : constant Long_Float := Z * Z;
         T1   : constant Long_Float := W * (Lg2 + W * (Lg4 + W * Lg6));
         T2   : constant Long_Float :=
           Z * (Lg1 + W * (Lg3 + W * (Lg5 + W * Lg7)));
         R    : constant Long_Float := T2 + T1;
         Dk   : constant Long_Float := Long_Float (K);
      begin
         return S * (Hfsq + R) + Dk * Ln2_Lo - Hfsq + F + Dk * Ln2_Hi;
      end;
   end Log;
end Ricemath_Teos10.Libm64;
