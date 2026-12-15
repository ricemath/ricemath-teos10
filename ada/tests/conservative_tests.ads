with AUnit;
with AUnit.Simple_Test_Cases;

package Conservative_Tests
  with SPARK_Mode => Off
is
   --  AUnit uses tagged dispatch and test exceptions.
   type Test is new AUnit.Simple_Test_Cases.Test_Case with null record;
   type Test_Access is access all Test;
   overriding
   function Name (T : Test) return AUnit.Message_String;
   overriding
   procedure Run_Test (T : in out Test);
end Conservative_Tests;
