with Nbody_Tests;

package body Nbody_Suite is

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Nbody_Tests.Test_Case);
      return Result;
   end Suite;

end Nbody_Suite;
