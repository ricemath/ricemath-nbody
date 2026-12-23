with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Invariants;

package body Ricemath_Nbody.Generic_Real.Units
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   package Gr is new Ricemath_Nbody.Generic_Real.Gravity;
   package Inv is new Ricemath_Nbody.Generic_Real.Invariants;
   Good : constant Error := (Ok, 0, 0);

   function Finite (X : Real) return Boolean
   is (X <= Real'Last and then X >= -Real'Last);

   function Failure (E : Error) return Result
   is ((Kind          => E.Kind,
        Name_Length   => E.Name_Length,
        Reason_Length => E.Reason_Length,
        State         => E,
        Units         => <>));

   function Sqrt_32 (X : Float) return Float
   with Import, Convention => Intrinsic, External_Name => "sqrtf";
   function Sqrt_64 (X : Long_Float) return Long_Float
   with Import, Convention => Intrinsic, External_Name => "sqrt";
   function Sqrt (X : Real) return Real
   is (if Real'Digits = Float'Digits
       then Real (Sqrt_32 (Float (X)))
       else Real (Sqrt_64 (Long_Float (X))));

   --  Good when X is finite and above 0.
   function Positive_Check (Name : String; X : Real) return Error
   is (if Finite (X) and then X > 0.0
       then Good
       else Invalid (Name, "must be finite and above 0"));

   function Henon_Units_Hm86
     (Total_Mass, Virial_Radius, G : Real) return Result
   is
      E    : Result := Failure (Positive_Check ("total_mass", Total_Mass));
      Time : Real;
   begin
      if E.Kind = Ok then
         E := Failure (Positive_Check ("virial_radius", Virial_Radius));
      end if;
      if E.Kind = Ok then
         E := Failure (Positive_Check ("g", G));
      end if;
      if E.Kind /= Ok then
         return E;
      end if;
      Time :=
        Sqrt
          (Virial_Radius * Virial_Radius * Virial_Radius / (G * Total_Mass));
      if not (Finite (Time) and then Time > 0.0) then
         return
           Failure
             (No_Value_Error ("the time unit is not a finite positive value"));
      end if;
      return
        (State  => Good,
         Units  => (Length => Virial_Radius, Mass => Total_Mass, Time => Time),
         others => <>);
   end Henon_Units_Hm86;

   function Check (U : Unit_System; Pos, Vel : Vector_Array) return Error;
   function Apply
     (U : Unit_System; Pos, Vel : in out Vector_Array; FP, FV : Real)
      return Result;

   function Check (U : Unit_System; Pos, Vel : Vector_Array) return Error is
   begin
      declare
         E : constant Error := Positive_Check ("length", U.Length);
      begin
         if E.Kind /= Ok then
            return E;
         end if;
      end;
      declare
         E : constant Error := Positive_Check ("mass", U.Mass);
      begin
         if E.Kind /= Ok then
            return E;
         end if;
      end;
      declare
         E : constant Error := Positive_Check ("time", U.Time);
      begin
         if E.Kind /= Ok then
            return E;
         end if;
      end;
      declare
         E : constant Error := Gr.Check_Vectors ("pos", Pos, Pos'Length);
      begin
         if E.Kind /= Ok then
            return E;
         end if;
      end;
      declare
         E : constant Error := Gr.Check_Len ("vel", Vel'Length, Pos'Length);
      begin
         if E.Kind /= Ok then
            return E;
         end if;
      end;
      return Gr.Check_Vectors ("vel", Vel, Pos'Length);
   end Check;

   --  Multiplies Pos by FP and Vel by FV; nothing changes on an error.
   function Apply
     (U : Unit_System; Pos, Vel : in out Vector_Array; FP, FV : Real)
      return Result
   is
      All_Good : Boolean := Finite (FP) and then Finite (FV);
   begin
      for P of Pos loop
         for X of P loop
            All_Good := All_Good and then Finite (X * FP);
         end loop;
      end loop;
      for P of Vel loop
         for X of P loop
            All_Good := All_Good and then Finite (X * FV);
         end loop;
      end loop;
      if not All_Good then
         return Failure (No_Value_Error ("a converted value is not finite"));
      end if;
      for I in Pos'Range loop
         for C in 1 .. 3 loop
            Pos (I) (C) := Pos (I) (C) * FP;
         end loop;
      end loop;
      for I in Vel'Range loop
         for C in 1 .. 3 loop
            Vel (I) (C) := Vel (I) (C) * FV;
         end loop;
      end loop;
      return (State => Good, Units => U, others => <>);
   end Apply;

   function To_Physical
     (U : Unit_System; Pos, Vel : in out Vector_Array) return Result
   is
      E : constant Error := Check (U, Pos, Vel);
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return Apply (U, Pos, Vel, U.Length, U.Length / U.Time);
   end To_Physical;

   function From_Physical
     (U : Unit_System; Pos, Vel : in out Vector_Array) return Result
   is
      E : constant Error := Check (U, Pos, Vel);
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      return Apply (U, Pos, Vel, 1.0 / U.Length, U.Time / U.Length);
   end From_Physical;

   function To_Henon_Hm86
     (Mu : in out Real_Array; Pos, Vel : in out Vector_Array) return Result
   is
      N      : constant Natural := Mu'Length;
      E      : Result := Failure (Gr.Check_Mu (Mu));
      Mass   : Real := 0.0;
      Energy : Gr.Result;
      Frame  : Inv.Result;
      Length : Real;
      Time   : Real;
   begin
      if E.Kind = Ok then
         E := Failure (Gr.Check_Vectors ("pos", Pos, N));
      end if;
      if E.Kind = Ok then
         E := Failure (Gr.Check_Vectors ("vel", Vel, N));
      end if;
      if E.Kind /= Ok then
         return E;
      end if;
      for M of Mu loop
         Mass := Mass + M;
      end loop;
      E := Failure (Positive_Check ("mu", Mass));
      if E.Kind /= Ok then
         return E;
      end if;
      Frame := Inv.To_Center_Of_Mass_Frame (Mu, Pos, Vel);
      if Frame.Kind /= Ok then
         return Failure (Frame.State);
      end if;
      Energy := Gr.Energy (Mu, Pos, Vel, 0.0);
      if Energy.Kind /= Ok then
         return Failure (Energy.State);
      end if;
      if Energy.Value >= 0.0 then
         return
           Failure
             (No_Value_Error ("the system is not bound (energy at least 0)"));
      end if;
      Length := -(Mass * Mass) / (4.0 * Energy.Value);
      Time := Sqrt (Length * Length * Length / Mass);
      if not (Finite (Length)
              and then Length > 0.0
              and then Finite (Time)
              and then Time > 0.0)
      then
         return
           Failure
             (No_Value_Error ("a unit size is not a finite positive value"));
      end if;
      E :=
        From_Physical
          ((Length => Length, Mass => Mass, Time => Time), Pos, Vel);
      if E.Kind /= Ok then
         return E;
      end if;
      for M of Mu loop
         M := M / Mass;
      end loop;
      return
        (State  => Good,
         Units  => (Length => Length, Mass => Mass, Time => Time),
         others => <>);
   end To_Henon_Hm86;

   function Henon_Units_Hm86
     (Total_Mass, Virial_Radius, G : Measured; Corr : Real_Array := No_Corr)
      return Result_U
   is
      Plain   : constant Result :=
        Henon_Units_Hm86 (Total_Mass.Value, Virial_Radius.Value, G.Value);
      Outputs : Measured_Outs (0 .. 2);
      Status  : Integer := 0;
   begin
      if Plain.Kind = Ok then
         Propagate
           (Henon_Units_Hm86_Id,
            [Total_Mass.Value, Virial_Radius.Value, G.Value],
            [Total_Mass.Std_Dev, Virial_Radius.Std_Dev, G.Std_Dev],
            Corr,
            Outputs,
            Status);
      end if;
      if Plain.Kind /= Ok or else Status /= 0 then
         declare
            Kind : constant Integer := Status mod 256;
            E    : constant Error :=
              (if Plain.Kind /= Ok
               then Plain.State
               elsif Kind = 6
               then Invalid ("std_dev", "must be finite and not negative")
               elsif Kind = 7
               then Invalid ("corr", "is not a valid correlation matrix")
               else No_Value_Error ("every output is unavailable"));
         begin
            return
              (Kind          => E.Kind,
               Name_Length   => E.Name_Length,
               Reason_Length => E.Reason_Length,
               State         => E,
               others        => <>);
         end;
      end if;
      --  The values of the plain Ada call: same bits as the plain result.
      Outputs (0).Value := Plain.Units.Length;
      Outputs (1).Value := Plain.Units.Mass;
      Outputs (2).Value := Plain.Units.Time;
      return
        (State  => Good,
         Length => Outputs (0),
         Mass   => Outputs (1),
         Time   => Outputs (2),
         others => <>);
   end Henon_Units_Hm86;
end Ricemath_Nbody.Generic_Real.Units;
