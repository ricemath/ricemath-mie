with AUnit.Test_Suites;

package Fixture_Tests
  with SPARK_Mode => Off
is
   --  SPARK is off: the tests use files and floating-point values.
   procedure Add_Tests (Suite : AUnit.Test_Suites.Access_Test_Suite);
end Fixture_Tests;
