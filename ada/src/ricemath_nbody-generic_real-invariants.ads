--  Conserved quantities and centered inertia. Sums follow body order.
--  Mu is G times mass in L^3/t^2; Pos is L and Vel is L/t.
--  Overflow of products or sums is not reported, as in Rust.

generic
package Ricemath_Nbody.Generic_Real.Invariants with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   --  Value holds one vector, a center pair, or the three tensor rows.
   --  Scalar holds scalar inertia or its time derivative.
   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State  : Error (Kind, Name_Length, Reason_Length);
      Value  : Vector_Array (1 .. 3) := [others => [others => 0.0]];
      Scalar : Real := 0.0;
   end record;

   --  Formula: sum mu_i vel_i. Units: G momentum, L^4/t^3.
   --  Errors: Invalid_Input for mu, then vel (length and finite parts).
   function Momentum (Mu : Real_Array; Vel : Vector_Array) return Result;

   --  Formula: sum mu_i (pos_i cross vel_i). Units: G angular momentum,
   --  L^5/t^3. Errors: Invalid_Input for mu, then pos, then vel.
   function Angular_Momentum
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result;

   --  Formula: [sum mu_i pos_i / M, sum mu_i vel_i / M], M = sum mu_i.
   --  Units: [L, L/t]. Each component is divided once at the end.
   --  Errors: Invalid_Input for mu, pos, vel, in order; No_Value for M = 0.
   function Center_Of_Mass
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result;

   --  Formula: pos_i -= R, vel_i -= V, including zero-mass particles.
   --  Units: L and L/t. Errors: those of Center_Of_Mass. Errors preserve
   --  both arrays. The result carries status only.
   function To_Center_Of_Mass_Frame
     (Mu : Real_Array; Pos, Vel : in out Vector_Array) return Result;

   --  Formula: sum mu_i dot (d_i, d_i), d_i = pos_i - R.
   --  Units: G inertia, L^5/t^2. Errors: Invalid_Input for mu then pos;
   --  No_Value for zero total mass.
   function Moment_Of_Inertia
     (Mu : Real_Array; Pos : Vector_Array) return Result;

   --  Formula: 2 sum mu_i dot (pos_i - R, vel_i - V).
   --  Units: G inertia rate, L^5/t^3. Errors: Invalid_Input for mu, pos,
   --  vel, in order; No_Value for zero total mass.
   function Moment_Of_Inertia_Rate
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result;

   --  Formula: sum mu_i (dot (d_i,d_i) delta_ab - d_ia d_ib).
   --  Units: G inertia tensor, L^5/t^2. Errors: Invalid_Input for mu then
   --  pos; No_Value for zero total mass.
   function Inertia_Tensor (Mu : Real_Array; Pos : Vector_Array) return Result;
end Ricemath_Nbody.Generic_Real.Invariants;
