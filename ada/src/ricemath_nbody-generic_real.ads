--  The float-generic part of the library. Real is Float or Long_Float.
--  A constant that Rust builds from an f64 is built as Real (C64) from a
--  Long_Float constant.

generic
   type Real is digits <>;
package Ricemath_Nbody.Generic_Real with
    SPARK_Mode => Off  --  units with float arithmetic are not proved
is

   --  Fixed three-vectors and caller-owned body arrays. Bounds may differ.
   type Vector_3 is array (Positive range 1 .. 3) of Real;
   type Vector_Array is array (Natural range <>) of Vector_3;
   type Real_Array is array (Natural range <>) of Real;

   --  The version of the crate, the same for every Real.
   function Version return String
   is (Ricemath_Nbody.Version);

   --  Digits of Real, to tell the instances apart in tests.
   Real_Digits : constant Positive := Real'Digits;

end Ricemath_Nbody.Generic_Real;
