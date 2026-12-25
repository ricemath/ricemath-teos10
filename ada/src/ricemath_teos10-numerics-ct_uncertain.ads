private generic
   with
     function Derivative (Ns, Nt, Np : Natural; SA, T, P : Real) return Real;
   with function Pt_From_Ct (SA, CT : Real) return Result;
   with function Pt_To_T (SA, PT, P : Real) return Result;
package Ricemath_Teos10.Numerics.Ct_Uncertain with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK. Uncertain form of the properties
   --  of (SA, CT, P). The gradient is per g/kg, per degree C and per dbar.
   --  It is the exact chain rule through the potential temperature and the
   --  in-situ temperature, by forward derivatives of order at most 3.
   type Form is
     (Rho,
      Specvol,
      Alpha,
      Beta,
      Sound_Speed,
      Enthalpy,
      Internal_Energy,
      Kappa,
      Alpha_On_Beta,
      Specvol_Anom,
      Dynamic_Enthalpy);

   --  Plain is the plain result of the same inputs.
   function Eval
     (Item : Form;
      Plain : Result;
      SA, CT, P : Measured;
      R : Correlation_3) return Measured_Result;
end Ricemath_Teos10.Numerics.Ct_Uncertain;
