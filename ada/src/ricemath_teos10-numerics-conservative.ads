generic
package Ricemath_Teos10.Numerics.Conservative with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Units: SA g/kg; PT, CT, T degrees C; P sea dbar; entropy J/(kg K);
   --  enthalpy J/kg. Invalid_Input names the first bad input in argument
   --  order; No_Value means a nonfinite result; No_Convergence means a
   --  failed Newton solve. h0(sa, x) = g(sa, x, 0) - (T0 + x) g_t(sa, x, 0).

   type Pair is array (1 .. 2) of Real;
   type Triple is array (1 .. 3) of Real;
   type Pair_Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      case Kind is
         when Ok =>
            Values : Pair;

         when others =>
            Failure : Status (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   type Triple_Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      case Kind is
         when Ok =>
            Values : Triple;

         when others =>
            Failure : Status (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   --  -g_t(sa, pt, 0); J/(kg K); errors sa, pt.
   function Entropy_From_Pt (SA, PT : Real) return Result;
   --  Solve -g_t(sa, x, 0) = entropy, start T0 (exp (s/CP0) - 1).
   function Pt_From_Entropy (SA, Entropy : Real) return Result;
   --  Entropy_From_Pt at pt from CT; errors sa, ct.
   function Entropy_From_Ct (SA, CT : Real) return Result;
   --  Ct_From_Pt at pt from entropy; errors sa, entropy.
   function Ct_From_Entropy (SA, Entropy : Real) return Result;
   --  h0 = g - (T0 + pt) g_t at p = 0; J/kg; errors sa, pt.
   function Pot_Enthalpy_From_Pt (SA, PT : Real) return Result;
   --  h0 / CP0; degrees C; errors sa, pt.
   function Ct_From_Pt (SA, PT : Real) return Result;
   --  Solve h0(sa, x) / CP0 = ct by Newton from x = ct; errors sa, ct.
   function Pt_From_Ct (SA, CT : Real) return Result;
   --  Ct_From_Pt at Pt0_From_T; errors sa, t, p.
   function Ct_From_T (SA, T, P : Real) return Result;
   --  Uncertain form: one Measured for each input and an optional
   --  correlation matrix. Value bits as Ct_From_T; the gradient is per
   --  g/kg, per degree C and per dbar. SA = 0 with an SA std_dev above 0
   --  gives the seam error.
   function Ct_From_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   --  Pt_From_T (pt, 0, p) with pt from CT; errors sa, ct, p.
   function T_From_Ct (SA, CT, P : Real) return Result;
   --  (dCT/dSA, dCT/dpt) at pt; errors sa, pt.
   function Ct_First_Derivatives (SA, PT : Real) return Pair_Result;
   --  (dCT/dSA, dCT/dt, dCT/dp) at t and p; errors sa, t, p.
   function Ct_First_Derivatives_Wrt_T (SA, T, P : Real) return Triple_Result;
   --  (dpt/dSA, dpt/dCT) at ct; errors sa, ct.
   function Pt_First_Derivatives (SA, CT : Real) return Pair_Result;
   --  Solve enthalpy(sa, ct, p) = h for ct; errors sa, h, p.
   function Ct_From_Enthalpy (SA, H, P : Real) return Result;
   --  Uncertain forms of the functions of (SA, PT) and (SA, CT): one
   --  Measured for each input and an optional correlation Rho of the two.
   --  Value bits as the plain call; the gradient is per g/kg and per
   --  degree C. SA = 0 with an SA std_dev above 0 gives the seam error.
   --  near_limit can name only sa.
   function Pot_Enthalpy_From_Pt
     (SA, PT : Measured; Rho : Real := 0.0) return Measured_Result;
   function Ct_From_Pt
     (SA, PT : Measured; Rho : Real := 0.0) return Measured_Result;
   function Entropy_From_Pt
     (SA, PT : Measured; Rho : Real := 0.0) return Measured_Result;
   function Pt_From_Ct
     (SA, CT : Measured; Rho : Real := 0.0) return Measured_Result;
   function Entropy_From_Ct
     (SA, CT : Measured; Rho : Real := 0.0) return Measured_Result;
   --  Uncertain forms of the functions that solve for a root, and of
   --  T_From_Ct and Ct_From_Enthalpy. Value bits as the plain call; the
   --  gradient is the implicit derivative, per g/kg, per degree C, per
   --  J/(kg K), per J/kg and per dbar. SA = 0 with an SA std_dev above 0
   --  gives the seam error.
   function Pt_From_Entropy
     (SA, Entropy : Measured; Rho : Real := 0.0) return Measured_Result;
   function Ct_From_Entropy
     (SA, Entropy : Measured; Rho : Real := 0.0) return Measured_Result;
   function T_From_Ct
     (SA, CT, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   function Ct_From_Enthalpy
     (SA, H, P : Measured; R : Correlation_3 := Independent_3)
      return Measured_Result;
   --  Uncertain forms of the first-derivative functions: one result for
   --  each output, in the order of the plain result. The gradient of each
   --  output is per g/kg, per degree C and per dbar (CT_p is per Pa). The
   --  first output of Ct_First_Derivatives and of Pt_First_Derivatives is
   --  the right limit at SA = 0 and has no derivative there: that output
   --  gives the seam error. Another output at SA = 0 with an SA std_dev
   --  above 0 also gives it.
   type Pair_Measured is array (1 .. 2) of Measured_Result;
   type Triple_Measured is array (1 .. 3) of Measured_Result;
   function Ct_First_Derivatives
     (SA, PT : Measured; Rho : Real := 0.0) return Pair_Measured;
   function Ct_First_Derivatives_Wrt_T
     (SA, T, P : Measured; R : Correlation_3 := Independent_3)
      return Triple_Measured;
   function Pt_First_Derivatives
     (SA, CT : Measured; Rho : Real := 0.0) return Pair_Measured;
end Ricemath_Teos10.Numerics.Conservative;
