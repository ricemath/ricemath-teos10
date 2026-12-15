with AUnit.Assertions;
with Fixture_Reader;
with Replay_Evals;
with Replay_Support;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Chemical;
with Ricemath_Teos10.Numerics.Density;

package body Gibbs_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;

   package E64 is new Replay_Evals (Long_Float);
   package E32 is new Replay_Evals (Float);

   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package G is new N.Gibbs;
   package C is new N.Chemical;
   package D is new N.Density;
   package N32 is new Ricemath_Teos10.Numerics (Float);
   package G32 is new N32.Gibbs;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given gibbs, chemical and density fixture rows, when replayed,"
           & " then every row passes in f64 and f32");
   end Name;

   function Func_Name (Index : Positive) return String
   is (case Index is
         when 1      => "gibbs",
         when 2      => "chem_potential_water_t",
         when 3      => "chem_potential_relative_t",
         when 4      => "dilution_coefficient_t",
         when 5      => "rho_t",
         when 6      => "specvol_t",
         when 7      => "alpha_wrt_t",
         when 8      => "beta_const_t",
         when 9      => "kappa_t",
         when 10     => "kappa_const_t",
         when others => "sound_speed_t");

   procedure Replay_All (Single : Boolean);
   procedure Replay_All (Single : Boolean) is
      Failures : Natural;
      Rows     : Natural;
      Report   : String (1 .. 2_000);
   begin
      for Index in 1 .. 11 loop
         declare
            Name : constant String := Func_Name (Index);
         begin
            Replay_Support.Replay
              (Func     => Name,
               Single   => Single,
               Eps      =>
                 (if Single
                  then Long_Float (Float'Epsilon)
                  else Long_Float'Epsilon),
               Eval     =>
                 (if Single then E32.Eval'Access else E64.Eval'Access),
               Failures => Failures,
               Rows     => Rows,
               Report   => Report);
            Assert (Rows > 0, Name & ": no rows");
            Assert
              (Failures = 0,
               Name & Failures'Image & " failed: " & Report (1 .. 600));
         end;
      end loop;
   end Replay_All;

   function Is_Invalid (R : N.Result; Name : String) return Boolean
   is (R.Kind = Invalid_Input and then R.Failure.Name = Name);

   procedure Check_Helpers;
   procedure Check_Helpers is
   begin
      Assert (G.Dpow (2.0, 3, 0) = 8.0, "dpow 3 0");
      Assert (G.Dpow (2.0, 3, 2) = 12.0, "dpow 3 2");
      Assert (G.Dpow (2.0, 1, 2) = 0.0, "dpow 1 2");
      Assert (G.Dbasis (1, 0.0, 0.0, 0) = 0.0, "dbasis 1");
      Assert (G.Dbasis (2, 4.0, 2.0, 2) = 0.0, "dbasis 2");
      Assert (G.Dbasis (3, 4.0, 2.0, 2) = 0.375, "dbasis 3");
      Assert (G.Dbasis (5, 4.0, 2.0, 1) = 20.0, "dbasis 5");
   end Check_Helpers;

   procedure Check_Orders_And_Errors;
   procedure Check_Orders_And_Errors is
      Nan : constant Long_Float := Fixture_Reader.To_Float ("nan");
      R   : N.Result;
   begin
      R := G.Gibbs (0, 0, 0, 0.0, 0.0, 0.0);
      Assert (R.Kind = Ok, "pure water ok");
      Assert (R.Value = 101.342_743_139_674, "pure water at 0");
      Assert
        (Is_Invalid (G.Gibbs (1, 1, 1, 35.0, 1.0, 1.0), "order"), "order 111");
      Assert
        (Is_Invalid (G.Gibbs (3, 0, 0, 35.0, 1.0, 1.0), "order"), "order 3");
      Assert
        (Is_Invalid (G.Gibbs (1, 0, 0, 0.0, 1.0, 1.0), "sa"),
         "sa zero with ns");
      Assert
        (Is_Invalid (G.Gibbs (0, 0, 0, -1.0, 1.0, 1.0), "sa"), "sa negative");
      Assert (Is_Invalid (G.Gibbs (0, 0, 0, 1.0, Nan, 1.0), "t"), "t nan");
      Assert
        (Is_Invalid (G.Gibbs (0, 0, 0, 1.0, 1.0, -1.0), "p"), "p negative");
      R := G.Gibbs (0, 2, 0, 35.0, 10.0, 1000.0);
      Assert (R.Kind = Ok and then R.Value < 0.0, "g_tt negative");
      Assert
        (R.Value = G.Gibbs_Unchecked (0, 2, 0, 35.0, 10.0, 1000.0),
         "checked equals unchecked");
   end Check_Orders_And_Errors;

   procedure Check_Chemical_Density;
   procedure Check_Chemical_Density is
      V  : constant N.Result := D.Specvol_T (35.0, 10.0, 1000.0);
      Rh : constant N.Result := D.Rho_T (35.0, 10.0, 1000.0);
      Gp : constant N.Result := G.Gibbs (0, 0, 1, 35.0, 10.0, 1000.0);
   begin
      Assert (V.Value = Gp.Value, "specvol is g_p");
      Assert (abs (Rh.Value * V.Value - 1.0) < 1.0E-15, "rho times v");
      Assert
        (Is_Invalid (C.Chem_Potential_Relative_T (0.0, 1.0, 1.0), "sa"),
         "relative needs sa");
      Assert
        (Is_Invalid (C.Dilution_Coefficient_T (0.0, 1.0, 1.0), "sa"),
         "dilution needs sa");
      Assert
        (C.Chem_Potential_Water_T (0.0, 1.0, 1.0).Kind = Ok, "water at sa 0");
      Assert
        (Is_Invalid (D.Beta_Const_T (0.0, 1.0, 1.0), "sa"), "beta needs sa");
      Assert (Is_Invalid (D.Rho_T (-1.0, 1.0, 1.0), "sa"), "rho sa");
      Assert (Is_Invalid (D.Sound_Speed_T (1.0, 1.0, -1.0), "p"), "sound p");
   end Check_Chemical_Density;

   procedure Check_F32;
   procedure Check_F32 is
      A : constant N32.Result := G32.Gibbs (0, 0, 1, 35.0, 10.0, 1000.0);
      B : constant N.Result := G.Gibbs (0, 0, 1, 35.0, 10.0, 1000.0);
   begin
      Assert
        (abs (Long_Float (A.Value) - B.Value) <= 1.0E-6 * B.Value,
         "f32 near f64");
   end Check_F32;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Check_Helpers;
      Check_Orders_And_Errors;
      Check_Chemical_Density;
      Check_F32;
      Replay_All (Single => False);
      Replay_All (Single => True);
   end Run_Test;
end Gibbs_Tests;
