--  Copyright (c) 2026 Kevin J. Rice

with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ricemath_Teos10;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Density;
with Ricemath_Teos10.Numerics.Gibbs;

package body Example_Demo is
   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package G is new N.Gibbs;
   package D is new N.Density;
   package C is new N.Conservative;

   use type Ricemath_Teos10.Status_Kind;

   function Image (Value : Long_Float) return String;
   function Image (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 6, Exp => 0);
      for First in Buffer'Range loop
         if Buffer (First) /= ' ' then
            return Buffer (First .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Image;

   function Output return String is
      LF   : constant Character := Ada.Characters.Latin_1.LF;
      Gib  : constant N.Result := G.Gibbs (0, 0, 0, 0.0, 0.0, 0.0);
      Rho  : constant N.Result := D.Rho_T (35.0, 10.0, 1_000.0);
      Ct   : constant N.Result := C.Ct_From_T (35.0, 10.0, 1_000.0);
      Bad  : constant N.Result := D.Rho_T (-1.0, 10.0, 1_000.0);
      Text : constant String :=
        (if Gib.Kind = Ricemath_Teos10.Ok
         then "gibbs: " & Image (Gib.Value) & " J/kg" & LF
         else "gibbs: error" & LF)
        & (if Rho.Kind = Ricemath_Teos10.Ok
           then "rho_t: " & Image (Rho.Value) & " kg/m^3" & LF
           else "rho_t: error" & LF)
        & (if Ct.Kind = Ricemath_Teos10.Ok
           then "ct_from_t: " & Image (Ct.Value) & " degC" & LF
           else "ct_from_t: error" & LF);
   begin
      if Bad.Kind = Ricemath_Teos10.Ok then
         return Text & "no error" & LF;
      end if;
      return Text & "error: " & Ricemath_Teos10.Display (Bad.Failure) & LF;
   end Output;
end Example_Demo;
