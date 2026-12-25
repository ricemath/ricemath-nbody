--  Time scales and orbit elements of pairs. Mu: L^3/t^2; Pos: L; Vel: L/t.
--  Each function has the contract of the Rust function of the same name.

generic
package Ricemath_Nbody.Generic_Real.Timescales with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   --  Read Value only when Kind = Ok.
   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State : Error (Kind, Name_Length, Reason_Length);
      Value : Real := 0.0;
   end record;

   --  Formula: a (1 - e) cbrt (mu_body / (3 mu_central)). Unit: L.
   --  Errors: Invalid_Input for a (finite, above 0), e (in [0, 1)), mu_body
   --  (finite, not below 0), mu_central (finite, above 0), in this order;
   --  No_Value if the result is not finite.
   function Hill_Radius
     (A, E, Mu_Body, Mu_Central : Real) return Result;

   --  Formula: min over pairs with m=mu_i+mu_j>0 of r sqrt (r/m). Unit: t.
   --  Errors: Invalid_Input for mu, pos; No_Value for no such pair.
   function Min_Free_Fall_Time
     (Mu : Real_Array; Pos : Vector_Array) return Result;

   --  Formula: min over pairs with |dv|^2>0 of sqrt (|dr|^2/|dv|^2). Unit: t.
   --  Errors: Invalid_Input for pos (also empty), vel; No_Value if no pair.
   function Min_Crossing_Time (Pos, Vel : Vector_Array) return Result;

   --  Formula: 2 K / |W| with Plummer softening. Units: none.
   --  Errors: Invalid_Input for mu, pos, vel, softening; No_Value when a
   --  softened distance or the potential sum is not above 0.
   function Virial_Ratio
     (Mu : Real_Array; Pos, Vel : Vector_Array; Softening : Real)
      return Result;

   --  Formula: 1 / (2/r - v.v/mu_pair). Unit: L; negative when unbound.
   --  Errors: Invalid_Input for mu_pair, dr, dv; No_Value for a nonfinite
   --  value (parabolic orbit).
   function Pair_Semi_Major_Axis
     (Mu_Pair : Real; Dr, Dv : Vector_3) return Result;

   --  Formula: |((v.v - mu/r) dr - (dr.dv) dv) / mu|. Unit: none.
   --  Errors: those of Pair_Semi_Major_Axis.
   function Pair_Eccentricity
     (Mu_Pair : Real; Dr, Dv : Vector_3) return Result;

   --  Formula: min over bound pairs of tau a sqrt (a/m). Unit: t.
   --  Errors: Invalid_Input for mu, pos, vel; No_Value for no bound pair.
   function Min_Pair_Period
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result;

   --  Numbers with an uncertainty; see Encounter. The plain function above
   --  does not change. Each input is one Measured, in the order of the plain
   --  function. Corr is row-major, or empty for independent inputs.
   type Result_U
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State  : Error (Kind, Name_Length, Reason_Length);
      Output : Measured_Out;
   end record;
   No_Corr : constant Real_Array (1 .. 0) := [];
   function Hill_Radius
     (A, E, Mu_Body, Mu_Central : Measured; Corr : Real_Array := No_Corr)
      return Result_U;
end Ricemath_Nbody.Generic_Real.Timescales;
