with AUnit.Test_Suites;
package Series_Tests with SPARK_Mode => Off is
   --  SPARK is off: tests use files and floating-point arithmetic.
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite);
end Series_Tests;
