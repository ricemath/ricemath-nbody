--  The tiled all-pairs field (Nyland, Harris and Prins 2007; read: none;
--  locator missing). Only the tile scheme is used. Indices start at zero.

generic
package Ricemath_Nbody.Generic_Real.Tiled with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State : Error (Kind, Name_Length, Reason_Length);
   end record;

   --  Formula: for each body i, the sources j /= i are taken tile by tile
   --  (0 .. Tile - 1, Tile .. 2 Tile - 1, ...); the tile sums are added in
   --  tile order. The bits differ from Gravity.Accelerations; the values
   --  agree to a few units of the rounding error.
   --  Units: Mu L^3/t^2, Pos and Softening L, Acc L/t^2. Acc is overwritten.
   --  Valid range: Mu not empty, finite, at least 0; Pos finite;
   --  Softening finite, at least 0; Tile at least 1.
   --  Errors: Invalid_Input in order "mu", "pos", "acc", "softening",
   --  "tile" (0); No_Value for two bodies at one position with softening 0,
   --  or an acceleration that is not finite. Acc is unspecified after an
   --  error.
   function Accelerations_Tiled_Nhp07
     (Mu        : Real_Array;
      Pos       : Vector_Array;
      Softening : Real;
      Tile      : Natural;
      Acc       : in out Vector_Array) return Result;
end Ricemath_Nbody.Generic_Real.Tiled;
