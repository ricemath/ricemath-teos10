with AUnit.Assertions;
with Fixture_Reader;
with Replay_Evals;
with Replay_Support;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Conservative;
with Ricemath_Teos10.Numerics.Freezing;

package body Freezing_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;
   package E64 is new Replay_Evals (Long_Float);
   package E32 is new Replay_Evals (Float);
   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package F is new N.Freezing;
   package C is new N.Conservative;
   package N32 is new Ricemath_Teos10.Numerics (Float);
   package F32 is new N32.Freezing;

   type Grid is array (Positive range <>) of Long_Float;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given freezing functions, when replayed, then rows pass");
   end Name;

   procedure Replay_One (Name : String; Single : Boolean);
   procedure Replay_One (Name : String; Single : Boolean) is
      Failures : Natural;
      Rows     : Natural;
      Report   : String (1 .. 2_000);
   begin
      Replay_Support.Replay
        (Name,
         Single,
         (if Single
          then Long_Float (Float'Model_Epsilon)
          else Long_Float'Model_Epsilon),
         (if Single then E32.Eval'Access else E64.Eval'Access),
         Failures,
         Rows,
         Report);
      Assert (Rows = 20 and Failures = 0, Name & Report (1 .. 600));
   end Replay_One;

   function Is_Invalid (R : N.Result; Name : String) return Boolean
   is (R.Kind = Invalid_Input and then R.Failure.Name = Name);

   function Same_Ct (SA, P, T : Long_Float) return Boolean
   is (F.Ct_Freezing (SA, P).Value = C.Ct_From_T (SA, T, P).Value);

   function Near_F32 (SA, P, T : Long_Float) return Boolean;
   function Near_F32 (SA, P, T : Long_Float) return Boolean is
      R : constant Float := F32.T_Freezing (Float (SA), Float (P)).Value;
   begin
      return abs (Long_Float (R) - T) <= 1.0E-4;
   end Near_F32;

   --  Rows of tests/data/<Source> for Func at the fixture tolerance.
   procedure Replay_Data
     (Func : String; Source : String; Single : Boolean; Least : Natural);
   procedure Replay_Data
     (Func : String; Source : String; Single : Boolean; Least : Natural)
   is
      Failures : Natural;
      Rows     : Natural;
      Report   : String (1 .. 2_000);
   begin
      Replay_Support.Replay
        (Func,
         Single,
         (if Single
          then Long_Float (Float'Model_Epsilon)
          else Long_Float'Model_Epsilon),
         (if Single then E32.Eval'Access else E64.Eval'Access),
         Failures,
         Rows,
         Report,
         Source);
      Assert
        (Rows >= Least and Failures = 0,
         Func & Rows'Image & Report (1 .. 600));
   end Replay_Data;

   procedure Properties;
   procedure Properties is
      Last : Long_Float := F.T_Freezing (0.0, 0.0).Value;
      T    : Long_Float;
   begin
      Assert (Last > 0.002 and Last < 0.003, "pure water");
      for SA of Grid'[10.0, 20.0, 35.0, 42.0] loop
         T := F.T_Freezing (SA, 0.0).Value;
         Assert (T < Last, "falls with salinity");
         Last := T;
      end loop;
      Last := F.T_Freezing (35.0, 0.0).Value;
      for P of Grid'[2_000.0, 6_000.0, 10_000.0] loop
         T := F.T_Freezing (35.0, P).Value;
         Assert (T < Last, "falls with pressure");
         Last := T;
      end loop;
      for SA of Grid'[0.0, 10.0, 35.0, 42.0] loop
         for P of Grid'[0.0, 2_000.0, 6_000.0, 10_000.0] loop
            T := F.T_Freezing (SA, P).Value;
            Assert (Same_Ct (SA, P, T), "Ct is the composition");
            Assert (Near_F32 (SA, P, T), "f32 agrees with f64");
         end loop;
      end loop;
   end Properties;

   procedure Checks_Come_First;
   procedure Checks_Come_First is
      Nan : constant Long_Float := Fixture_Reader.To_Float ("nan");
      Inf : constant Long_Float := Fixture_Reader.To_Float ("inf");
   begin
      for Bad of Grid'[-1.0, Nan, Inf] loop
         Assert (Is_Invalid (F.T_Freezing (Bad, Nan), "sa"), "t sa");
         Assert (Is_Invalid (F.Ct_Freezing (Bad, Nan), "sa"), "ct sa");
         Assert (Is_Invalid (F.T_Freezing (35.0, Bad), "p"), "t p");
         Assert (Is_Invalid (F.Ct_Freezing (35.0, Bad), "p"), "ct p");
      end loop;
   end Checks_Come_First;

   procedure Replay_Air (Single : Boolean);
   procedure Replay_Air (Single : Boolean) is
      Item : constant Fixture_Reader.Table :=
        Fixture_Reader.Read
          (if Single
           then "tests/data/freezing_air_f32.tsv"
           else "tests/data/freezing_air.tsv");
      function Col (Name : String) return Natural
      is (Fixture_Reader.Column (Item, Name));
      function Cell (Row : Positive; Name : String) return String
      is (Fixture_Reader.Field (Item, Row, Col (Name)));
      Rows : Natural := 0;
   begin
      for Row in 1 .. Fixture_Reader.Row_Count (Item) loop
         declare
            Func  : constant String := Cell (Row, "function");
            Error : constant String := Cell (Row, "error");
            SA    : constant Long_Float :=
              Fixture_Reader.To_Float (Cell (Row, "sa"));
            P     : constant Long_Float :=
              Fixture_Reader.To_Float (Cell (Row, "p"));
            Fr    : constant Long_Float :=
              Fixture_Reader.To_Float (Cell (Row, "saturation_fraction"));
            R64   : constant N.Result :=
              (if Func = "t_freezing_air"
               then F.T_Freezing_Air (SA, P, Fr)
               else F.Ct_Freezing_Air (SA, P, Fr));
            R32   : constant N32.Result :=
              (if Func = "t_freezing_air"
               then F32.T_Freezing_Air (Float (SA), Float (P), Float (Fr))
               else F32.Ct_Freezing_Air (Float (SA), Float (P), Float (Fr)));
         begin
            Rows := Rows + 1;
            if Error /= "-" then
               Assert
                 (Error'Length > 13
                  and then Error (Error'First .. Error'First + 12)
                           = "InvalidInput:",
                  "fixture error form");
               if Single then
                  Assert
                    (R32.Kind = Invalid_Input
                     and then R32.Failure.Name
                              = Error (Error'First + 13 .. Error'Last),
                     "f32 error " & Func);
               else
                  Assert
                    (Is_Invalid (R64, Error (Error'First + 13 .. Error'Last)),
                     "f64 error " & Func);
               end if;
            else
               declare
                  O     : constant Long_Float :=
                    Fixture_Reader.To_Float (Cell (Row, "o"));
                  Bound : constant Long_Float :=
                    Fixture_Reader.To_Float (Cell (Row, "k"))
                    * (if Single
                       then Long_Float (Float'Model_Epsilon)
                       else Long_Float'Model_Epsilon)
                    * Fixture_Reader.To_Float (Cell (Row, "scale"));
                  Got   : constant Long_Float :=
                    (if Single then Long_Float (R32.Value) else R64.Value);
               begin
                  Assert
                    ((if Single then R32.Kind else R64.Kind) = Ok
                     and then abs (Got - O) <= Bound,
                     "air value " & Func & Row'Image);
               end;
            end if;
         end;
      end loop;
      Assert (Rows >= 20, "air rows");
   end Replay_Air;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      for Single in Boolean loop
         Replay_One ("t_freezing", Single);
         Replay_One ("ct_freezing", Single);
      end loop;
      for Single in Boolean loop
         Replay_Data ("t_freezing_dsa", "freezing2", Single, 21);
         Replay_Data ("t_freezing_dp", "freezing2", Single, 19);
         Replay_Data ("latentheat_melting", "freezing2", Single, 18);
         Replay_Data ("sa_freezing_from_t", "freezing2", Single, 21);
         Replay_Data
           ("ct_freezing_first_derivatives", "freezing3", Single, 52);
         Replay_Data ("pot_enthalpy_ice_freezing", "freezing3", Single, 26);
         Replay_Data ("pressure_freezing_ct", "freezing3", Single, 26);
         Replay_Data ("sa_freezing_from_ct", "freezing3", Single, 26);
         Replay_Data ("melting_ice_sa_ct_ratio", "melting", Single, 26);
         Replay_Data
           ("melting_ice_equilibrium_sa_ct_ratio", "melting", Single, 20);
         Replay_Data ("melting_ice_into_seawater", "melting", Single, 48);
      end loop;
      Replay_Air (False);
      Replay_Air (True);
      Properties;
      Checks_Come_First;
   end Run_Test;
end Freezing_Tests;
