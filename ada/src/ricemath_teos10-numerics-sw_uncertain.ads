private generic
   with
     function Derivative (Ns, Nt, Np : Natural; SA, T, P : Real) return Real;
package Ricemath_Teos10.Numerics.Sw_Uncertain with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK. Uncertain form of the seawater
   --  functions of (SA, T, P). Gradients are per g/kg, per degree C and per
   --  dbar. The gradient uses Gibbs derivatives of order at most 3.
   type Form is
     (Alpha,
      Beta_Const,
      Kappa_Const,
      Kappa,
      Cp,
      Entropy,
      Enthalpy,
      Internal_Energy,
      Mu_Water,
      Mu_Relative,
      Dilution,
      Rho,
      Specvol,
      Sound_Speed);

   --  Plain is the plain result of the same inputs. With an SA std_dev
   --  above 0 at SA = 0 the slope is infinite and the result is an error.
   function Eval
     (Item  : Form;
      Plain : Result;
      SA, T : Measured;
      P     : Measured;
      R     : Correlation_3) return Measured_Result;
end Ricemath_Teos10.Numerics.Sw_Uncertain;
