--  The Barnes-Hut octree field with monopole cells (Barnes and Hut 1986,
--  Nature 324:446; read: none; locator missing). No recursion; the caller
--  gives the work memory. Indices start at zero.

generic
package Ricemath_Nbody.Generic_Real.Tree with
    SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   None : constant Integer := -1;

   --  One cell of the octree. Units: lengths L, cell mass Mu L^3/t^2.
   --  Make the work array from Empty_Node; the fields are the tree state.
   type Node is record
      Center : Vector_3 := [others => 0.0];
      Half   : Real := 0.0;
      Mu     : Real := 0.0;
      Com    : Vector_3 := [others => 0.0];
      First  : Natural := 0;
      Last   : Natural := 0;
      Child  : Integer := None;
      Next   : Integer := None;
      Depth  : Natural := 0;
   end record;

   Empty_Node : constant Node := (others => <>);

   type Node_Array is array (Natural range <>) of Node;
   type Index_Array is array (Natural range <>) of Natural;

   type Result
     (Kind          : Status_Kind := Ok;
      Name_Length   : Text_Length := 0;
      Reason_Length : Text_Length := 0)
   is record
      State : Error (Kind, Name_Length, Reason_Length);
   end record;

   --  Formula: a cell of side s with its center of mass at distance d from
   --  a body is one point mass when s < Theta d; a cell that holds the body
   --  is opened. Theta = 0 gives the direct sum up to rounding. No error
   --  bound.
   --  Units: Mu L^3/t^2; Pos, Softening L; Theta none; Acc L/t^2.
   --  Valid range: Mu not empty, finite, at least 0; Pos finite; Softening
   --  and Theta finite, at least 0. Order has one entry for each body;
   --  8 N nodes serve separated bodies, a close pair needs up to 64 more.
   --  Errors: Invalid_Input in order "mu", "pos", "softening", "theta",
   --  "order", "acc", "nodes" (too small); No_Value for coincident bodies
   --  with softening 0, or a result that is not finite. Acc is unspecified
   --  after an error.
   function Accelerations_Tree_Bh86
     (Mu        : Real_Array;
      Pos       : Vector_Array;
      Softening : Real;
      Theta     : Real;
      Nodes     : in out Node_Array;
      Order     : in out Index_Array;
      Acc       : in out Vector_Array) return Result;
end Ricemath_Nbody.Generic_Real.Tree;
