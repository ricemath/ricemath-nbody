with Nbody_Tests;

package body Nbody_Suite is

   --  AUnit owns the test case after Add_Test; it is never freed here.
   type Case_Access is access Nbody_Tests.Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        AUnit.Test_Suites.New_Suite;
      Cases  : constant Case_Access := new Nbody_Tests.Test_Case;
   begin
      Result.Add_Test (Cases);
      return Result;
   end Suite;

end Nbody_Suite;
