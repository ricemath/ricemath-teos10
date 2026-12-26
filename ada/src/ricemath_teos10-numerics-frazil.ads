generic
package Ricemath_Teos10.Numerics.Frazil with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK.
   --  Frazil ice: air-free seawater and ice Ih at the freezing equilibrium.
   --  SA g/kg, P dbar, H J/kg. Invalid_Input names the first bad input.
   type Triple is array (1 .. 3) of Real;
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
   --  (dsa/dct, dsa/dp, dct/dp) of the freezing state while ice melts
   --  or forms at constant entropy: (1/(g/kg))... ratio in (g/kg)/K, then
   --  g/kg per dbar and K per dbar. Errors: sa (positive), p, w_ih (0 to
   --  below 1); freezing errors pass through.
   function Frazil_Ratios_Adiabatic (SA, P, W_Ih : Real) return Triple_Result;
   --  (sa, ct, w) after freezing out ice from bulk salinity SA_Bulk and
   --  bulk enthalpy H_Bulk at P: final salinity g/kg, Conservative
   --  Temperature degrees C, ice mass fraction. Errors: sa_bulk
   --  (positive), h_bulk, p; No_Value if no fraction in [0, 1) fits;
   --  No_Convergence from the Newton solve.
   function Frazil_Properties (SA_Bulk, H_Bulk, P : Real) return Triple_Result;
   --  As Frazil_Properties with the bulk potential enthalpy H_Pot_Bulk
   --  J/kg. Errors: sa_bulk, h_pot_bulk, p.
   function Frazil_Properties_Potential
     (SA_Bulk, H_Pot_Bulk, P : Real) return Triple_Result;
   --  Uncertain forms of the three frazil functions. One Measured for each
   --  input, in the order of the plain call; R is the correlation matrix of
   --  the inputs (identity when none). One Measured_Result for each output,
   --  in the order of the plain result. Value bits as the plain call. The
   --  gradient is a 5-point finite difference of the plain call, one-sided
   --  where the central stencil leaves the domain or crosses the regime
   --  change; the variance is the full quadratic form with R. near_limit
   --  names the first input whose value minus 2 std_dev is below 0, the
   --  input w_ih when value plus 2 std_dev reaches 1, or h_bulk (h_pot_bulk)
   --  when value plus or minus 2 std_dev is on the other side of the regime
   --  change. Errors: the plain error, then "std_dev", then "r".
   type Triple_Measured is array (1 .. 3) of Measured_Result;
   function Frazil_Ratios_Adiabatic
     (SA, P, W_Ih : Measured; R : Correlation_3 := Independent_3)
      return Triple_Measured;
   function Frazil_Properties
     (SA_Bulk, H_Bulk, P : Measured; R : Correlation_3 := Independent_3)
      return Triple_Measured;
   function Frazil_Properties_Potential
     (SA_Bulk, H_Pot_Bulk, P : Measured; R : Correlation_3 := Independent_3)
      return Triple_Measured;
end Ricemath_Teos10.Numerics.Frazil;
