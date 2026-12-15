with AUnit.Test_Suites;
package Angular_Tests with SPARK_Mode => Off is
   --  SPARK is off: these tests use floating-point arithmetic.
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite);
end Angular_Tests;
