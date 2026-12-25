--  Higher-order symplectic compositions of drift-kick-drift sub-steps.
--  Each routine advances Pos and Vel by Steps steps of size Dt in place.
--  Units: mu L^3/t^2, pos and softening L, vel L/t, acc (work) L/t^2, dt t.
--  Errors, in this order: Invalid_Input "mu", "pos", "vel", "acc",
--  "softening", "dt"; No_Value from a force evaluation. Zero Dt or zero
--  Steps only validates. State may be partly advanced after an error.

with Interfaces;

generic
package Ricemath_Nbody.Generic_Real.Composition with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State : Error (Kind, Name_Length, Reason_Length);
   end record;

   subtype Step_Count is Interfaces.Unsigned_32;

   --  Formula: triple jump of the leapfrog, order 4, 3 forces per step.
   function Yoshida4
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count) return Result;

   --  Formula: triple jump of Yoshida4, order 6, 9 forces per step.
   function Triple_Jump6
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count) return Result;

   --  Formula: seven-stage Yoshida (1990, solution A), order 6, 7 forces.
   function Yoshida6
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count) return Result;

   --  Formula: triple jump of Triple_Jump6, order 8, 27 forces per step.
   function Triple_Jump8
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count) return Result;

   --  Formula: fractal stages (p, p, 1-4p, p, p), order 4, 5 forces.
   function Suzuki4
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count) return Result;

   --  Formula: fractal stages applied twice more, order 6, 25 forces.
   function Suzuki6
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count) return Result;
end Ricemath_Nbody.Generic_Real.Composition;
