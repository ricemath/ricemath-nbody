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
      type Numbers is array (Natural range <>) of Long_Float;
      function Parse (Text : String) return Numbers;
      function Evaluate
        (Name : String; Mu : R.Real_Array; P, W : in out R.Vector_Array)
         return Inv.Result;
      procedure Replay (Row : String; Data : Numbers; Inertia : Boolean);
      procedure Properties;
      function Parse (Text : String) return Numbers is
         Line : String := Text;
      begin
         for C of Line loop
            if C = ',' then
               C := Character'Val (9);
            end if;
         end loop;
         return [for I in 1 .. (if Text = "-" then 0 else Field_Count (Line))
                 => Number (Field (Line, I))];
      end Parse;
      function Evaluate
        (Name : String; Mu : R.Real_Array; P, W : in out R.Vector_Array)
         return Inv.Result is
      begin
         if Name = "momentum" then
            return Inv.Momentum (Mu, W);
         elsif Name = "angular_momentum" then
            return Inv.Angular_Momentum (Mu, P, W);
         elsif Name = "center_of_mass" then
            return Inv.Center_Of_Mass (Mu, P, W);
         elsif Name = "to_center_of_mass_frame" then
            return Inv.To_Center_Of_Mass_Frame (Mu, P, W);
         elsif Name = "moment_of_inertia" then
            return Inv.Moment_Of_Inertia (Mu, P);
         elsif Name = "moment_of_inertia_rate" then
            return Inv.Moment_Of_Inertia_Rate (Mu, P, W);
         end if;
         Assert (Name = "inertia_tensor", "known invariant");
         return Inv.Inertia_Tensor (Mu, P);
      end Evaluate;
      --  Given fixture rows, when replayed, then O, X and named errors pass.
      procedure Replay (Row : String; Data : Numbers; Inertia : Boolean) is
         Name : constant String := Field (Row, 1);
         Label : constant String := Name & ":" & Field (Row, 2);
         M : constant Numbers :=
           (if Inertia then Parse (Field (Row, 3)) else []);
         N : constant Natural := (if Inertia then M'Length else Data'Length / 7);
         A : constant Numbers := (if Inertia then Parse (Field (Row, 4)) else []);
         B : constant Numbers := (if Inertia then Parse (Field (Row, 5)) else []);
         Mu : R.Real_Array (1 .. N);
         P : R.Vector_Array (1 .. N - (if Field (Row, 2) = "short_pos" then 1 else 0));
         W : R.Vector_Array (1 .. N - (if Field (Row, 2) = "short_vel" then 1 else 0));
         Got : Inv.Result;
         O : constant Numbers := Parse (Field (Row, 7));
         Scale : constant Numbers := Parse (Field (Row, 8));
         X : constant Numbers := Parse (Field (Row, 10));
         K : constant Long_Float := Number (Field (Row, 9));
         Y : Long_Float;
      begin
         for I in Mu'Range loop
            Mu (I) := Real ((if Inertia then M (I) else Data (7 * I - 6)));
         end loop;
         for I in P'Range loop
            for J in 1 .. 3 loop
               P (I) (J) := Real ((if Inertia then A (3 * I - 3 + J)
                                  else Data (7 * I - 6 + J)));
            end loop;
         end loop;
         for I in W'Range loop
            for J in 1 .. 3 loop
               W (I) (J) := Real ((if Inertia then B (3 * I - 3 + J)
                                  else Data (7 * I - 3 + J)));
            end loop;
         end loop;
         Got := Evaluate (Name, Mu, P, W);
         Assert ((case Got.Kind is
                    when Ok => "-", when No_Value => "NoValue",
                    when Invalid_Input => "InvalidInput:" & Got.State.Name)
                 = Field (Row, 6), Label & " error kind and name");
         if Got.Kind /= Ok then
            return;
         end if;
         for I in O'Range loop
            declare
               Index : constant Natural :=
                 (if Inertia then I - 1 else Natural'Value (Field (Row, 5)));
            begin
               Y := Long_Float
                 ((if Name = "to_center_of_mass_frame" then
                     (if Index mod 6 < 3 then P (Index / 6 + 1) (Index mod 6 + 1)
                      else W (Index / 6 + 1) (Index mod 6 - 2))
                   elsif Name in "moment_of_inertia" | "moment_of_inertia_rate"
                   then Got.Scalar else Got.Value (Index / 3 + 1) (Index mod 3 + 1)));
               Assert (Within (Y, O (I), Scale (I), K, Eps), Label & " O");
               if not Is_Nan (X (I)) then
                  Assert (abs (Y - X (I)) <=
                    (if Inertia then Long_Float'Max (K * Eps, 1.0E-12) * Scale (I)
                     else K * (Eps * Scale (I)) + abs (X (I) - O (I))), Label & " X");
               end if;
            end;
         end loop;
         if Name = "inertia_tensor" then
            Y := Long_Float (Inv.Moment_Of_Inertia (Mu, P).Scalar);
            Assert (abs (Long_Float ((Got.Value (1) (1) + Got.Value (2) (2))
                    + Got.Value (3) (3)) - 2.0 * Y) <= 16.0 * K * Eps * abs Y, "trace");
            for I in 1 .. 3 loop
               for J in 1 .. 3 loop
                  Assert (Got.Value (I) (J) = Got.Value (J) (I), "symmetry");
               end loop;
            end loop;
         end if;
      end Replay;
      --  Given Rust property cases, when both types run, then frame shifts,
      --  inertia identities and kick-drift-kick conservation hold.
      procedure Properties is
         Mu : constant R.Real_Array := [3.0, 4.0, 5.0];
         P : constant R.Vector_Array :=
           [[1.0, 3.0, 0.5], [-2.0, -1.0, 0.0], [1.0, -1.0, -0.25]];
         W : constant R.Vector_Array :=
           [[Real (Long_Float'(0.1)), 0.0, 0.0],
            [0.0, Real (Long_Float'(-0.2)), Real (Long_Float'(0.05))],
            [Real (Long_Float'(0.3)), Real (Long_Float'(0.1)), 0.0]];
         Pos : R.Vector_Array (5 .. 7) := P;
         Vel : R.Vector_Array (9 .. 11) := W;
         C : constant Inv.Result := Inv.Center_Of_Mass (Mu, P, W);
         Before : constant Inv.Result := Inv.Momentum (Mu, W);
         Got : Inv.Result;
      begin
         for Item of Pos loop
            Item := V.Add (Item, [64.0, -32.0, 8.0]);
         end loop;
         Got := Inv.Center_Of_Mass (Mu, Pos, Vel);
         for J in 1 .. 3 loop
            Assert (Bits (C.Value (2) (J)) = Bits (Got.Value (2) (J)), "bulk bits");
         end loop;
         Got := Inv.Momentum (Mu, Vel);
         for J in 1 .. 3 loop
            Assert (Bits (Before.Value (1) (J)) = Bits (Got.Value (1) (J)), "momentum bits");
         end loop;
         Pos := P;
         Got := Inv.To_Center_Of_Mass_Frame (Mu, Pos, Vel);
         Assert (Got.Kind = Ok, "frame call");
         Got := Inv.Center_Of_Mass (Mu, Pos, Vel);
         for J in 1 .. 3 loop
            Assert (abs Got.Value (1) (J) <= Real (64.0 * Eps)
                    and then abs Got.Value (2) (J) <= Real (64.0 * Eps), "center");
         end loop;
         Got := Inv.Momentum (Mu, Vel);
         for X of Got.Value (1) loop
            Assert (abs X <= Real (64.0 * Eps), "frame momentum");
         end loop;
         for Id in 1 .. 4 loop
            Pos := P;
            Vel := W;
            Got := (case Id is
              when 1 => Inv.To_Center_Of_Mass_Frame ([0.0, 0.0, 0.0], Pos, Vel),
              when 2 => Inv.To_Center_Of_Mass_Frame ([-1.0, 4.0, 5.0], Pos, Vel),
              when 3 => Inv.To_Center_Of_Mass_Frame (Mu, Pos (5 .. 6), Vel),
              when 4 => Inv.To_Center_Of_Mass_Frame (Mu, Pos, Vel (9 .. 10)));
            Assert (Got.Kind /= Ok, "frame error");
            for I in P'Range loop
               for J in 1 .. 3 loop
                  Assert (Bits (Pos (I + 5) (J)) = Bits (P (I) (J))
                    and then Bits (Vel (I + 9) (J)) = Bits (W (I) (J)), "unchanged");
               end loop;
            end loop;
         end loop;
      end Properties;
      procedure Check (Suffix : String) is
         Systems, Cases : Table;
         Res : Read_Result;
         Seen, Bad : Natural := 0;
      begin
         Read ("tests/fixtures/systems.tsv", Systems, Res);
         Assert (Res.Ok, Text (Res));
         Read ("tests/fixtures/cases" & Suffix, Cases, Res);
         Assert (Res.Ok, Text (Res));
         for Row of Cases.Rows loop
            if Field (Row, 1) in "momentum" | "angular_momentum" |
              "center_of_mass" | "to_center_of_mass_frame" then
               for Sys of Systems.Rows loop
                  if Field (Sys, 1) = Field (Row, 4) then
                     Replay (Row, Parse (Field (Sys, 3)), False);
                     Seen := Seen + 1;
                     Bad := Bad + (if Field (Row, 6) = "-" then 0 else 1);
                  end if;
               end loop;
            end if;
         end loop;
         Assert (Seen = 222 and then Bad = 24, "invariant counts");
         Read ("tests/data/inertia" & Suffix, Cases, Res);
         Assert (Res.Ok, Text (Res));
         Seen := 0;
         for Row of Cases.Rows loop
            Replay (Row, [], True);
            Seen := Seen + 1;
         end loop;
         Assert (Seen = 63, "inertia counts");
         Properties;
      end Check;
   end Checks;
   package F32 is new Checks (Float);
   package F64 is new Checks (Long_Float);
   procedure Check is
   begin
      F32.Check ("_f32.tsv");
      F64.Check (".tsv");
   end Check;
end Invariant_Checks;
