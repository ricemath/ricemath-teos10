package body Ricemath_Teos10
  with SPARK_Mode => On
is
   function Display (Item : Status) return String is
   begin
      case Item.Kind is
         when Invalid_Input  =>
            return "invalid input " & Item.Name & ": " & Item.Reason;

         when No_Value       =>
            return "no value: " & Item.Reason;

         when No_Convergence =>
            return "no convergence: " & Item.Reason;
      end case;
   end Display;

   function Image (Value : Length) return String
   with Post => Image'Result'Length <= 20;
   function Image (Value : Length) return String is
      Text : constant String := Length'Image (Value);
   begin
      return Text (Text'First + 1 .. Text'Last);
   end Image;

   function Display (Item : Batch_Error) return String is
   begin
      return
        "slice length "
        & Image (Item.Found)
        & " differs from "
        & Image (Item.Expected);
   end Display;
end Ricemath_Teos10;
