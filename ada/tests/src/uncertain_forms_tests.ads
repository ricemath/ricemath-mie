with AUnit.Test_Suites;
package Uncertain_Forms_Tests with SPARK_Mode => Off is
   --  SPARK is off: the tests use files and floating-point arithmetic.
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite);
end Uncertain_Forms_Tests;
