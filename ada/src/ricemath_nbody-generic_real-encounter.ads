--  Close encounters under straight motion. Indices start at zero, as in Rust.

generic
package Ricemath_Nbody.Generic_Real.Encounter with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   type Result_Values is array (Natural range 0 .. 6) of Real;
   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State         : Error (Kind, Name_Length, Reason_Length);
      Values        : Result_Values := [others => 0.0];
      First, Second : Natural := 0;
      Present       : Boolean := True;
   end record;
   --  Formula: first argmin |pos[j]-pos[i]|^2, then its square root.
   --  Units: positions and distance L. Values = [i,j,distance].
   --  Errors: finite pos parts, then at least two bodies;
   --  No_Value for a nonfinite minimum distance.
   function Closest_Pair (Pos : Vector_Array) return Result;
   --  Formula: t = clamp (-dr.dv / dv.dv, 0, dt); d = |dr+t dv|.
   --  Interior distance uses |dr cross dv| / |dv|. Values = [time,distance].
   --  Units: positions L, velocities L/t, dt and time t, distance L.
   --  Errors: finite r1,v1,r2,v2, then finite dt >= 0, in that order;
   --  No_Value if time or distance is not finite.
   function Linear_Closest_Approach
     (R1, V1, R2, V2 : Vector_3; Dt : Real) return Result;
   --  Formula: solve |dr+t dv| = radius_sum on [0,dt]. Overlap gives zero.
   --  Values (0) is time; Present is false if no contact occurs.
   --  Units: positions and radii L, velocities L/t, dt and result t.
   --  Errors: finite vectors in argument order, then radius_sum and dt
   --  finite and nonnegative; No_Value if contact time is not finite.
   function Linear_Collision_Time
     (R1, V1, R2, V2 : Vector_3; Radius_Sum, Dt : Real) return Result;
   --  Formula: mu=mu1+mu2, w=mu2/mu, r=r1+w(r2-r1), v=v1+w(v2-v1).
   --  Values = [mu,r_x,r_y,r_z,v_x,v_y,v_z].
   --  Units: mu L^3/t^2, positions L, velocities L/t.
   --  Errors: finite arguments in order; masses nonnegative;
   --  No_Value if the combined mass is zero or not finite.
   function Merge_Pair
     (Mu1 : Real; R1, V1 : Vector_3; Mu2 : Real; R2, V2 : Vector_3)
      return Result;
   --  Formula: y^3(10+y(6y-15)), y=(r-r_crit/10)/(9*r_crit/10),
   --  clamped to zero or one outside the transition. Values (0) is weight.
   --  Units: radii L; result dimensionless. Errors: finite r >= 0,
   --  then finite r_crit > 0; No_Value if the result is not finite.
   function Changeover_Weight (Radius, R_Crit : Real) return Result;
   --  Formula: (30y^2-60y^3+30y^4)/(9*r_crit/10), zero outside (0,1).
   --  Values (0) is slope. Units: radii L; result 1/L.
   --  Errors: same input order and conditions as Changeover_Weight;
   --  No_Value if the result is not finite.
   function Changeover_Weight_Derivative (Radius, R_Crit : Real) return Result;
   --  Formula: cbrt((mu1+mu2)/(3*mu_central)) * ((a1+a2)/2).
   --  Values (0) is radius. Units: axes and result L; masses L^3/t^2.
   --  Errors: finite a1,a2 > 0, mu1,mu2 >= 0, mu_central > 0, in order;
   --  No_Value if the result is not finite.
   function Mutual_Hill_Radius
     (A1, A2, Mu1, Mu2, Mu_Central : Real) return Result;

   --  Numbers with an uncertainty. The plain functions above do not
   --  change. Each overload takes one Measured (value, std_dev) for each
   --  input, in the order of the plain function. Corr is the correlation
   --  matrix, row-major, or empty for independent inputs.
   --  Errors of the plain call are the same errors. A std_dev that is
   --  negative, infinite or NaN gives Invalid_Input "std_dev". Output.Note
   --  holds the near_limit warning; the status is still Ok.
   type Result_U
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State  : Error (Kind, Name_Length, Reason_Length);
      Output : Measured_Out;
   end record;
   No_Corr : constant Real_Array (1 .. 0) := [];
   function Changeover_Weight
     (Radius, R_Crit : Measured; Corr : Real_Array := No_Corr)
      return Result_U;
   function Changeover_Weight_Derivative
     (Radius, R_Crit : Measured; Corr : Real_Array := No_Corr)
      return Result_U;
   function Mutual_Hill_Radius
     (A1, A2, Mu1, Mu2, Mu_Central : Measured;
      Corr                         : Real_Array := No_Corr) return Result_U;
end Ricemath_Nbody.Generic_Real.Encounter;
