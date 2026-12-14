with AUnit.Test_Fixtures;
package Ricemath_Mie_Tests is
   type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
   procedure Test_Version (T : in out Fixture);
   procedure Test_Errors (T : in out Fixture);
   procedure Test_Batch (T : in out Fixture);
   procedure Test_Float (T : in out Fixture);
   procedure Test_Long (T : in out Fixture);
end Ricemath_Mie_Tests;
