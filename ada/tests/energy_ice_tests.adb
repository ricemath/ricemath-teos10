with AUnit.Assertions;
with Fixture_Reader;
with Replay_Evals;
with Replay_Support;
with Ricemath_Teos10.Numerics;
with Ricemath_Teos10.Numerics.Gibbs;
with Ricemath_Teos10.Numerics.Energy;
with Ricemath_Teos10.Numerics.Ice;

package body Energy_Ice_Tests is
   use AUnit.Assertions;
   use Ricemath_Teos10;

   package E64 is new Replay_Evals (Long_Float);
   package E32 is new Replay_Evals (Float);

   package N is new Ricemath_Teos10.Numerics (Long_Float);
   package G is new N.Gibbs;
   package E is new N.Energy;
   package I is new N.Ice;
   package N32 is new Ricemath_Teos10.Numerics (Float);
   package E32_N is new N32.Energy;
   package I32 is new N32.Ice;

   overriding
   function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return
        AUnit.Format
          ("Given energy and ice fixture rows, when replayed,"
           & " then every row passes in f64 and f32");
   end Name;

   function Func_Name (Index : Positive) return String
   is (case Index is
         when 1 => "entropy_t",
         when 2 => "enthalpy_t",
         when 3 => "internal_energy_t",
         when 4 => "cp_t",
         when 5 => "gibbs_ice",
         when 6 => "rho_ice",
         when 7 => "entropy_ice",
         when 8 => "enthalpy_ice",
         when 9 => "internal_energy_ice",
         when 10 => "cp_ice",
         when 11 => "specvol_ice",
         when 12 => "alpha_wrt_t_ice",
         when 13 => "kappa_t_ice",
         when 14 => "pt0_from_t_ice",
         when 15 => "kappa_ice",
         when 16 => "sound_speed_ice",
         when 17 => "adiabatic_lapse_rate_ice",
         when 18 => "pressure_coefficient_ice",
         when 19 => "helmholtz_energy_ice",
         when 20 => "chem_potential_water_ice",
         when 21 => "pt_from_t_ice",
         when others => "t_from_pt0_ice");

   procedure Replay_All (Single : Boolean);
   procedure Replay_All (Single : Boolean) is
      Failures : Natural;
      Rows     : Natural;
      Report   : String (1 .. 2_000);
   begin
      for Index in 1 .. 22 loop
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
               Report   => Report,
               Source => (if Index <= 6 then "values"
                          elsif Index <= 14 then "ice_props"
                          else "ice_props2"));
            Assert (Rows > 0, Name & ": no rows");
            Assert
              (Failures = 0,
               Name & Failures'Image & " failed: " & Report (1 .. 600));
         end;
      end loop;
   end Replay_All;

   overriding
   procedure Run_Test (T : in out Test) is
      pragma Unreferenced (T);
   begin
      Replay_All (Single => False);
      Replay_All (Single => True);
   end Run_Test;
end Energy_Ice_Tests;
