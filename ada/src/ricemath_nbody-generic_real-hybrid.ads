--  Hybrid encounter-switching integrators, as src/hybrid.rs. Body 0 is the
--  central body. Mu: L^3/t^2; Pos and R_Crit: L; Vel: L/t; Dt: t.
--  Indices of the caller arrays may start at any value.

with Interfaces;

generic
package Ricemath_Nbody.Generic_Real.Hybrid with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   Max_Levels : constant := 8;

   subtype Step_Count is Interfaces.Unsigned_32;
   subtype Sub_Count is Interfaces.Unsigned_32;
   subtype Byte is Interfaces.Unsigned_8;

   type Flag_Array is array (Natural range <>) of Boolean;

   --  Shell parameters of Hybrid_Dll98: Levels in 0 .. Max_Levels, Substeps
   --  at least 1, Ratio in (0, 1).
   type Shells is record
      Levels   : Byte;
      Substeps : Byte;
      Ratio    : Real;
   end record;

   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State : Error (Kind, Name_Length, Reason_Length);
   end record;

   --  Changeover-function method (Chambers 1999 kind). Q, V and Close are
   --  work memory with one entry for each body.
   --  Errors: Invalid_Input in order "mu", "pos", "vel", "r_crit", "q", "v",
   --  "close", "dt", "substeps" (1 .. 65535); No_Value for a failed Kepler
   --  drift or a result that is not finite.
   function Hybrid_C99
     (Mu       : Real_Array;
      Pos, Vel : in out Vector_Array;
      R_Crit   : Real_Array;
      Q, V     : in out Vector_Array;
      Close    : in out Flag_Array;
      Dt       : Real;
      Steps    : Step_Count;
      Substeps : Sub_Count) return Result;

   --  Nested time-step method (Duncan, Levison and Lee 1998 kind).
   --  Errors: as Hybrid_C99 up to "dt", then "levels", "substeps", "ratio".
   function Hybrid_Dll98
     (Mu       : Real_Array;
      Pos, Vel : in out Vector_Array;
      R_Crit   : Real_Array;
      Q, V     : in out Vector_Array;
      Close    : in out Flag_Array;
      Dt       : Real;
      Steps    : Step_Count;
      Nest     : Shells) return Result;
end Ricemath_Nbody.Generic_Real.Hybrid;
