with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Stages;

package body Ricemath_Nbody.Generic_Real.Leapfrog
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   package G is new Ricemath_Nbody.Generic_Real.Gravity;
   package S is new Ricemath_Nbody.Generic_Real.Stages;
   use type Interfaces.Unsigned_32;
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
      E    : Result := Wrap (G.Check_Mu (Mu));
      F    : G.Result;
      Half : constant Real := Dt * 0.5;
      N    : constant Natural := Mu'Length;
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
      return Wrap ((Ok, 0, 0));
   end Run;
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
