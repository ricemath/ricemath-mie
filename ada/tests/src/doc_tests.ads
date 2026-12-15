with AUnit.Test_Suites;
package Doc_Tests with SPARK_Mode => Off is
   --  SPARK is off: the tests read files.
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite);
end Doc_Tests;
