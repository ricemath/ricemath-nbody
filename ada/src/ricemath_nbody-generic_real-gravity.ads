--  The Newtonian point-mass field: accelerations and total energy, in units
--  of G. Plummer softening eps gives the pair potential
--  -mu_i mu_j / sqrt (r^2 + eps^2). Indices start at zero, as in Rust.

generic
package Ricemath_Nbody.Generic_Real.Gravity with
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

   --  Input checks shared with the integrators. Each returns Ok or the
   --  error of the Rust check of the same name.
   --  Mu: not empty, each finite and at least 0 (name "mu").
   function Check_Mu (Mu : Real_Array) return Error;
   --  Vectors: length N, each part finite (name as given).
   function Check_Vectors
     (Name : String; V : Vector_Array; N : Natural) return Error;
   --  Length N of an output or work array (name as given).
   function Check_Len (Name : String; Len, N : Natural) return Error;
   --  Softening: finite, then at least 0 (name "softening").
   function Check_Softening (Softening : Real) return Error;
   --  A finite scalar (name as given).
   function Check_Finite (Name : String; X : Real) return Error;

   --  Formula: acc_i = sum_j mu_j d / (d2 sqrt d2), d = pos_j - pos_i,
   --  d2 = |d|^2 + eps^2, by the pair sum with the Rust operation order.
   --  Units: mu L^3/t^2, pos and softening L, acc L/t^2. Acc is overwritten.
   --  Errors: Invalid_Input in order "mu", "pos", "acc", "softening";
   --  No_Value for d2 not above 0 or a nonfinite acceleration.
   function Accelerations
     (Mu        : Real_Array;
      Pos       : Vector_Array;
      Softening : Real;
      Acc       : in out Vector_Array) return Result;

   --  Formula: sum mu_i |v_i|^2 / 2 - sum_{i<j} mu_i mu_j / sqrt (d2).
   --  Value is G times energy. Units: L^5/t^4.
   --  Errors: Invalid_Input in order "mu", "pos", "vel", "softening";
   --  No_Value for d2 not above 0 or a nonfinite energy.
   function Energy
     (Mu : Real_Array; Pos, Vel : Vector_Array; Softening : Real)
      return Result;
end Ricemath_Nbody.Generic_Real.Gravity;
