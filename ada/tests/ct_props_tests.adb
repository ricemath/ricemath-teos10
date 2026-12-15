with Ada.Characters.Handling;
with AUnit.Assertions;
with Fixture_Reader;
with Replay_Evals;
with Replay_Support;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Ct_Props;
with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Gibbs;

package body Ct_Props_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;
   package E64 is new Replay_Evals (Long_Float);
   package E32 is new Replay_Evals (Float);
   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package C is new N.Ct_Props;
   package Con is new N.Conservative;
   package G is new N.Gibbs;
   package N32 is new Ricemath_Teos10.Numerics (Float);
   package C32 is new N32.Ct_Props;
   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given CT properties, when replayed, "
           & "then fixtures and identities pass");
   end Name;

   procedure Replay_All (Single : Boolean);
   procedure Replay_All (Single : Boolean) is
      Failures, Rows : Natural;
      Report         : String (1 .. 2_000);
   begin
      for F in E64.Ct_Function loop
         declare
            Func  : constant String :=
              Ada.Characters.Handling.To_Lower (F'Image);
            Count : constant Natural :=
              (case F is
                 when E64.Beta   => 55,
                 when E64.Sigma0 => 20,
                 when others     => 70);
         begin
            Replay_Support.Replay
              (Func,
               Single,
               (if Single
                then Long_Float (Float'Epsilon)
                else Long_Float'Epsilon),
               (if Single then E32.Eval'Access else E64.Eval'Access),
               Failures,
               Rows,
               Report);
            Assert
              (Rows = Count and Failures = 0,
               Func & " rows" & Rows'Image & Report);
         end;
      end loop;
   end Replay_All;

   procedure Replay_Extra (Single : Boolean);
   procedure Replay_Extra (Single : Boolean) is
      Failures, Rows : Natural;
      Report : String (1 .. 2_000);
   begin
      for F in E64.Ct_Extra_Function loop
         declare
            Func : constant String :=
              Ada.Characters.Handling.To_Lower (F'Image);
         begin
            Replay_Support.Replay
              (Func, Single,
               (if Single then Long_Float (Float'Epsilon)
                else Long_Float'Epsilon),
               (if Single then E32.Eval'Access else E64.Eval'Access),
               Failures, Rows, Report, Source => "ct_props2");
            Assert (Rows >= 20 and Failures = 0, Func & Report);
         end;
      end loop;
   end Replay_Extra;

   procedure Identities;
   procedure Identities is
      type Grid is array (Positive range <>) of Long_Float;
      Step               : constant Long_Float := 1.0E-3;
      T, R, DA, DB, A, B : Long_Float;
   begin
      for SA of Grid'[0.0, 10.0, 35.0, 35.165_04, 42.0] loop
         for CT of Grid'[3.0, 4.0, 15.0, 30.0] loop
            for P of Grid'[0.0, 1_000.0, 4_000.0, 10_000.0] loop
               T := Con.T_From_Ct (SA, CT, P).Value;
               R := C.Rho (SA, CT, P).Value;
               Assert (R = 1.0 / C.Specvol (SA, CT, P).Value, "reciprocal");
               Assert
                 (abs (R - 1.0 / G.Gibbs (0, 0, 1, SA, T, P).Value)
                  <= 8.0 * Long_Float'Epsilon * abs R,
                  "Gibbs density");
               Assert (C.Sound_Speed (SA, CT, P).Value > 0.0, "sound speed");
            end loop;
            Assert
              (C.Sigma0 (SA, CT).Value = C.Rho (SA, CT, 0.0).Value - 1_000.0,
               "sigma0");
         end loop;
      end loop;
      for CT of Grid'[3.0, 15.0] loop
         for P of Grid'[0.0, 4_000.0] loop
            R := C.Rho (35.0, CT, P).Value;
            DA :=
              (C.Rho (35.0, CT + Step, P).Value
               - C.Rho (35.0, CT - Step, P).Value)
              / (2.0 * Step);
            DB :=
              (C.Rho (35.0 + Step, CT, P).Value
               - C.Rho (35.0 - Step, CT, P).Value)
              / (2.0 * Step);
            A := C.Alpha (35.0, CT, P).Value;
            B := C.Beta (35.0, CT, P).Value;
            Assert (abs (A + DA / R) <= 1.0E-6 * abs A, "alpha derivative");
            Assert (abs (B - DB / R) <= 1.0E-6 * abs B, "beta derivative");
         end loop;
      end loop;
   end Identities;

   procedure Checks_And_Precision;
   procedure Checks_And_Precision is
      use Replay_Support;
      type Grid is array (Positive range <>) of Long_Float;
      Nan      : constant Long_Float := Fixture_Reader.To_Float ("nan");
      Got, Ref : Outcome;
      function Invalid (R : N.Result; Name : String) return Boolean
      is (R.Kind = Invalid_Input and then R.Failure.Name = Name);
   begin
      Assert (Invalid (C.Beta (0.0, Nan, -1.0), "sa"), "beta checks first");
      Assert (Invalid (C.Rho (35.0, Nan, -1.0), "ct"), "ct checks first");
      Assert (Invalid (C.Sound_Speed (35.0, 1.0, -1.0), "p"), "p check");
      Assert (Invalid (C.Sigma0 (-1.0, Nan), "sa"), "sa checks first");
      Assert
        (C32.Sigma0 (0.0, 4.0).Value = C32.Rho (0.0, 4.0, 0.0).Value - 1_000.0,
         "f32 sigma0");
      Assert
        (C32.Sigma0 (35.0, 15.0).Value
         = C32.Rho (35.0, 15.0, 0.0).Value - 1_000.0,
         "f32 sigma0");
      for SA of Grid'[20.0, 35.0] loop
         for CT of Grid'[3.0, 15.0] loop
            for P of Grid'[0.0, 4_000.0] loop
               for F in E64.Ct_Function loop
                  declare
                     Func : constant String :=
                       Ada.Characters.Handling.To_Lower (F'Image);
                  begin
                     Got := E32.Eval (Func, "-", [SA, CT, P, others => 0.0]);
                     Ref := E64.Eval (Func, "-", [SA, CT, P, others => 0.0]);
                     Assert (Got.Kind = Ok and Ref.Kind = Ok, Func);
                     Assert
                       (abs (Got.Value - Ref.Value) <= 1.0E-4 * abs Ref.Value,
                        Func & " f32");
                  end;
               end loop;
            end loop;
         end loop;
      end loop;
   end Checks_And_Precision;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Replay_All (False);
      Replay_All (True);
      Replay_Extra (False);
      Replay_Extra (True);
      Identities;
      Checks_And_Precision;
   end Run_Test;
end Ct_Props_Tests;
