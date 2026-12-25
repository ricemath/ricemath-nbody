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

   --  Numbers with an uncertainty. A program that does not use them
   --  never needs these types. A measured number is a value and a
   --  standard deviation (std_dev 0 is an exact input).
   type Measured is record
      Value   : Real;
      Std_Dev : Real := 0.0;
   end record;

   --  Note of one output: near_limit (an input is within 2 standard
   --  deviations of a limit; the result is valid) or unavailable.
   type Note_Kind is (No_Note, Near_Limit, Unavailable);

   --  Gradient of one output: one slot for each input, in the order of
   --  the arguments of the plain function (at most five inputs).
   type Gradient_Values is array (Natural range 0 .. 4) of Real;

   --  Input is the zero-based position of the input the note names.
   type Measured_Out is record
      Value    : Real := 0.0;
      Std_Dev  : Real := 0.0;
      Note     : Note_Kind := No_Note;
      Input    : Natural := 0;
      Gradient : Gradient_Values := [others => 0.0];
   end record;
   type Measured_Outs is array (Natural range <>) of Measured_Out;

   --  Raised by Value_Of for an unavailable output.
   Unavailable_Output : exception;

   --  The text of the note: empty when there is none.
   function Image (Item : Measured_Out) return String;

   --  The value of an output. Raises Unavailable_Output when the output
   --  is unavailable.
   function Value_Of (Item : Measured_Out) return Real;

   type Function_Id is
     (Changeover_Weight_Id,
      Changeover_Weight_Derivative_Id,
      Hill_Radius_Id,
      Mutual_Hill_Radius_Id,
      Henon_Units_Hm86_Id);

   --  Calls the C function with the ending _propagate. Corr is the
   --  correlation matrix, row-major, or empty for independent inputs.
   --  Status is the status of the C library (0 is success).
   procedure Propagate
     (Id       : Function_Id;
      Values   : Real_Array;
      Std_Devs : Real_Array;
      Corr     : Real_Array;
      Outputs  : out Measured_Outs;
      Status   : out Integer);

   --  The version of the crate, the same for every Real.
   function Version return String
   is (Ricemath_Nbody.Version);

   --  Digits of Real, to tell the instances apart in tests.
   Real_Digits : constant Positive := Real'Digits;

end Ricemath_Nbody.Generic_Real;
