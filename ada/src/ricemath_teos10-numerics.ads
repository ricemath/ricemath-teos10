generic
   type Real is digits <>;
package Ricemath_Teos10.Numerics with SPARK_Mode => Off is
   --  Float constants must round from binary64 before conversion to Real.
   SSO_C64        : constant Long_Float := 35.165_04;
   UPS_C64        : constant Long_Float := 1.004_715_428_571_428_6;
   CP0_C64        : constant Long_Float := 3_991.867_957_119_63;
   T0_C64         : constant Long_Float := 273.15;
   P0_C64         : constant Long_Float := 101_325.0;
   Dbar_To_Pa_C64 : constant Long_Float := 1.0E4;

   SSO        : constant Real := Real (SSO_C64);
   UPS        : constant Real := Real (UPS_C64);
   CP0        : constant Real := Real (CP0_C64);
   T0         : constant Real := Real (T0_C64);
   P0         : constant Real := Real (P0_C64);
   Dbar_To_Pa : constant Real := Real (Dbar_To_Pa_C64);

   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      case Kind is
         when Ok =>
            Value : Real;

         when others =>
            Failure : Status (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   --  Result helpers. A passing check returns Kind Ok with Value 0.0.
   function Is_Finite (X : Real) return Boolean;
   function Invalid (Name : String; Reason : String) return Result
   with Pre => Name'Length <= 1_024 and then Reason'Length <= 1_024;
   function Check_Finite (Name : String; X : Real) return Result
   with Pre => Name'Length <= 1_024;
   function Check_Non_Negative (Name : String; X : Real) return Result
   with Pre => Name'Length <= 1_024;
   function Check_Positive (Name : String; X : Real) return Result
   with Pre => Name'Length <= 1_024;
   --  Checks sa, t and p in this order (names "sa", "t", "p").
   function Check_State (SA, T, P : Real) return Result;

   --  Numbers with an uncertainty. A plain call does not use these types.
   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;
   --  Gradient of a result with respect to its inputs, in input order.
   type Gradient is array (Positive range <>) of Real;

   subtype Grad_Count is Natural range 0 .. 8;

   Unavailable_Output : exception;

   --  Result of an uncertain call: the plain result, its std_dev, the
   --  gradient and a note. Kind /= Ok gives the same error as a plain call.
   type Measured_Result
     (Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0;
      Note_Length   : Text_Length := 0;
      Count         : Grad_Count := 0)
   is record
      Kind    : Status_Kind := Ok;
      Number  : Real := 0.0;
      Std_Dev : Real := 0.0;
      Grad    : Gradient (1 .. Count) := [others => 0.0];
      Note    : String (1 .. Note_Length) := [others => ' '];
      --  Name of the input and reason, when Kind /= Ok.
      Name    : String (1 .. Name_Length) := [others => ' '];
      Reason  : String (1 .. Reason_Length) := [others => ' '];
   end record;

   --  The error of a plain result as a Measured_Result.
   function Failed (Item : Result) return Measured_Result
   with Pre => Item.Kind /= Ok;

   --  Value of an output. Raises Unavailable_Output for an error result.
   function Value_Of (Item : Measured_Result) return Real;
   --  Text of the output: value, std_dev and note (or the error text).
   function Image (Item : Measured_Result) return String;
   --  Error "std_dev" for a negative, infinite or NaN std_dev.
   function Check_Measured (Item : Measured) return Result;
   --  Error "r" for a correlation that is not in -1 .. 1.
   function Check_Correlation (Rho : Real) return Result;
   --  Two inputs (T, P) with correlation Rho. Plain is the plain result;
   --  the near_limit rule uses the lower limit 0.0 of P.
   function Propagate_Two
     (Plain : Result; Gt : Real; Gp : Real; T, P : Measured; Rho : Real)
      return Measured_Result;
   --  Two inputs (SA, P) with correlation Rho. Plain is the plain result;
   --  near_limit names the first of sa, p whose value minus 2 std_dev is
   --  below 0.
   function Propagate_Sa_P
     (Plain : Result; Gsa : Real; Gp : Real; SA, P : Measured; Rho : Real)
      return Measured_Result;
   --  Correlation matrix of the three inputs (SA, T, P) of a seawater call.
   type Correlation_3 is array (1 .. 3, 1 .. 3) of Real;
   Independent_3 : constant Correlation_3 :=
     [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
   --  Error "r" for a matrix that is not symmetric, has a diagonal other
   --  than 1 or is not positive semidefinite (tolerance 1.0E-10).
   function Check_Correlation_3 (R : Correlation_3) return Result;
   --  Three inputs (SA, T, P) with the correlation matrix R. Grad holds
   --  the three partial derivatives in input order. The variance is the
   --  full quadratic form. near_limit names the first of sa, p whose value
   --  minus 2 std_dev is below 0. Plain is the plain result.
   function Propagate_Three
     (Plain : Result; Grad : Gradient; SA, T, P : Measured; R : Correlation_3)
      return Measured_Result
   with Pre => Grad'First = 1 and then Grad'Last = 3;
   --  Correlation matrix of N inputs and the list of the N inputs.
   type Correlation is array (Positive range <>, Positive range <>) of Real;
   type Measured_List is array (Positive range <>) of Measured;
   function Identity (N : Positive) return Correlation
   is ([for I in 1 .. N => [for J in 1 .. N => (if I = J then 1.0 else 0.0)]]);
   --  Error of the first bad input, then error "r" for a matrix that is not
   --  N by N, not symmetric, without diagonal 1 or not positive semidefinite.
   function Check_Inputs
     (Items : Measured_List; R : Correlation) return Result;
   --  N inputs with the correlation matrix R. Grad holds the N partial
   --  derivatives in input order. The variance is the full quadratic form.
   --  Note is the text of the note. Plain is the plain result.
   function Propagate_N
     (Plain : Result;
      Grad  : Gradient;
      Items : Measured_List;
      R     : Correlation;
      Note  : String) return Measured_Result
   with
     Pre =>
       Grad'First = 1
       and then Items'First = 1
       and then Grad'Last = Items'Last
       and then Items'Last <= 8;
   --  The error of a slope with respect to SA that is infinite at SA = 0.
   function Seam_Error return Measured_Result;
   --  X when it is finite, else the No_Value error.
   function Value (X : Real) return Result;
   --  X raised to the power M by M multiplications.
   function Powu (X : Real; M : Natural) return Real;
   function From_Natural (N : Natural) return Real;
   function Sqrt (X : Real) return Real;
   --  The natural logarithm of the libm port in binary64.
   function Ln (X : Real) return Real;
   --  The exponential of the libm port in binary64.
   function Exp (X : Real) return Real;
end Ricemath_Teos10.Numerics;
