generic
   with
     function Derivative (Ns, Nt, Np : Natural; SA, T, P : Real) return Real;
package Ricemath_Teos10.Numerics.Properties with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK. Inputs and errors follow Check_State.
   type Property is
     (Density,
      Volume,
      Expansion,
      Contraction,
      Isothermal,
      Isentropic,
      Sound,
      Entropy,
      Enthalpy,
      Internal,
      Heat,
      Lapse,
      Pressure,
      Helmholtz,
      Chemical);
   function Eval (Item : Property; SA, T, P : Real) return Result;
end Ricemath_Teos10.Numerics.Properties;
