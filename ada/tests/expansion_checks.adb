with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Invariants;
with Ricemath_Nbody.Generic_Real.Tiled;
with Ricemath_Nbody.Generic_Real.Tree;
with Ricemath_Nbody.Generic_Real.Units;

package body Expansion_Checks is
   use AUnit.Assertions;
   use Ricemath_Nbody;

   Max_Rows : constant := 64;
   type Table is array (0 .. Max_Rows - 1, 0 .. 15) of Long_Float;

   --  Given a data file, when read, then each non-comment line is a row of
   --  numbers.
   procedure Load (Path : String; Data : out Table; Count : out Natural);
   procedure Load (Path : String; Data : out Table; Count : out Natural) is
      File : Ada.Text_IO.File_Type;
   begin
      Data := [others => [others => 0.0]];
      Count := 0;
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for C in 1 .. Fixture_Reader.Field_Count (Line) loop
                  Data (Count, C - 1) :=
                    Fixture_Reader.Number (Fixture_Reader.Field (Line, C));
               end loop;
               Count := Count + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Load;

   function Norm (A, B, C : Long_Float) return Long_Float
   is (Ada.Numerics.Long_Elementary_Functions.Sqrt (A * A + B * B + C * C));

   generic
      type Real is digits <>;
   package Real_Checks is
      --  Tree_Tol: relative error of the exact (theta 0) sums; Unit_Tol:
      --  relative error of the unit conversion.
      procedure Check (Tree_Tol, Unit_Tol : Long_Float);
   end Real_Checks;

   package body Real_Checks is
      package R is new Ricemath_Nbody.Generic_Real (Real);
      package G is new R.Gravity;
      package Inv is new R.Invariants;
      package Tr is new R.Tree;
      package Ti is new R.Tiled;
      package Un is new R.Units;
      use type R.Vector_Array;
      use type R.Vector_3;

      procedure Tree_And_Tiled (Tree_Tol : Long_Float);
      procedure Units_Replay (Tol : Long_Float);
      procedure Units_Values;
      procedure Edge_Cases;
      function Close (A, B, Tol : Long_Float) return Boolean;

      function Close (A, B, Tol : Long_Float) return Boolean
      is (abs (A - B) <= Tol * Long_Float'Max (abs B, 1.0e-3));

      --  Given the mpmath direct sum, when the tree and tiled sums run,
      --  then the errors are inside the tolerances of the method.
      procedure Tree_And_Tiled (Tree_Tol : Long_Float) is
         Data  : Table;
         Count : Natural;
      begin
         Load ("tests/data/tree.tsv", Data, Count);
         Assert (Count >= 8, "tree.tsv rows");
         declare
            Mu    : R.Real_Array (0 .. Count - 1);
            Pos   : R.Vector_Array (0 .. Count - 1);
            Acc   : R.Vector_Array (0 .. Count - 1) :=
              [others => [others => 0.0]];
            Nodes : Tr.Node_Array (0 .. 511) := [others => Tr.Empty_Node];
            Order : Tr.Index_Array (0 .. Count - 1) := [others => 0];
            Tiles : constant Tr.Index_Array := [1, 5, 16, 48, 1000];
            TR_R  : Tr.Result;
            TI_R  : Ti.Result;

            --  The largest error of one body, relative to its reference.
            function Worst return Long_Float;
            function Worst return Long_Float is
               W : Long_Float := 0.0;
            begin
               for I in 0 .. Count - 1 loop
                  declare
                     D : constant Long_Float :=
                       Norm
                         (Long_Float (Acc (I) (1)) - Data (I, 4),
                          Long_Float (Acc (I) (2)) - Data (I, 5),
                          Long_Float (Acc (I) (3)) - Data (I, 6));
                  begin
                     W :=
                       Long_Float'Max
                         (W, D / Norm (Data (I, 4), Data (I, 5), Data (I, 6)));
                  end;
               end loop;
               return W;
            end Worst;
         begin
            for I in 0 .. Count - 1 loop
               Mu (I) := Real (Data (I, 0));
               Pos (I) :=
                 [Real (Data (I, 1)), Real (Data (I, 2)), Real (Data (I, 3))];
            end loop;
            --  Theta 0 opens every cell: the direct sum.
            TR_R := Tr.Accelerations_Tree_Bh86 (Mu, Pos, 0.05, 0.0, Nodes,
                                                Order, Acc);
            Assert (TR_R.Kind = Ok, "tree theta 0");
            Assert (Worst < Tree_Tol, "tree theta 0 error");
            TR_R := Tr.Accelerations_Tree_Bh86 (Mu, Pos, 0.05, 0.3, Nodes,
                                                Order, Acc);
            Assert (TR_R.Kind = Ok and then Worst < 1.0e-2, "tree theta 0.3");
            TR_R := Tr.Accelerations_Tree_Bh86 (Mu, Pos, 0.05, 0.7, Nodes,
                                                Order, Acc);
            Assert
              (TR_R.Kind = Ok and then Worst < 1.0e-1 and then Worst > 1.0e-6,
               "tree theta 0.7 uses cells");
            TR_R := Tr.Accelerations_Tree_Bh86 (Mu, Pos, 0.05, 1.0e6, Nodes,
                                                Order, Acc);
            Assert (TR_R.Kind = Ok, "tree wide angle");
            for Tile of Tiles loop
               TI_R := Ti.Accelerations_Tiled_Nhp07 (Mu, Pos, 0.05, Tile,
                                                     Acc);
               Assert (TI_R.Kind = Ok, "tiled run");
               Assert (Worst < Tree_Tol, "tiled error, tile"
                       & Integer'Image (Tile));
            end loop;
         end;
      end Tree_And_Tiled;

      --  Given the mpmath scaling, when To_Henon_Hm86 runs, then mu, pos,
      --  vel and the three sizes agree, and M = 1, E = -1/4.
      procedure Units_Replay (Tol : Long_Float) is
         Data  : Table;
         Count : Natural;
      begin
         Load ("tests/data/units.tsv", Data, Count);
         declare
            N   : constant Natural := Count - 1;
            Mu  : R.Real_Array (0 .. N - 1);
            Pos : R.Vector_Array (0 .. N - 1);
            Vel : R.Vector_Array (0 .. N - 1);
            P0  : R.Vector_Array (0 .. N - 1);
            V0  : R.Vector_Array (0 .. N - 1);
            U   : Un.Result;
            Sum : Long_Float := 0.0;
            Fr  : Inv.Result;
         begin
            for I in 0 .. N - 1 loop
               Mu (I) := Real (Data (I, 0));
               for C in 1 .. 3 loop
                  Pos (I) (C) := Real (Data (I, C));
                  Vel (I) (C) := Real (Data (I, C + 3));
               end loop;
            end loop;
            P0 := Pos;
            V0 := Vel;
            Fr := Inv.To_Center_Of_Mass_Frame (Mu, P0, V0);
            Assert (Fr.Kind = Ok, "center-of-mass frame");
            U := Un.To_Henon_Hm86 (Mu, Pos, Vel);
            Assert (U.Kind = Ok, "to_henon");
            Assert
              (Close (Long_Float (U.Units.Mass), Data (N, 0), Tol)
               and then Close (Long_Float (U.Units.Length), Data (N, 1), Tol)
               and then Close (Long_Float (U.Units.Time), Data (N, 2), Tol),
               "henon unit sizes");
            for I in 0 .. N - 1 loop
               Assert (Close (Long_Float (Mu (I)), Data (I, 7), Tol), "mu");
               for C in 1 .. 3 loop
                  Assert
                    (Close (Long_Float (Pos (I) (C)), Data (I, 7 + C), Tol),
                     "pos");
                  Assert
                    (Close (Long_Float (Vel (I) (C)), Data (I, 10 + C), Tol),
                     "vel");
               end loop;
               Sum := Sum + Long_Float (Mu (I));
            end loop;
            Assert (abs (Sum - 1.0) < 1.0e3 * Tol * 1.0e-3, "total mass 1");
            Assert
              (abs (Long_Float (G.Energy (Mu, Pos, Vel, 0.0).Value) + 0.25)
               < 10.0 * Tol,
               "energy -1/4");
            --  The round trip gives the start value in the frame.
            U := Un.To_Physical (U.Units, Pos, Vel);
            Assert (U.Kind = Ok, "to_physical");
            for I in 0 .. N - 1 loop
               for C in 1 .. 3 loop
                  Assert
                    (Close (Long_Float (Pos (I) (C)),
                            Long_Float (P0 (I) (C)), Tol)
                     and then Close (Long_Float (Vel (I) (C)),
                                     Long_Float (V0 (I) (C)), Tol),
                     "round trip");
               end loop;
            end loop;
         end;
      end Units_Replay;

      --  Given the stated formulas, when evaluated at easy numbers, then
      --  the values are exact.
      procedure Units_Values is
         U : Un.Result := Un.Henon_Units_Hm86 (4.0, 1.0, 1.0);
         P : R.Vector_Array (0 .. 0) := [[1.0, 0.0, 0.0]];
         V : R.Vector_Array (0 .. 0) := [[1.0, 0.0, 0.0]];
      begin
         Assert (U.Kind = Ok and then U.Units.Time = 0.5, "time 0.5");
         U := Un.Henon_Units_Hm86 (1.0, 4.0, 1.0);
         Assert (U.Kind = Ok and then U.Units.Time = 8.0, "time 8");
         U := Un.To_Physical ((Length => 2.0, Mass => 1.0, Time => 4.0),
                              P, V);
         Assert (U.Kind = Ok and then P (0) (1) = 2.0 and then V (0) (1)
                 = 0.5, "to_physical values");
         U := Un.From_Physical ((Length => 2.0, Mass => 1.0, Time => 4.0),
                                P, V);
         Assert (U.Kind = Ok and then P (0) (1) = 1.0 and then V (0) (1)
                 = 1.0, "from_physical values");
      end Units_Values;

      --  Given bad input, when a function runs, then the named error comes
      --  back in the documented order.
      procedure Edge_Cases is
         Mu1   : constant R.Real_Array := [1.0];
         Mu3   : constant R.Real_Array := [1.0, 1.0, 1.0];
         Same  : constant R.Vector_Array (0 .. 2) :=
           [others => [1.0, 1.0, 1.0]];
         Zero3 : constant R.Vector_Array (0 .. 2) :=
           [others => [0.0, 0.0, 0.0]];
         No_M  : constant R.Real_Array (1 .. 0) := [];
         No_P  : constant R.Vector_Array (1 .. 0) := [];
         No_O  : Tr.Index_Array (1 .. 0) := [];
         No_A  : R.Vector_Array (1 .. 0) := [];
         Big   : R.Vector_Array (0 .. 0) := [[2.0, 0.0, 0.0]];
         Nodes : Tr.Node_Array (0 .. 63) := [others => Tr.Empty_Node];
         Small : Tr.Node_Array (0 .. 1) := [others => Tr.Empty_Node];
         Order : Tr.Index_Array (0 .. 2) := [others => 0];
         O1    : Tr.Index_Array (0 .. 0) := [0];
         O2    : Tr.Index_Array (0 .. 1) := [0, 1];
         Acc3  : R.Vector_Array (0 .. 2) := [others => [others => 0.0]];
         Acc1  : R.Vector_Array (0 .. 0) := [others => [others => 0.0]];
         Two   : constant R.Vector_Array := [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
         Mu2   : constant R.Real_Array := [1.0, 1.0];
         Acc2  : R.Vector_Array (0 .. 1) := [others => [others => 0.0]];
         T     : Tr.Result;
         I     : Ti.Result;
         Nan   : constant Real := Real (Fixture_Reader.Number ("nan"));
         M     : R.Real_Array (0 .. 0) := [1.0];
         P     : R.Vector_Array (0 .. 0) := [[0.0, 0.0, 0.0]];
         V     : R.Vector_Array (0 .. 0) := [[0.0, 0.0, 0.0]];
         Q     : Un.Result;
         Bads  : constant R.Real_Array := [0.0, -1.0, Nan];
      begin
         --  Finding F6: an overflow of a valid input is No_Value, not Ok.
         declare
            Wide : R.Vector_Array := [[Real'Last, 0.0, 0.0],
                                      [-Real'Last, 0.0, 0.0]];
            Fast : R.Vector_Array := [[-Real'Last, 0.0, 0.0],
                                      [Real'Last, 0.0, 0.0]];
            Keep : constant R.Vector_Array := Wide;
            Mu13 : constant R.Real_Array := [1.0, 3.0];
         begin
            Assert (Inv.Moment_Of_Inertia (Mu2, Wide).Kind = No_Value,
                    "F6 moment of inertia overflow");
            Assert (Inv.Inertia_Tensor (Mu2, Wide).Kind = No_Value,
                    "F6 inertia tensor overflow");
            Assert (Inv.To_Center_Of_Mass_Frame (Mu13, Wide, Fast).Kind
                      = No_Value and then Wide = Keep,
                    "F6 frame overflow leaves the state");
         end;
         --  Tree.
         T := Tr.Accelerations_Tree_Bh86 (No_M, No_P, 0.1, 0.5, Nodes, No_O,
                                          No_A);
         Assert (T.Kind = Invalid_Input and then T.State.Name = "mu",
                 "tree mu");
         T := Tr.Accelerations_Tree_Bh86 (Mu1, [[1.0, 1.0, 1.0]], 0.0, 0.5,
                                          Nodes, O1, Acc1);
         Assert (T.Kind = Ok and then Acc1 (0) = [0.0, 0.0, 0.0],
                 "tree one body");
         T := Tr.Accelerations_Tree_Bh86 (Mu3, Same, 0.1, 0.5, Nodes, Order,
                                          Acc3);
         Assert (T.Kind = Ok and then Acc3 = Zero3,
                 "tree coincident with softening");
         T := Tr.Accelerations_Tree_Bh86 (Mu3, Same, 0.0, 0.5, Nodes, Order,
                                          Acc3);
         Assert (T.Kind = No_Value, "tree coincident");
         T := Tr.Accelerations_Tree_Bh86 (Mu1, [[0.0, 0.0, 0.0]], 0.1, Nan,
                                          Nodes, O1, Acc1);
         Assert (T.Kind = Invalid_Input and then T.State.Name = "theta",
                 "tree theta");
         T := Tr.Accelerations_Tree_Bh86 (Mu1, [[0.0, 0.0, 0.0]], -1.0, 0.5,
                                          Nodes, O1, Acc1);
         Assert (T.Kind = Invalid_Input and then T.State.Name = "softening",
                 "tree softening");
         T := Tr.Accelerations_Tree_Bh86 (Mu2, Two, 0.0, 0.5, Small, O2,
                                          Acc2);
         Assert (T.Kind = Invalid_Input and then T.State.Name = "nodes",
                 "tree nodes");
         T := Tr.Accelerations_Tree_Bh86 (Mu2, Two, 0.0, 0.5, Nodes, O1,
                                          Acc2);
         Assert (T.Kind = Invalid_Input and then T.State.Name = "order",
                 "tree order");
         T := Tr.Accelerations_Tree_Bh86 (Mu2, Two, 0.0, 0.5, Nodes, O2,
                                          Acc1);
         Assert (T.Kind = Invalid_Input and then T.State.Name = "acc",
                 "tree acc");
         --  Tiled.
         I := Ti.Accelerations_Tiled_Nhp07 (Mu2, Two, 0.0, 1, Acc2);
         Assert (I.Kind = Ok and then Acc2 (0) = [1.0, 0.0, 0.0]
                 and then Acc2 (1) = [-1.0, 0.0, 0.0], "tiled pair");
         I := Ti.Accelerations_Tiled_Nhp07 (Mu2, Two, 0.1, 0, Acc2);
         Assert (I.Kind = Invalid_Input and then I.State.Name = "tile",
                 "tiled tile");
         I := Ti.Accelerations_Tiled_Nhp07 (Mu3, Same, 0.0, 2, Acc3);
         Assert (I.Kind = No_Value, "tiled coincident");
         I := Ti.Accelerations_Tiled_Nhp07 (Mu3, Same, 0.1, 2, Acc3);
         Assert (I.Kind = Ok and then Acc3 = Zero3,
                 "tiled coincident with softening");
         I := Ti.Accelerations_Tiled_Nhp07 (No_M, No_P, 0.1, 4, No_A);
         Assert (I.Kind = Invalid_Input and then I.State.Name = "mu",
                 "tiled mu");
         I := Ti.Accelerations_Tiled_Nhp07 (Mu2, Two, -1.0, 1, Acc2);
         Assert (I.Kind = Invalid_Input and then I.State.Name = "softening",
                 "tiled softening");
         --  Units.
         for Bad of Bads loop
            Q := Un.Henon_Units_Hm86 (Bad, 1.0, 1.0);
            Assert (Q.Kind = Invalid_Input
                    and then Q.State.Name = "total_mass", "total_mass");
            Q := Un.Henon_Units_Hm86 (1.0, Bad, 1.0);
            Assert (Q.Kind = Invalid_Input
                    and then Q.State.Name = "virial_radius", "radius");
            Q := Un.Henon_Units_Hm86 (1.0, 1.0, Bad);
            Assert (Q.Kind = Invalid_Input and then Q.State.Name = "g", "g");
         end loop;
         Q := Un.To_Physical ((Length => 0.0, Mass => 1.0, Time => 1.0),
                              P, V);
         Assert (Q.Kind = Invalid_Input and then Q.State.Name = "length",
                 "length");
         Q := Un.From_Physical ((Length => 1.0, Mass => 1.0, Time => Nan),
                               P, V);
         Assert (Q.Kind = Invalid_Input and then Q.State.Name = "time",
                 "time");
         Q := Un.To_Physical ((Length => Real'Last, Mass => 1.0, Time => 1.0),
                              Big, V);
         Assert (Q.Kind = No_Value, "overflow");
         --  Two bodies at rest, not bound by the energy: both unbound.
         M := [1.0];
         Q := Un.To_Henon_Hm86 (M, P, V);
         Assert (Q.Kind = No_Value, "one body is not bound");
         declare
            Zero : R.Real_Array (0 .. 1) := [0.0, 0.0];
            Ps   : R.Vector_Array (0 .. 1) := Two;
            Vs   : R.Vector_Array (0 .. 1) := [others => [others => 0.0]];
         begin
            Q := Un.To_Henon_Hm86 (Zero, Ps, Vs);
            Assert (Q.Kind = Invalid_Input and then Q.State.Name = "mu",
                    "total mu 0");
         end;
      end Edge_Cases;

      procedure Check (Tree_Tol, Unit_Tol : Long_Float) is
      begin
         Tree_And_Tiled (Tree_Tol);
         Units_Replay (Unit_Tol);
         Units_Values;
         Edge_Cases;
      end Check;
   end Real_Checks;

   procedure Check is
      package Check_32 is new Real_Checks (Float);
      package Check_64 is new Real_Checks (Long_Float);
   begin
      Check_32.Check (1.0e-3, 1.0e-3);
      Check_64.Check (1.0e-12, 1.0e-12);
   end Check;
end Expansion_Checks;
