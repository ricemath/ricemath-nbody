--  Standard N-body (Henon) units: G = 1, total mass 1, total energy -1/4
--  (Henon 1971; Heggie and Mathieu 1986; read: none; locator missing).
--  The library is unit-neutral (mu = G m); a Unit_System only records the
--  size of the three base units. The caller gives G.

generic
package Ricemath_Nbody.Generic_Real.Units with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   --  The size of one length unit, mass unit and time unit of a system.
   --  Valid range: every field finite and above 0.
   type Unit_System is record
      Length : Real := 1.0;
      Mass   : Real := 1.0;
      Time   : Real := 1.0;
   end record;

   --  Units holds the unit system on success (the input system for the
   --  two conversions).
   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State : Error (Kind, Name_Length, Reason_Length);
      Units : Unit_System;
   end record;

   --  Formula: Length = Virial_Radius, Mass = Total_Mass,
   --  Time = sqrt (Length^3 / (G Mass)).
   --  Units: Total_Mass M, Virial_Radius L, G L^3 / (M t^2).
   --  Errors: Invalid_Input "total_mass", "virial_radius", "g" (in this
   --  order) when not finite and above 0; No_Value if the time is not
   --  finite and above 0.
   function Henon_Units_Hm86
     (Total_Mass, Virial_Radius, G : Real) return Result;

   --  Shift to the center-of-mass frame and scale to total mass 1 and
   --  total energy -1/4 (G = 1). Units in: Mu L^3/t^2, Pos L, Vel L/t.
   --  Units.Mass is the old total Mu, Units.Length = Mass^2 / (4 |E|) with
   --  E the energy before scaling, Units.Time = sqrt (Length^3 / Mass).
   --  Errors: Invalid_Input "mu", "pos", "vel" (in this order) or a total
   --  of Mu of 0 (name "mu"); No_Value if the system is not bound or a
   --  result is not finite. On error the arrays are not scaled; they may
   --  be shifted to the center-of-mass frame.
   function To_Henon_Hm86
     (Mu : in out Real_Array; Pos, Vel : in out Vector_Array) return Result;

   --  Formula: Pos = Pos / Length, Vel = Vel * Time / Length.
   --  Units: Pos L and Vel L/t on entry; system units on return.
   --  Errors: Invalid_Input "length", "mass", "time", then "pos", "vel";
   --  No_Value if a result is not finite (arrays unchanged).
   function From_Physical
     (U : Unit_System; Pos, Vel : in out Vector_Array) return Result;

   --  Formula: Pos = Pos * Length, Vel = Vel * Length / Time.
   --  Units: system units on entry; Pos L and Vel L/t on return.
   --  Errors: as From_Physical.
   function To_Physical
     (U : Unit_System; Pos, Vel : in out Vector_Array) return Result;

   --  Numbers with an uncertainty; see Encounter. Length, Mass and Time
   --  each have a Measured_Out with their own note and gradient. The
   --  plain function above does not change.
   type Result_U
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State  : Error (Kind, Name_Length, Reason_Length);
      Length : Measured_Out;
      Mass   : Measured_Out;
      Time   : Measured_Out;
   end record;
   No_Corr : constant Real_Array (1 .. 0) := [];
   function Henon_Units_Hm86
     (Total_Mass, Virial_Radius, G : Measured;
      Corr                         : Real_Array := No_Corr) return Result_U;
end Ricemath_Nbody.Generic_Real.Units;
