generic
package Ricemath_Teos10.Numerics.Freezing with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   type Pair is array (1 .. 2) of Real;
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
   --  Root of g - sa g_s - gi = 0 (Newton from 0); degrees C (ITS-90).
   --  SA g/kg, P dbar. Invalid_Input checks sa then p.
   --  No_Convergence: zero or nonfinite step, or no stop in 50 steps.
   --  No_Value: nonfinite result. Air-free water.
   function T_Freezing (SA, P : Real) return Result;
   --  Uncertain form: one Measured for sa and p, optional correlation Rho
   --  of the two. Value bits as T_Freezing; gradient per g/kg and per dbar
   --  by the implicit derivative. SA = 0 with an SA std_dev above 0 gives
   --  the seam error.
   function T_Freezing
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result;
   --  Same for Ct_Freezing.
   function Ct_Freezing
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result;
   --  Ct_From_T (sa, T_Freezing (sa, p), p); degrees C.
   --  Errors as T_Freezing; conversion errors pass through.
   function Ct_Freezing (SA, P : Real) return Result;
   --  Freezing temperature of air-saturated seawater, degrees C. The
   --  air lowering is the line through 2.4 mK at SA 0 and 1.9 mK at SA
   --  35.16504 g/kg (TEOS-10 manual 3.33), times Saturation_Fraction (0 to
   --  1). Invalid_Input checks sa, p, saturation_fraction in this order.
   --  Fraction 0 gives T_Freezing.
   function T_Freezing_Air (SA, P, Saturation_Fraction : Real) return Result;
   --  Ct_From_T (sa, T_Freezing_Air (sa, p, f), p); degrees C.
   --  Fraction 0 gives Ct_Freezing. Errors as T_Freezing_Air.
   function Ct_Freezing_Air (SA, P, Saturation_Fraction : Real) return Result;
   --  sa g_ss / D, K/(g/kg), D = g_t - sa g_st - gi_t at freezing. Errors:
   --  sa must be positive, then as T_Freezing.
   function T_Freezing_Dsa (SA, P : Real) return Result;
   --  -(g_p - sa g_sp - gi_p) / D, K/Pa. Errors as T_Freezing.
   function T_Freezing_Dp (SA, P : Real) return Result;
   --  -(T0 + tf) D, J/kg. Errors as T_Freezing.
   function Latentheat_Melting (SA, P : Real) return Result;
   --  Salinity g/kg that freezes at T (degrees C) and P (dbar). Errors:
   --  t, p; No_Value above the pure-water freezing point or for a
   --  negative root; No_Convergence.
   function Sa_Freezing_From_T (T, P : Real) return Result;
   --  sa h_ct / (h - h_ih - sa h_sa), (g/kg)/K. Errors: sa (positive),
   --  ct, p, t_ih.
   function Melting_Ice_Sa_Ct_Ratio (SA, CT, P, T_Ih : Real) return Result;
   --  Melting_Ice_Sa_Ct_Ratio at the freezing state. Errors: sa, p.
   function Melting_Ice_Equilibrium_Sa_Ct_Ratio (SA, P : Real) return Result;
   --  (sa_f, ct_f) after melting ice mass fraction W_Ih (0 to below 1) at
   --  T_Ih into seawater at constant enthalpy. Errors: sa, ct, p, w_ih,
   --  t_ih.
   function Melting_Ice_Into_Seawater
     (SA, CT, P, W_Ih, T_Ih : Real) return Pair_Result;
   --  (dCT/dSA, dCT/dp) of the freezing curve, K/(g/kg) and K/Pa.
   --  Errors as T_Freezing.
   function Ct_Freezing_First_Derivatives (SA, P : Real) return Pair_Result;
   --  Salinity g/kg whose freezing CT at P is CT. Errors: ct, p; No_Value
   --  above the pure-water limit or for a negative root.
   function Sa_Freezing_From_Ct (CT, P : Real) return Result;
   --  Pressure dbar whose freezing CT at SA is CT. Errors: sa, ct;
   --  No_Value above the surface limit or for a negative root.
   function Pressure_Freezing_Ct (SA, CT : Real) return Result;
   --  Enthalpy_Ice (Pt0_From_T_Ice (tf, p), 0), J/kg. Errors as T_Freezing.
   function Pot_Enthalpy_Ice_Freezing (SA, P : Real) return Result;
   --  Uncertain forms: one Measured for each input and a correlation Rho
   --  of the two; Saturation_Fraction is a plain number. Value bits as the
   --  plain call. The gradient is a 5-point finite difference of the plain
   --  call (per g/kg, degree C and dbar). SA = 0 with an SA std_dev above 0
   --  gives the seam error. near_limit names the first input (sa or p)
   --  whose value minus 2 std_dev is below 0.
   function T_Freezing_Air
     (SA, P : Measured; Saturation_Fraction : Real; Rho : Real := 0.0)
      return Measured_Result;
   function Ct_Freezing_Air
     (SA, P : Measured; Saturation_Fraction : Real; Rho : Real := 0.0)
      return Measured_Result;
   function T_Freezing_Dsa
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function T_Freezing_Dp
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Latentheat_Melting
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Pot_Enthalpy_Ice_Freezing
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Sa_Freezing_From_T
     (T, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Sa_Freezing_From_Ct
     (CT, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Pressure_Freezing_Ct
     (SA, CT : Measured; Rho : Real := 0.0) return Measured_Result;
   --  Uncertain forms of the melting-ice and freezing-slope functions. One
   --  Measured for each input, in the order of the plain call. R is the
   --  correlation matrix of the inputs (identity when none); Rho is the
   --  correlation of the two inputs of a two-input call. Value bits as the
   --  plain call. The gradient is a 5-point finite difference of the plain
   --  call, per input in input order. near_limit names the first input
   --  sa, p or w_ih whose value minus 2 std_dev is below 0.
   --  Errors: "std_dev", "r", then the errors of the plain call.
   type Correlation_Matrix is
     array (Positive range <>, Positive range <>) of Real;
   subtype Correlation_4 is Correlation_Matrix (1 .. 4, 1 .. 4);
   subtype Correlation_5 is Correlation_Matrix (1 .. 5, 1 .. 5);
   Independent_4 : constant Correlation_4 :=
     [[1.0, 0.0, 0.0, 0.0],
      [0.0, 1.0, 0.0, 0.0],
      [0.0, 0.0, 1.0, 0.0],
      [0.0, 0.0, 0.0, 1.0]];
   Independent_5 : constant Correlation_5 :=
     [[1.0, 0.0, 0.0, 0.0, 0.0],
      [0.0, 1.0, 0.0, 0.0, 0.0],
      [0.0, 0.0, 1.0, 0.0, 0.0],
      [0.0, 0.0, 0.0, 1.0, 0.0],
      [0.0, 0.0, 0.0, 0.0, 1.0]];
   --  One result for each output, in the order of the plain result.
   type Pair_Measured is array (1 .. 2) of Measured_Result;
   function Melting_Ice_Equilibrium_Sa_Ct_Ratio
     (SA, P : Measured; Rho : Real := 0.0) return Measured_Result;
   function Ct_Freezing_First_Derivatives
     (SA, P : Measured; Rho : Real := 0.0) return Pair_Measured;
   function Melting_Ice_Sa_Ct_Ratio
     (SA, CT, P, T_Ih : Measured; R : Correlation_4 := Independent_4)
      return Measured_Result;
   function Melting_Ice_Into_Seawater
     (SA, CT, P, W_Ih, T_Ih : Measured; R : Correlation_5 := Independent_5)
      return Pair_Measured;
end Ricemath_Teos10.Numerics.Freezing;
