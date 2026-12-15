with AUnit.Assertions;
with Ada.Unchecked_Conversion;
with Interfaces;
with Fixture_Reader;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Invariants;
with Ricemath_Nbody.Generic_Real.Vector;
with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Stages;

package body Invariant_Checks is
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ricemath_Nbody;
   generic
      type Real is digits <>;
   package Checks is
      procedure Check (Suffix : String);
   end Checks;
   package body Checks is
      package R is new Ricemath_Nbody.Generic_Real (Real);
      package Inv is new R.Invariants;
      package V is new R.Vector;
      package G is new R.Gravity;
      package S is new R.Stages;
      Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
      type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8;
      function Bits is new Ada.Unchecked_Conversion (Real, Bytes);
      function Parse (Text : String) return R.Real_Array;
      function Vectors (A : R.Real_Array) return R.Vector_Array;
      function Evaluate
        (Name : String; Mu : R.Real_Array; Pos, Vel : in out R.Vector_Array)
         return Inv.Result;
      procedure Error_Is (E : Error; Expected, Label : String);
      procedure Compare
        (Y, O, Scale, K, X : Long_Float;
         Label             : String;
         Inertia           : Boolean := False);
      procedure Fixture_Row (Row : String; Systems : Table);
      procedure Inertia_Row (Row : String);
      function Part (Text : String; Index : Natural) return Long_Float;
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
      function Vectors (A : R.Real_Array) return R.Vector_Array is
      begin
         return Result : R.Vector_Array (0 .. A'Length / 3 - 1) do
            for I in Result'Range loop
               Result (I) := [A (3 * I), A (3 * I + 1), A (3 * I + 2)];
            end loop;
         end return;
      end Vectors;
      function Evaluate
        (Name : String; Mu : R.Real_Array; Pos, Vel : in out R.Vector_Array)
         return Inv.Result is
      begin
         if Name = "momentum" then
            return Inv.Momentum (Mu, Vel);
         elsif Name = "angular_momentum" then
            return Inv.Angular_Momentum (Mu, Pos, Vel);
         elsif Name = "center_of_mass" then
            return Inv.Center_Of_Mass (Mu, Pos, Vel);
         elsif Name = "to_center_of_mass_frame" then
            return Inv.To_Center_Of_Mass_Frame (Mu, Pos, Vel);
         elsif Name = "moment_of_inertia" then
            return Inv.Moment_Of_Inertia (Mu, Pos);
         elsif Name = "moment_of_inertia_rate" then
            return Inv.Moment_Of_Inertia_Rate (Mu, Pos, Vel);
         end if;
         Assert (Name = "inertia_tensor", "known invariant");
         return Inv.Inertia_Tensor (Mu, Pos);
      end Evaluate;
      procedure Error_Is (E : Error; Expected, Label : String) is
      begin
         if Expected = "NoValue" then
            Assert (E.Kind = No_Value, Label & " NoValue");
         elsif Expected = "-" then
            Assert (E.Kind = Ok, Label & " " & Ricemath_Nbody.Text (E));
         else
            Assert (E.Kind = Invalid_Input, Label & " InvalidInput");
            Assert ("InvalidInput:" & E.Name = Expected, Label & " name");
         end if;
      end Error_Is;
      procedure Compare
        (Y, O, Scale, K, X : Long_Float;
         Label             : String;
         Inertia           : Boolean := False) is
      begin
         Assert (Within (Y, O, Scale, K, Eps), Label & " route O");
         if not Is_Nan (X) then
            Assert
              (abs (Y - X)
               <= (if Inertia
                   then Long_Float'Max (K * Eps, 1.0E-12) * Scale
                   else K * (Eps * Scale) + abs (X - O)),
               Label & " route X");
         end if;
      end Compare;
      procedure Fixture_Row (Row : String; Systems : Table) is
         Name  : constant String := Field (Row, 1);
         Label : constant String := Name & ":" & Field (Row, 2);
         Data  : R.Real_Array (0 .. 255) := [others => 0.0];
         N     : Natural := 0;
      begin
         for Sys of Systems.Rows loop
            if Field (Sys, 1) = Field (Row, 4) then
               declare
                  A : constant R.Real_Array := Parse (Field (Sys, 3));
               begin
                  N := Natural'Value (Field (Sys, 2));
                  Data (0 .. A'Length - 1) := A;
               end;
            end if;
         end loop;
         declare
            Mu    : R.Real_Array (0 .. N - 1);
            Pos   :
              R.Vector_Array
                (0 .. N - 1 - (if Field (Row, 2) = "short_pos" then 1 else 0));
            Vel   :
              R.Vector_Array
                (0 .. N - 1 - (if Field (Row, 2) = "short_vel" then 1 else 0));
            Got   : Inv.Result;
            Index : constant Natural := Natural'Value (Field (Row, 5));
            Y     : Real;
         begin
            for I in Mu'Range loop
               Mu (I) := Data (7 * I);
            end loop;
            for I in Pos'Range loop
               Pos (I) :=
                 [Data (7 * I + 1), Data (7 * I + 2), Data (7 * I + 3)];
            end loop;
            for I in Vel'Range loop
               Vel (I) :=
                 [Data (7 * I + 4), Data (7 * I + 5), Data (7 * I + 6)];
            end loop;
            Got := Evaluate (Name, Mu, Pos, Vel);
            Error_Is (Got.State, Field (Row, 6), Label);
            if Got.Kind /= Ok then
               return;
            end if;
            if Name = "to_center_of_mass_frame" then
               Y :=
                 (if Index mod 6 < 3
                  then Pos (Index / 6) (Index mod 6 + 1)
                  else Vel (Index / 6) (Index mod 6 - 2));
            else
               Y := Got.Value (Index / 3 + 1) (Index mod 3 + 1);
            end if;
            Compare
              (Long_Float (Y),
               Number (Field (Row, 7)),
               Number (Field (Row, 8)),
               Number (Field (Row, 9)),
               Number (Field (Row, 10)),
               Label);
         end;
      end Fixture_Row;
      function Part (Text : String; Index : Natural) return Long_Float is
         Start : Positive := Text'First;
         J     : Natural := 0;
      begin
         for I in Text'Range loop
            if Text (I) = ',' or else I = Text'Last then
               if J = Index then
                  return
                    Number
                      (Text (Start .. (if Text (I) = ',' then I - 1 else I)));
               end if;
               J := J + 1;
               Start := I + 1;
            end if;
         end loop;
         raise Program_Error;
      end Part;
      procedure Inertia_Row (Row : String) is
         Name  : constant String := Field (Row, 1);
         Label : constant String := Name & ":" & Field (Row, 2);
         Mu    : constant R.Real_Array := Parse (Field (Row, 3));
         P     : constant R.Vector_Array := Vectors (Parse (Field (Row, 4)));
         W     : constant R.Vector_Array := Vectors (Parse (Field (Row, 5)));
         Pos   : R.Vector_Array :=
           P
             (0
              .. P'Length
                 - 1
                 - (if Field (Row, 2) = "short_pos" then 1 else 0));
         Vel   : R.Vector_Array :=
           W
             (0
              .. W'Length
                 - 1
                 - (if Field (Row, 2) = "short_vel" then 1 else 0));
         Got   : constant Inv.Result := Evaluate (Name, Mu, Pos, Vel);
      begin
         Error_Is (Got.State, Field (Row, 6), Label);
         if Got.Kind /= Ok then
            return;
         end if;
         declare
            O : constant R.Real_Array := Parse (Field (Row, 7));
            --  Parse oracle values in Long_Float, never round them to Real.
            K : constant Long_Float := Number (Field (Row, 9));

         begin
            for I in O'Range loop
               Compare
                 (Long_Float
                    ((if Name = "inertia_tensor"
                      then Got.Value (I / 3 + 1) (I mod 3 + 1)
                      else Got.Scalar)),
                  Part (Field (Row, 7), I),
                  Part (Field (Row, 8), I),
                  K,
                  Part (Field (Row, 10), I),
                  Label,
                  True);
            end loop;
            if Name = "inertia_tensor" then
               declare
                  Moment : constant Real :=
                    Inv.Moment_Of_Inertia (Mu, Pos).Scalar;
                  Bound  : constant Real := Real (16.0 * K * Eps) * abs Moment;
               begin
                  Assert
                    (abs ((Got.Value (1) (1) + Got.Value (2) (2))
                          + Got.Value (3) (3)
                          - 2.0 * Moment)
                     <= Bound,
                     "trace");
                  for I in 1 .. 3 loop
                     for J in 1 .. 3 loop
                        Assert
                          (abs (Got.Value (I) (J) - Got.Value (J) (I))
                           <= Bound,
                           "symmetry");
                     end loop;
                  end loop;
               end;
            end if;
         end;
      end Inertia_Row;
      procedure Properties;
      procedure Check (Suffix : String) is
         Systems, Cases : Table;
         Res            : Read_Result;
         Seen, Bad      : Natural := 0;
      begin
         Read ("tests/fixtures/systems.tsv", Systems, Res);
         Assert (Res.Ok, Text (Res));
         Read ("tests/fixtures/cases" & Suffix, Cases, Res);
         Assert (Res.Ok, Text (Res));
         --  Given generated rows, when replayed, then O/X and errors pass.
         for Row of Cases.Rows loop
            if Field (Row, 1)
               in "momentum"
                | "angular_momentum"
                | "center_of_mass"
                | "to_center_of_mass_frame"
            then
               Fixture_Row (Row, Systems);
               Seen := Seen + 1;
               Bad := Bad + (if Field (Row, 6) = "-" then 0 else 1);
            end if;
         end loop;
         Assert (Seen = 222 and then Bad = 24, "invariant row counts");
         Read ("tests/data/inertia" & Suffix, Cases, Res);
         Assert (Res.Ok, Text (Res));
         Seen := 0;
         for Row of Cases.Rows loop
            Inertia_Row (Row);
            Seen := Seen + 1;
         end loop;
         Assert (Seen = 63, "inertia row counts");
         Properties;
      end Check;
      procedure Frame_Properties;
      procedure Inertia_Properties;
      procedure Conservation;
      procedure Inertia_Errors;
      procedure Properties is
      begin
         Frame_Properties;
         Inertia_Properties;
         Inertia_Errors;
         Conservation;
      end Properties;
      --  Given a system, when moved to its mass frame, then its center and
      --  momentum vanish; translations preserve bulk velocity bits.
      procedure Frame_Properties is
         Mu  : constant R.Real_Array := [3.0, 4.0, 5.0];
         P   : constant R.Vector_Array :=
           [[1.0, 3.0, 0.5], [-2.0, -1.0, 0.0], [1.0, -1.0, -0.25]];
         W   : constant R.Vector_Array :=
           [[Real (Long_Float'(0.1)), 0.0, 0.0],
            [0.0, Real (Long_Float'(-0.2)), Real (Long_Float'(0.05))],
            [Real (Long_Float'(0.3)), Real (Long_Float'(0.1)), 0.0]];
         Pos : R.Vector_Array (5 .. 7) := P;
         Vel : R.Vector_Array (9 .. 11) := W;
         C   : constant Inv.Result := Inv.Center_Of_Mass (Mu, Pos, Vel);
         Got : Inv.Result;
      begin
         for Item of Pos loop
            Item := V.Add (Item, [64.0, -32.0, 8.0]);
         end loop;
         Got := Inv.Center_Of_Mass (Mu, Pos, Vel);
         for J in 1 .. 3 loop
            Assert
              (Bits (C.Value (2) (J)) = Bits (Got.Value (2) (J)),
               "translation velocity bits");
         end loop;
         Pos := P;
         Got := Inv.To_Center_Of_Mass_Frame (Mu, Pos, Vel);
         Error_Is (Got.State, "-", "frame");
         Got := Inv.Center_Of_Mass (Mu, Pos, Vel);
         for J in 1 .. 3 loop
            Assert
              (abs Got.Value (1) (J)
               <= Real
                    (if Real'Digits = Long_Float'Digits
                     then 1.0E-14
                     else 64.0 * Eps)
               and then abs Got.Value (2) (J)
                        <= Real
                             (if Real'Digits = Long_Float'Digits
                              then 1.0E-14
                              else 64.0 * Eps),
               "center");
         end loop;
         Got := Inv.Momentum (Mu, Vel);
         for X of Got.Value (1) loop
            Assert
              (abs X
               <= Real
                    (if Real'Digits = Long_Float'Digits
                     then 1.0E-14
                     else 64.0 * Eps),
               "frame momentum");
         end loop;
         for Case_Id in 1 .. 4 loop
            Pos := P;
            Vel := W;
            Got :=
              (case Case_Id is
                 when 1 =>
                   Inv.To_Center_Of_Mass_Frame ([0.0, 0.0, 0.0], Pos, Vel),
                 when 2 =>
                   Inv.To_Center_Of_Mass_Frame ([-1.0, 4.0, 5.0], Pos, Vel),
                 when 3 => Inv.To_Center_Of_Mass_Frame (Mu, Pos (5 .. 6), Vel),
                 when 4 =>
                   Inv.To_Center_Of_Mass_Frame (Mu, Pos, Vel (9 .. 10)));
            Assert (Got.Kind /= Ok, "frame error");
            for I in 0 .. 2 loop
               for J in 1 .. 3 loop
                  Assert
                    (Bits (Pos (5 + I) (J)) = Bits (P (I) (J))
                     and then Bits (Vel (9 + I) (J)) = Bits (W (I) (J)),
                     "error preserves state");
               end loop;
            end loop;
         end loop;
      end Frame_Properties;
      --  Given centered diagnostics, when translated or differentiated,
      --  then inertia is invariant and its rate matches a centered difference.
      procedure Inertia_Properties is
         Mu          : constant R.Real_Array := [1.0, 2.0, 1.0, 0.0];
         P           : constant R.Vector_Array :=
           [[-2.0, 1.0, 0.5],
            [1.0, -1.0, 2.0],
            [0.0, 3.0, -1.0],
            [8.0, 8.0, 8.0]];
         W           : constant R.Vector_Array :=
           [[0.5, -1.0, 0.0],
            [1.0, 0.5, -0.5],
            [-1.0, 0.0, 1.0],
            [4.0, 4.0, 4.0]];
         Moment      : constant Real := Inv.Moment_Of_Inertia (Mu, P).Scalar;
         Rate        : constant Real :=
           Inv.Moment_Of_Inertia_Rate (Mu, P, W).Scalar;
         Plus, Minus : R.Vector_Array := P;
         A, B, Tau   : Real;
      begin
         for Step in 1 .. 3 loop
            Tau :=
              (case Step is
                 when 1 => 0.25,
                 when 2 => 1.0,
                 when 3 => 2.0);
            for I in P'Range loop
               Plus (I) := V.Add (P (I), V.Scale (Tau, W (I)));
               Minus (I) := V.Add (P (I), V.Scale (-Tau, W (I)));
            end loop;
            A := Inv.Moment_Of_Inertia (Mu, Plus).Scalar;
            B := Inv.Moment_Of_Inertia (Mu, Minus).Scalar;
            Assert
              (abs ((A - B) / (2.0 * Tau) - Rate)
               <= Real (64.0 * Eps) * (abs A + abs B + abs Rate),
               "inertia rate");
         end loop;
         for I in P'Range loop
            Plus (I) := V.Add (P (I), [16.0, 16.0, 16.0]);
         end loop;
         Assert
           (abs (Inv.Moment_Of_Inertia (Mu, Plus).Scalar - Moment)
            <= Real (16.0 * Eps) * Moment,
            "inertia translation");
      end Inertia_Properties;
      procedure Inertia_Errors is
         Bad  : constant R.Vector_Array := [[Real (Number ("nan")), 0.0, 0.0]];
         Good : constant R.Vector_Array := [[0.0, 0.0, 0.0]];
      begin
         Assert
           (Bits (Inv.Moment_Of_Inertia ([2.0], [[3.0, -4.0, 5.0]]).Scalar)
            = Bits (0.0),
            "single inertia");
         Assert
           (Bits
              (Inv.Moment_Of_Inertia_Rate
                 ([2.0], [[3.0, -4.0, 5.0]], [[1.0, 2.0, 3.0]])
                 .Scalar)
            = Bits (0.0),
            "single rate");
         for Row of Inv.Inertia_Tensor ([2.0], [[3.0, -4.0, 5.0]]).Value loop
            for X of Row loop
               Assert (Bits (X) = Bits (0.0), "single tensor");
            end loop;
         end loop;
         Error_Is
           (Inv.Moment_Of_Inertia ([], Bad).State,
            "InvalidInput:mu",
            "check order");
         Error_Is
           (Inv.Moment_Of_Inertia ([0.0], Bad).State,
            "InvalidInput:pos",
            "check order");
         Error_Is
           (Inv.Moment_Of_Inertia_Rate ([0.0], Good, Bad).State,
            "InvalidInput:vel",
            "check order");
      end Inertia_Errors;
      --  Given a kick-drift-kick step, when invariants are measured, then
      --  linear and angular momenta are conserved within roundoff.
      procedure Conservation is
         Mu     : constant R.Real_Array := [3.0, 4.0, 5.0];
         Pos    : R.Vector_Array :=
           [[1.0, 3.0, 0.5], [-2.0, -1.0, 0.0], [1.0, -1.0, -0.25]];
         Vel    : R.Vector_Array :=
           [[Real (Long_Float'(0.1)), 0.0, 0.0],
            [0.0, Real (Long_Float'(-0.2)), Real (Long_Float'(0.05))],
            [Real (Long_Float'(0.3)), Real (Long_Float'(0.1)), 0.0]];
         Acc    : R.Vector_Array (Pos'Range);
         P      : constant Inv.Result := Inv.Momentum (Mu, Vel);
         H      : constant Inv.Result := Inv.Angular_Momentum (Mu, Pos, Vel);
         PS, HS : R.Vector_3 := [others => 0.0];
         Got    : Inv.Result;
         Force  : G.Result;
      begin
         for I in Mu'Range loop
            for J in 1 .. 3 loop
               PS (J) := PS (J) + abs (Mu (I) * Vel (I) (J));
               declare
                  A : constant Positive := J mod 3 + 1;
                  B : constant Positive := (J + 1) mod 3 + 1;
               begin
                  HS (J) :=
                    HS (J)
                    + Mu (I)
                      * (abs (Pos (I) (A) * Vel (I) (B))
                         + abs (Pos (I) (B) * Vel (I) (A)));
               end;
            end loop;
         end loop;
         Force := G.Accelerations (Mu, Pos, 0.0, Acc);
         Error_Is (Force.State, "-", "force");
         S.Kick (Vel, Acc, Real (Long_Float'(0.005)));
         S.Drift (Pos, Vel, Real (Long_Float'(0.01)));
         Force := G.Accelerations (Mu, Pos, 0.0, Acc);
         Error_Is (Force.State, "-", "force");
         S.Kick (Vel, Acc, Real (Long_Float'(0.005)));
         Got := Inv.Momentum (Mu, Vel);
         for J in 1 .. 3 loop
            Assert
              (abs (Got.Value (1) (J) - P.Value (1) (J))
               <= Real
                    (if Real'Digits = Long_Float'Digits
                     then 1.0E-13
                     else 512.0 * Eps)
                  * PS (J),
               "momentum conservation");
         end loop;
         Got := Inv.Angular_Momentum (Mu, Pos, Vel);
         for J in 1 .. 3 loop
            Assert
              (abs (Got.Value (1) (J) - H.Value (1) (J))
               <= Real
                    (if Real'Digits = Long_Float'Digits
                     then 1.0E-13
                     else 512.0 * Eps)
                  * HS (J),
               "angular conservation");
         end loop;
      end Conservation;
   end Checks;
   package F32 is new Checks (Float);
   package F64 is new Checks (Long_Float);
   procedure Check is
   begin
      F32.Check ("_f32.tsv");
      F64.Check (".tsv");
   end Check;
end Invariant_Checks;
