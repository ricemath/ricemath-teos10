with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Teos10.Libm64;

package body Ricemath_Teos10.Numerics
  with SPARK_Mode => Off
is
   --  Float arithmetic is outside SPARK.
   package Functions is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Is_Finite (X : Real) return Boolean
   is (X in -Real'Last .. Real'Last);
   function Invalid (Name : String; Reason : String) return Result
   is ((Invalid_Input,
        Name'Length,
        Reason'Length,
        (Invalid_Input, Name'Length, Reason'Length, Reason, Name)));
   Passed : constant Result := (Ok, 0, 0, 0.0);
   function Checked (Name, Why : String; Good : Boolean) return Result;
   function Checked (Name, Why : String; Good : Boolean) return Result is
   begin
      if Good then
         return Passed;
      end if;
      return Invalid (Name, Why);
   end Checked;
   function Check_Finite (Name : String; X : Real) return Result
   is (Checked (Name, "must be finite", Is_Finite (X)));
   function Check_Non_Negative (Name : String; X : Real) return Result
   is (Checked
         (Name,
          "must be finite and at least 0",
          Is_Finite (X) and then X >= 0.0));
   function Check_Positive (Name : String; X : Real) return Result
   is (Checked
         (Name,
          "must be finite and greater than 0",
          Is_Finite (X) and then X > 0.0));
   function Check_State (SA, T, P : Real) return Result is
      Item : Result := Check_Non_Negative ("sa", SA);
   begin
      if Item.Kind = Ok then
         Item := Check_Finite ("t", T);
      end if;
      if Item.Kind = Ok then
         Item := Check_Non_Negative ("p", P);
      end if;
      return Item;
   end Check_State;
   function Value (X : Real) return Result is
      Text : constant String := "the result is not a finite value of the type";
   begin
      if Is_Finite (X) then
         return (Kind => Ok, Name_Length => 0, Reason_Length => 0, Value => X);
      end if;
      return (No_Value, 0, Text'Length, (No_Value, 0, Text'Length, Text));
   end Value;
   function Failed (Item : Result) return Measured_Result is
      Out_Item : Measured_Result (Item.Name_Length, Item.Reason_Length, 0, 0);
   begin
      Out_Item.Kind := Item.Failure.Kind;
      Out_Item.Reason := Item.Failure.Reason;
      if Item.Failure.Kind = Invalid_Input then
         Out_Item.Name := Item.Failure.Name;
      end if;
      return Out_Item;
   end Failed;
   function Value_Of (Item : Measured_Result) return Real is
   begin
      if Item.Kind /= Ok then
         raise Unavailable_Output with Item.Reason;
      end if;
      return Item.Number;
   end Value_Of;
   function Image (Item : Measured_Result) return String is
   begin
      if Item.Kind = Invalid_Input then
         return "invalid input " & Item.Name & ": " & Item.Reason;
      elsif Item.Kind /= Ok then
         return Item.Reason;
      end if;
      declare
         Text : constant String :=
           "value "
           & Real'Image (Item.Number)
           & " std_dev "
           & Real'Image (Item.Std_Dev);
      begin
         if Item.Note'Length = 0 then
            return Text;
         end if;
         return Text & " note " & Item.Note;
      end;
   end Image;
   function Check_Measured (Item : Measured) return Result
   is (Checked
         ("std_dev",
          "must be finite and at least 0",
          Is_Finite (Item.Std_Dev) and then Item.Std_Dev >= 0.0));
   function Check_Correlation (Rho : Real) return Result
   is (Checked
         ("r",
          "must be finite and in -1 .. 1",
          Is_Finite (Rho) and then abs Rho <= 1.0));
   function Propagate_Two
     (Plain : Result; Gt : Real; Gp : Real; T, P : Measured; Rho : Real)
      return Measured_Result
   is
      Ut  : constant Real := Gt * T.Std_Dev;
      Up  : constant Real := Gp * P.Std_Dev;
      Var : Real;
      Sd  : Real;
   begin
      if Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      Var := Ut * Ut + Up * Up + 2.0 * Rho * Ut * Up;
      if Var < 0.0 then
         Var := 0.0;
      end if;
      Sd := Sqrt (Var);
      if not Is_Finite (Sd) then
         return
           Failed (Invalid ("std_dev", "the propagated value is not finite"));
      end if;
      declare
         Near : constant Boolean :=
           P.Std_Dev > 0.0 and then P.Value - 2.0 * P.Std_Dev < 0.0;
         Text : constant String := (if Near then "near_limit: p" else "");
      begin
         return
           (Name_Length   => 0,
            Reason_Length => 0,
            Note_Length   => Text'Length,
            Count         => 2,
            Kind          => Ok,
            Number        => Plain.Value,
            Std_Dev       => Sd,
            Grad          => [Gt, Gp],
            Note          => Text,
            Name          => "",
            Reason        => "");
      end;
   end Propagate_Two;
   function Propagate_Sa_P
     (Plain : Result; Gsa : Real; Gp : Real; SA, P : Measured; Rho : Real)
      return Measured_Result
   is
      Us  : constant Real := Gsa * SA.Std_Dev;
      Up  : constant Real := Gp * P.Std_Dev;
      Var : Real;
      Sd  : Real;
   begin
      if Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      Var := Us * Us + Up * Up + 2.0 * Rho * Us * Up;
      Sd := (if Var > 0.0 then Sqrt (Var) else 0.0);
      if not Is_Finite (Sd) then
         return
           Failed (Invalid ("std_dev", "the propagated value is not finite"));
      end if;
      declare
         Text : constant String :=
           (if SA.Std_Dev > 0.0 and then SA.Value - 2.0 * SA.Std_Dev < 0.0
            then "near_limit: sa"
            elsif P.Std_Dev > 0.0 and then P.Value - 2.0 * P.Std_Dev < 0.0
            then "near_limit: p"
            else "");
      begin
         return
           (Name_Length   => 0,
            Reason_Length => 0,
            Note_Length   => Text'Length,
            Count         => 2,
            Kind          => Ok,
            Number        => Plain.Value,
            Std_Dev       => Sd,
            Grad          => [Gsa, Gp],
            Note          => Text,
            Name          => "",
            Reason        => "");
      end;
   end Propagate_Sa_P;
   function Check_Correlation_3 (R : Correlation_3) return Result is
      Tol : constant Real := 1.0E-10;
      L   : Correlation_3 := [others => [others => 0.0]];
      D   : Real;
      S   : Real;
      Pv  : Real;
      Bad : constant String := "must be symmetric, with diagonal 1 and PSD";
   begin
      for I in 1 .. 3 loop
         if not Is_Finite (R (I, I)) or else abs (R (I, I) - 1.0) > 1.0E-12
         then
            return Invalid ("r", Bad);
         end if;
         for J in 1 .. I - 1 loop
            if not Is_Finite (R (I, J))
              or else not Is_Finite (R (J, I))
              or else abs (R (I, J) - R (J, I)) > 1.0E-12
            then
               return Invalid ("r", Bad);
            end if;
         end loop;
      end loop;
      for J in 1 .. 3 loop
         D := R (J, J);
         for K in 1 .. J - 1 loop
            D := D - L (J, K) * L (J, K);
         end loop;
         if D < -Tol then
            return Invalid ("r", Bad);
         end if;
         Pv := (if D > Tol then Sqrt (D) else 0.0);
         for I in J + 1 .. 3 loop
            S := R (I, J);
            for K in 1 .. J - 1 loop
               S := S - L (I, K) * L (J, K);
            end loop;
            if Pv = 0.0 then
               if abs S > Tol then
                  return Invalid ("r", Bad);
               end if;
            else
               L (I, J) := S / Pv;
            end if;
         end loop;
         L (J, J) := Pv;
      end loop;
      return Passed;
   end Check_Correlation_3;
   function Check_Inputs
     (Items : Measured_List; R : Correlation) return Result
   is
      N   : constant Natural := Items'Length;
      Tol : constant Real := 1.0E-10;
      L   : Correlation (1 .. N, 1 .. N) := [others => [others => 0.0]];
      Bad : constant String := "must be symmetric, with diagonal 1 and PSD";
      D   : Real;
      S   : Real;
      Pv  : Real;
      Chk : Result;
   begin
      for Item of Items loop
         Chk := Check_Measured (Item);
         if Chk.Kind /= Ok then
            return Chk;
         end if;
      end loop;
      if R'Length (1) /= N or else R'Length (2) /= N then
         return Invalid ("r", "must have one row and one column per input");
      end if;
      for I in 1 .. N loop
         for J in 1 .. I loop
            declare
               A : constant Real :=
                 R (R'First (1) + I - 1, R'First (2) + J - 1);
               B : constant Real :=
                 R (R'First (1) + J - 1, R'First (2) + I - 1);
            begin
               if not Is_Finite (A)
                 or else not Is_Finite (B)
                 or else abs (A - B) > 1.0E-12
                 or else (I = J and then abs (A - 1.0) > 1.0E-12)
               then
                  return Invalid ("r", Bad);
               end if;
            end;
         end loop;
      end loop;
      for J in 1 .. N loop
         D := 1.0;
         for K in 1 .. J - 1 loop
            D := D - L (J, K) * L (J, K);
         end loop;
         if D < -Tol then
            return Invalid ("r", Bad);
         end if;
         Pv := (if D > Tol then Sqrt (D) else 0.0);
         for I in J + 1 .. N loop
            S := R (R'First (1) + I - 1, R'First (2) + J - 1);
            for K in 1 .. J - 1 loop
               S := S - L (I, K) * L (J, K);
            end loop;
            if Pv = 0.0 then
               if abs S > Tol then
                  return Invalid ("r", Bad);
               end if;
            else
               L (I, J) := S / Pv;
            end if;
         end loop;
         L (J, J) := Pv;
      end loop;
      return Passed;
   end Check_Inputs;
   function Propagate_N
     (Plain : Result;
      Grad  : Gradient;
      Items : Measured_List;
      R     : Correlation;
      Note  : String) return Measured_Result
   is
      N   : constant Natural := Items'Length;
      Var : Real := 0.0;
      Sd  : Real;
   begin
      if Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      for I in 1 .. N loop
         for J in 1 .. N loop
            Var :=
              Var
              + Grad (I)
                * Grad (J)
                * Items (I).Std_Dev
                * Items (J).Std_Dev
                * R (R'First (1) + I - 1, R'First (2) + J - 1);
         end loop;
      end loop;
      Sd := (if Var > 0.0 then Sqrt (Var) else 0.0);
      if not Is_Finite (Sd) then
         return
           Failed (Invalid ("std_dev", "the propagated value is not finite"));
      end if;
      return
        (Name_Length   => 0,
         Reason_Length => 0,
         Note_Length   => Note'Length,
         Count         => N,
         Kind          => Ok,
         Number        => Plain.Value,
         Std_Dev       => Sd,
         Grad          => Grad,
         Note          => Note,
         Name          => "",
         Reason        => "");
   end Propagate_N;
   function Seam_Error return Measured_Result is
      Text : constant String :=
        "the slope with respect to sa is infinite at sa = 0";
   begin
      return
        Failed ((No_Value, 0, Text'Length, (No_Value, 0, Text'Length, Text)));
   end Seam_Error;
   function Propagate_Three
     (Plain : Result; Grad : Gradient; SA, T, P : Measured; R : Correlation_3)
      return Measured_Result
   is
      V   : constant Gradient (1 .. 3) := [SA.Value, T.Value, P.Value];
      U   : constant Gradient (1 .. 3) := [SA.Std_Dev, T.Std_Dev, P.Std_Dev];
      Var : Real := 0.0;
      Sd  : Real;
   begin
      if Plain.Kind /= Ok then
         return Failed (Plain);
      end if;
      for I in 1 .. 3 loop
         for J in 1 .. 3 loop
            Var := Var + Grad (I) * Grad (J) * U (I) * U (J) * R (I, J);
         end loop;
      end loop;
      Sd := (if Var > 0.0 then Sqrt (Var) else 0.0);
      if not Is_Finite (Sd) then
         return
           Failed (Invalid ("std_dev", "the propagated value is not finite"));
      end if;
      declare
         Text : constant String :=
           (if V (1) - 2.0 * U (1) < 0.0
            then "near_limit: sa"
            elsif V (3) - 2.0 * U (3) < 0.0
            then "near_limit: p"
            else "");
      begin
         return
           (Name_Length   => 0,
            Reason_Length => 0,
            Note_Length   => Text'Length,
            Count         => 3,
            Kind          => Ok,
            Number        => Plain.Value,
            Std_Dev       => Sd,
            Grad          => [Grad (1), Grad (2), Grad (3)],
            Note          => Text,
            Name          => "",
            Reason        => "");
      end;
   end Propagate_Three;
   function Powu (X : Real; M : Natural) return Real is
      R : Real := 1.0;
   begin
      for Unused in 1 .. M loop
         R := R * X;
      end loop;
      return R;
   end Powu;
   function From_Natural (N : Natural) return Real
   is (Real (Long_Float (N)));
   function Sqrt (X : Real) return Real
   is (Functions.Sqrt (X));
   function Ln (X : Real) return Real
   is (Real (Libm64.Log (Long_Float (X))));
   function Exp (X : Real) return Real
   is (Real (Libm64.Exp (Long_Float (X))));
end Ricemath_Teos10.Numerics;
