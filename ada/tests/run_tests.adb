with AUnit.Reporter.Text;
with AUnit.Run;
with Ada.Command_Line;
with Nbody_Suite;

procedure Run_Tests is
   function Runner is new
     AUnit.Run.Test_Runner_With_Status (Nbody_Suite.Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Runner (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
