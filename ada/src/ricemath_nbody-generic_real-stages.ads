generic
package Ricemath_Nbody.Generic_Real.Stages with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   --  Formula: vel = vel + h acc, each part, through the shorter array.
   --  Units: vel L/t, acc L/t^2, h t. Errors: none. Inputs are unchecked;
   --  nonfinite values propagate. Later entries of Vel stay unchanged.
   procedure Kick (Vel : in out Vector_Array; Acc : Vector_Array; H : Real);

   --  Formula: pos = pos + h vel, each part, through the shorter array.
   --  Units: pos L, vel L/t, h t. Errors: none. Inputs are unchecked;
   --  nonfinite values propagate. Later entries of Pos stay unchanged.
   procedure Drift (Pos : in out Vector_Array; Vel : Vector_Array; H : Real);
end Ricemath_Nbody.Generic_Real.Stages;
