with AUnit.Test_Caller;
with Ricemath_Mie_Tests;
package body Ricemath_Mie_Suite is
   package Caller is new AUnit.Test_Caller (Ricemath_Mie_Tests.Fixture);

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (Caller.Create ("Version equals Cargo.toml",
                  Ricemath_Mie_Tests.Test_Version'Access));
      S.Add_Test (Caller.Create ("Error texts equal the Rust text",
                  Ricemath_Mie_Tests.Test_Errors'Access));
      S.Add_Test (Caller.Create ("Batch error text",
                  Ricemath_Mie_Tests.Test_Batch'Access));
      S.Add_Test (Caller.Create ("Constants for Float",
                  Ricemath_Mie_Tests.Test_Float'Access));
      S.Add_Test (Caller.Create ("Constants for Long_Float",
                  Ricemath_Mie_Tests.Test_Long'Access));
      return S;
   end Suite;
end Ricemath_Mie_Suite;
