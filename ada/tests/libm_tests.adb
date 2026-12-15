with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Ricemath_Teos10.Libm64;

package body Libm_Tests is
   use AUnit.Assertions;
   use type Interfaces.Unsigned_64;

   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given test values, when a ported libm function runs, "
           & "then it gives the Rust bits");
   end Name;

   function Hex (Text : String) return Interfaces.Unsigned_64;
   function Hex (Text : String) return Interfaces.Unsigned_64 is
   begin
      return Interfaces.Unsigned_64'Value ("16#" & Text & "#");
   end Hex;

   function From_Hex (Text : String) return Long_Float;
   function From_Hex (Text : String) return Long_Float is
      function Convert is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   begin
      return Convert (Hex (Text));
   end From_Hex;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
      Item  : constant Fixture_Reader.Table :=
        Fixture_Reader.Read ("ada/tests/libm_bits.tsv");
      Count : Natural := 0;
   begin
      for Row in 1 .. Fixture_Reader.Row_Count (Item) loop
         declare
            Name   : constant String := Fixture_Reader.Field (Item, Row, 1);
            X      : constant Long_Float :=
              From_Hex (Fixture_Reader.Field (Item, Row, 2));
            Want   : constant Interfaces.Unsigned_64 :=
              Hex (Fixture_Reader.Field (Item, Row, 3));
            Got    : constant Long_Float :=
              (if Name = "exp"
               then Ricemath_Teos10.Libm64.Exp (X)
               else Ricemath_Teos10.Libm64.Log (X));
            Wanted : constant Long_Float :=
              From_Hex (Fixture_Reader.Field (Item, Row, 3));
         begin
            Assert
              ((Got /= Got and then Wanted /= Wanted)
               or else To_Bits (Got) = Want,
               Name & " row" & Row'Image & ": bits differ");
            Count := Count + 1;
         end;
      end loop;
      Assert (Count > 2_000, "enough rows");
   end Run_Test;
end Libm_Tests;
