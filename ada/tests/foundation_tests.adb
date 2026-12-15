with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Teos10.Float32;
with Ricemath_Teos10.Float64;
with Ricemath_Teos10.Numerics;

package body Foundation_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format ("Given Rust API, when Ada is read, then values agree");
   end Name;

   procedure Check_Version;
   procedure Check_Version is
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & Version & """" then
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version equals Cargo.toml");
   end Check_Version;

   generic
      type Real is digits <>;
      with package API is new Numerics (Real);
   procedure Check_Numerics;

   procedure Check_Numerics is
      Item : constant API.Result :=
        (Kind          => Ok,
         Value         => Real (1.0),
         Name_Length   => 0,
         Reason_Length => 0);
      Bad  : constant API.Result :=
        (Kind          => No_Value,
         Name_Length   => 0,
         Reason_Length => 1,
         Failure       => (No_Value, 0, 1, "r"));
   begin
      Assert
        (API.SSO = Real'Machine (Real (Long_Float'(35.165_04))),
         "SSO: "
         & Long_Float'Image (Long_Float (API.SSO))
         & " expected "
         & Long_Float'Image
             (Long_Float (Real'Machine (Real (Long_Float'(35.165_04))))));
      Assert
        (API.UPS = Real'Machine (Real (Long_Float'(1.004_715_428_571_428_6))),
         "UPS");
      Assert
        (API.CP0 = Real'Machine (Real (Long_Float'(3_991.867_957_119_63))),
         "CP0");
      Assert (API.T0 = Real'Machine (Real (Long_Float'(273.15))), "T0");
      Assert (API.P0 = Real'Machine (Real (Long_Float'(101_325.0))), "P0");
      Assert
        (API.Dbar_To_Pa = Real'Machine (Real (Long_Float'(1.0E4))),
         "dbar to Pa");
      Assert (Item.Value = Real (1.0), "success carries a value");
      Assert (Display (Bad.Failure) = "no value: r", "failure carries status");
   end Check_Numerics;

   procedure Check_Errors;
   procedure Check_Errors is
      Reason : constant String (1 .. Text_Length'Last) := (others => 'r');
   begin
      Assert
        (Display (Status'(Invalid_Input, 2, 1, "x", "sa"))
         = "invalid input sa: x",
         "InvalidInput Display");
      Assert
        (Display (Status'(No_Value, 0, 1, "r")) = "no value: r",
         "NoValue Display");
      Assert
        (Display (Status'(No_Convergence, 0, 1, "r")) = "no convergence: r",
         "NoConvergence Display");
      Assert
        (Display (Status'(Invalid_Input, 0, 0, "", "")) = "invalid input : ",
         "empty fields");
      Assert
        (Display (Status'(No_Value, 0, 0, "")) = "no value: ", "empty reason");
      Assert
        (Display (Batch_Error'(Length_Mismatch, 10, 2))
         = "slice length 2 differs from 10",
         "BatchError Display");
      Assert
        (Display (Batch_Error'(Length_Mismatch, 0, 0))
         = "slice length 0 differs from 0",
         "zero lengths");
      Assert
        (Display (Batch_Error'(Length_Mismatch, Length'Last, Length'Last))
         = "slice length 18446744073709551615"
           & " differs from 18446744073709551615",
         "maximum lengths");
      Assert
        (Display (Status'(No_Convergence, 0, Reason'Length, Reason))
         = "no convergence: " & Reason,
         "maximum reason length");
   end Check_Errors;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
      procedure Check_32 is new Check_Numerics (Float, Float32);
      procedure Check_64 is new Check_Numerics (Long_Float, Float64);
   begin
      Check_Version;
      Check_Errors;
      Check_32;
      Check_64;
   end Run_Test;
end Foundation_Tests;
