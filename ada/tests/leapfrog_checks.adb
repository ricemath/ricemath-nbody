with Ada.Numerics.Generic_Elementary_Functions;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Leapfrog;

package body Leapfrog_Checks is
   use AUnit.Assertions;
   use Ricemath_Nbody;
   generic
      type Real is digits <>;
   procedure Properties;
   procedure Properties is
      package R is new Ricemath_Nbody.Generic_Real (Real);
      package G is new R.Gravity;
      package L is new R.Leapfrog;
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      use type R.Vector_Array;
      P0                               : constant R.Vector_Array :=
        [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
      V0                               : constant R.Vector_Array :=
        [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
      Mu                               : constant R.Real_Array := [1.0, 0.0];
      P, V, A, B, Pc, Vc, Q, W, Qc, Wc : R.Vector_Array (0 .. 1);
      E                                : L.Result;
      F                                : G.Result;
      Nan                              : constant Real :=
        Real (Fixture_Reader.Number ("nan"));
      function Run
        (Dkd : Boolean; Dt : Real; N : L.Step_Count) return L.Result;
      function Run (Dkd : Boolean; Dt : Real; N : L.Step_Count) return L.Result
      is (if Dkd
          then L.Leapfrog_Dkd (Mu, P, V, A, 0.0, Dt, N)
          else L.Leapfrog_Kdk (Mu, P, V, A, 0.0, Dt, N));
      function Energy_Error (Dkd : Boolean; N : Positive) return Real;
      function Energy_Error (Dkd : Boolean; N : Positive) return Real is
         Mass             : constant R.Real_Array := [1.0, 0.5];
         Dt               : constant Real :=
           Real (6.283_185_307_179_586)
           * Math.Sqrt ((2.0 / 3.0)**3 / 1.5)
           / Real (N);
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
            Assert (E.Kind = Ok and then P = P0 and then V = V0, "zero");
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
      P := P0;
      V := V0;
      E := Run (False, 0.01, 3);
      F := G.Accelerations (Mu, P, 0.0, B);
      Assert (F.Kind = Ok and then A = B, "KDK scratch");
      P := P0;
      V := V0;
      F := G.Accelerations (Mu, [[0.0, 0.0, 0.0], [1.0, 0.005, 0.0]], 0.0, B);
      E := Run (True, 0.01, 1);
      Assert (F.Kind = Ok and then E.Kind = Ok and then A = B, "DKD midpoint");
      --  Given persistent corrections, when split, then calls agree exactly.
      P := P0;
      V := V0;
      Pc := [others => [others => 0.0]];
      Vc := Pc;
      Q := P;
      W := V;
      Qc := Pc;
      Wc := Vc;
      E := L.Leapfrog_Kdk_Compensated (Mu, P, V, A, Pc, Vc, 0.0, 0.001, 123);
      Assert (E.Kind = Ok, "compensated whole");
      E := L.Leapfrog_Kdk_Compensated (Mu, Q, W, B, Qc, Wc, 0.0, 0.001, 7);
      Assert (E.Kind = Ok, "compensated first");
      E := L.Leapfrog_Kdk_Compensated (Mu, Q, W, B, Qc, Wc, 0.0, 0.001, 116);
      Assert
        (E.Kind = Ok
         and then P = Q
         and then V = W
         and then A = B
         and then Pc = Qc
         and then Vc = Wc,
         "persistent corrections");
   end Properties;
   procedure Check_32 is new Properties (Float);
   procedure Check_64 is new Properties (Long_Float);
   procedure Check is
   begin
      Check_32;
      Check_64;
   end Check;
end Leapfrog_Checks;
