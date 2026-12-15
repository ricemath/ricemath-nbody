generic
package Ricemath_Nbody.Generic_Real.Timescales with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State : Error (Kind, Name_Length, Reason_Length);
      Value : Real := 0.0;
   end record;
   --  Formula: min r*sqrt(r/(mu_i+mu_j)), positive-mass pairs.
   --  Units: mu L^3/t^2, pos L, result t. Checks mu then pos.
   --  Errors: invalid inputs; no positive-mass pair or nonfinite time.
   function Min_Free_Fall_Time
     (Mu : Real_Array; Pos : Vector_Array) return Result;
   --  Formula: min sqrt(dr.dr/dv.dv), moving pairs.
   --  Units: pos L, vel L/t, result t. Checks nonempty pos then vel.
   --  Errors: invalid inputs; no moving pair or nonfinite time.
   function Min_Crossing_Time (Pos, Vel : Vector_Array) return Result;
   --  Formula: (a*(1-e))*cbrt(mu_body/(3*mu_central)).
   --  Units: a/result L, e dimensionless, mu L^3/t^2.
   --  Errors: checks finite a>0, 0<=e<1, body>=0, central>0 in order;
   --  No_Value for a nonfinite radius.
   function Hill_Radius (A, E, Mu_Body, Mu_Central : Real) return Result;
   --  Formula: sum mu*v.v / sum mu_i*mu_j/sqrt(dr.dr+softening^2).
   --  Units: mu L^3/t^2, pos/softening L, vel L/t, result dimensionless.
   --  Errors: checks mu, pos, vel, softening; No_Value for zero distance,
   --  nonpositive potential or a nonfinite result.
   function Virial_Ratio
     (Mu : Real_Array; Pos, Vel : Vector_Array; Softening : Real)
      return Result;
end Ricemath_Nbody.Generic_Real.Timescales;
