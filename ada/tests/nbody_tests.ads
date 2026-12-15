with AUnit;
with AUnit.Test_Cases;

package Nbody_Tests is

   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

   procedure Test_Document (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Kinds (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Instances (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Encounter (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Jacobi (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Gravity (T : in out AUnit.Test_Cases.Test_Case'Class);

   procedure Test_Stages_Vector (T : in out AUnit.Test_Cases.Test_Case'Class);

   overriding
   procedure Register_Tests (T : in out Test_Case);

   overriding
   function Name (T : Test_Case) return AUnit.Message_String;

end Nbody_Tests;
