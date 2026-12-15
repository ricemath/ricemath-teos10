private generic
   with
     function Derivative (Ns, Nt, Np : Natural; SA, T, P : Real) return Real;
package Ricemath_Teos10.Numerics.Properties with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK. Inputs and errors follow Check_State.
   type Property is
     (Rho, V, Alpha, Beta, Kt, Ks, C, S, H, U, Cp, Lapse, Pc, A, Mu);
   function Eval (Item : Property; SA, T, P : Real) return Result;
end Ricemath_Teos10.Numerics.Properties;
