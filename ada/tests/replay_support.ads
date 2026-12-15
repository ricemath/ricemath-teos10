with Ricemath_Teos10;

package Replay_Support
  with SPARK_Mode => Off
is
   --  Test code: strings and fixture files are outside SPARK.
   use Ricemath_Teos10;
   type Arg_Array is array (1 .. 7) of Long_Float;
   --  The result of one function call, with binary64 value.
   type Outcome
     (Kind        : Status_Kind := Ok;
      Name_Length : Text_Length := 0)
   is record
      Value : Long_Float := 0.0;
      Name  : String (1 .. Name_Length) := [others => ' '];
   end record;
   type Evaluator is
     access function
       (Func : String; Variant : String; Args : Arg_Array) return Outcome;
   --  Replays every row of Func in the fixture file of the precision.
   --  Error rows match by kind and input name. Other rows: route O bound
   --  k * eps * scale, route X bound + |x - o|. Returns the failed rows as
   --  text ("" when none) and the number of rows.
   procedure Replay
     (Func     : String;
      Single   : Boolean;
      Eps      : Long_Float;
      Eval     : Evaluator;
      Failures : out Natural;
      Rows     : out Natural;
      Report   : out String;
      Source   : String := "values";
      Wide     : Evaluator := null);
end Replay_Support;
