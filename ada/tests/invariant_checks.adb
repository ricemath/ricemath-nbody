with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Fixture_Reader;
with Interfaces;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Invariants;

package body Invariant_Checks is
   use AUnit.Assertions;
   use Ricemath_Nbody;

   generic
      type Real is digits <>;
   package Real_Checks is
      procedure Check;
   end Real_Checks;

   package body Real_Checks is
      package R is new Ricemath_Nbody.Generic_Real (Real);
      package Inv is new R.Invariants;
      type Quantity is (Linear, Angular, Center, Frame, Moment, Rate, Tensor);
      type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8;
      function Bits is new Ada.Unchecked_Conversion (Real, Bytes);
      function Measure
        (Q : Quantity; Mu : R.Real_Array; P, W : R.Vector_Array)
         return Inv.Result;
      procedure Validation;
      procedure Atomicity;
      procedure Single_Body;

      function Measure
        (Q : Quantity; Mu : R.Real_Array; P, W : R.Vector_Array)
         return Inv.Result
      is
         Pos : R.Vector_Array := P;
         Vel : R.Vector_Array := W;
      begin
         return
           (case Q is
              when Linear  => Inv.Momentum (Mu, W),
              when Angular => Inv.Angular_Momentum (Mu, P, W),
              when Center  => Inv.Center_Of_Mass (Mu, P, W),
              when Frame   => Inv.To_Center_Of_Mass_Frame (Mu, Pos, Vel),
              when Moment  => Inv.Moment_Of_Inertia (Mu, P),
              when Rate    => Inv.Moment_Of_Inertia_Rate (Mu, P, W),
              when Tensor  => Inv.Inertia_Tensor (Mu, P));
      end Measure;

      --  Given invalid inputs, when measured, then Rust's check order and
      --  error text hold for all seven public functions in both precisions.
      procedure Validation is
         Valid : constant R.Vector_Array := [[0.0, 0.0, 0.0]];
         Bad   : constant R.Vector_Array :=
           [[Real (Fixture_Reader.Number ("nan")), 0.0, 0.0]];
         Empty : constant R.Real_Array := [];
         Got   : Inv.Result;
      begin
         for Q in Quantity loop
            Got := Measure (Q, Empty, Bad, Bad);
            Assert
              (Text (Got.State) = "invalid input mu: "
               & "must hold at least one body",
               "empty mass first");
            for M of R.Real_Array'
              ([-1.0, Real (Fixture_Reader.Number ("inf")),
                Real (Fixture_Reader.Number ("nan"))])
            loop
               Got := Measure (Q, [M], Bad, Bad);
               Assert
                 (Text (Got.State) = "invalid input mu: each value must be "
                  & "finite and at least 0", "invalid mass first");
            end loop;
            Got := Measure (Q, [0.0], Bad, Bad);
            Assert
              (Text (Got.State) = "invalid input "
               & (if Q = Linear then "vel" else "pos")
               & ": each part must be finite", "vectors before zero mass");
            Got := Measure (Q, [0.0], [], []);
            Assert
              (Text (Got.State) = "invalid input "
               & (if Q = Linear then "vel" else "pos")
               & ": must have one entry for each body",
               "length before values");
            if Q in Linear | Angular | Center | Frame | Rate then
               Got := Measure (Q, [0.0], Valid, Bad);
               Assert
                 (Text (Got.State) = "invalid input vel: "
                  & "each part must be finite",
                  "velocity before zero mass");
            end if;
            Got := Measure (Q, [0.0], Valid, Valid);
            Assert
              ((if Q in Linear | Angular then Got.Kind = Ok
                else Text (Got.State) =
                  "no value: the total mass is zero"),
               "zero mass contract");
         end loop;
      end Validation;

      --  Given a frame error, when called in place, then every input bit
      --  survives, including signed zero and a nonfinite velocity component.
      procedure Atomicity is
         P : constant R.Vector_Array (7 .. 8) :=
           [[-0.0, 2.0, 3.0], [4.0, 5.0, 6.0]];
         W : constant R.Vector_Array (11 .. 12) :=
           [[1.0, -0.0, 3.0], [4.0, 5.0, 6.0]];
         Pos : R.Vector_Array := P;
         Vel : R.Vector_Array := W;
         Got : Inv.Result;
         procedure Unchanged (Old_P, Old_W : R.Vector_Array);
         procedure Unchanged (Old_P, Old_W : R.Vector_Array) is
         begin
            for I in Pos'Range loop
               for J in 1 .. 3 loop
                  Assert (Bits (Pos (I) (J)) = Bits (Old_P (I) (J)),
                          "position changed on error");
               end loop;
            end loop;
            for I in Vel'Range loop
               for J in 1 .. 3 loop
                  Assert (Bits (Vel (I) (J)) = Bits (Old_W (I) (J)),
                          "velocity changed on error");
               end loop;
            end loop;
         end Unchanged;
      begin
         Got := Inv.To_Center_Of_Mass_Frame ([0.0, 0.0], Pos, Vel);
         Assert (Got.Kind = No_Value, "zero mass frame");
         Unchanged (P, W);
         Got := Inv.To_Center_Of_Mass_Frame ([-1.0, 1.0], Pos, Vel);
         Assert (Got.Kind = Invalid_Input, "bad mass frame");
         Unchanged (P, W);
         Got := Inv.To_Center_Of_Mass_Frame ([1.0, 1.0], Pos (7 .. 7), Vel);
         Assert (Got.State.Name = "pos", "short position frame");
         Unchanged (P, W);
         Got := Inv.To_Center_Of_Mass_Frame ([1.0, 1.0], Pos, Vel (11 .. 11));
         Assert (Got.State.Name = "vel", "short velocity frame");
         Unchanged (P, W);
         Vel (11) (1) := Real (Fixture_Reader.Number ("nan"));
         declare
            Old : constant R.Vector_Array := Vel;
         begin
            Got := Inv.To_Center_Of_Mass_Frame ([1.0, 1.0], Pos, Vel);
            Assert (Got.State.Name = "vel", "nonfinite velocity frame");
            Unchanged (P, Old);
         end;
      end Atomicity;

      --  Given one massive body and distinct array bounds, when measured,
      --  then all centered inertia diagnostics are exactly positive zero.
      procedure Single_Body is
         Mu : constant R.Real_Array (Natural'Last .. Natural'Last) := [2.0];
         P  : constant R.Vector_Array (3 .. 3) := [[3.0, -4.0, 5.0]];
         W  : constant R.Vector_Array (9 .. 9) := [[1.0, 2.0, 3.0]];
         Got : Inv.Result;
      begin
         for Q in Moment .. Tensor loop
            Got := Measure (Q, Mu, P, W);
            Assert (Got.Kind = Ok, "single body status");
            Assert (Bits (Got.Scalar) = Bits (Real'(0.0)), "scalar zero");
            for Row of Got.Value loop
               for X of Row loop
                  Assert (Bits (X) = Bits (Real'(0.0)), "tensor zero");
               end loop;
            end loop;
         end loop;
      end Single_Body;

      procedure Check is
      begin
         Validation;
         Atomicity;
         Single_Body;
      end Check;
   end Real_Checks;

   procedure Check is
      package Check_32 is new Real_Checks (Float);
      package Check_64 is new Real_Checks (Long_Float);
   begin
      Check_32.Check;
      Check_64.Check;
   end Check;
end Invariant_Checks;
