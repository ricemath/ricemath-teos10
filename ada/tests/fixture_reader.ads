with Ada.Containers.Indefinite_Vectors;

package Fixture_Reader
  with SPARK_Mode => Off
is
   --  Test code: strings and containers are outside SPARK.
   Fixture_Error : exception;
   --  The message of the exception names the file and the line.

   type Table is private;

   function Parse (Name : String; Text : String) return Table;
   function Read (Path : String) return Table;
   function Row_Count (Item : Table) return Natural;
   function Column_Count (Item : Table) return Natural;
   --  Column index (1 .. Column_Count) or 0 when the name is absent.
   function Column (Item : Table; Name : String) return Natural;
   function Field
     (Item : Table; Row : Positive; Col : Positive) return String;
   --  A numeric field: decimal text, nan, inf or -inf.
   function To_Float (Field : String) return Long_Float;

private
   package Text_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   type Table is record
      Columns : Text_Vectors.Vector;
      Fields  : Text_Vectors.Vector;
   end record;
end Fixture_Reader;
