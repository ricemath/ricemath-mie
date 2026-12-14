with AUnit.Reporter.Text;
with AUnit.Run;
with Ricemath_Mie_Suite;
with GNAT.OS_Lib;

procedure Run_Tests is
   function Runner is new
     AUnit.Run.Test_Runner_With_Status (Ricemath_Mie_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : constant AUnit.Status := Runner (Reporter);
   use type AUnit.Status;
begin
   if Status /= AUnit.Success then
      GNAT.OS_Lib.OS_Exit (1);
   end if;
end Run_Tests;
