package body Ricemath_Teos10.Numerics.Sw_Uncertain
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   --  Derivative of the form in the direction (Ds, Dt, Dp) of one base
   --  variable (p per Pa), by the chain rule on the Gibbs derivatives.
   function Slope
     (Item : Form; Ds, Dt, Dp : Natural; SA, T, P : Real) return Real;
   function Slope
     (Item : Form; Ds, Dt, Dp : Natural; SA, T, P : Real) return Real
   is
      function G (Ns, Nt, Np : Natural) return Real
      is (Derivative (Ns, Nt, Np, SA, T, P));
      function H (Ns, Nt, Np : Natural) return Real
      is (Derivative (Ns + Ds, Nt + Dt, Np + Dp, SA, T, P));
      Dtv : constant Real := (if Dt = 1 then 1.0 else 0.0);
      Dpv : constant Real := (if Dp = 1 then 1.0 else 0.0);
      Dsv : constant Real := (if Ds = 1 then 1.0 else 0.0);
      Tk  : constant Real := T0 + T;
      Pa  : constant Real := P0 + Dbar_To_Pa * P;
      --  Derivative of the enthalpy g - (T0 + t) g_t.
      function Dh return Real
      is (H (0, 0, 0) - Tk * H (0, 1, 0) - Dtv * G (0, 1, 0));
   begin
      case Item is
         when Alpha           =>
            return
              (H (0, 1, 1) * G (0, 0, 1) - G (0, 1, 1) * H (0, 0, 1))
              / (G (0, 0, 1)**2);

         when Beta_Const      =>
            return
              -(H (1, 0, 1) * G (0, 0, 1) - G (1, 0, 1) * H (0, 0, 1))
              / (G (0, 0, 1)**2);

         when Kappa_Const     =>
            return
              -(H (0, 0, 2) * G (0, 0, 1) - G (0, 0, 2) * H (0, 0, 1))
              / (G (0, 0, 1)**2);

         when Kappa           =>
            declare
               Num : constant Real :=
                 G (0, 1, 1)**2 - G (0, 2, 0) * G (0, 0, 2);
               Den : constant Real := G (0, 0, 1) * G (0, 2, 0);
               Dn  : constant Real :=
                 2.0
                 * G (0, 1, 1)
                 * H (0, 1, 1)
                 - H (0, 2, 0) * G (0, 0, 2)
                 - G (0, 2, 0) * H (0, 0, 2);
               Dd  : constant Real :=
                 H (0, 0, 1) * G (0, 2, 0) + G (0, 0, 1) * H (0, 2, 0);
            begin
               return (Dn * Den - Num * Dd) / (Den * Den);
            end;

         when Cp              =>
            return -Tk * H (0, 2, 0) - Dtv * G (0, 2, 0);

         when Entropy         =>
            return -H (0, 1, 0);

         when Enthalpy        =>
            return Dh;

         when Internal_Energy =>
            return Dh - Pa * H (0, 0, 1) - Dpv * G (0, 0, 1);

         when Mu_Water        =>
            return
              (H (0, 0, 0)
               - (if SA = 0.0 then 0.0 else SA * H (1, 0, 0))
               - Dsv * G (1, 0, 0))
              / 1000.0;

         when Mu_Relative     =>
            return H (1, 0, 0);

         when Dilution        =>
            return SA * H (2, 0, 0) + Dsv * G (2, 0, 0);

         when Rho             =>
            return -H (0, 0, 1) / (G (0, 0, 1)**2);

         when Specvol         =>
            return H (0, 0, 1);

         when Sound_Speed     =>
            declare
               N  : constant Real := G (0, 2, 0);
               D  : constant Real :=
                 G (0, 1, 1)**2 - G (0, 2, 0) * G (0, 0, 2);
               Dd : constant Real :=
                 2.0
                 * G (0, 1, 1)
                 * H (0, 1, 1)
                 - H (0, 2, 0) * G (0, 0, 2)
                 - G (0, 2, 0) * H (0, 0, 2);
               Q  : constant Real := N / D;
               Dq : constant Real := (H (0, 2, 0) * D - N * Dd) / (D * D);
               Sq : constant Real := Sqrt (Q);
            begin
               return H (0, 0, 1) * Sq + G (0, 0, 1) * Dq / (2.0 * Sq);
            end;
      end case;
   end Slope;

   function Eval
     (Item  : Form;
      Plain : Result;
      SA, T : Measured;
      P     : Measured;
      R     : Correlation_3) return Measured_Result
   is
      Check : Result := Check_Measured (SA);
   begin
      if Check.Kind = Ok then
         Check := Check_Measured (T);
      end if;
      if Check.Kind = Ok then
         Check := Check_Measured (P);
      end if;
      if Check.Kind = Ok then
         Check := Check_Correlation_3 (R);
      end if;
      if Check.Kind /= Ok then
         return Failed (Check);
      end if;
      if Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      if SA.Value = 0.0 then
         if SA.Std_Dev > 0.0 then
            return Seam_Error;
         end if;
         --  The slope with respect to SA is not used (std_dev 0): 0.0.
         return
           Propagate_Three
             (Plain,
              [0.0,
               Slope (Item, 0, 1, 0, SA.Value, T.Value, P.Value),
               Dbar_To_Pa * Slope (Item, 0, 0, 1, SA.Value, T.Value, P.Value)],
              SA,
              T,
              P,
              R);
      end if;
      return
        Propagate_Three
          (Plain,
           [Slope (Item, 1, 0, 0, SA.Value, T.Value, P.Value),
            Slope (Item, 0, 1, 0, SA.Value, T.Value, P.Value),
            Dbar_To_Pa * Slope (Item, 0, 0, 1, SA.Value, T.Value, P.Value)],
           SA,
           T,
           P,
           R);
   end Eval;
end Ricemath_Teos10.Numerics.Sw_Uncertain;
