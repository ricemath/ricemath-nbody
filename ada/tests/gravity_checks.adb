with AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Composition;
with Ricemath_Nbody.Generic_Real.Leapfrog;
with Ricemath_Nbody.Generic_Real.Timescales;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;

package body Gravity_Checks is
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ricemath_Nbody;

   generic
      type Real is digits <>;
   package Real_Checks is
      procedure Check (Suffix : String);
   end Real_Checks;

   package body Real_Checks is
      package R is new Ricemath_Nbody.Generic_Real (Real);
      package G is new R.Gravity;
      package C is new R.Composition;
      package L is new R.Leapfrog;
      package T is new R.Timescales;
      use type R.Vector_Array;

      Systems : Table;
      Res     : Read_Result;
      Eps     : constant Long_Float := Long_Float (Real'Model_Epsilon);

      --  The state after a call: a flat list of values and the error text.
      type Outcome is record
         Values : R.Real_Array (0 .. 255) := [others => 0.0];
         Text   : String (1 .. 60) := [others => ' '];
         Last   : Natural := 0;
      end record;

      function Parse (Text : String) return R.Real_Array;
      procedure Note (O : in out Outcome; E : Error);
      procedure Run (Row : String; O : out Outcome);
      procedure Replay (Path : String);
      procedure Ported_Tests;
      procedure Leapfrog_Properties;
      procedure Timescale_Properties;
      procedure Compensation_Properties;

      function Parse (Text : String) return R.Real_Array is
         Count : Natural := 1;
         Start : Positive := Text'First;
      begin
         if Text = "-" then
            return [];
         end if;
         for Ch of Text loop
            if Ch = ',' then
               Count := Count + 1;
            end if;
         end loop;
         return Result : R.Real_Array (0 .. Count - 1) do
            Count := 0;
            for I in Text'Range loop
               if Text (I) = ',' or else I = Text'Last then
                  Result (Count) :=
                    Real
                      (Number
                         (Text
                            (Start .. (if Text (I) = ',' then I - 1 else I))));
                  Count := Count + 1;
                  Start := I + 1;
               end if;
            end loop;
         end return;
      end Parse;

      procedure Note (O : in out Outcome; E : Error) is
         Item : constant String :=
           (case E.Kind is
              when Ok            => "",
              when No_Value      => "NoValue",
              when Invalid_Input => "InvalidInput:" & E.Name);
      begin
         O.Last := Item'Length;
         O.Text (1 .. O.Last) := Item;
      end Note;

      procedure Run (Row : String; O : out Outcome) is
         Name  : constant String := Field (Row, 1);
         Label : constant String := Field (Row, 2);
         A     : constant R.Real_Array := Parse (Field (Row, 3));
         Vals  : R.Real_Array (0 .. 255) := [others => 0.0];
         Count : Natural := 0;
         N     : Natural := 0;
         Soft  : constant Real := (if A'Length = 0 then 0.0 else A (0));
      begin
         for Sys of Systems.Rows loop
            if Field (Sys, 1) = Field (Row, 4)
              or else (Field (Row, 4) = "circular"
                       and then Field (Sys, 1) = "kepler")
            then
               declare
                  P : constant R.Real_Array := Parse (Field (Sys, 3));
               begin
                  N := Natural'Value (Field (Sys, 2));
                  Count := P'Length;
                  Vals (0 .. Count - 1) := P;
               end;
            end if;
         end loop;
         declare
            Mu    : R.Real_Array (0 .. N - 1);
            Pos_N : constant Natural :=
              N - (if Label = "short_pos" and then N > 0 then 1 else 0);
            Vel_N : constant Natural :=
              N - (if Label = "short_vel" and then N > 0 then 1 else 0);
            Acc_N : constant Natural :=
              N - (if Label = "short_acc" and then N > 0 then 1 else 0);
            Pos   : R.Vector_Array (0 .. Pos_N - 1);
            Vel   : R.Vector_Array (0 .. Vel_N - 1);
            Acc   : R.Vector_Array (0 .. Acc_N - 1);
            Steps : Interfaces.Unsigned_32 := 0;
            Gr    : G.Result;
            Tr    : T.Result;
            Cr    : C.Result;
            Lr    : L.Result;
            Pc    : R.Vector_Array (0 .. N - 1) := [others => [others => 0.0]];
            Vc    : R.Vector_Array (0 .. N - 1) := [others => [others => 0.0]];
            Pn    : Natural := N;
            Vn    : Natural := N;
         begin
            for I in 0 .. N - 1 loop
               Mu (I) := Vals (7 * I);
            end loop;
            for I in Pos'Range loop
               Pos (I) :=
                 [Vals (7 * I + 1), Vals (7 * I + 2), Vals (7 * I + 3)];
            end loop;
            for I in Vel'Range loop
               Vel (I) :=
                 [Vals (7 * I + 4), Vals (7 * I + 5), Vals (7 * I + 6)];
            end loop;
            if Field (Row, 4) = "circular" then
               Mu (1) := 0.0;
               Vel (1) := [0.0, 1.0, 0.0];
            end if;
            if Label = "short_pos_c" then
               Pn := N - 1;
            end if;
            if Label = "short_vel_c" then
               Vn := N - 1;
            end if;
            if Label = "nan_pos_c" then
               Pc (0) (2) := Real (Number ("nan"));
            end if;
            if Label = "nan_vel_c" then
               Vc (0) (2) := Real (Number ("nan"));
            end if;
            if Label = "inf_pos_c" then
               Pc (0) (3) := Real (Number ("inf"));
            end if;
            if Label = "inf_vel_c" then
               Vc (0) (3) := Real (Number ("inf"));
            end if;
            if Name in "min_free_fall_time" | "min_crossing_time"
              | "hill_radius" | "virial_ratio"
            then
               if Name = "min_free_fall_time" then
                  Tr := T.Min_Free_Fall_Time (Mu, Pos);
               elsif Name = "min_crossing_time" then
                  Tr := T.Min_Crossing_Time (Pos, Vel);
               elsif Name = "hill_radius" then
                  Tr := T.Hill_Radius (A (0), A (1), A (2), A (3));
               else
                  Tr := T.Virial_Ratio (Mu, Pos, Vel, Soft);
               end if;
               Note (O, Tr.State);
               O.Values (0) := Tr.Value;
            elsif Name = "accelerations" then
               Gr := G.Accelerations (Mu, Pos, Soft, Acc);
               Note (O, Gr.State);
               for I in Acc'Range loop
                  O.Values (3 * I .. 3 * I + 2) := R.Real_Array (Acc (I));
               end loop;
            elsif Name = "energy" then
               Gr := G.Energy (Mu, Pos, Vel, Soft);
               Note (O, Gr.State);
               O.Values (0) := Gr.Value;
            else
               if A'Length > 2 and then A (2) >= 0.0 then
                  Steps := Interfaces.Unsigned_32 (Real'Floor (A (2)));
               end if;
               if Name = "leapfrog_kdk" then
                  Lr := L.Leapfrog_Kdk (Mu, Pos, Vel, Acc, Soft, A (1), Steps);
               elsif Name = "leapfrog_dkd" then
                  Lr := L.Leapfrog_Dkd (Mu, Pos, Vel, Acc, Soft, A (1), Steps);
               elsif Name = "leapfrog_kdk_compensated" then
                  Lr :=
                    L.Leapfrog_Kdk_Compensated
                      (Mu,
                       Pos,
                       Vel,
                       Acc,
                       Pc (0 .. Pn - 1),
                       Vc (0 .. Vn - 1),
                       Soft,
                       A (1),
                       Steps);
               elsif Name = "yoshida4" then
                  Cr := C.Yoshida4 (Mu, Pos, Vel, Acc, Soft, A (1), Steps);
               elsif Name = "triple_jump6" then
                  Cr := C.Triple_Jump6 (Mu, Pos, Vel, Acc, Soft, A (1), Steps);
               else
                  Cr := C.Triple_Jump8 (Mu, Pos, Vel, Acc, Soft, A (1), Steps);
               end if;
               if Name
                  in "leapfrog_kdk"
                   | "leapfrog_dkd"
                   | "leapfrog_kdk_compensated"
               then
                  Note (O, Lr.State);
               else
                  Note (O, Cr.State);
               end if;
               for I in 0 .. Natural'Min (Pos'Last, Vel'Last) loop
                  O.Values (6 * I .. 6 * I + 2) := R.Real_Array (Pos (I));
                  O.Values (6 * I + 3 .. 6 * I + 5) := R.Real_Array (Vel (I));
               end loop;
            end if;
         end;
      end Run;

      procedure Replay (Path : String) is
         Tab       : Table;
         Seen, Bad : Natural := 0;
      begin
         Read (Path, Tab, Res);
         Assert (Res.Ok, Text (Res));
         for Row of Tab.Rows loop
            if Field (Row, 1)
               in "min_free_fall_time" | "min_crossing_time"
                | "hill_radius" | "virial_ratio" | "accelerations"
                | "energy"
                | "leapfrog_kdk"
                | "leapfrog_dkd"
                | "leapfrog_kdk_compensated"
                | "yoshida4"
                | "triple_jump6"
                | "triple_jump8"
            then
               declare
                  O     : Outcome;
                  Err   : constant String := Field (Row, 6);
                  Label : constant String :=
                    Field (Row, 1) & ":" & Field (Row, 2);
               begin
                  Run (Row, O);
                  Seen := Seen + 1;
                  if Err /= "-" then
                     Bad := Bad + 1;
                     Assert (O.Text (1 .. O.Last) = Err, Label & " error");
                  else
                     Assert (O.Last = 0, Label & " " & O.Text (1 .. O.Last));
                     declare
                        Index  : constant Natural :=
                          Natural'Value (Field (Row, 5));
                        Oracle : constant Long_Float :=
                          Number (Field (Row, 7));
                        Scale  : constant Long_Float :=
                          Number (Field (Row, 8));
                        K      : constant Long_Float :=
                          Number (Field (Row, 9));
                        Y      : constant Long_Float :=
                          Long_Float (O.Values (Index));
                     begin
                        Assert (Within (Y, Oracle, Scale, K, Eps), Label);
                        if Field (Row, 10) /= "-" then
                           declare
                              X : constant Long_Float :=
                                Number (Field (Row, 10));
                           begin
                              --  Route X includes its oracle discrepancy,
                              --  as in tests/common/mod.rs.
                              Assert
                                (abs (Y - X)
                                 <= K * (Eps * Scale) + abs (X - Oracle),
                                 Label & " route X");
                           end;
                        end if;
                     end;
                  end if;
               end;
            end if;
         end loop;
         Assert
           ((Seen = 1124 and then Bad = 112)
            or else (Seen = 282 and then Bad = 18),
            Path & " row counts");
      end Replay;

      subtype Pair is R.Vector_Array (0 .. 1);
      type Bytes is array (1 .. 6 * Real'Size / 8) of Interfaces.Unsigned_8;
      function Bits is new Ada.Unchecked_Conversion (Pair, Bytes);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      P0         : constant R.Vector_Array :=
        [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
      V0         : constant R.Vector_Array :=
        [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
      Mu         : constant R.Real_Array := [1.0, 0.0];
      P, V, A, B : R.Vector_Array (0 .. 1);
      E          : L.Result;
      F          : G.Result;
      Nan        : constant Real := Real (Fixture_Reader.Number ("nan"));
      function Run
        (Dkd : Boolean; Dt : Real; N : L.Step_Count) return L.Result;
      function Run (Dkd : Boolean; Dt : Real; N : L.Step_Count) return L.Result
      is (if Dkd
          then L.Leapfrog_Dkd (Mu, P, V, A, 0.0, Dt, N)
          else L.Leapfrog_Kdk (Mu, P, V, A, 0.0, Dt, N));
      function Energy_Error (Dkd : Boolean; N : Positive) return Real;
      function Energy_Error (Dkd : Boolean; N : Positive) return Real is
         Mass             : constant R.Real_Array := [1.0, 0.5];
         Tau              : constant Long_Float := 6.283_185_307_179_586;
         Dt               : constant Real :=
           Real (Tau) * Math.Sqrt ((2.0 / 3.0)**3 / 1.5) / Real (N);
         Initial, Largest : Real;
      begin
         P := P0;
         V :=
           [[0.0, -Math.Sqrt (0.75) / 3.0, 0.0],
            [0.0, 2.0 * Math.Sqrt (0.75) / 3.0, 0.0]];
         Initial := G.Energy (Mass, P, V, 0.0).Value;
         Largest := 0.0;
         for I in 1 .. N loop
            E :=
              (if Dkd
               then L.Leapfrog_Dkd (Mass, P, V, A, 0.0, Dt, 1)
               else L.Leapfrog_Kdk (Mass, P, V, A, 0.0, Dt, 1));
            Assert (E.Kind = Ok, "energy step");
            Largest :=
              Real'Max
                (Largest,
                 abs ((G.Energy (Mass, P, V, 0.0).Value - Initial) / Initial));
         end loop;
         return Largest;
      end Energy_Error;
      procedure Workspace_Properties;
      procedure Workspace_Properties is
      begin
         P := P0;
         V := V0;
         E := Run (False, 0.01, 3);
         F := G.Accelerations (Mu, P, 0.0, B);
         Assert (F.Kind = Ok and then A = B, "KDK scratch");
         P := P0;
         V := V0;
         F :=
           G.Accelerations (Mu, [[0.0, 0.0, 0.0], [1.0, 0.005, 0.0]], 0.0, B);
         E := Run (True, 0.01, 1);
         Assert
           (F.Kind = Ok and then E.Kind = Ok and then A = B, "DKD midpoint");
      end Workspace_Properties;
      procedure Leapfrog_Properties is
      begin
         --  Given either splitting, when reversed, then the state returns.
         for Dkd in Boolean loop
            P := P0;
            V := V0;
            E := Run (Dkd, 0.01, 100);
            Assert (E.Kind = Ok, "forward");
            E := Run (Dkd, -0.01, 100);
            Assert (E.Kind = Ok, "reverse");
            for I in P'Range loop
               for J in 1 .. 3 loop
                  Assert
                    (abs (P (I) (J) - P0 (I) (J)) < 4096.0 * Real'Model_Epsilon
                     and then abs (V (I) (J) - V0 (I) (J))
                              < 4096.0 * Real'Model_Epsilon,
                     "reversal");
               end loop;
            end loop;
            --  Given zero steps or dt, when run, then state stays exact.
            for Zero_Steps in Boolean loop
               P := P0;
               V := V0;
               A := [others => [others => 42.0]];
               E :=
                 Run
                   (Dkd,
                    (if Zero_Steps then 0.01 else 0.0),
                    (if Zero_Steps then 0 else 100));
               Assert
                 (E.Kind = Ok
                  and then Bits (P) = Bits (P0)
                  and then Bits (V) = Bits (V0),
                  "zero bits");
               if Dkd and Zero_Steps then
                  Assert
                    (A = [[42.0, 42.0, 42.0], [42.0, 42.0, 42.0]],
                     "unused scratch");
               end if;
            end loop;
            P := P0;
            V := V0;
            A := [others => [others => 42.0]];
            E :=
              (if Dkd
               then L.Leapfrog_Dkd ([-1.0, 0.0], P, V, A, -1.0, Nan, 0)
               else L.Leapfrog_Kdk ([-1.0, 0.0], P, V, A, -1.0, Nan, 0));
            Assert
              (E.State.Name = "mu"
               and then P = P0
               and then V = V0
               and then A = [[42.0, 42.0, 42.0], [42.0, 42.0, 42.0]],
               "checks before mutation");
            P := [others => [others => 0.0]];
            V := P;
            E := Run (Dkd, 0.01, 1);
            Assert (E.Kind = No_Value, "collision");
            declare
               Coarse : constant Real := Energy_Error (Dkd, 200);
               Fine   : constant Real := Energy_Error (Dkd, 400);
            begin
               Assert (Coarse / Fine in 3.0 .. 5.0, "second order");
            end;
         end loop;
      end Leapfrog_Properties;

      --  Ports of the Rust tests of gravity.rs and composition.rs.
      procedure Ported_Tests is
         Mu    : constant R.Real_Array := [2.0, 3.0];
         Pos   : constant R.Vector_Array := [[0.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
         Acc   : R.Vector_Array (0 .. 1);
         Short : R.Vector_Array (0 .. 0);
         P2    : R.Vector_Array := Pos;
         V2    : R.Vector_Array := [[1.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
         Z     : constant R.Vector_Array := [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
         Step  : G.Result;
         Run   : C.Result;
      begin
         --  Given two bodies, when the field is built, then the third law
         --  holds with the exact values.
         Step := G.Accelerations (Mu, Pos, 0.0, Acc);
         Assert (Step.State.Kind = Ok, "third law call");
         Assert
           (Acc = [[0.0, 0.75, 0.0], [0.0, -0.5, 0.0]], "third law values");
         --  Given coincident bodies, then the field has no value.
         Assert
           (G.Accelerations (Mu, Z, 0.0, Acc).State.Kind = No_Value,
            "coincident");
         Assert
           (G.Accelerations (Mu, Pos, 0.0, Short).State.Kind = Invalid_Input
            and then G.Accelerations (Mu, Pos, 0.0, Short).State.Name = "acc",
            "short acc");
         Assert
           (G.Energy (Mu, Pos, Short, 0.0).State.Name = "vel", "short vel");
         Assert
           (G.Energy (Mu, Pos, Z, -1.0).State.Name = "softening",
            "negative softening");
         Assert
           (G.Energy ([1.0, 1.0], [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]], Z, 0.0)
              .Value
            = -0.5,
            "doc energy");
         --  Given zero dt, then the state keeps its bits.
         Run := C.Yoshida4 (Mu, P2, V2, Acc, 0.0, 0.0, 5);
         Assert (Run.State.Kind = Ok and then P2 = Pos, "zero dt");
         --  Given a free test body, then it coasts with its velocity.
         Run := C.Yoshida4 ([1.0, 0.0], P2, V2, Acc, 0.0, 0.125, 8);
         Assert (Run.State.Kind = Ok and then V2 (0) (1) = 1.0, "free body");
         Assert
           (C.Suzuki4 (Mu, P2, V2, Acc, -1.0, 0.1, 1).State.Name = "softening",
            "negative softening in composition");
         Assert
           (C.Suzuki6 (Mu, P2, V2, Acc, 0.0, 0.0, 1).State.Kind = Ok,
            "suzuki6 zero dt");
      end Ported_Tests;

      --  Given retained corrections, when split into calls, then KDK
      --  gives the same state and corrections as one call (Rust property).
      procedure Compensation_Properties is
         Q, W, Pc, Vc, Qc, Wc : R.Vector_Array (0 .. 1) :=
           [others => [others => 0.0]];
         Short : R.Vector_Array (0 .. 0) := [others => [others => 0.0]];
         Dt : constant Long_Float := 0.0001;
      begin
         P := P0;
         V := V0;
         Q := P;
         W := V;
         E := L.Leapfrog_Kdk_Compensated
           (Mu, P, V, A, Pc, Vc, 0.0, Real (Dt), 20);
         Assert (E.Kind = Ok, "compensated combined");
         for I in 1 .. 2 loop
            E := L.Leapfrog_Kdk_Compensated
              (Mu, Q, W, B, Qc, Wc, 0.0, Real (Dt), 10);
            Assert (E.Kind = Ok, "compensated split");
         end loop;
         Assert (P = Q and then V = W and then Pc = Qc and then Vc = Wc,
                 "split calls retain corrections");
         E := L.Leapfrog_Kdk_Compensated
           (Mu, P, V, A, Pc, Vc, 0.0, Real (Dt), 0);
         Assert (E.Kind = Ok and then P = Q and then V = W
                 and then Pc = Qc and then Vc = Wc, "zero corrections");
         E := L.Leapfrog_Kdk_Compensated
           (Mu, P, V, A, Short, Vc, 0.0, Real (Dt), 0);
         Assert (E.State.Name = "pos_c", "short correction");
         for Dkd in Boolean loop
            E := (if Dkd then
                    L.Leapfrog_Dkd (Mu, P, V, Short, 0.0, 0.01, 1)
                  else L.Leapfrog_Kdk (Mu, P, V, Short, 0.0, 0.01, 1));
            Assert (E.State.Name = "acc", "short leapfrog workspace");
            E := (if Dkd then
                    L.Leapfrog_Dkd (Mu, P, V, A, -1.0, Nan, 0)
                  else L.Leapfrog_Kdk (Mu, P, V, A, -1.0, Nan, 0));
            Assert (E.State.Name = "softening", "softening before dt");
            E := (if Dkd then
                    L.Leapfrog_Dkd (Mu, P, V, A, 0.0, Nan, 0)
                  else L.Leapfrog_Kdk (Mu, P, V, A, 0.0, Nan, 0));
            Assert (E.State.Name = "dt", "nonfinite dt");
         end loop;
      end Compensation_Properties;

      --  Given Rust scale and boundary cases, when both precisions run,
      --  then the scale laws, circular ratio and validation order hold.
      procedure Timescale_Properties is
         Q : T.Result;
         Mass : constant R.Real_Array := [1.0, 1.0, 3.0];
         X : constant R.Vector_Array :=
           [[-1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 3.0, 1.0]];
         Scaled : R.Vector_Array := X;
         One : constant R.Vector_Array := [[0.0, 0.0, 0.0]];
         Radius : constant Real := T.Hill_Radius (3.0, 0.5, 2.0, 7.0).Value;
      begin
         for I in Scaled'Range loop
            for J in 1 .. 3 loop
               Scaled (I) (J) := 4.0 * X (I) (J);
            end loop;
         end loop;
         Q := T.Min_Free_Fall_Time (Mass, Scaled);
         Assert (abs (Q.Value - 8.0 * T.Min_Free_Fall_Time (Mass, X).Value)
                 <= 4.0 * Real'Model_Epsilon * Q.Value, "free-fall scaling");
         Q := T.Virial_Ratio
           ([1.0, 1.0], X (0 .. 1),
            [[0.0, -0.5, 0.0], [0.0, 0.5, 0.0]], 0.0);
         Assert (abs (Q.Value - 1.0) <= 4.0 * Real'Model_Epsilon,
                 "circular ratio");
         Q := T.Hill_Radius (24.0, 0.5, 2.0, 7.0);
         Assert (abs (Q.Value - 8.0 * Radius)
                 <= 8.0 * Real'Model_Epsilon * Q.Value, "axis scaling");
         Q := T.Hill_Radius (3.0, 0.5, 16.0, 7.0);
         Assert (abs (Q.Value - 2.0 * Radius)
                 <= 8.0 * Real'Model_Epsilon * Q.Value, "mass scaling");
         Assert (T.Min_Free_Fall_Time ([1.0], One).Kind = No_Value,
                 "single free-fall");
         Assert (T.Min_Crossing_Time (One, One).Kind = No_Value,
                 "single crossing");
         Assert (T.Min_Crossing_Time ([], []).State.Name = "pos", "empty");
         Assert (T.Min_Free_Fall_Time ([], []).State.Name = "mu", "mass");
         Assert (T.Virial_Ratio ([1.0], One, [], -1.0).State.Name = "vel",
                 "velocity before softening");
         Assert (T.Hill_Radius (Nan, Nan, -1.0, 0.0).State.Name = "a",
                 "axis first");
         Assert (T.Hill_Radius (1.0, 1.0, 1.0, 1.0).State.Name = "e",
                 "eccentricity boundary");
         Q := T.Min_Crossing_Time
           ([[2.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]);
         Assert (Q.Kind = Ok and then Q.Value = 0.0, "zero separation");
      end Timescale_Properties;

      procedure Check (Suffix : String) is
      begin
         Read ("tests/fixtures/systems.tsv", Systems, Res);
         Assert (Res.Ok, Text (Res));
         Replay ("tests/fixtures/cases" & Suffix);
         Replay ("tests/data/leapfrog_compensated" & Suffix);
         Ported_Tests;
         Leapfrog_Properties;
         Workspace_Properties;
         Timescale_Properties;
         Compensation_Properties;
      end Check;
   end Real_Checks;

   package Check_32 is new Real_Checks (Float);
   package Check_64 is new Real_Checks (Long_Float);

   procedure Check is
   begin
      --  Given generated gravity and composition rows, when both precisions
      --  run, then every oracle, route and named error passes its bound.
      Check_32.Check ("_f32.tsv");
      Check_64.Check (".tsv");
   end Check;
end Gravity_Checks;
