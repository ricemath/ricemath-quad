with AUnit.Test_Fixtures;

package API_Tests
  with SPARK_Mode => Off
is
   --  AUnit owns the test fixture and uses dynamic dispatch.
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Check_API (Test : in out Fixture);
end API_Tests;
