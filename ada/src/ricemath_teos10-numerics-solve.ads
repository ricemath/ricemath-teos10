private generic
   with
     function Eval (X : Real; Residual, Slope : out Real) return Result;
package Ricemath_Teos10.Numerics.Solve with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Newton iteration from X0 for Residual = 0 with at most 50 steps.
   --  Eval gives the residual and its slope, or an error that ends the
   --  solve. No_Convergence: zero or nonfinite step, or no stop in 50 steps.
   --  No_Value if the root is not finite.
   function Newton (X0 : Real) return Result;
end Ricemath_Teos10.Numerics.Solve;
