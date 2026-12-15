--  Ports of the libm 0.2.16 functions exp and log for binary64.
--  The libm functions come from FreeBSD msun (Sun Microsystems notice):
--  Copyright (C) 1993, 2004 by Sun Microsystems, Inc. All rights reserved.
--  Permission to use, copy, modify, and distribute this software is
--  freely granted, provided that this notice is preserved.

package Ricemath_Teos10.Libm64
  with SPARK_Mode => Off
is
   --  Float arithmetic and bit casts are outside SPARK.
   function Scalbn (X : Long_Float; N : Integer) return Long_Float;
   function Exp (X : Long_Float) return Long_Float;
   function Log (X : Long_Float) return Long_Float;
end Ricemath_Teos10.Libm64;
