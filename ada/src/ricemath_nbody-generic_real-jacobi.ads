--  Jacobi coordinates and the Wisdom-Holman map. Mu: L^3/t^2; Pos: L;
--  Vel: L/t; Dt: t. Indices of the caller arrays may start at any value.

with Interfaces;

generic
package Ricemath_Nbody.Generic_Real.Jacobi with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State : Error (Kind, Name_Length, Reason_Length);
   end record;

   --  Pos and Vel hold the state after Kepler_Drift. Read them only when
   --  Kind = Ok.
   type Drift_Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State : Error (Kind, Name_Length, Reason_Length);
      Pos   : Vector_3 := [others => 0.0];
      Vel   : Vector_3 := [others => 0.0];
   end record;

   subtype Step_Count is Interfaces.Unsigned_32;

   --  Formula: rho_k = x_k - sum_(j<k) mu_j x_j / M_(k-1), rho_0 = sum mu x / M.
   --  Units: mu L^3/t^2, pos and out_pos L, vel and out_vel L/t.
   --  Errors: Invalid_Input in order "mu" (also first value above 0), "pos",
   --  "vel", "out_pos", "out_vel"; No_Value for a nonfinite result (outputs
   --  may be partly written).
   function To_Jacobi
     (Mu               : Real_Array;
      Pos, Vel         : Vector_Array;
      Out_Pos, Out_Vel : in out Vector_Array) return Result;

   --  Formula: R_k = R_(k-1) + (mu_k / M_k) rho_k, x_k = rho_k + R_(k-1).
   --  Units and errors: as To_Jacobi; Pos and Vel hold Jacobi coordinates.
   function From_Jacobi
     (Mu               : Real_Array;
      Pos, Vel         : Vector_Array;
      Out_Pos, Out_Vel : in out Vector_Array) return Result;

   --  Formula: universal-variable f and g functions, r = f r0 + g v0,
   --  v = fd r0 + gd v0. Units: gm L^3/t^2, pos L, vel L/t, dt t (signed).
   --  Errors: Invalid_Input in order "gm" (finite, then above 0), "pos"
   --  (finite, then nonzero), "vel", "dt"; No_Value if 50 Newton updates
   --  fail or a result is not finite. Zero dt returns the input unchanged.
   function Kepler_Drift
     (Gm : Real; Pos, Vel : Vector_3; Dt : Real) return Drift_Result;

   --  Formula: kick, Kepler drift, kick for Steps steps of Dt, in Jacobi
   --  coordinates. Body i has gm = mu_0 M_i / M_(i-1); body 0 drifts in a
   --  line. Units: acc L/t^2, others as To_Jacobi; no softening.
   --  Errors: Invalid_Input in order "mu", "pos", "vel", "acc", "dt",
   --  "jpos", "jvel", then "mu" for a first value not above 0; No_Value
   --  for an inner failure (state may be partly written).
   function Wisdom_Holman
     (Mu         : Real_Array;
      Pos, Vel   : in out Vector_Array;
      Acc        : in out Vector_Array;
      Jpos, Jvel : in out Vector_Array;
      Dt         : Real;
      Steps      : Step_Count) return Result;
end Ricemath_Nbody.Generic_Real.Jacobi;
