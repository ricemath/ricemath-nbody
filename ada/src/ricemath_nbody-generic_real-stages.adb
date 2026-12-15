package body Ricemath_Nbody.Generic_Real.Stages
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   procedure Kick (Vel : in out Vector_Array; Acc : Vector_Array; H : Real) is
      Count : constant Natural := Natural'Min (Vel'Length, Acc'Length);
   begin
      for I in 1 .. Count loop
         for J in 1 .. 3 loop
            Vel (Vel'First + (I - 1)) (J) :=
              Vel (Vel'First + (I - 1)) (J)
              + H * Acc (Acc'First + (I - 1)) (J);
         end loop;
      end loop;
   end Kick;

   procedure Drift (Pos : in out Vector_Array; Vel : Vector_Array; H : Real) is
   begin
      Kick (Pos, Vel, H);
   end Drift;
end Ricemath_Nbody.Generic_Real.Stages;
