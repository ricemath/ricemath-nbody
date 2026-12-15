with Ada.Text_IO;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Stages;
with Ricemath_Nbody.Generic_Real.Leapfrog;

procedure Nbody_Example is
   package R is new Ricemath_Nbody.Generic_Real (Long_Float);
   package G is new R.Gravity;
   package S is new R.Stages;
   package L is new R.Leapfrog;
   Mu  : constant R.Real_Array := [1.0, 0.0];
   Pos : R.Vector_Array := [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
   Vel : R.Vector_Array := [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
   Acc : R.Vector_Array (0 .. 1);
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);
   use type Ricemath_Nbody.Status_Kind;
begin
   if G.Accelerations (Mu, Pos, 0.0, Acc).Kind /= Ricemath_Nbody.Ok then
      raise Program_Error;
   end if;
   S.Kick (Vel, Acc, 0.5);
   Ada.Text_IO.Put ("vx = ");
   Numbers.Put (Vel (1) (1), Fore => 1, Aft => 2, Exp => 0);
   Ada.Text_IO.New_Line;
   Ada.Text_IO.Put_Line
     ("energy: " & Ricemath_Nbody.Status_Kind'Image
        (G.Energy (Mu, Pos, Vel, 0.0).Kind));
   Ada.Text_IO.Put_Line
     ("step: " & Ricemath_Nbody.Status_Kind'Image
        (L.Leapfrog_Kdk (Mu, Pos, Vel, Acc, 0.0, 0.01, 1).Kind));
   Ada.Text_IO.Put_Line
     (Ricemath_Nbody.Text (G.Accelerations (Mu, Pos, -1.0, Acc).State));
end Nbody_Example;
