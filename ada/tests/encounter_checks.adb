with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Vector;
with Ricemath_Nbody.Generic_Real.Encounter;

procedure Encounter_Checks is
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ricemath_Nbody;
   generic
      type Real is digits <>;
   procedure Check (Suffix : String);
   procedure Check (Suffix : String) is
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
                        declare
                           Oracle : constant Long_Float :=
                             Number (Field (Row, O));
                           Scale  : constant Long_Float :=
                             (if Field_Count (Row) = 5
                              then Long_Float'Max (1.0, abs Oracle)
                              else Number (Field (Row, O + 1)));
                           K      : constant Long_Float :=
                             (if Field_Count (Row) = 5
                              then 4.0
                              else Number (Field (Row, O + 2)));
                           Y      : constant Long_Float :=
                             Long_Float (Got.Values (Index));
                        begin
                           Assert
                             (Got.Present
                              and then Within (Y, Oracle, Scale, K, Eps),
                              Label);
                           if Field_Count (Row) /= 5
                             and then Field (Row, O + 3) /= "-"
                           then
                              Assert
                                (Within
                                   (Y,
                                    Number (Field (Row, O + 3)),
                                    Scale,
                                    K,
                                    Eps),
                                 Label & " route X");
                           end if;
                        end;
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
   begin
      Read ("tests/fixtures/systems.tsv", Systems, Res);
      Assert (Res.Ok, Text (Res));
      Replay ("tests/fixtures/cases" & Suffix, 48, 9);
      Replay ("tests/data/changeover" & Suffix, 254, 98);
      Replay ("tests/data/collision" & Suffix, 6, 0);
      Geometry;
   end Check;
   procedure Check_32 is new Check (Float);
   procedure Check_64 is new Check (Long_Float);
begin
   --  Given generated encounter rows, when both precisions run, then every
   --  oracle, independent route, and named error passes with its row bound.
   Check_32 ("_f32.tsv");
   Check_64 (".tsv");
end Encounter_Checks;
