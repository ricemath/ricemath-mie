with AUnit.Test_Suites;
package Efficiency_Tests with SPARK_Mode => Off is
   --  SPARK is off: the tests use files and floating-point arithmetic.
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite);
end Efficiency_Tests;
