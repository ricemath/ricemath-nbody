with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Vector;

package body Ricemath_Nbody.Generic_Real.Jacobi
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   package G is new Ricemath_Nbody.Generic_Real.Gravity;
   package V is new Ricemath_Nbody.Generic_Real.Vector;
   package EF is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Good : constant Error := (Ok, 0, 0);
   C64  : constant Long_Float := 0.1;

   type Pair is record
      C, S : Real;
   end record;

   function Failure (E : Error) return Result;
   function Drift_Failure (E : Error) return Drift_Result;
   function Finite (X : Real) return Boolean;
   function Finite_All (X : Vector_Array) return Boolean;
   function Range_Error return Error;
   function Inner_Error return Error;
   function Check_Inputs
     (Mu               : Real_Array;
      Pos, Vel         : Vector_Array;
      Out_Pos, Out_Vel : Vector_Array) return Error;
   function Check_Result (Mass : Real; Y : Vector_Array) return Error;
   function Forward
     (Mu : Real_Array; X : Vector_Array; Y : in out Vector_Array) return Error;
   function Inverse
     (Mu : Real_Array; X : Vector_Array; Y : in out Vector_Array) return Error;
   function Stumpff (Z : Real) return Pair;
   procedure Universal_Anomaly
     (R0, Radial, Root_Gm, Alpha, Dt : Real;
      Chi                            : out Real;
      Found                          : out Boolean);
   function Check_Kepler
     (Gm : Real; Pos, Vel : Vector_3; Dt : Real) return Error;
   function Perturbation
     (Mu             : Real_Array;
      Pos, Work, Acc : in out Vector_Array;
      Jpos           : Vector_Array;
      Jvel           : in out Vector_Array;
      H              : Real) return Error;
   function Drift_All
     (Mu         : Real_Array;
      Jpos, Jvel : in out Vector_Array;
      Dt         : Real;
      Mass       : out Real) return Error;
   function Check_Wisdom
     (Mu            : Real_Array;
      Pos, Vel, Acc : Vector_Array;
      Jpos, Jvel    : Vector_Array;
      Dt            : Real) return Error;

   function Failure (E : Error) return Result
   is ((E.Kind, E.Name_Length, E.Reason_Length, E));

   function Drift_Failure (E : Error) return Drift_Result
   is ((E.Kind, E.Name_Length, E.Reason_Length, E, others => <>));

   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   function Finite_All (X : Vector_Array) return Boolean is
   begin
      for Item of X loop
         for P of Item loop
            if not Finite (P) then
               return False;
            end if;
         end loop;
      end loop;
      return True;
   end Finite_All;

   function Range_Error return Error
   is (No_Value_Error
         ("the coordinate transform exceeds the range of the type"));

   function Inner_Error return Error
   is (No_Value_Error ("Wisdom-Holman inner evaluation failed"));

   function Check_Inputs
     (Mu               : Real_Array;
      Pos, Vel         : Vector_Array;
      Out_Pos, Out_Vel : Vector_Array) return Error
   is
      N : constant Natural := Mu'Length;
      E : Result := Failure (G.Check_Mu (Mu));
   begin
      if E.Kind = Ok and then not (Mu (Mu'First) > 0.0) then
         E := Failure (Invalid ("mu", "the first value must be above 0"));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Vectors ("pos", Pos, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Vectors ("vel", Vel, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Len ("out_pos", Out_Pos'Length, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Len ("out_vel", Out_Vel'Length, N));
      end if;
      return E.State;
   end Check_Inputs;

   function Check_Result (Mass : Real; Y : Vector_Array) return Error
   is (if Finite (Mass) and then Finite_All (Y) then Good else Range_Error);

   --  rho_k = x_k - s / m, then s += mu_k x_k, m += mu_k; rho_0 = s / m.
   function Forward
     (Mu : Real_Array; X : Vector_Array; Y : in out Vector_Array) return Error
   is
      M0   : constant Real := Mu (Mu'First);
      Mass : Real := M0;
      Sum  : Vector_3 := V.Scale (M0, X (X'First));
   begin
      for K in 1 .. Mu'Length - 1 loop
         for C in 1 .. 3 loop
            Y (Y'First + K) (C) := X (X'First + K) (C) - Sum (C) / Mass;
         end loop;
         Sum := V.Add (Sum, V.Scale (Mu (Mu'First + K), X (X'First + K)));
         Mass := Mass + Mu (Mu'First + K);
      end loop;
      for C in 1 .. 3 loop
         Y (Y'First) (C) := Sum (C) / Mass;
      end loop;
      return Check_Result (Mass, Y);
   end Forward;

   --  R_k = R_(k-1) + (mu_k / M_k) rho_k, in body order.
   function Inverse
     (Mu : Real_Array; X : Vector_Array; Y : in out Vector_Array) return Error
   is
      M0    : constant Real := Mu (Mu'First);
      Mass  : Real := M0;
      Sum   : Vector_3 := [others => 0.0];
      Total : Real;
      Big   : Vector_3;
   begin
      for K in 1 .. Mu'Length - 1 loop
         Mass := Mass + Mu (Mu'First + K);
         Sum :=
           V.Add (Sum, V.Scale (Mu (Mu'First + K) / Mass, X (X'First + K)));
      end loop;
      Total := Mass;
      Big := V.Sub (X (X'First), Sum);
      Y (Y'First) := Big;
      Mass := M0;
      for K in 1 .. Mu'Length - 1 loop
         Y (Y'First + K) := V.Add (X (X'First + K), Big);
         Mass := Mass + Mu (Mu'First + K);
         Big :=
           V.Add (Big, V.Scale (Mu (Mu'First + K) / Mass, X (X'First + K)));
      end loop;
      return Check_Result (Total, Y);
   end Inverse;

   function To_Jacobi
     (Mu               : Real_Array;
      Pos, Vel         : Vector_Array;
      Out_Pos, Out_Vel : in out Vector_Array) return Result
   is
      E : Result := Failure (Check_Inputs (Mu, Pos, Vel, Out_Pos, Out_Vel));
   begin
      if E.Kind = Ok then
         E := Failure (Forward (Mu, Pos, Out_Pos));
      end if;
      if E.Kind = Ok then
         E := Failure (Forward (Mu, Vel, Out_Vel));
      end if;
      return E;
   end To_Jacobi;

   function From_Jacobi
     (Mu               : Real_Array;
      Pos, Vel         : Vector_Array;
      Out_Pos, Out_Vel : in out Vector_Array) return Result
   is
      E : Result := Failure (Check_Inputs (Mu, Pos, Vel, Out_Pos, Out_Vel));
   begin
      if E.Kind = Ok then
         E := Failure (Inverse (Mu, Pos, Out_Pos));
      end if;
      if E.Kind = Ok then
         E := Failure (Inverse (Mu, Vel, Out_Vel));
      end if;
      return E;
   end From_Jacobi;

   --  Stumpff functions c2 and c3 of z: series near zero, else closed form.
   function Stumpff (Z : Real) return Pair is
      C, S, Dc, Ds, Q : Real;
   begin
      if abs Z < Real (C64) then
         C := 0.5;
         S := Real (1) / Real (6);
         Dc := C;
         Ds := S;
         for K in 1 .. 12 loop
            Dc := -Dc * Z / Real ((2 * K + 1) * (2 * K + 2));
            Ds := -Ds * Z / Real ((2 * K + 2) * (2 * K + 3));
            C := C + Dc;
            S := S + Ds;
         end loop;
         return (C, S);
      elsif Z > 0.0 then
         Q := EF.Sqrt (Z);
         return ((1.0 - EF.Cos (Q)) / Z, (Q - EF.Sin (Q)) / (Q * Z));
      else
         Q := EF.Sqrt (-Z);
         return ((1.0 - EF.Cosh (Q)) / Z, (EF.Sinh (Q) - Q) / (Q * (-Z)));
      end if;
   end Stumpff;

   --  Newton iteration for the universal anomaly; Found = False after 50
   --  updates without convergence or on a nonfinite value.
   procedure Universal_Anomaly
     (R0, Radial, Root_Gm, Alpha, Dt : Real;
      Chi                            : out Real;
      Found                          : out Boolean)
   is
      Z, A, B, Residual, Derivative, Step : Real;
      P                                   : Pair;
   begin
      Found := False;
      Chi := (if Alpha > 0.0 then Root_Gm * Alpha * Dt else Root_Gm * Dt / R0);
      for Unused in 1 .. 50 loop
         Z := Alpha * Chi * Chi;
         if not Finite (Z) then
            return;
         end if;
         P := Stumpff (Z);
         A := R0 * Radial / Root_Gm;
         B := 1.0 - Alpha * R0;
         Residual :=
           A
           * Chi
           * Chi
           * P.C
           + B * Chi * Chi * Chi * P.S
           + R0 * Chi
           - Root_Gm * Dt;
         Derivative := A * Chi * (1.0 - Z * P.S) + B * Chi * Chi * P.C + R0;
         Step := Residual / Derivative;
         Chi := Chi - Step;
         exit when not Finite (Chi) or else not Finite (Step);
         if abs Step <= Real (4) * Real'Model_Epsilon * abs Chi then
            Found := True;
            return;
         end if;
      end loop;
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         --  Elementary functions can raise instead of returning infinity.
         Found := False;
   end Universal_Anomaly;

   function Check_Kepler
     (Gm : Real; Pos, Vel : Vector_3; Dt : Real) return Error
   is
      E : Result := Failure (G.Check_Finite ("gm", Gm));
   begin
      if E.Kind = Ok and then Gm <= 0.0 then
         E := Failure (Invalid ("gm", "must be above 0"));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Vectors ("pos", [Pos], 1));
      end if;
      if E.Kind = Ok and then (for all P of Pos => P = 0.0) then
         E := Failure (Invalid ("pos", "must be nonzero"));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Vectors ("vel", [Vel], 1));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Finite ("dt", Dt));
      end if;
      return E.State;
   end Check_Kepler;

   function Kepler_Drift
     (Gm : Real; Pos, Vel : Vector_3; Dt : Real) return Drift_Result
   is
      E                               : constant Error :=
        Check_Kepler (Gm, Pos, Vel, Dt);
      R0, Root_Gm, Radial, Alpha, Chi : Real;
      R, Fd, Gd, F, Gg                : Real;
      Found                           : Boolean;
      P                               : Pair;
      Next, Next_V                    : Vector_3;
   begin
      if E.Kind /= Ok then
         return Drift_Failure (E);
      end if;
      if Dt = 0.0 then
         return (Ok, 0, 0, Good, Pos, Vel);
      end if;
      R0 := V.Norm (Pos);
      Root_Gm := EF.Sqrt (Gm);
      Radial := V.Dot (Pos, Vel) / R0;
      Alpha := 2.0 / R0 - V.Dot (Vel, Vel) / Gm;
      Universal_Anomaly (R0, Radial, Root_Gm, Alpha, Dt, Chi, Found);
      if not Found then
         return
           Drift_Failure
             (No_Value_Error
                ("the universal Kepler iteration did not converge"));
      end if;
      P := Stumpff (Alpha * Chi * Chi);
      F := 1.0 - Chi * Chi * P.C / R0;
      Gg := Dt - Chi * Chi * Chi * P.S / Root_Gm;
      Next := V.Add (V.Scale (F, Pos), V.Scale (Gg, Vel));
      R := V.Norm (Next);
      Fd := Root_Gm / (R * R0) * (Alpha * Chi * Chi * Chi * P.S - Chi);
      Gd := 1.0 - Chi * Chi * P.C / R;
      Next_V := V.Add (V.Scale (Fd, Pos), V.Scale (Gd, Vel));
      if R > 0.0 and then Finite (R) and then Finite_All ([Next, Next_V]) then
         return (Ok, 0, 0, Good, Next, Next_V);
      end if;
      return
        Drift_Failure
          (No_Value_Error ("the Kepler drift exceeds the range of the type"));
   end Kepler_Drift;

   --  Kick of the Jacobi velocities: positions from Jpos, field, forward map,
   --  then the Keplerian part of the field is removed. Work is overwritten.
   function Perturbation
     (Mu             : Real_Array;
      Pos, Work, Acc : in out Vector_Array;
      Jpos           : Vector_Array;
      Jvel           : in out Vector_Array;
      H              : Real) return Error
   is
      Central              : constant Real := Mu (Mu'First);
      Mass                 : Real := Central;
      Previous, Gm, Radius : Real;
      E                    : Result := Failure (Inverse (Mu, Jpos, Pos));
   begin
      if E.Kind = Ok then
         E := Failure (G.Accelerations (Mu, Pos, 0.0, Acc).State);
      end if;
      if E.Kind = Ok then
         E := Failure (Forward (Mu, Acc, Work));
      end if;
      if E.Kind /= Ok then
         return E.State;
      end if;
      for K in 1 .. Mu'Length - 1 loop
         Previous := Mass;
         Mass := Mass + Mu (Mu'First + K);
         Gm := Central * Mass / Previous;
         Radius := V.Norm (Jpos (Jpos'First + K));
         Work (Work'First + K) :=
           V.Add
             (Work (Work'First + K),
              V.Scale
                (Gm / (Radius * Radius * Radius), Jpos (Jpos'First + K)));
         Jvel (Jvel'First + K) :=
           V.Add (Jvel (Jvel'First + K), V.Scale (H, Work (Work'First + K)));
      end loop;
      return Check_Result (Mass, Work);
   end Perturbation;

   --  Body 0 drifts in a line; body k moves on its Kepler orbit. Mass is
   --  the total mass as the loop sums it.
   function Drift_All
     (Mu         : Real_Array;
      Jpos, Jvel : in out Vector_Array;
      Dt         : Real;
      Mass       : out Real) return Error
   is
      Central  : constant Real := Mu (Mu'First);
      Previous : Real;
   begin
      Mass := Central;
      Jpos (Jpos'First) :=
        V.Add (Jpos (Jpos'First), V.Scale (Dt, Jvel (Jvel'First)));
      for K in 1 .. Mu'Length - 1 loop
         Previous := Mass;
         Mass := Mass + Mu (Mu'First + K);
         declare
            D : constant Drift_Result :=
              Kepler_Drift
                (Central * Mass / Previous,
                 Jpos (Jpos'First + K),
                 Jvel (Jvel'First + K),
                 Dt);
         begin
            if D.Kind /= Ok then
               return Inner_Error;
            end if;
            Jpos (Jpos'First + K) := D.Pos;
            Jvel (Jvel'First + K) := D.Vel;
         end;
      end loop;
      return Good;
   end Drift_All;

   function Check_Wisdom
     (Mu            : Real_Array;
      Pos, Vel, Acc : Vector_Array;
      Jpos, Jvel    : Vector_Array;
      Dt            : Real) return Error
   is
      N : constant Natural := Mu'Length;
      E : Result := Failure (G.Check_Mu (Mu));
   begin
      if E.Kind = Ok then
         E := Failure (G.Check_Vectors ("pos", Pos, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Vectors ("vel", Vel, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Len ("acc", Acc'Length, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Finite ("dt", Dt));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Len ("jpos", Jpos'Length, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Len ("jvel", Jvel'Length, N));
      end if;
      if E.Kind = Ok and then not (Mu (Mu'First) > 0.0) then
         E := Failure (Invalid ("mu", "the first value must be above 0"));
      end if;
      return E.State;
   end Check_Wisdom;

   function Wisdom_Holman
     (Mu         : Real_Array;
      Pos, Vel   : in out Vector_Array;
      Acc        : in out Vector_Array;
      Jpos, Jvel : in out Vector_Array;
      Dt         : Real;
      Steps      : Step_Count) return Result
   is
      use type Interfaces.Unsigned_32;
      E    : Result :=
        Failure (Check_Wisdom (Mu, Pos, Vel, Acc, Jpos, Jvel, Dt));
      Half : constant Real := Dt * 0.5;
      Mass : Real := 0.0;
   begin
      if E.Kind /= Ok then
         return E;
      end if;
      if G.Accelerations (Mu, Pos, 0.0, Acc).State.Kind /= Ok then
         return Failure (Inner_Error);
      end if;
      if Steps = 0 or else Dt = 0.0 then
         return Failure (Good);
      end if;
      if To_Jacobi (Mu, Pos, Vel, Jpos, Jvel).Kind /= Ok then
         return Failure (Inner_Error);
      end if;
      for Unused in 1 .. Steps loop
         E := Failure (Perturbation (Mu, Pos, Vel, Acc, Jpos, Jvel, Half));
         if E.Kind = Ok then
            E := Failure (Drift_All (Mu, Jpos, Jvel, Dt, Mass));
         end if;
         if E.Kind = Ok then
            E := Failure (Perturbation (Mu, Pos, Vel, Acc, Jpos, Jvel, Half));
         end if;
         if E.Kind /= Ok then
            return Failure (Inner_Error);
         end if;
         E := Failure (Check_Result (Mass, Jvel));
         if E.Kind /= Ok then
            return E;
         end if;
      end loop;
      if From_Jacobi (Mu, Jpos, Jvel, Pos, Vel).Kind /= Ok then
         return Failure (Inner_Error);
      end if;
      return Failure (Good);
   end Wisdom_Holman;
end Ricemath_Nbody.Generic_Real.Jacobi;
