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
                  Result (Count) := Real (Number
                    (Text (Start .. (if Text (I) = ',' then I - 1 else I))));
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
      procedure Compare (Y, O, Scale, K, X : Long_Float; Label : String;
                         Inertia : Boolean := False) is
      begin
         Assert (Within (Y, O, Scale, K, Eps), Label & " route O");
         if not Is_Nan (X) then
            Assert (abs (Y - X) <=
              (if Inertia then Long_Float'Max (K * Eps, 1.0E-12) * Scale
               else K * (Eps * Scale) + abs (X - O)), Label & " route X");
         end if;
      end Compare;
      procedure Fixture_Row (Row : String; Systems : Table) is
         Name : constant String := Field (Row, 1);
         Label : constant String := Name & ":" & Field (Row, 2);
         Data : R.Real_Array (0 .. 255) := [others => 0.0];
         N : Natural := 0;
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
            Mu : R.Real_Array (0 .. N - 1);
            Pos : R.Vector_Array (0 .. N - 1 -
              (if Field (Row, 2) = "short_pos" then 1 else 0));
            Vel : R.Vector_Array (0 .. N - 1 -
              (if Field (Row, 2) = "short_vel" then 1 else 0));
            Got : Inv.Result;
            Index : constant Natural := Natural'Value (Field (Row, 5));
            Y : Real;
         begin
            for I in Mu'Range loop
               Mu (I) := Data (7 * I);
            end loop;
            for I in Pos'Range loop
               Pos (I) := [Data (7 * I + 1), Data (7 * I + 2),
                           Data (7 * I + 3)];
            end loop;
            for I in Vel'Range loop
               Vel (I) := [Data (7 * I + 4), Data (7 * I + 5),
                           Data (7 * I + 6)];
            end loop;
            Got := Evaluate (Name, Mu, Pos, Vel);
            Error_Is (Got.State, Field (Row, 6), Label);
            if Got.Kind /= Ok then
               return;
            end if;
            if Name = "to_center_of_mass_frame" then
               Y := (if Index mod 6 < 3 then Pos (Index / 6) (Index mod 6 + 1)
                     else Vel (Index / 6) (Index mod 6 - 2));
            else
               Y := Got.Value (Index / 3 + 1) (Index mod 3 + 1);
            end if;
            Compare (Long_Float (Y), Number (Field (Row, 7)),
              Number (Field (Row, 8)), Number (Field (Row, 9)),
              Number (Field (Row, 10)), Label);
         end;
      end Fixture_Row;
      procedure Inertia_Row (Row : String) is
         Name : constant String := Field (Row, 1);
         Label : constant String := Name & ":" & Field (Row, 2);
         Mu : constant R.Real_Array := Parse (Field (Row, 3));
         P : constant R.Vector_Array := Vectors (Parse (Field (Row, 4)));
         W : constant R.Vector_Array := Vectors (Parse (Field (Row, 5)));
         Pos : R.Vector_Array := P (0 .. P'Length - 1 -
           (if Field (Row, 2) = "short_pos" then 1 else 0));
         Vel : R.Vector_Array := W (0 .. W'Length - 1 -
           (if Field (Row, 2) = "short_vel" then 1 else 0));
         Got : constant Inv.Result := Evaluate (Name, Mu, Pos, Vel);
      begin
         Error_Is (Got.State, Field (Row, 6), Label);
         if Got.Kind /= Ok then
            return;
         end if;
         declare
            O : constant R.Real_Array := Parse (Field (Row, 7));
            --  Parse oracle values in Long_Float, never round them to Real.
            Oracle, Scale, X : R.Real_Array (O'Range);
            pragma Unreferenced (Oracle, Scale, X);
            K : constant Long_Float := Number (Field (Row, 9));
            function Part (Text : String; Index : Natural) return Long_Float is
               Start : Positive := Text'First;
               J : Natural := 0;
            begin
               for I in Text'Range loop
                  if Text (I) = ',' or else I = Text'Last then
                     if J = Index then
                        return Number (Text (Start ..
                          (if Text (I) = ',' then I - 1 else I)));
                     end if;
                     J := J + 1;
                     Start := I + 1;
                  end if;
               end loop;
               raise Program_Error;
            end Part;
         begin
            for I in O'Range loop
               Compare (Long_Float
                 ((if Name = "inertia_tensor" then
                   Got.Value (I / 3 + 1) (I mod 3 + 1) else Got.Scalar)),
                 Part (Field (Row, 7), I), Part (Field (Row, 8), I), K,
                 Part (Field (Row, 10), I), Label, True);
            end loop;
            if Name = "inertia_tensor" then
               declare
                  Moment : constant Real := Inv.Moment_Of_Inertia (Mu, Pos).Scalar;
                  Bound : constant Real := Real (16.0 * K * Eps) * abs Moment;
               begin
                  Assert (abs ((Got.Value (1) (1) + Got.Value (2) (2)) +
                    Got.Value (3) (3) - 2.0 * Moment) <= Bound, "trace");
                  for I in 1 .. 3 loop
                     for J in 1 .. 3 loop
                        Assert (abs (Got.Value (I) (J) - Got.Value (J) (I))
                          <= Bound, "symmetry");
                     end loop;
                  end loop;
               end;
            end if;
         end;
      end Inertia_Row;
      procedure Properties;
      procedure Check (Suffix : String) is
         Systems, Cases : Table;
         Res : Read_Result;
         Seen, Bad : Natural := 0;
      begin
         Read ("tests/fixtures/systems.tsv", Systems, Res);
         Assert (Res.Ok, Text (Res));
         Read ("tests/fixtures/cases" & Suffix, Cases, Res);
         Assert (Res.Ok, Text (Res));
         --  Given generated rows, when replayed, then O/X and errors pass.
         for Row of Cases.Rows loop
            if Field (Row, 1) in "momentum" | "angular_momentum" |
              "center_of_mass" | "to_center_of_mass_frame" then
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
      procedure Properties is
      begin
         Assert (Inv.Momentum ([2.0], [[1.0, -2.0, 0.5]]).Value (1) (1)
           = 2.0, "exact momentum");
      end Properties;
   end Checks;
   package F32 is new Checks (Float);
   package F64 is new Checks (Long_Float);
   procedure Check is
   begin
      F32.Check ("_f32.tsv");
      F64.Check (".tsv");
   end Check;
end Invariant_Checks;
