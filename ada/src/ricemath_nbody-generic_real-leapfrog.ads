with Interfaces;

generic
package Ricemath_Nbody.Generic_Real.Leapfrog with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   subtype Step_Count is Interfaces.Unsigned_32;
   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State : Error (Kind, Name_Length, Reason_Length);
   end record;
   --  Formula: v += dt/2 a; x += dt v; a = force(x); v += dt/2 a.
   --  Units: mu L^3/t^2, pos/softening L, vel L/t, acc L/t^2, dt t.
   --  Errors: checks mu, pos, vel, acc length, softening, dt in order.
   --  Force errors pass through; partial state may remain. Zero steps
   --  evaluates force. Negative dt reverses time.
   function Leapfrog_Kdk
     (Mu            : Real_Array;
      Pos, Vel, Acc : in out Vector_Array;
      Softening, Dt : Real;
      Steps         : Step_Count) return Result;
   --  Formula: x += dt/2 v; a = force(x); v += dt a; x += dt/2 v.
   --  Units and errors: as KDK. Zero steps only checks inputs.
   --  Acc holds the last midpoint force. Zero dt still evaluates force.
   function Leapfrog_Dkd
     (Mu            : Real_Array;
      Pos, Vel, Acc : in out Vector_Array;
      Softening, Dt : Real;
      Steps         : Step_Count) return Result;
   --  Formula: KDK with y=h*rate-c; s=x+y; c=(s-x)-y; x=s.
   --  Units and errors: as KDK; checks pos_c then vel_c after dt.
   --  Corrections have position/velocity units. Start at zero and retain
   --  across calls. Zero steps preserves corrections and evaluates force.
   function Leapfrog_Kdk_Compensated
     (Mu                          : Real_Array;
      Pos, Vel, Acc, Pos_C, Vel_C : in out Vector_Array;
      Softening, Dt               : Real;
      Steps                       : Step_Count) return Result;
end Ricemath_Nbody.Generic_Real.Leapfrog;
