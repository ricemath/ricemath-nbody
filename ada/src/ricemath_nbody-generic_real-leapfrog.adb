with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Stages;

package body Ricemath_Nbody.Generic_Real.Leapfrog
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   package G is new Ricemath_Nbody.Generic_Real.Gravity;
   package S is new Ricemath_Nbody.Generic_Real.Stages;
   type Mode is (Kdk, Dkd, Compensated);
   function Wrap (E : Error) return Result
   is ((E.Kind, E.Name_Length, E.Reason_Length, E));
   procedure Update
     (X      : in out Vector_Array;
      Rate   : Vector_Array;
      C      : in out Vector_Array;
      H      : Real;
      Method : Mode);
   procedure Update
     (X      : in out Vector_Array;
      Rate   : Vector_Array;
      C      : in out Vector_Array;
      H      : Real;
      Method : Mode)
   is
      Y, Sum : Real;
   begin
      if Method /= Compensated then
         S.Kick (X, Rate, H);
         return;
      end if;
      for I in 0 .. X'Length - 1 loop
         for J in 1 .. 3 loop
            Y := H * Rate (Rate'First + I) (J) - C (C'First + I) (J);
            Sum := X (X'First + I) (J) + Y;
            C (C'First + I) (J) := (Sum - X (X'First + I) (J)) - Y;
            X (X'First + I) (J) := Sum;
         end loop;
      end loop;
   end Update;
   function Finite_Rows (X : Vector_Array) return Boolean
   is (for all Row of X =>
         (for all C of Row => C <= Real'Last and then C >= -Real'Last));
   type Saved_State
     (N : Natural;
      K : Natural)
   is record
      P, V, A : Vector_Array (1 .. N);
      Pc, Vc  : Vector_Array (1 .. K);
   end record;
   function Advance
     (Mu                    : Real_Array;
      Pos, Vel, Acc, Pc, Vc : in out Vector_Array;
      Softening, Dt         : Real;
      Steps                 : Step_Count;
      Method                : Mode) return Result;
   procedure Restore
     (S : Saved_State; Pos, Vel, Acc, Pc, Vc : in out Vector_Array);
   procedure Restore
     (S : Saved_State; Pos, Vel, Acc, Pc, Vc : in out Vector_Array) is
   begin
      Pos := S.P;
      Vel := S.V;
      Acc := S.A;
      Pc := S.Pc;
      Vc := S.Vc;
   end Restore;
   function Run
     (Mu                    : Real_Array;
      Pos, Vel, Acc, Pc, Vc : in out Vector_Array;
      Softening, Dt         : Real;
      Steps                 : Step_Count;
      Method                : Mode) return Result;
   function Run
     (Mu                    : Real_Array;
      Pos, Vel, Acc, Pc, Vc : in out Vector_Array;
      Softening, Dt         : Real;
      Steps                 : Step_Count;
      Method                : Mode) return Result
   is
      E : Result := Wrap (G.Check_Mu (Mu));
      N : constant Natural := Mu'Length;
   begin
      if E.Kind = Ok then
         E := Wrap (G.Check_Vectors ("pos", Pos, N));
      end if;
      if E.Kind = Ok then
         E := Wrap (G.Check_Vectors ("vel", Vel, N));
      end if;
      if E.Kind = Ok then
         E := Wrap (G.Check_Len ("acc", Acc'Length, N));
      end if;
      if E.Kind = Ok then
         E := Wrap (G.Check_Softening (Softening));
      end if;
      if E.Kind = Ok then
         E := Wrap (G.Check_Finite ("dt", Dt));
      end if;
      if E.Kind = Ok and then Method = Compensated then
         E := Wrap (G.Check_Vectors ("pos_c", Pc, N));
         if E.Kind = Ok then
            E := Wrap (G.Check_Vectors ("vel_c", Vc, N));
         end if;
      end if;
      if E.Kind /= Ok then
         return E;
      end if;
      declare
         Saved  : constant Saved_State :=
           (N  => Pos'Length,
            K  => Pc'Length,
            P  => Pos,
            V  => Vel,
            A  => Acc,
            Pc => Pc,
            Vc => Vc);
         Answer : constant Result :=
           Advance (Mu, Pos, Vel, Acc, Pc, Vc, Softening, Dt, Steps, Method);
      begin
         if Answer.Kind /= Ok then
            --  An overflow of a valid input is No_Value, and nothing changes.
            Restore (Saved, Pos, Vel, Acc, Pc, Vc);
            return
              (if Answer.State.Kind = Invalid_Input
               then Wrap (No_Value_Error ("a step overflowed the type range"))
               else Answer);
         end if;
         return Answer;
      end;
   end Run;
   function Advance
     (Mu                    : Real_Array;
      Pos, Vel, Acc, Pc, Vc : in out Vector_Array;
      Softening, Dt         : Real;
      Steps                 : Step_Count;
      Method                : Mode) return Result
   is
      F    : G.Result;
      Half : constant Real := Dt * 0.5;
   begin
      if Method /= Dkd then
         F := G.Accelerations (Mu, Pos, Softening, Acc);
         if F.Kind /= Ok then
            return Wrap (F.State);
         end if;
      end if;
      for Step in 1 .. Steps loop
         if Method = Dkd then
            S.Drift (Pos, Vel, Half);
         else
            Update (Vel, Acc, Vc, Half, Method);
            Update (Pos, Vel, Pc, Dt, Method);
         end if;
         F := G.Accelerations (Mu, Pos, Softening, Acc);
         if F.Kind /= Ok then
            return Wrap (F.State);
         end if;
         if Method = Dkd then
            S.Kick (Vel, Acc, Dt);
            S.Drift (Pos, Vel, Half);
         else
            Update (Vel, Acc, Vc, Half, Method);
         end if;
      end loop;
      if not (Finite_Rows (Pos) and then Finite_Rows (Vel)) then
         return Wrap (No_Value_Error ("a step overflowed the type range"));
      end if;
      return Wrap ((Ok, 0, 0));
   end Advance;
   function Leapfrog_Kdk
     (Mu            : Real_Array;
      Pos, Vel, Acc : in out Vector_Array;
      Softening, Dt : Real;
      Steps         : Step_Count) return Result
   is
      Pc, Vc : Vector_Array (1 .. 0);
   begin
      return Run (Mu, Pos, Vel, Acc, Pc, Vc, Softening, Dt, Steps, Kdk);
   end Leapfrog_Kdk;
   function Leapfrog_Dkd
     (Mu            : Real_Array;
      Pos, Vel, Acc : in out Vector_Array;
      Softening, Dt : Real;
      Steps         : Step_Count) return Result
   is
      Pc, Vc : Vector_Array (1 .. 0);
   begin
      return Run (Mu, Pos, Vel, Acc, Pc, Vc, Softening, Dt, Steps, Dkd);
   end Leapfrog_Dkd;
   function Leapfrog_Kdk_Compensated
     (Mu                          : Real_Array;
      Pos, Vel, Acc, Pos_C, Vel_C : in out Vector_Array;
      Softening, Dt               : Real;
      Steps                       : Step_Count) return Result
   is (Run
         (Mu, Pos, Vel, Acc, Pos_C, Vel_C, Softening, Dt, Steps, Compensated));
end Ricemath_Nbody.Generic_Real.Leapfrog;
