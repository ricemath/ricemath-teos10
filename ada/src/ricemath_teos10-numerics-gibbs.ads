generic
package Ricemath_Teos10.Numerics.Gibbs with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.

   --  The derivative (Ns, Nt, Np) of the Gibbs function, no input checks.
   --  The caller has checked the state, Ns + Nt + Np <= 2 and SA > 0 when
   --  Ns >= 1.
   function Gibbs_Unchecked
     (Ns, Nt, Np : Natural; SA, T, P : Real) return Real;

   --  Specific Gibbs energy of seawater of TEOS-10 and its derivatives.
   --  Formula: g = sum g_jk y^j z^k + sum g_ijk B_i(x) y^j z^k with
   --  x^2 = SA / Su, y = t / 40, z = p / 10^4, B_1 = x^2 ln x, B_i = x^i.
   --  Units: J/kg / ((g/kg)^Ns K^Nt Pa^Np); SA in g/kg, T in degrees C,
   --  P in dbar (sea pressure).
   --  Errors: Invalid_Input "order" if Ns + Nt + Np > 2; then "sa", "t",
   --  "p" for a bad input; then "sa" for SA = 0 when Ns >= 1. No_Value if
   --  the result is not finite.
   function Gibbs (Ns, Nt, Np : Natural; SA, T, P : Real) return Result;

   --  Helpers, public for the tests.
   function Dpow (V : Real; J, N : Natural) return Real;
   function Dbasis (I : Natural; XX, X : Real; N : Natural) return Real;
end Ricemath_Teos10.Numerics.Gibbs;
