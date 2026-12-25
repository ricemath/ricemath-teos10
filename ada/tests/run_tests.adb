with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Suites;
with Fixture_Tests;
with Gibbs_Tests;
with Foundation_Tests;
with Libm_Tests;
with Conservative_Tests;
with Freezing_Tests;
with Stability_Tests;
with Geostrophy_Tests;
with Frazil_Tests;
with Docs_Tests;
with Uncertain_Tests;

procedure Run_Tests with SPARK_Mode => Off is
   use type AUnit.Status;
   --  AUnit reports test failures through exceptions and process status.
   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Tests  : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item   : constant Foundation_Tests.Test_Access :=
        new Foundation_Tests.Test;
      Reader : constant Fixture_Tests.Test_Access := new Fixture_Tests.Test;
      Libm   : constant Libm_Tests.Test_Access := new Libm_Tests.Test;
      Gibbs  : constant Gibbs_Tests.Test_Access := new Gibbs_Tests.Test;
      Cons   : constant Conservative_Tests.Test_Access :=
        new Conservative_Tests.Test;
      Frz    : constant Freezing_Tests.Test_Access := new Freezing_Tests.Test;
      Stab   : constant Stability_Tests.Test_Access :=
        new Stability_Tests.Test;
      Geo    : constant Geostrophy_Tests.Test_Access :=
        new Geostrophy_Tests.Test;
      Fraz   : constant Frazil_Tests.Test_Access := new Frazil_Tests.Test;
      Docs   : constant Docs_Tests.Test_Access := new Docs_Tests.Test;
      Unc    : constant Uncertain_Tests.Test_Access :=
        new Uncertain_Tests.Test;
   begin
      Tests.Add_Test (Item);
      Tests.Add_Test (Reader);
      Tests.Add_Test (Libm);
      Tests.Add_Test (Gibbs);
      Tests.Add_Test (Cons);
      Tests.Add_Test (Frz);
      Tests.Add_Test (Stab);
      Tests.Add_Test (Geo);
      Tests.Add_Test (Fraz);
      Tests.Add_Test (Docs);
      Tests.Add_Test (Unc);
      return Tests;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
