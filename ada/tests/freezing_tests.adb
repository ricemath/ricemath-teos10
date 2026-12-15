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
          then Long_Float (Float'Epsilon)
          else Long_Float'Epsilon),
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

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      for Single in Boolean loop
         Replay_One ("t_freezing", Single);
         Replay_One ("ct_freezing", Single);
      end loop;
      Properties;
      Checks_Come_First;
   end Run_Test;
end Freezing_Tests;
