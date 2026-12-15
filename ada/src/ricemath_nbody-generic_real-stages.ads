generic
package Ricemath_Nbody.Generic_Real.Stages with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   --  Formula: vel = vel + h acc. Units: vel L/t, acc L/t^2, h t.
   --  Errors: none; unchecked. Nonfinite values propagate. Only pairs update.
   procedure Kick (Vel : in out Vector_Array; Acc : Vector_Array; H : Real);

   --  Formula: pos = pos + h vel. Units: pos L, vel L/t, h t.
   --  Errors: none; unchecked. Nonfinite values propagate. Only pairs update.
   procedure Drift (Pos : in out Vector_Array; Vel : Vector_Array; H : Real);
end Ricemath_Nbody.Generic_Real.Stages;
