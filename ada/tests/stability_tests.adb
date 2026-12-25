with AUnit.Assertions;
with Fixture_Reader;
with Replay_Evals;
with Replay_Support;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Stability;

package body Stability_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;
   package E64 is new Replay_Evals (Long_Float);
   package E32 is new Replay_Evals (Float);
   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package S is new N.Stability;
   package N32 is new Ricemath_Teos10.Numerics (Float);
   package S32 is new N32.Stability;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given stability functions, when replayed, then rows pass");
   end Name;

   procedure Replay_One (Single : Boolean);
   procedure Replay_One (Single : Boolean) is
      Failures : Natural;
      Rows     : Natural;
      Report   : String (1 .. 2_000);
   begin
      Replay_Support.Replay
        ("n_squared",
         Single,
         (if Single
          then Long_Float (Float'Model_Epsilon)
          else Long_Float'Model_Epsilon),
         (if Single then E32.Eval'Access else E64.Eval'Access),
         Failures,
         Rows,
         Report);
      Assert (Rows = 32 and Failures = 0, "n_squared" & Report (1 .. 600));
   end Replay_One;

   function Is_Invalid (R : N.Result; Name : String) return Boolean
   is (R.Kind = Invalid_Input and then R.Failure.Name = Name);

   procedure Bottles;
   procedure Bottles is
      Nan : constant Long_Float := Fixture_Reader.To_Float ("nan");
   begin
      for Ct2 in 1 .. 3 loop
         Assert
           (S.N_Squared
              (35.0,
               15.0 - 5.0 * Long_Float (Ct2 - 1),
               0.0,
               35.0,
               10.0 - 4.0 * Long_Float (Ct2 - 1),
               1000.0,
               9.81)
              .Value
            > 0.0,
            "colder below is stable");
      end loop;
      Assert
        (Is_Invalid
           (S.N_Squared (35.0, 10.0, 100.0, 35.0, 9.0, 100.0, 9.81), "p2"),
         "p2 equal");
      Assert
        (Is_Invalid (S.N_Squared (0.0, Nan, -1.0, 0.0, Nan, -1.0, 0.0), "sa1"),
         "sa1 first");
      Assert
        (Is_Invalid
           (S.N_Squared (35.0, 10.0, 100.0, 35.0, 9.0, 50.0, 0.0), "p2"),
         "p2 before grav");
      Assert
        (Is_Invalid
           (S.N_Squared (35.0, 10.0, 0.0, 35.0, 9.0, 50.0, 0.0), "grav"),
         "grav last");
      declare
         G32  : constant Float := 9.81;
         Got  : constant Float :=
           S32.N_Squared (35.0, 10.0, 100.0, 35.5, 15.0, 1100.0, G32).Value;
         Want : constant Long_Float :=
           S.N_Squared
             (35.0,
              10.0,
              100.0,
              Long_Float (Float (35.5)),
              15.0,
              1100.0,
              Long_Float (G32))
             .Value;
      begin
         Assert (abs (Long_Float (Got) - Want) <= 1.0E-3 * abs Want, "f32");
      end;
   end Bottles;

   procedure Profiles;
   procedure Profiles is
      SA : constant S.Vector := [34.5, 34.6, 34.7, 34.8, 34.9, 35.0];
      CT : constant S.Vector := [15.0, 12.0, 9.0, 6.0, 4.0, 2.0];
      P  : constant S.Vector := [0.0, 1000.0, 2000.0, 3000.0, 4000.0, 5000.0];
      N2 : S.Vector (1 .. 5) := [others => 0.0];
      PM : S.Vector (1 .. 5) := [others => 0.0];
      R  : N.Result := S.N_Squared_Profile (SA, CT, P, 9.81, N2, PM);
      X  : S.Vector (1 .. 2) := [others => -1.0];
      Y  : S.Vector (1 .. 2) := [others => -1.0];
   begin
      Assert (R.Kind = Ok, "profile ok");
      for I in 1 .. 5 loop
         Assert
           (N2 (I)
            = S.N_Squared
                (SA (I),
                 CT (I),
                 P (I),
                 SA (I + 1),
                 CT (I + 1),
                 P (I + 1),
                 9.81)
                .Value
            and then PM (I) = (P (I) + P (I + 1)) / 2.0,
            "pair equal");
      end loop;
      R :=
        S.N_Squared_Profile
          ([35.0], [35.0], [35.0], 9.81, X (1 .. 0), Y (1 .. 0));
      Assert (Is_Invalid (R, "sa"), "short");
      R :=
        S.N_Squared_Profile
          ([35.0, 35.0], [10.0], [0.0, 1.0], 9.81, X (1 .. 1), Y (1 .. 1));
      Assert (Is_Invalid (R, "ct"), "ct length");
      R :=
        S.N_Squared_Profile
          ([35.0, 35.0], [10.0, 9.0], [0.0], 9.81, X (1 .. 1), Y (1 .. 1));
      Assert (Is_Invalid (R, "p"), "p length");
      R :=
        S.N_Squared_Profile
          ([35.0, 35.0],
           [10.0, 9.0],
           [0.0, 1.0],
           9.81,
           X (1 .. 0),
           Y (1 .. 1));
      Assert (Is_Invalid (R, "n2"), "n2 length");
      R :=
        S.N_Squared_Profile
          ([35.0, 35.0],
           [10.0, 9.0],
           [0.0, 1.0],
           9.81,
           X (1 .. 1),
           Y (1 .. 0));
      Assert (Is_Invalid (R, "p_mid"), "p_mid length");
      R :=
        S.N_Squared_Profile
          ([35.0, 35.0, 35.0],
           [10.0, 9.0, 8.0],
           [0.0, 100.0, 100.0],
           9.81,
           X,
           Y);
      Assert (Is_Invalid (R, "p2"), "stops at pair two");
      Assert (X (1) > 0.0 and then Y (1) = 50.0, "first pair kept");
      Assert (X (2) = -1.0 and then Y (2) = -1.0, "second untouched");
   end Profiles;

   procedure Turner;
   procedure Turner is
      Tu : constant N.Result :=
        S.Turner_Angle (35.0, 15.0, 0.0, 34.97, 14.8, 10.0);
      Rr : constant N.Result :=
        S.Stability_Ratio (35.0, 15.0, 0.0, 34.97, 14.8, 10.0);
      A  : S.Vector (1 .. 1) := [0.0];
      B  : S.Vector (1 .. 1) := [0.0];
      M  : S.Vector (1 .. 1) := [0.0];
      R  : constant N.Result :=
        S.Turner_Profile ([35.0, 34.97], [15.0, 14.8], [0.0, 10.0], A, B, M);
   begin
      Assert (Tu.Kind = Ok and then Tu.Value > 45.0, "salt fingering angle");
      Assert (Rr.Kind = Ok and then Rr.Value > 1.0, "ratio above one");
      Assert (R.Kind = Ok and then A (1) = Tu.Value, "profile angle");
      Assert (B (1) = Rr.Value and then M (1) = 5.0, "profile ratio, mid");
      Assert
        (S.Stability_Ratio (35.0, 15.0, 0.0, 35.0, 14.8, 10.0).Kind = No_Value,
         "zero dSA");
      Assert
        (Is_Invalid (S.Turner_Angle (35.0, 15.0, 5.0, 35.0, 1.0, 5.0), "p2"),
         "turner p2");
      Assert
        (Is_Invalid
           (S.Turner_Profile
              ([35.0], [35.0], [0.0], A (1 .. 0), B (1 .. 0), M (1 .. 0)),
            "sa"),
         "turner short");
   end Turner;

   procedure Gravity;
   procedure Gravity is
      Nan : constant Long_Float := Fixture_Reader.To_Float ("nan");
   begin
      Assert (S.Grav (0.0, 0.0).Value = 9.780_327, "equator");
      Assert (S.Grav (90.0, 0.0).Value > 9.83, "pole");
      Assert (Is_Invalid (S.Grav (91.0, 0.0), "lat"), "lat range");
      Assert (Is_Invalid (S.Grav (Nan, Nan), "lat"), "lat first");
      Assert (Is_Invalid (S.Grav (45.0, 1.0), "z"), "z above surface");
   end Gravity;

   type Six is array (1 .. 6) of Long_Float;
   type Kind_Of is (Angle, Ratio);

   function Plain_Six (K : Kind_Of; V : Six) return N.Result;
   function Plain_Six (K : Kind_Of; V : Six) return N.Result
   is (if K = Angle
       then S.Turner_Angle (V (1), V (2), V (3), V (4), V (5), V (6))
       else S.Stability_Ratio (V (1), V (2), V (3), V (4), V (5), V (6)));

   function Meas_Six
     (K : Kind_Of; V, U : Six; R : S.Correlation_6) return N.Measured_Result;
   function Meas_Six
     (K : Kind_Of; V, U : Six; R : S.Correlation_6) return N.Measured_Result
   is
      function M (I : Positive) return N.Measured
      is ((V (I), U (I)));
   begin
      if K = Angle then
         return S.Turner_Angle (M (1), M (2), M (3), M (4), M (5), M (6), R);
      end if;
      return S.Stability_Ratio (M (1), M (2), M (3), M (4), M (5), M (6), R);
   end Meas_Six;

   procedure Six_Case (K : Kind_Of);
   procedure Six_Case (K : Kind_Of) is
      V     : constant Six := [35.0, 15.0, 10.0, 34.97, 14.8, 1000.0];
      U     : constant Six := [0.01, 0.02, 0.5, 0.01, 0.02, 5.0];
      Plain : constant N.Result := Plain_Six (K, V);
      Got   : constant N.Measured_Result :=
        Meas_Six (K, V, U, S.Independent_6);
      Var   : Long_Float := 0.0;
   begin
      Assert (Got.Kind = Ok and then Got.Count = 6, "six gradients");
      Assert (Got.Number = Plain.Value, "same value bits");
      for I in 1 .. 6 loop
         declare
            H  : constant Long_Float :=
              1.0E-7 * Long_Float'Max (1.0, abs V (I));
            Hi : Six := V;
            Lo : Six := V;
            D  : Long_Float;
         begin
            Hi (I) := V (I) + H;
            Lo (I) := V (I) - H;
            D :=
              (Plain_Six (K, Hi).Value - Plain_Six (K, Lo).Value) / (2.0 * H);
            Assert
              (abs (D - Got.Grad (I)) <= 1.0E-5 * abs D + 1.0E-9,
               "gradient agrees with the difference quotient");
            Var := Var + (Got.Grad (I) * U (I))**2;
         end;
      end loop;
      Assert
        (abs (Got.Std_Dev**2 - Var) <= 1.0E-12 * Var, "independent variance");
      --  Correlated case: ct1 and ct2 fully correlated.
      declare
         Rc : S.Correlation_6 := S.Independent_6;
         Gc : N.Measured_Result;
         X  : constant Long_Float :=
           (Got.Grad (2) * U (2))
           **2
           + (Got.Grad (5) * U (5))**2
           + 2.0 * Got.Grad (2) * U (2) * Got.Grad (5) * U (5) * 0.5;
         Y  : constant Long_Float :=
           Var - (Got.Grad (2) * U (2))**2 - (Got.Grad (5) * U (5))**2;
      begin
         Rc (2, 5) := 0.5;
         Rc (5, 2) := 0.5;
         Gc := Meas_Six (K, V, U, Rc);
         Assert
           (abs (Gc.Std_Dev**2 - (X + Y)) <= 1.0E-10 * (X + Y),
            "correlated variance");
         Rc (2, 5) := 2.0;
         Assert
           (Meas_Six (K, V, U, Rc).Kind = Invalid_Input, "bad correlation");
      end;
   end Six_Case;

   procedure Uncertain;
   procedure Uncertain is
      function M (V, U : Long_Float) return N.Measured
      is ((V, U));
      Nsq  : constant N.Result :=
        S.N_Squared (35.0, 15.0, 0.0, 34.97, 14.8, 1000.0, 9.81);
      Got  : constant N.Measured_Result :=
        S.N_Squared
          (M (35.0, 0.01),
           M (15.0, 0.02),
           M (0.0, 0.0),
           M (34.97, 0.01),
           M (14.8, 0.02),
           M (1000.0, 5.0),
           M (9.81, 0.0));
      Base : constant Long_Float := 1.0E-6;
      Gv   : N.Measured_Result;
      Lat  : constant N.Result := S.Grav (45.0, -100.0);
   begin
      Assert (Got.Kind = Ok and then Got.Count = 7, "n2 seven gradients");
      Assert (Got.Number = Nsq.Value, "n2 same value bits");
      for I in 1 .. 7 loop
         declare
            V  : constant N.Gradient (1 .. 7) :=
              [35.0, 15.0, 0.0, 34.97, 14.8, 1000.0, 9.81];
            H  : constant Long_Float := Base * Long_Float'Max (1.0, abs V (I));
            Hi : N.Gradient (1 .. 7) := V;
            Lo : N.Gradient (1 .. 7) := V;
            Fh : N.Result;
            Fl : N.Result;
         begin
            Hi (I) := V (I) + H;
            Lo (I) := V (I) - H;
            if I /= 3 then
               Fh :=
                 S.N_Squared
                   (Hi (1), Hi (2), Hi (3), Hi (4), Hi (5), Hi (6), Hi (7));
               Fl :=
                 S.N_Squared
                   (Lo (1), Lo (2), Lo (3), Lo (4), Lo (5), Lo (6), Lo (7));
               Assert
                 (abs ((Fh.Value - Fl.Value) / (2.0 * H) - Got.Grad (I))
                  <= 1.0E-4 * abs Got.Grad (I) + 1.0E-14,
                  "n2 gradient agrees with the difference quotient");
            end if;
         end;
      end loop;
      Assert (Got.Std_Dev > 0.0, "n2 std_dev");
      Assert
        (S.N_Squared
           (M (35.0, 0.0),
            M (15.0, 0.0),
            M (0.0, 0.0),
            M (35.0, 0.0),
            M (14.0, 0.0),
            M (0.0, 0.0),
            M (9.81, 0.0))
           .Kind
         = Invalid_Input,
         "n2 plain error passes through");
      Assert
        (S.N_Squared
           (M (35.0, -1.0),
            M (15.0, 0.0),
            M (0.0, 0.0),
            M (34.9, 0.0),
            M (14.0, 0.0),
            M (10.0, 0.0),
            M (9.81, 0.0))
           .Kind
         = Invalid_Input,
         "n2 bad std_dev");
      Six_Case (Angle);
      Six_Case (Ratio);
      Assert
        (S.Turner_Angle
           (M (35.0, 0.0),
            M (15.0, 0.0),
            M (0.0, 0.0),
            M (35.0, 0.0),
            M (15.0, 0.0),
            M (10.0, 0.0))
           .Kind
         = No_Value,
         "turner has no slope where both terms are zero");
      --  Grav: value bits, gradient, correlation, near limit.
      Gv := S.Grav (M (45.0, 0.5), M (-100.0, 10.0));
      Assert (Gv.Number = Lat.Value, "grav same value bits");
      Assert (Gv.Count = 2 and then Gv.Note = "", "grav outputs");
      declare
         H  : constant Long_Float := 1.0E-3;
         Hz : constant Long_Float := 1.0;
         Dl : constant Long_Float :=
           (S.Grav (45.0 + H, -100.0).Value - S.Grav (45.0 - H, -100.0).Value)
           / (2.0 * H);
         Dz : constant Long_Float :=
           (S.Grav (45.0, -100.0 + Hz).Value
            - S.Grav (45.0, -100.0 - Hz).Value)
           / (2.0 * Hz);
         Rc : S.Correlation_2 := S.Independent_2;
      begin
         Assert (abs (Gv.Grad (1) - Dl) <= 1.0E-5 * abs Dl, "grav d lat");
         Assert (abs (Gv.Grad (2) - Dz) <= 1.0E-6 * abs Dz, "grav d z");
         Rc (1, 2) := 1.0;
         Rc (2, 1) := 1.0;
         Assert
           (abs (S.Grav (M (45.0, 0.5), M (-100.0, 10.0), Rc).Std_Dev
                 - abs (Gv.Grad (1) * 0.5 + Gv.Grad (2) * 10.0))
            <= 1.0E-12,
            "grav fully correlated");
      end;
      Assert
        (S.Grav (M (89.9, 0.1), M (-100.0, 0.0)).Note = "near_limit: lat",
         "grav near the pole");
      Assert
        (S.Grav (M (45.0, 0.1), M (-5.0, 10.0)).Note = "near_limit: z",
         "grav near the surface");
      Gv := S.Grav (M (91.0, 0.0), M (0.0, 0.0));
      Assert
        (Gv.Kind = Invalid_Input and then Gv.Name = "lat", "grav plain error");
   end Uncertain;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      for Single in Boolean loop
         Replay_One (Single);
      end loop;
      Bottles;
      Profiles;
      Turner;
      Gravity;
      Uncertain;
   end Run_Test;
end Stability_Tests;
