with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Vector;
with Ricemath_Nbody.Generic_Real.Encounter;

package body Encounter_Checks is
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
      package V is new R.Vector;
      package E is new R.Encounter;
      type Numbers is array (Natural range <>) of Real;
      Systems : Table;
      Res     : Read_Result;
      Eps     : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Z       : constant R.Vector_3 := [others => 0.0];
      function Parse (Text : String) return Numbers;
      function Positions (Name : String) return R.Vector_Array;
      function Run (Row : String) return E.Result;
      procedure Paths (Row : String; Got : E.Result);
      procedure Replay (Path : String; Expected, Errors : Natural);
      procedure Geometry;
      procedure Properties;
      procedure Weights;
      function Parse (Text : String) return Numbers is
         Count : Natural := 1;
         Start : Positive := Text'First;
      begin
         if Text = "-" then
            return [];
         end if;
         for C of Text loop
            if C = ',' then
               Count := Count + 1;
            end if;
         end loop;
         return Result : Numbers (0 .. Count - 1) do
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
      function Vec (A : Numbers; I : Natural) return R.Vector_3
      is ([A (I), A (I + 1), A (I + 2)]);
      function Positions (Name : String) return R.Vector_Array is
      begin
         for Row of Systems.Rows loop
            if Field (Row, 1) = Name then
               declare
                  A : constant Numbers := Parse (Field (Row, 3));
                  N : constant Natural := Natural'Value (Field (Row, 2));
               begin
                  return P : R.Vector_Array (1 .. N) do
                     for I in P'Range loop
                        P (I) := Vec (A, (I - 1) * 7 + 1);
                     end loop;
                  end return;
               end;
            end if;
         end loop;
         Assert (False, "missing system " & Name);
         return [];
      end Positions;
      function Run (Row : String) return E.Result is
         Name : constant String := Field (Row, 1);
         A    : constant Numbers := Parse (Field (Row, 3));
      begin
         if Name = "closest_pair" then
            return E.Closest_Pair (Positions (Field (Row, 4)));
         elsif Name = "linear_closest_approach" then
            return
              E.Linear_Closest_Approach
                (Vec (A, 0), Vec (A, 3), Vec (A, 6), Vec (A, 9), A (12));
         elsif Name = "linear_collision_time" then
            return
              E.Linear_Collision_Time
                (Vec (A, 0),
                 Vec (A, 3),
                 Vec (A, 6),
                 Vec (A, 9),
                 A (12),
                 A (13));
         elsif Name = "merge_pair" then
            return
              E.Merge_Pair
                (A (0),
                 Vec (A, 1),
                 Vec (A, 4),
                 A (7),
                 Vec (A, 8),
                 Vec (A, 11));
         elsif Name = "changeover_weight" then
            return E.Changeover_Weight (A (0), A (1));
         elsif Name = "changeover_weight_derivative" then
            return E.Changeover_Weight_Derivative (A (0), A (1));
         else
            return E.Mutual_Hill_Radius (A (0), A (1), A (2), A (3), A (4));
         end if;
      end Run;
      procedure Paths (Row : String; Got : E.Result) is
         A             : constant Numbers := Parse (Field (Row, 3));
         Swapped       : constant E.Result :=
           E.Linear_Closest_Approach
             (Vec (A, 6), Vec (A, 9), Vec (A, 0), Vec (A, 3), A (12));
         Start, Finish : Long_Float := 0.0;
      begin
         Assert (Swapped.State.Kind = Ok, "swapped paths");
         for I in 0 .. 1 loop
            Assert
              (abs (Got.Values (I) - Swapped.Values (I))
               <= Real (4.0 * Eps) * abs Got.Values (I),
               "path exchange");
         end loop;
         Assert
           (Got.Values (0) >= 0.0 and then Got.Values (0) <= A (12),
            "clamped time");
         for I in 0 .. 2 loop
            declare
               D : constant Long_Float :=
                 Long_Float (A (I + 6)) - Long_Float (A (I));
               F : constant Long_Float :=
                 D
                 + Long_Float (A (12))
                   * (Long_Float (A (I + 9)) - Long_Float (A (I + 3)));
            begin
               Start := Start + D * D;
               Finish := Finish + F * F;
            end;
         end loop;
         Assert
           (Long_Float (Got.Values (1))**2
            <= Long_Float'Min (Start, Finish) * (1.0 + 8.0 * Eps),
            "endpoints");
      end Paths;
      procedure Numeric_Check
        (Row   : String;
         Got   : E.Result;
         O     : Positive;
         Index : Natural;
         Label : String);
      procedure Numeric_Check
        (Row   : String;
         Got   : E.Result;
         O     : Positive;
         Index : Natural;
         Label : String)
      is
         Oracle : constant Long_Float := Number (Field (Row, O));
         Scale  : constant Long_Float :=
           (if Field_Count (Row) = 5
            then Long_Float'Max (1.0, abs Oracle)
            else Number (Field (Row, O + 1)));
         K      : constant Long_Float :=
           (if Field_Count (Row) = 5
            then 4.0
            else Number (Field (Row, O + 2)));
         Y      : constant Long_Float := Long_Float (Got.Values (Index));
      begin
         Assert
           (Got.Present and then Within (Y, Oracle, Scale, K, Eps), Label);
         if Field_Count (Row) /= 5 and then Field (Row, O + 3) /= "-" then
            Assert
              (Within (Y, Number (Field (Row, O + 3)), Scale, K, Eps),
               Label & " route X");
         end if;
      end Numeric_Check;
      procedure Replay (Path : String; Expected, Errors : Natural) is
         Tab       : Table;
         Seen, Bad : Natural := 0;
      begin
         Read (Path, Tab, Res);
         Assert (Res.Ok, Text (Res));
         for Row of Tab.Rows loop
            if Field (Row, 1)
               in "closest_pair"
                | "linear_closest_approach"
                | "linear_collision_time"
                | "merge_pair"
                | "changeover_weight"
                | "changeover_weight_derivative"
                | "mutual_hill_radius"
            then
               declare
                  Got   : constant E.Result := Run (Row);
                  Wide  : constant Boolean := Field_Count (Row) = 10;
                  Err   : constant String :=
                    Field (Row, (if Wide then 6 else 4));
                  O     : constant Positive := (if Wide then 7 else 5);
                  Index : constant Natural :=
                    (if Wide then Natural'Value (Field (Row, 5)) else 0);
                  Label : constant String :=
                    Field (Row, 1) & ":" & Field (Row, 2);
               begin
                  Seen := Seen + 1;
                  if Err /= "-" then
                     Bad := Bad + 1;
                     Assert
                       ((if Err = "NoValue"
                         then Got.State.Kind = No_Value
                         else
                           Got.State.Kind = Invalid_Input
                           and then "InvalidInput:" & Got.State.Name = Err),
                        Label);
                  else
                     Assert
                       (Got.State.Kind = Ok, Label & " " & Text (Got.State));
                     if Field (Row, O) = "none" then
                        Assert (not Got.Present, Label & " absent contact");
                     else
                        Numeric_Check (Row, Got, O, Index, Label);
                     end if;
                     if Field (Row, 1) = "linear_closest_approach" then
                        Paths (Row, Got);
                     end if;
                  end if;
               end;
            end if;
         end loop;
         Assert (Seen = Expected and then Bad = Errors, Path & " row counts");
      end Replay;
      procedure Geometry is
         P     : constant R.Vector_Array :=
           [Z, [2.0, 0.0, 0.0], [1.0, 0.0, 0.0], [3.0, 0.0, 0.0]];
         Pair  : constant E.Result := E.Closest_Pair (P);
         Ties  : constant E.Result := E.Closest_Pair ([Z, Z, Z]);
         Near  : constant E.Result :=
           E.Linear_Closest_Approach
             (Z,
              Z,
              [1.0, Real (Long_Float'(1.0E-8)), 0.0],
              [-1.0, 0.0, 0.0],
              2.0);
         A     : constant R.Vector_3 := [0.25, -0.5, 1.0];
         B     : constant R.Vector_3 := [3.0, 2.0, -1.0];
         U     : constant R.Vector_3 := [0.5, 0.25, -1.0];
         W     : constant R.Vector_3 := [-1.0, -0.5, 0.25];
         Shift : constant R.Vector_3 := [1024.0, 0.0, 0.0];
         Old   : constant E.Result :=
           E.Linear_Closest_Approach (A, U, B, W, 4.0);
         Moved : constant E.Result :=
           E.Linear_Closest_Approach
             (V.Add (A, Shift), U, V.Add (B, Shift), W, 4.0);
         P1    : constant E.Result := E.Closest_Pair ([A, B, [1.0, 2.0, 3.0]]);
         P2    : constant E.Result :=
           E.Closest_Pair
             ([V.Add (A, Shift), V.Add (B, Shift), [1025.0, 2.0, 3.0]]);
      begin
         Assert
           (Pair.First = 0
            and then Pair.Second = 2
            and then Pair.Values (2) = 1.0,
            "first equal distance pair");
         Assert
           (Ties.First = 0
            and then Ties.Second = 1
            and then Ties.Values (2) = 0.0,
            "coincident ties");
         Assert
           (Near.Values (0) = 1.0
            and then abs (Near.Values (1) - Real (Long_Float'(1.0E-8)))
                     <= Real (Eps) * Real (Long_Float'(1.0E-8)),
            "near miss");
         for I in 0 .. 1 loop
            Assert (Old.Values (I) = Moved.Values (I), "translated paths");
         end loop;
         Assert
           (P1.First = P2.First
            and then P1.Second = P2.Second
            and then P1.Values (2) = P2.Values (2),
            "translated pair");
      end Geometry;
      --  Given Rust property cases, when both precisions run, then closed
      --  contact intervals, conservation, and smooth transition rules hold.
      procedure Properties is
         Tol     : constant Real := Real (8.0 * Eps);
         A       : constant R.Vector_3 := [0.0, 1.0, 0.0];
         B       : constant R.Vector_3 := [2.0, 0.0, 1.0];
         U       : constant R.Vector_3 := [0.5, 0.0, 0.0];
         W       : constant R.Vector_3 := [0.0, -0.5, 0.0];
         M       : constant E.Result := E.Merge_Pair (1.0, A, U, 3.0, B, W);
         S       : constant E.Result := E.Merge_Pair (3.0, B, W, 1.0, A, U);
         Single  : constant E.Result := E.Merge_Pair (1.0, A, U, 0.0, B, W);
         Bad     : constant E.Result := E.Merge_Pair (0.0, Z, Z, 0.0, Z, Z);
         Tangent : constant E.Result :=
           E.Linear_Collision_Time
             (Z, Z, [3.0, 4.0, 0.0], [-1.0, 0.0, 0.0], 4.0, 3.0);
         Point   : constant E.Result :=
           E.Linear_Collision_Time
             (Z, Z, [2.0, 0.0, 0.0], [-1.0, 0.0, 0.0], 0.0, 2.0);
         Touch   : constant E.Result :=
           E.Linear_Collision_Time (Z, Z, [1.0, 0.0, 0.0], Z, 1.0, 0.0);
         Round   : constant E.Result :=
           E.Linear_Collision_Time
             ([-3.0, 1.0, 0.0], [1.0, 0.0, 0.0], Z, Z, 1.0, 12.0);
         Near    : constant E.Result :=
           E.Linear_Collision_Time
             ([-3.0, 1.0, 0.0], [1.0, 0.0, 0.0], Z, Z, 0.99609375, 12.0);
         F8      : constant E.Result :=
           E.Linear_Collision_Time
             ([-2.0, 1.0, 0.0], [1.0, 0.0, 0.0], Z, Z, 1.0, 4.0);
      begin
         Assert
           (Round.Present and then abs (Round.Values (0) - 3.0) <= 1.0E-6,
            "finding F3: touch with a rounded start distance");
         Assert (not Near.Present, "near miss gives no collision");
         Assert
           (F8.Present and then F8.Values (0) = 2.0,
            "finding F8: bodies that only touch collide");
         Assert (Bad.State.Kind = No_Value, "zero combined mass");
         Assert
           (Tangent.Present and then Tangent.Values (0) = 3.0,
            "tangent at interval end");
         Assert
           (Point.Present and then Point.Values (0) = 2.0,
            "zero radius at interval end");
         Assert
           (Touch.Present and then Touch.Values (0) = 0.0,
            "contact at zero duration");
         Assert (M.Values (0) = 4.0, "combined mass");
         for I in 1 .. 3 loop
            Assert
              (abs (M.Values (I) - S.Values (I)) <= Tol
               and then abs (M.Values (I + 3) - S.Values (I + 3)) <= Tol,
               "merge exchange");
            Assert
              (abs (4.0 * M.Values (I + 3) - (U (I) + 3.0 * W (I))) <= Tol,
               "momentum");
            Assert
              (Single.Values (I) = A (I)
               and then Single.Values (I + 3) = U (I),
               "zero mass body");
         end loop;
      end Properties;
      procedure Weights is
         Prev : Real := 0.0;
         Tol  : constant Real := Real (8.0 * Eps);
      begin
         for I in 0 .. 10 loop
            declare
               Y  : constant Real := Real (I) / 10.0;
               R1 : constant Real :=
                 Real (Long_Float'(0.1)) + Real (Long_Float'(0.9)) * Y;
               R2 : constant Real :=
                 Real (Long_Float'(0.1)) + Real (Long_Float'(0.9)) * (1.0 - Y);
               K  : constant E.Result := E.Changeover_Weight (R1, 1.0);
               C  : constant E.Result := E.Changeover_Weight (R2, 1.0);
               D  : constant E.Result :=
                 E.Changeover_Weight_Derivative (R1, 1.0);
               H  : constant Real := Real (Long_Float'(1.0E-4));
            begin
               Assert
                 (K.Values (0) >= Prev and then K.Values (0) <= 1.0,
                  "monotonic weight");
               Assert
                 (abs (K.Values (0) + C.Values (0) - 1.0) <= Tol,
                  "complementary weights");
               Prev := K.Values (0);
               if I in 1 .. 9 and then Real'Digits > Float'Digits then
                  declare
                     Hi : constant E.Result :=
                       E.Changeover_Weight (R1 + H, 1.0);
                     Lo : constant E.Result :=
                       E.Changeover_Weight (R1 - H, 1.0);
                  begin
                     Assert
                       (abs (D.Values (0)
                             - (Hi.Values (0) - Lo.Values (0)) / (2.0 * H))
                        <= Real (Long_Float'(1.0E-6)),
                        "radial slope");
                  end;
               end if;
            end;
         end loop;
      end Weights;
      procedure Check (Suffix : String) is
      begin
         Read ("tests/fixtures/systems.tsv", Systems, Res);
         Assert (Res.Ok, Text (Res));
         Replay ("tests/fixtures/cases" & Suffix, 48, 9);
         Replay ("tests/data/changeover" & Suffix, 254, 98);
         Replay ("tests/data/collision" & Suffix, 6, 0);
         Geometry;
         Properties;
         Weights;
      end Check;
   end Real_Checks;
   package Check_32 is new Real_Checks (Float);
   package Check_64 is new Real_Checks (Long_Float);
   procedure Check is
   begin
      --  Given generated encounter rows, when both precisions run, then every
      --  oracle, independent route, and named error passes with its row bound.
      Check_32.Check ("_f32.tsv");
      Check_64.Check (".tsv");
   end Check;
end Encounter_Checks;
