with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Jacobi;
with Ricemath_Nbody.Generic_Real.Vector;
with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Stages;

package body Orbit_Checks is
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
      package J is new R.Jacobi;
      package V is new R.Vector;
      package G is new R.Gravity;
      package St is new R.Stages;
      package EF is new Ada.Numerics.Generic_Elementary_Functions (Real);
      Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
      use type J.Step_Count;

      function Numbers (S : String) return R.Real_Array;
      function Reference (S : String; Index : Natural) return Long_Float;
      function Vectors (S : String) return R.Vector_Array;
      function Error_Name (E : Error) return String;
      procedure Kepler_Replay (Suffix : String);
      function Wisdom_Error (Label : String) return Error;
      procedure Wisdom_Row (Row : String);
      procedure Wisdom_Replay (Suffix : String);
      procedure Conics;
      procedure Radial_And_Systems;
      procedure Energy_Order;
      procedure Extreme_Zeros;

      function Numbers (S : String) return R.Real_Array is
         N     : Natural := 1;
         Start : Positive := S'First;
      begin
         for Ch of S loop
            if Ch = ',' then
               N := N + 1;
            end if;
         end loop;
         return A : R.Real_Array (0 .. N - 1) do
            N := 0;
            for I in S'Range loop
               if S (I) = ',' or else I = S'Last then
                  A (N) :=
                    Real
                      (Number
                         (S (Start .. (if S (I) = ',' then I - 1 else I))));
                  N := N + 1;
                  Start := I + 1;
               end if;
            end loop;
         end return;
      end Numbers;

      --  Keep reference values in f64 even when testing Float.
      function Reference (S : String; Index : Natural) return Long_Float is
         N     : Natural := 0;
         Start : Positive := S'First;
      begin
         for I in S'Range loop
            if S (I) = ',' or else I = S'Last then
               if N = Index then
                  return
                    Number (S (Start .. (if S (I) = ',' then I - 1 else I)));
               end if;
               N := N + 1;
               Start := I + 1;
            end if;
         end loop;
         Assert (False, "reference index");
         return 0.0;
      end Reference;

      function Vectors (S : String) return R.Vector_Array is
         A : constant R.Real_Array := Numbers (S);
      begin
         return B : R.Vector_Array (0 .. A'Length / 3 - 1) do
            for I in B'Range loop
               B (I) := [A (3 * I), A (3 * I + 1), A (3 * I + 2)];
            end loop;
         end return;
      end Vectors;

      function Error_Name (E : Error) return String is
      begin
         case E.Kind is
            when Ok            =>
               return "-";

            when Invalid_Input =>
               return "InvalidInput:" & E.Name;

            when No_Value      =>
               return "NoValue";
         end case;
      end Error_Name;

      procedure Kepler_Replay (Suffix : String) is
         T                  : Table;
         Read_State         : Read_Result;
         Good, Bad, X_Count : Natural := 0;
      begin
         Read ("tests/data/kepler_drift" & Suffix, T, Read_State);
         Assert (Read_State.Ok, Text (Read_State));
         for Row of T.Rows loop
            declare
               A     : constant R.Real_Array := Numbers (Field (Row, 3));
               D     : constant J.Drift_Result :=
                 J.Kepler_Drift
                   (A (0),
                    [A (1), A (2), A (3)],
                    [A (4), A (5), A (6)],
                    A (7));
               Label : constant String := Field (Row, 2);
               Y     : Long_Float;
               I     : Natural;
            begin
               Assert (Error_Name (D.State) = Field (Row, 6), Label);
               if D.Kind /= Ok then
                  Bad := Bad + 1;
               else
                  Good := Good + 1;
                  I := Natural'Value (Field (Row, 5));
                  Y :=
                    Long_Float
                      ((if I < 3 then D.Pos (I + 1) else D.Vel (I - 2)));
                  Assert
                    (Within
                       (Y,
                        Number (Field (Row, 7)),
                        Number (Field (Row, 8)),
                        Number (Field (Row, 9)),
                        Eps),
                     Label & " oracle" & Natural'Image (I));
                  if Field (Row, 10) /= "-" then
                     X_Count := X_Count + 1;
                     Assert
                       (abs (Y - Number (Field (Row, 10)))
                        <= (0.05 + Number (Field (Row, 9)) * Eps)
                           * Number (Field (Row, 8)),
                        Label & " route X");
                  end if;
               end if;
            end;
         end loop;
         Assert
           (Good = (if Real'Digits = Float'Digits then 234 else 228)
            and then Bad = (if Real'Digits = Float'Digits then 12 else 13)
            and then X_Count = Good,
            "Kepler row counts");
      end Kepler_Replay;

      function Wisdom_Error (Label : String) return Error is
         Mu                       : R.Real_Array (0 .. 2) := [1.0, 0.001, 0.0];
         P                        : R.Vector_Array (0 .. 2) :=
           [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.5, 0.0, 0.0]];
         W                        : R.Vector_Array (0 .. 2) :=
           [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]];
         A, Jp, Jv                : R.Vector_Array (0 .. 2) :=
           [others => [others => 0.0]];
         N                        : Natural := 2;
         Nm, Np, Nv, Na, Njp, Njv : Natural := 2;
         Dt                       : Real := 0.01;
         Nan                      : constant Real := Real (Number ("nan"));
      begin
         if Label = "inner_zero" then
            N := 3;
            Mu (1) := 1.0;
         end if;
         Nm := N;
         Np := N;
         Nv := N;
         Na := N;
         Njp := N;
         Njv := N;
         if Label = "empty" then
            Nm := 0;
         elsif Label = "negative_mu" then
            Mu (1) := -1.0;
         elsif Label = "nan_mu" then
            Mu (1) := Nan;
         elsif Label = "central_zero" then
            Mu (0) := 0.0;
         elsif Label = "short_pos" then
            Np := 1;
         elsif Label = "nan_pos" then
            P (0) (1) := Nan;
         elsif Label = "short_vel" then
            Nv := 1;
         elsif Label = "nan_vel" then
            W (0) (1) := Nan;
         elsif Label = "short_acc" then
            Na := 1;
         elsif Label = "nan_dt" then
            Dt := Nan;
         elsif Label = "short_jpos" then
            Njp := 1;
         elsif Label = "short_jvel" then
            Njv := 1;
         elsif Label = "collision" then
            P (1) := P (0);
         elsif Label = "overflow" then
            Mu := [others => Real'Last];
         else
            Assert (Label = "inner_zero", "unknown error " & Label);
         end if;
         return
           J.Wisdom_Holman
             (Mu (0 .. Nm - 1),
              P (0 .. Np - 1),
              W (0 .. Nv - 1),
              A (0 .. Na - 1),
              Jp (0 .. Njp - 1),
              Jv (0 .. Njv - 1),
              Dt,
              1)
             .State;
      end Wisdom_Error;

      procedure Compare_Row (Row : String; P, W : R.Vector_Array);
      procedure Compare_Row (Row : String; P, W : R.Vector_Array) is
         Scale : constant Long_Float := Number (Field (Row, 10));
         Bound : constant Long_Float := Number (Field (Row, 11)) * Eps * Scale;
         Label : constant String := Field (Row, 2);
      begin
         for I in P'Range loop
            for C in 1 .. 3 loop
               declare
                  K : constant Natural := 6 * I + C - 1;
               begin
                  Assert
                    (abs (Long_Float (P (I) (C))
                          - Reference (Field (Row, 9), K))
                     <= Bound,
                     Label & " position");
                  Assert
                    (abs (Long_Float (W (I) (C))
                          - Reference (Field (Row, 9), K + 3))
                     <= Bound,
                     Label & " velocity");
                  Assert
                    (abs ((Long_Float (P (I) (C))
                           - Reference (Field (Row, 12), K)))
                     <= 0.05 * Scale + Bound,
                     Label & " X position");
                  Assert
                    (abs ((Long_Float (W (I) (C))
                           - Reference (Field (Row, 12), K + 3)))
                     <= 0.05 * Scale + Bound,
                     Label & " X velocity");
               end;
            end loop;
         end loop;
      end Compare_Row;

      procedure Wisdom_Row (Row : String) is
         Mu        : constant R.Real_Array := Numbers (Field (Row, 3));
         P         : R.Vector_Array := Vectors (Field (Row, 4));
         W         : R.Vector_Array := Vectors (Field (Row, 5));
         P0        : constant R.Vector_Array := P;
         W0        : constant R.Vector_Array := W;
         A, Jp, Jv : R.Vector_Array (P'Range) := [others => [others => 0.0]];
         Scale     : constant Long_Float := Number (Field (Row, 10));
         Dt        : constant Real := Real (Number (Field (Row, 6)));
         Steps     : constant J.Step_Count :=
           J.Step_Count'Value (Field (Row, 7));
         Label     : constant String := Field (Row, 2);
         D         : J.Drift_Result;
      begin
         if Mu'Length = 2 and then Steps = 1 then
            D :=
              J.Kepler_Drift
                (Mu (0) + Mu (1),
                 V.Sub (P (1), P (0)),
                 V.Sub (W (1), W (0)),
                 Dt);
            Assert (D.Kind = Ok, Label & " relative drift");
         end if;
         Assert
           (J.Wisdom_Holman (Mu, P, W, A, Jp, Jv, Dt, Steps).Kind = Ok,
            Label & " map");
         Compare_Row (Row, P, W);
         if Mu'Length = 2 and then Steps = 1 then
            for C in 1 .. 3 loop
               Assert
                 (abs (Long_Float (P (1) (C) - P (0) (C) - D.Pos (C)))
                  <= 64.0 * Eps * Scale,
                  Label & " relative position");
               Assert
                 (abs (Long_Float (W (1) (C) - W (0) (C) - D.Vel (C)))
                  <= 64.0 * Eps * Scale,
                  Label & " relative velocity");
            end loop;
         end if;
         if Steps = 1 then
            Assert
              (J.Wisdom_Holman (Mu, P, W, A, Jp, Jv, -Dt, 1).Kind = Ok,
               Label & " reverse");
            for I in P'Range loop
               for C in 1 .. 3 loop
                  Assert
                    (abs (Long_Float (P (I) (C) - P0 (I) (C)))
                     <= 1000.0 * Eps * Scale,
                     Label & " reverse position");
                  Assert
                    (abs (Long_Float (W (I) (C) - W0 (I) (C)))
                     <= 1000.0 * Eps * Scale,
                     Label & " reverse velocity");
               end loop;
            end loop;
         end if;
      end Wisdom_Row;

      procedure Wisdom_Replay (Suffix : String) is
         T          : Table;
         Read_State : Read_Result;
         Good, Bad  : Natural := 0;
      begin
         Read ("tests/data/wisdom_holman" & Suffix, T, Read_State);
         Assert (Read_State.Ok, Text (Read_State));
         for Row of T.Rows loop
            if Field (Row, 8) = "-" then
               Wisdom_Row (Row);
               Good := Good + 1;
            else
               Assert
                 (Error_Name (Wisdom_Error (Field (Row, 2))) = Field (Row, 8),
                  Field (Row, 2) & " error");
               Bad := Bad + 1;
            end if;
         end loop;
         Assert (Good = 20 and then Bad = 15, "Wisdom row counts");
      end Wisdom_Replay;

      procedure Conics is
         Ecc     : constant R.Real_Array :=
           [0.0, 0.5, 0.9, 0.999, 1.0, 1.5, 5.0];
         Times   : constant R.Real_Array := [0.001, -0.001, 0.1, -0.1];
         P       : constant R.Vector_3 := [1.0, 0.0, 0.0];
         W       : R.Vector_3;
         D, Back : J.Drift_Result;
         Tol     : constant Real := 64.0 * Real'Model_Epsilon;
      begin
         --  Given all conics, when signed drifts run, then energy, angular
         --  momentum, reversal and the f,g determinant are preserved.
         for E of Ecc loop
            W := [0.0, EF.Sqrt (1.0 + E), 0.0];
            for Dt of Times loop
               D := J.Kepler_Drift (1.0, P, W, Dt);
               Assert (D.Kind = Ok, "conic drift");
               Assert
                 (abs (V.Dot (W, W)
                       * 0.5
                       - 1.0
                       - (V.Dot (D.Vel, D.Vel) * 0.5 - 1.0 / V.Norm (D.Pos)))
                  <= Tol,
                  "conic energy");
               declare
                  H0 : constant R.Vector_3 := V.Cross (P, W);
                  H1 : constant R.Vector_3 := V.Cross (D.Pos, D.Vel);
               begin
                  for C in 1 .. 3 loop
                     Assert (abs (H0 (C) - H1 (C)) <= 4.0 * Tol, "angular");
                  end loop;
               end;
               Back := J.Kepler_Drift (1.0, D.Pos, D.Vel, -Dt);
               Assert (Back.Kind = Ok, "conic reverse");
               for C in 1 .. 3 loop
                  Assert (abs (Back.Pos (C) - P (C)) <= 4.0 * Tol, "back pos");
                  Assert (abs (Back.Vel (C) - W (C)) <= 4.0 * Tol, "back vel");
               end loop;
               Assert
                 (abs (D.Pos (1)
                       * (D.Vel (2) / W (2))
                       - D.Vel (1) * (D.Pos (2) / W (2))
                       - 1.0)
                  <= Tol,
                  "determinant");
            end loop;
         end loop;
      end Conics;

      --  Given fixture systems and radial motion, when drifted and
      --  reversed, then all components return within the Rust bounds.
      procedure Radial_And_Systems is
         T          : Table;
         Read_State : Read_Result;
         P, W       : R.Vector_3;
         D, Back    : J.Drift_Result;
         Tol        : constant Real :=
           (if Real'Digits = Float'Digits
            then 500.0 * Real'Model_Epsilon
            else 1.0E-13);
         Speeds     : constant R.Vector_Array :=
           [[0.2, 0.3, -0.1], [-0.2, 0.0, 0.0], [0.0, 0.0, 0.0]];
      begin
         Read ("tests/fixtures/systems.tsv", T, Read_State);
         Assert (Read_State.Ok, Text (Read_State));
         for Row of T.Rows loop
            if Field (Row, 1) in "kepler" | "binary" | "planets" | "chain5"
            then
               declare
                  B : constant R.Real_Array := Numbers (Field (Row, 3));
               begin
                  for C in 1 .. 3 loop
                     P (C) := B (7 + C) - B (C);
                     W (C) := B (10 + C) - B (3 + C);
                  end loop;
                  D := J.Kepler_Drift (B (0) + B (7), P, W, 0.01);
                  Assert (D.Kind = Ok, "system drift");
                  Back := J.Kepler_Drift (B (0) + B (7), D.Pos, D.Vel, -0.01);
                  Assert (Back.Kind = Ok, "system reverse");
                  for C in 1 .. 3 loop
                     Assert (abs (Back.Pos (C) - P (C)) <= Tol, "system pos");
                     Assert (abs (Back.Vel (C) - W (C)) <= Tol, "system vel");
                  end loop;
               end;
            end if;
         end loop;
         P := [1.0, 0.0, 0.0];
         for Speed of Speeds loop
            D := J.Kepler_Drift (2.0, P, Speed, 0.1);
            Assert (D.Kind = Ok, "radial drift");
            Back := J.Kepler_Drift (2.0, D.Pos, D.Vel, -0.1);
            Assert (Back.Kind = Ok, "radial reverse");
            for C in 1 .. 3 loop
               Assert (abs (Back.Pos (C) - P (C)) <= Tol, "radial pos");
               Assert (abs (Back.Vel (C) - Speed (C)) <= Tol, "radial vel");
            end loop;
         end loop;
      end Radial_And_Systems;

      --  Given three bodies, when 1000 steps run, then Wisdom-Holman
      --  energy error stays below 1e-6 and beats the KDK leapfrog.
      procedure Energy_Order is
         T                      : Table;
         Read_State             : Read_Result;
         Pi64                   : constant Long_Float := Ada.Numerics.Pi;
         Dt                     : constant Real := 2.0 * Real (Pi64) / 100.0;
         E0, Wh_Error, Lf_Error : Real;
      begin
         if Real'Digits = Float'Digits then
            return;  --  The Rust energy comparison uses f64 only.

         end if;
         Read ("tests/data/wisdom_holman.tsv", T, Read_State);
         Assert (Read_State.Ok, Text (Read_State));
         declare
            Row       : constant String := T.Rows.First_Element;
            Mu        : constant R.Real_Array := Numbers (Field (Row, 3));
            P         : R.Vector_Array := Vectors (Field (Row, 4));
            W         : R.Vector_Array := Vectors (Field (Row, 5));
            Lp        : R.Vector_Array := P;
            Lw        : R.Vector_Array := W;
            A, Jp, Jv : R.Vector_Array (P'Range);
         begin
            E0 := G.Energy (Mu, P, W, 0.0).Value;
            Wh_Error := 0.0;
            Lf_Error := 0.0;
            for Unused in 1 .. 1000 loop
               Assert
                 (J.Wisdom_Holman (Mu, P, W, A, Jp, Jv, Dt, 1).Kind = Ok,
                  "energy step");
               Wh_Error :=
                 Real'Max
                   (Wh_Error, abs (G.Energy (Mu, P, W, 0.0).Value - E0));
               --  KDK reference from the Rust stages: half kick, drift,
               --  new acceleration, half kick.
               Assert
                 (G.Accelerations (Mu, Lp, 0.0, A).Kind = Ok, "KDK field");
               St.Kick (Lw, A, Dt * 0.5);
               St.Drift (Lp, Lw, Dt);
               Assert
                 (G.Accelerations (Mu, Lp, 0.0, A).Kind = Ok, "KDK field");
               St.Kick (Lw, A, Dt * 0.5);
               Lf_Error :=
                 Real'Max
                   (Lf_Error, abs (G.Energy (Mu, Lp, Lw, 0.0).Value - E0));
            end loop;
            Assert
              (Wh_Error < 1.0E-6 and then Wh_Error < Lf_Error,
               "energy below leapfrog");
         end;
      end Energy_Order;

      --  Given extreme finite radii and signed zeros, when dt is zero,
      --  then bits survive; a nonzero step reports No_Value.
      procedure Extreme_Zeros is
         Smallest : constant Real :=
           Real'Scaling (1.0, Real'Machine_Emin - Real'Machine_Mantissa);
         Radii    : constant R.Real_Array :=
           [Real'Last, Real'Model_Small, Smallest];
         P        : R.Vector_3 := [1.0, -0.0, 0.0];
         W        : constant R.Vector_3 := [0.0, 1.0, -0.0];
         D        : J.Drift_Result;
      begin
         D := J.Kepler_Drift (1.0, P, W, -0.0);
         Assert
           (D.Kind = Ok and then D.Pos (1) = P (1) and then D.Vel (2) = W (2),
            "signed zero drift");
         Assert
           (Real'Copy_Sign (1.0, D.Pos (2)) = -1.0
            and then Real'Copy_Sign (1.0, D.Vel (3)) = -1.0,
            "signed zero bits");
         for Radius of Radii loop
            P := [Radius, -0.0, 0.0];
            D := J.Kepler_Drift (1.0, P, [others => 0.0], -0.0);
            Assert
              (D.Kind = Ok and then D.Pos (1) = Radius, "extreme zero step");
            D := J.Kepler_Drift (1.0, P, [others => 0.0], 1.0);
            Assert (D.Kind = No_Value, "extreme nonzero step");
         end loop;
      end Extreme_Zeros;

      procedure Check (Suffix : String) is
      begin
         Kepler_Replay (Suffix);
         Wisdom_Replay (Suffix);
         Conics;
         Radial_And_Systems;
         Energy_Order;
         Extreme_Zeros;
      end Check;
   end Checks;

   package Check_32 is new Checks (Float);
   package Check_64 is new Checks (Long_Float);

   procedure Check is
   begin
      Check_32.Check ("_f32.tsv");
      Check_64.Check (".tsv");
   end Check;
end Orbit_Checks;
