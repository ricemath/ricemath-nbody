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
