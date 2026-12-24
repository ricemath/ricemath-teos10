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
   end Run_Test;
end Stability_Tests;
