with AUnit.Assertions;
with Fixture_Reader;
with Orbit_Checks;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Jacobi;

package body Jacobi_Checks is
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
      package J is new R.Jacobi;
      use type R.Vector_Array;
      use type R.Vector_3;
      subtype Line is String (1 .. 60);

      Systems : Table;
      Res     : Read_Result;
      Eps     : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Tol     : constant Real :=
        (if Real'Digits = Float'Digits
         then 500.0 * Real'Model_Epsilon
         else 1.0E-13);

      Mu    : constant R.Real_Array := [1.0, 0.1, 0.01, 1.0E-4];
      Pos   : constant R.Vector_Array :=
        [[0.0, 0.0, 0.0], [1.0, 0.1, 0.0], [-3.0, 0.5, 0.2], [0.0, 7.0, -1.0]];
      Vel   : constant R.Vector_Array :=
        [[0.2, -0.1, 0.3],
         [-1.0, 2.0, 0.1],
         [0.5, -0.4, 1.2],
         [-0.2, 0.7, -0.6]];
      Zero4 : constant R.Vector_Array (0 .. 3) := [others => [others => 0.0]];

      function Parse (Text : String) return R.Real_Array;
      function Close (A, B : R.Vector_Array) return Boolean;
      procedure Replay (Path : String);
      procedure Ported_Tests;
      procedure Ported_Errors;
      procedure Ported_Kepler;
      procedure Kinetic_Energy;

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

      function Close (A, B : R.Vector_Array) return Boolean is
         Scale : Real := 0.0;
      begin
         for Item of B loop
            for X of Item loop
               Scale := Real'Max (Scale, abs X);
            end loop;
         end loop;
         for I in A'Range loop
            for C in 1 .. 3 loop
               if abs (A (I) (C) - B (I) (C)) > Tol * Scale then
                  return False;
               end if;
            end loop;
         end loop;
         return True;
      end Close;

      --  Replays one row: returns the error text and the flat values.
      procedure Run
        (Row    : String;
         Text   : out Line;
         Last   : out Natural;
         Values : out R.Real_Array);
      procedure Run
        (Row    : String;
         Text   : out Line;
         Last   : out Natural;
         Values : out R.Real_Array)
      is
         Label : constant String := Field (Row, 2);
         Vals  : R.Real_Array (0 .. 255) := [others => 0.0];
         N     : Natural := 0;
      begin
         Values := [others => 0.0];
         for Sys of Systems.Rows loop
            if Field (Sys, 1) = Field (Row, 4) then
               declare
                  P : constant R.Real_Array := Parse (Field (Sys, 3));
               begin
                  N := Natural'Value (Field (Sys, 2));
                  Vals (0 .. P'Length - 1) := P;
               end;
            end if;
         end loop;
         declare
            Mu_In : R.Real_Array (0 .. N - 1);
            Pos_N : constant Natural :=
              N - (if Label = "short_pos" and then N > 0 then 1 else 0);
            Vel_N : constant Natural :=
              N - (if Label = "short_vel" and then N > 0 then 1 else 0);
            Out_N : constant Natural :=
              N - (if Label = "short_out" and then N > 0 then 1 else 0);
            P_In  : R.Vector_Array (0 .. Pos_N - 1);
            V_In  : R.Vector_Array (0 .. Vel_N - 1);
            P_Out : R.Vector_Array (0 .. Out_N - 1);
            V_Out : R.Vector_Array (0 .. N - 1);
            Res_J : J.Result;
         begin
            for I in 0 .. N - 1 loop
               Mu_In (I) := Vals (7 * I);
            end loop;
            for I in P_In'Range loop
               P_In (I) :=
                 [Vals (7 * I + 1), Vals (7 * I + 2), Vals (7 * I + 3)];
            end loop;
            for I in V_In'Range loop
               V_In (I) :=
                 [Vals (7 * I + 4), Vals (7 * I + 5), Vals (7 * I + 6)];
            end loop;
            P_Out := [others => [others => 0.0]];
            V_Out := [others => [others => 0.0]];
            if Field (Row, 1) = "to_jacobi" then
               Res_J := J.To_Jacobi (Mu_In, P_In, V_In, P_Out, V_Out);
            else
               Res_J := J.From_Jacobi (Mu_In, P_In, V_In, P_Out, V_Out);
            end if;
            Last := 0;
            case Res_J.Kind is
               when Ok            =>
                  null;

               when No_Value      =>
                  Text (1 .. 7) := "NoValue";
                  Last := 7;

               when Invalid_Input =>
                  Last := 13 + Res_J.State.Name'Length;
                  Text (1 .. Last) := "InvalidInput:" & Res_J.State.Name;
            end case;
            for I in P_Out'Range loop
               Values (6 * I .. 6 * I + 2) := R.Real_Array (P_Out (I));
            end loop;
            for I in V_Out'Range loop
               Values (6 * I + 3 .. 6 * I + 5) := R.Real_Array (V_Out (I));
            end loop;
         end;
      end Run;

      procedure Replay (Path : String) is
         Tab       : Table;
         Seen, Bad : Natural := 0;
      begin
         Read (Path, Tab, Res);
         Assert (Res.Ok, Text (Res));
         for Row of Tab.Rows loop
            if Field (Row, 1) in "to_jacobi" | "from_jacobi" then
               declare
                  Txt    : Line := [others => ' '];
                  Last   : Natural;
                  Values : R.Real_Array (0 .. 255);
                  Err    : constant String := Field (Row, 6);
                  Label  : constant String :=
                    Field (Row, 1) & ":" & Field (Row, 2);
               begin
                  Run (Row, Txt, Last, Values);
                  Seen := Seen + 1;
                  if Err /= "-" then
                     Bad := Bad + 1;
                     Assert (Txt (1 .. Last) = Err, Label & " error");
                  else
                     Assert (Last = 0, Label & " " & Txt (1 .. Last));
                     declare
                        Oracle : constant Long_Float :=
                          Number (Field (Row, 7));
                        Scale  : constant Long_Float :=
                          Number (Field (Row, 8));
                        K      : constant Long_Float :=
                          Number (Field (Row, 9));
                        Y      : constant Long_Float :=
                          Long_Float (Values (Natural'Value (Field (Row, 5))));
                     begin
                        Assert (Within (Y, Oracle, Scale, K, Eps), Label);
                        if Field (Row, 10) /= "-" then
                           declare
                              X : constant Long_Float :=
                                Number (Field (Row, 10));
                           begin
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
         Assert (Seen = 244 and then Bad = 16, Path & " row counts");
      end Replay;

      --  Ports of round_trip, center_of_mass, two_body_difference_bits,
      --  single_body_and_test_particle.
      procedure Ported_Tests is
         P, V, Q, W : R.Vector_Array (0 .. 3) := Zero4;
         Mass       : Real := 0.0;
         Cm         : Real;
         Mu2        : constant R.Real_Array := [2.0, 0.5];
         Pos2       : constant R.Vector_Array :=
           [[1.0, -2.0, 0.5], [3.0, 0.25, -4.0]];
         Vel2       : constant R.Vector_Array :=
           [[-1.0, 0.5, 2.0], [0.25, -3.0, 4.0]];
         P2, V2     : R.Vector_Array (0 .. 1) := Zero4 (0 .. 1);
      begin
         --  Given a hierarchical system, when mapped both ways, then the
         --  input returns.
         Assert (J.To_Jacobi (Mu, Pos, Vel, P, V).Kind = Ok, "to");
         Assert (J.From_Jacobi (Mu, P, V, Q, W).Kind = Ok, "from");
         Assert (Close (Q, Pos) and then Close (W, Vel), "round trip");
         --  Coordinate zero is the mass-weighted center.
         for M of Mu loop
            Mass := Mass + M;
         end loop;
         for C in 1 .. 3 loop
            Cm := 0.0;
            for I in Mu'Range loop
               Cm := Cm + Mu (I) * Pos (I) (C);
            end loop;
            Cm := Cm / Mass;
            Assert (abs (P (0) (C) - Cm) <= Tol * abs Cm, "center");
         end loop;
         --  Two bodies: coordinate one is exactly the difference.
         Assert (J.To_Jacobi (Mu2, Pos2, Vel2, P2, V2).Kind = Ok, "two body");
         for C in 1 .. 3 loop
            Assert (P2 (1) (C) = Pos2 (1) (C) - Pos2 (0) (C), "diff pos");
            Assert (V2 (1) (C) = Vel2 (1) (C) - Vel2 (0) (C), "diff vel");
         end loop;
         --  One body, and a massless second body, come back unchanged.
         declare
            One_P, One_V, One_Q, One_W : R.Vector_Array (0 .. 0);
            Two_P, Two_V, Two_Q, Two_W : R.Vector_Array (0 .. 1);
         begin
            Assert
              (J.To_Jacobi ([2.0], Pos (0 .. 0), Vel (0 .. 0), One_P, One_V)
                 .Kind
               = Ok
               and then J.From_Jacobi ([2.0], One_P, One_V, One_Q, One_W).Kind
                        = Ok
               and then One_Q = Pos (0 .. 0)
               and then One_W = Vel (0 .. 0),
               "single body");
            Assert
              (J.To_Jacobi
                 ([2.0, 0.0], Pos (0 .. 1), Vel (0 .. 1), Two_P, Two_V)
                 .Kind
               = Ok
               and then J.From_Jacobi ([2.0, 0.0], Two_P, Two_V, Two_Q, Two_W)
                          .Kind
                        = Ok
               and then (if Real'Digits = Float'Digits
                         then
                           Close (Two_Q, Pos (0 .. 1))
                           and then Close (Two_W, Vel (0 .. 1))
                         else
                           Two_Q = Pos (0 .. 1) and then Two_W = Vel (0 .. 1)),
               "test particle");
         end;
      end Ported_Tests;

      --  Ports of zero_first_mass, validation_order_and_output_lengths and
      --  arithmetic_overflow.
      function Call
        (Forward      : Boolean;
         Mu_In        : R.Real_Array;
         P_In, V_In   : R.Vector_Array;
         Out_P, Out_V : in out R.Vector_Array) return J.Result;
      function Call
        (Forward      : Boolean;
         Mu_In        : R.Real_Array;
         P_In, V_In   : R.Vector_Array;
         Out_P, Out_V : in out R.Vector_Array) return J.Result
      is (if Forward
          then J.To_Jacobi (Mu_In, P_In, V_In, Out_P, Out_V)
          else J.From_Jacobi (Mu_In, P_In, V_In, Out_P, Out_V));

      procedure Ported_Errors is
         Nine    : constant R.Vector_Array (0 .. 1) :=
           [others => [9.0, 9.0, 9.0]];
         Eight   : constant R.Vector_Array (0 .. 1) :=
           [others => [8.0, 8.0, 8.0]];
         P       : R.Vector_Array (0 .. 1);
         V       : R.Vector_Array (0 .. 1);
         Empty   : constant R.Vector_Array (1 .. 0) := [];
         Short_P : R.Vector_Array (1 .. 0);
         Short_V : R.Vector_Array (1 .. 0);
         Inf     : constant Real := Real (Number ("inf"));
         Valid   : constant R.Vector_Array (0 .. 1) :=
           [others => [0.0, 0.0, 0.0]];
         Bad     : constant R.Vector_Array (0 .. 1) :=
           [others => [Inf - Inf, 0.0, 0.0]];
         Two     : constant R.Real_Array := [1.0, 0.0];
         Big     : constant R.Vector_Array (0 .. 1) :=
           [[Real'Last, 0.0, 0.0], [-Real'Last, 0.0, 0.0]];
         No_Mu   : constant R.Real_Array (1 .. 0) := [];
      begin
         for Forward in Boolean loop
            P := Nine;
            V := Eight;
            Assert
              (Call (Forward, [0.0, 1.0], Empty, Empty, P, V).State.Name
               = "mu",
               "zero first mass");
            Assert
              (Call (Forward, No_Mu, Bad, Bad, P, V).State.Name = "mu",
               "empty mu");
            Assert
              (Call (Forward, Two, Bad, Bad, P, V).State.Name = "pos", "pos");
            Assert
              (Call (Forward, Two, Valid, Bad, P, V).State.Name = "vel",
               "vel");
            Assert
              (Call (Forward, Two, Valid, Valid, Short_P, Short_V).State.Name
               = "out_pos",
               "out_pos");
            Assert
              (Call (Forward, Two, Valid, Valid, P, Short_V).State.Name
               = "out_vel",
               "out_vel");
            Assert (P = Nine and then V = Eight, "outputs unchanged");
            --  Valid inputs that overflow have no finite value.
            Assert
              (Call (Forward, [Real'Last, Real'Last], Valid, Valid, P, V).Kind
               = No_Value,
               "mass overflow");
            Assert
              (Call (Forward, [1.0, 1.0], Big, Valid, P, V).Kind = No_Value,
               "coordinate overflow");
         end loop;
      end Ported_Errors;

      --  Given hierarchical velocities, when transformed, then reduced
      --  masses preserve kinetic energy and entry zero is the velocity center.
      procedure Kinetic_Energy is
         P, W                        : R.Vector_Array (0 .. 3) := Zero4;
         Mass, Body_E, Jacobi_E, Sum : Real := 0.0;
      begin
         Assert (J.To_Jacobi (Mu, Pos, Vel, P, W).Kind = Ok, "kinetic map");
         for I in Mu'Range loop
            Mass := Mass + Mu (I);
            for C in 1 .. 3 loop
               Body_E := Body_E + Mu (I) * Vel (I) (C) * Vel (I) (C) / 2.0;
            end loop;
         end loop;
         for C in 1 .. 3 loop
            Sum := 0.0;
            for I in Mu'Range loop
               Sum := Sum + Mu (I) * Vel (I) (C);
            end loop;
            Assert
              (abs (W (0) (C) - Sum / Mass) <= Tol * abs (Sum / Mass),
               "velocity center");
            Jacobi_E := Jacobi_E + Mass * W (0) (C) * W (0) (C) / 2.0;
         end loop;
         Mass := Mu (0);
         for I in 1 .. 3 loop
            for C in 1 .. 3 loop
               Jacobi_E :=
                 Jacobi_E
                 + (Mu (I) * Mass / (Mass + Mu (I)))
                   * W (I) (C)
                   * W (I) (C)
                   / 2.0;
            end loop;
            Mass := Mass + Mu (I);
         end loop;
         Assert
           (abs (Body_E - Jacobi_E) <= Tol * abs Body_E, "kinetic energy");
      end Kinetic_Energy;

      --  Kepler_Drift and Wisdom_Holman: checks, order and exact cases.
      procedure Ported_Kepler is
         Unit_X      : constant R.Vector_3 := [1.0, 0.0, 0.0];
         Unit_Y      : constant R.Vector_3 := [0.0, 1.0, 0.0];
         Zero        : constant R.Vector_3 := [0.0, 0.0, 0.0];
         D           : J.Drift_Result;
         Half_Pi     : constant Real := 1.5707963267948966;
         M2          : constant R.Real_Array := [1.0, 1.0E-3];
         P           : R.Vector_Array (0 .. 1) :=
           [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
         V           : R.Vector_Array (0 .. 1) :=
           [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
         Acc, Jp, Jv : R.Vector_Array (0 .. 1) := Zero4 (0 .. 1);
         Short       : R.Vector_Array (0 .. 0);
         Start       : constant R.Vector_Array := P;
      begin
         --  Given a circular orbit, when drifted a quarter turn, then the
         --  body is at (0, 1, 0).
         D := J.Kepler_Drift (1.0, Unit_X, Unit_Y, Half_Pi);
         Assert (D.Kind = Ok, "kepler ok");
         Assert
           (abs D.Pos (1) < 1.0E3 * Tol
            and then abs (D.Pos (2) - 1.0) < 1.0E3 * Tol,
            "quarter turn position");
         --  Zero dt keeps the bits.
         D := J.Kepler_Drift (1.0, Unit_X, Unit_Y, 0.0);
         Assert (D.Pos = Unit_X and then D.Vel = Unit_Y, "zero dt");
         --  Check order: gm, pos, vel, dt.
         Assert
           (J.Kepler_Drift (0.0, Zero, Unit_Y, 1.0).State.Name = "gm", "gm");
         Assert
           (J.Kepler_Drift (1.0, Zero, Unit_Y, 1.0).State.Name = "pos", "pos");
         Assert
           (J.Kepler_Drift
              (1.0, Unit_X, [0.0, Real (Number ("nan")), 0.0], 1.0)
              .State
              .Name
            = "vel",
            "vel");
         Assert
           (J.Kepler_Drift (1.0, Unit_X, Unit_Y, Real (Number ("inf")))
              .State
              .Name
            = "dt",
            "dt");
         --  Wisdom_Holman: error order, zero steps keeps the state.
         Assert
           (J.Wisdom_Holman (M2, P, V, Short, Jp, Jv, 0.1, 1).State.Name
            = "acc",
            "acc length");
         Assert
           (J.Wisdom_Holman ([0.0, 1.0], P, V, Acc, Jp, Jv, 0.1, 1).State.Name
            = "mu",
            "first mass");
         Assert
           (J.Wisdom_Holman (M2, P, V, Acc, Jp, Jv, 0.1, 0).Kind = Ok
            and then P = Start,
            "zero steps");
         --  One step of a near-circular pair stays close to the Kepler result.
         Assert
           (J.Wisdom_Holman (M2, P, V, Acc, Jp, Jv, 0.01, 10).Kind = Ok,
            "steps");
         Assert
           (abs (P (1) (1) - 0.995) < 0.01
            and then abs (P (1) (2) - 0.1) < 0.01,
            "orbit after t=0.1");
      end Ported_Kepler;

      procedure Check (Suffix : String) is
      begin
         Read ("tests/fixtures/systems.tsv", Systems, Res);
         Assert (Res.Ok, Text (Res));
         Replay ("tests/fixtures/cases" & Suffix);
         Ported_Tests;
         Ported_Errors;
         Kinetic_Energy;
         Ported_Kepler;
      end Check;
   end Real_Checks;

   package Check_32 is new Real_Checks (Float);
   package Check_64 is new Real_Checks (Long_Float);

   procedure Check is
   begin
      --  Given generated Jacobi rows, when both precisions run, then every
      --  oracle, route and named error passes its bound.
      Orbit_Checks.Check;
      Check_32.Check ("_f32.tsv");
      Check_64.Check (".tsv");
   end Check;
end Jacobi_Checks;
