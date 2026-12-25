with Ricemath_Teos10.Coefficients;

package body Ricemath_Teos10.Numerics.Gibbs
  with SPARK_Mode => Off
is
   Max_Order : constant := 2;

   Y_Scale : constant Real := Real (Long_Float'(0.025));
   Z_Scale : constant Real := Real (Long_Float'(1.0E-4));
   Chain_P : constant Real := Real (Long_Float'(1.0E-8));
   Sfac    : constant Real := Real (Ricemath_Teos10.Coefficients.SFAC);
   Half    : constant Real := 0.5;

   --  The N-th derivative of V**J: J (J - 1) .. (J - N + 1) V**(J - N).
   function Dpow (V : Real; J, N : Natural) return Real is
      Factor : Natural := 1;
   begin
      if N > J then
         return 0.0;
      end if;
      for M in 0 .. N - 1 loop
         Factor := Factor * (J - M);
      end loop;
      return From_Natural (Factor) * Powu (V, J - N);
   end Dpow;

   --  The N-th derivative with respect to X**2 of the saline term B_I.
   function Dbasis (I : Natural; XX, X : Real; N : Natural) return Real is
      Factor : Real := 1.0;
   begin
      if I = 1 then
         case N is
            when 0      =>
               if XX = 0.0 then
                  return 0.0;
               end if;
               return XX * Ln (XX) * Half;

            when 1      =>
               return (Ln (XX) + 1.0) * Half;

            when 2      =>
               return Half / XX;

            when others =>
               --  (-1)**N (N - 2)! / (2 XX**(N - 1)) for N >= 3.
               declare
                  F : Real := Half;
               begin
                  for M in 2 .. N - 2 loop
                     F := F * Real (Long_Float (M));
                  end loop;
                  F := F / Powu (XX, N - 1);
                  return (if N mod 2 = 0 then F else -F);
               end;
         end case;
      end if;
      for M in 0 .. N - 1 loop
         Factor := Factor * Real (Long_Float (I - 2 * M)) * Half;
      end loop;
      if Factor = 0.0 then
         return 0.0;
      end if;
      --  X**(I - 2N); the exponent is negative when I < 2N.
      if I >= 2 * N then
         return Factor * Powu (X, I - 2 * N);
      end if;
      return Factor / Powu (X, 2 * N - I);
   end Dbasis;

   function Gibbs_Unchecked (Ns, Nt, Np : Natural; SA, T, P : Real) return Real
   is
      use Ricemath_Teos10.Coefficients;
      Y     : constant Real := T * Y_Scale;
      Z     : constant Real := P * Z_Scale;
      XX    : constant Real := SA * Sfac;
      X     : constant Real := Sqrt (XX);
      Sum   : Real := 0.0;
      Chain : Real;
   begin
      if Ns = 0 then
         for Term of Pure_Water loop
            Sum :=
              Sum
              + Real (Term.C) * Dpow (Y, Term.J, Nt) * Dpow (Z, Term.K, Np);
         end loop;
      end if;
      for Term of Saline loop
         Sum :=
           Sum
           + Real (Term.C)
             * Dpow (Y, Term.J, Nt)
             * Dpow (Z, Term.K, Np)
             * Dbasis (Term.I, XX, X, Ns);
      end loop;
      Chain := Powu (Sfac, Ns) * Powu (Y_Scale, Nt) * Powu (Chain_P, Np);
      return Sum * Chain;
   end Gibbs_Unchecked;

   function Gibbs (Ns, Nt, Np : Natural; SA, T, P : Real) return Result is
      Check : Result;
   begin
      if Ns > Max_Order
        or else Nt > Max_Order
        or else Np > Max_Order
        or else Ns + Nt + Np > Max_Order
      then
         return Invalid ("order", "ns + nt + np must be at most 2");
      end if;
      Check := Check_State (SA, T, P);
      if Check.Kind /= Ok then
         return Check;
      end if;
      if Ns >= 1 then
         Check := Check_Positive ("sa", SA);
         if Check.Kind /= Ok then
            return Check;
         end if;
      end if;
      return Value (Gibbs_Unchecked (Ns, Nt, Np, SA, T, P));
   end Gibbs;

   function Gibbs
     (Ns, Nt, Np : Natural;
      SA, T, P   : Measured;
      R          : Correlation_3 := Independent_3) return Measured_Result
   is
      Plain : constant Result :=
        Gibbs (Ns, Nt, Np, SA.Value, T.Value, P.Value);
      Check : Result := Check_Measured (SA);
      Text  : constant String :=
        "the derivative of order ns + nt + np + 1 > 2 is not available";
      Gs    : Real := 0.0;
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
      if Ns + Nt + Np + 1 > Max_Order then
         return
           Failed
             ((No_Value, 0, Text'Length, (No_Value, 0, Text'Length, Text)));
      end if;
      if SA.Value = 0.0 then
         if SA.Std_Dev > 0.0 then
            return Seam_Error;
         end if;
      else
         Gs := Gibbs_Unchecked (Ns + 1, Nt, Np, SA.Value, T.Value, P.Value);
      end if;
      return
        Propagate_Three
          (Plain,
           [Gs,
            Gibbs_Unchecked (Ns, Nt + 1, Np, SA.Value, T.Value, P.Value),
            Dbar_To_Pa
            * Gibbs_Unchecked (Ns, Nt, Np + 1, SA.Value, T.Value, P.Value)],
           SA,
           T,
           P,
           R);
   end Gibbs;
end Ricemath_Teos10.Numerics.Gibbs;
