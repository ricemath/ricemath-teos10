with Replay_Support;

generic
   type Real is digits <>;
package Replay_Evals
  with SPARK_Mode => Off
is
   --  Test code: it calls the functions by name and converts results.
   function Eval
     (Func    : String;
      Variant : String;
      Args    : Replay_Support.Arg_Array) return Replay_Support.Outcome;
end Replay_Evals;
