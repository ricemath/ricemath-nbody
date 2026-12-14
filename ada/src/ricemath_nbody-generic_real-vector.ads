--  Fixed operation order, with no fused multiply-add.

generic
package Ricemath_Nbody.Generic_Real.Vector with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   --  Formula: a + b, each part. Units: common input unit.
   --  Errors: none. Inputs are unchecked; nonfinite values propagate.
   function Add (A, B : Vector_3) return Vector_3
   is ([A (1) + B (1), A (2) + B (2), A (3) + B (3)]);

   --  Formula: a - b, each part. Units: common input unit.
   --  Errors: none. Inputs are unchecked; nonfinite values propagate.
   function Sub (A, B : Vector_3) return Vector_3
   is ([A (1) - B (1), A (2) - B (2), A (3) - B (3)]);

   --  Formula: s a, each part. Units: scalar unit times vector unit.
   --  Errors: none. Inputs are unchecked; nonfinite values propagate.
   function Scale (S : Real; A : Vector_3) return Vector_3
   is ([S * A (1), S * A (2), S * A (3)]);

   --  Formula: (a1 b1 + a2 b2) + a3 b3. Units: input units multiplied.
   --  Errors: none. Inputs are unchecked; nonfinite values propagate.
   function Dot (A, B : Vector_3) return Real
   is ((A (1) * B (1) + A (2) * B (2)) + A (3) * B (3));

   --  Formula: [a2 b3 - a3 b2, a3 b1 - a1 b3, a1 b2 - a2 b1].
   --  Units: input units multiplied. Errors: none. Inputs are unchecked;
   --  nonfinite values propagate.
   function Cross (A, B : Vector_3) return Vector_3
   is ([A (2) * B (3) - A (3) * B (2),
        A (3) * B (1) - A (1) * B (3),
        A (1) * B (2) - A (2) * B (1)]);

   --  Formula: sqrt (Dot (a, a)). Units: input unit.
   --  Errors: none. Inputs are unchecked. Squares can overflow or underflow.
   --  Nonfinite values propagate without an error report.
   function Norm (A : Vector_3) return Real;

private
   --  The compiler intrinsic gives the correctly rounded square root, as
   --  required by the Rust sqrt operation, in the precision of Real.
   function Sqrt_32 (X : Float) return Float
   with Import, Convention => Intrinsic, External_Name => "sqrtf";
   function Sqrt_64 (X : Long_Float) return Long_Float
   with Import, Convention => Intrinsic, External_Name => "sqrt";

   function Norm (A : Vector_3) return Real
   is (if Real'Digits = Float'Digits
       then Real (Sqrt_32 (Float (Dot (A, A))))
       else Real (Sqrt_64 (Long_Float (Dot (A, A)))));
end Ricemath_Nbody.Generic_Real.Vector;
