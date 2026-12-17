--  The operation order is that of src/hybrid.rs, so that results have the
--  same bits.

with Ricemath_Nbody.Generic_Real.Encounter;
with Ricemath_Nbody.Generic_Real.Jacobi;
with Ricemath_Nbody.Generic_Real.Vector;

package body Ricemath_Nbody.Generic_Real.Hybrid
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   use type Interfaces.Unsigned_8;
   use type Interfaces.Unsigned_32;

   package E is new Ricemath_Nbody.Generic_Real.Encounter;
   package J is new Ricemath_Nbody.Generic_Real.Jacobi;
   package W3 is new Ricemath_Nbody.Generic_Real.Vector;

   Good : constant Error := (Ok, 0, 0);
   Zero : constant Vector_3 := [0.0, 0.0, 0.0];

   function Cbrt_32 (X : Float) return Float
   with Import, Convention => Intrinsic, External_Name => "cbrtf";
   function Cbrt_64 (X : Long_Float) return Long_Float
   with Import, Convention => Intrinsic, External_Name => "cbrt";
   function Cbrt (X : Real) return Real
   is (if Real'Digits = Float'Digits
       then Real (Cbrt_32 (Float (X)))
       else Real (Cbrt_64 (Long_Float (X))));

   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   function Finite_All (X : Vector_Array) return Boolean
   is (for all A of X => (for all P of A => Finite (P)));

   function Failure (F : Error) return Result
   is ((F.Kind, F.Name_Length, F.Reason_Length, F));

   function No_Finite return Error
   is (No_Value_Error ("the hybrid step has no finite value"));

   function Check_Vectors
     (Name : String; A : Vector_Array; N : Natural) return Error;

   function Check_Inputs
     (Mu         : Real_Array;
      Pos, Vel   : Vector_Array;
      R_Crit     : Real_Array;
      NQ, NV, NC : Natural;
      Dt         : Real) return Error;

   function Check_Vectors
     (Name : String; A : Vector_Array; N : Natural) return Error is
   begin
      if A'Length /= N then
         return Invalid (Name, "must have one entry for each body");
      elsif not Finite_All (A) then
         return Invalid (Name, "each part must be finite");
      end if;
      return Good;
   end Check_Vectors;

   function Check_Inputs
     (Mu         : Real_Array;
      Pos, Vel   : Vector_Array;
      R_Crit     : Real_Array;
      NQ, NV, NC : Natural;
      Dt         : Real) return Error
   is
      N      : constant Natural := Mu'Length;
      Reason : constant String := "must have one entry for each body";
   begin
      if N = 0 then
         return Invalid ("mu", "must hold at least one body");
      elsif not (for all M of Mu => Finite (M) and then M >= 0.0) then
         return Invalid ("mu", "each value must be finite and at least 0");
      elsif not (Mu (Mu'First) > 0.0) then
         return Invalid ("mu", "the first value must be above 0");
      end if;
      declare
         P : constant Error := Check_Vectors ("pos", Pos, N);
         U : constant Error := Check_Vectors ("vel", Vel, N);
      begin
         if P.Kind /= Ok then
            return P;
         elsif U.Kind /= Ok then
            return U;
         end if;
      end;
      if R_Crit'Length /= N then
         return Invalid ("r_crit", Reason);
      elsif not (for all R of R_Crit => Finite (R) and then R > 0.0) then
         return Invalid ("r_crit", "must be finite and above 0");
      elsif NQ /= N then
         return Invalid ("q", Reason);
      elsif NV /= N then
         return Invalid ("v", Reason);
      elsif NC /= N then
         return Invalid ("close", Reason);
      elsif not Finite (Dt) then
         return Invalid ("dt", "must be finite");
      end if;
      return Good;
   end Check_Inputs;

   --  Runs Steps steps of one method in heliocentric variables. C99 selects
   --  the method; Substeps serves c99 and Nest serves dll98.
   function Run
     (Mu       : Real_Array;
      Pos, Vel : in out Vector_Array;
      R_Crit   : Real_Array;
      Work_Q   : in out Vector_Array;
      Work_V   : in out Vector_Array;
      Flags    : in out Flag_Array;
      Dt       : Real;
      Steps    : Step_Count;
      C99      : Boolean;
      Substeps : Sub_Count;
      Nest     : Shells) return Result;

   function Run
     (Mu       : Real_Array;
      Pos, Vel : in out Vector_Array;
      R_Crit   : Real_Array;
      Work_Q   : in out Vector_Array;
      Work_V   : in out Vector_Array;
      Flags    : in out Flag_Array;
      Dt       : Real;
      Steps    : Step_Count;
      C99      : Boolean;
      Substeps : Sub_Count;
      Nest     : Shells) return Result
   is
      --  The non-central bodies are 1 .. Last.
      Last : constant Natural := Mu'Length - 1;
      Mu0  : constant Real := Mu (Mu'First);
      M    : constant Real_Array (0 .. Last) := Mu;
      RC   : constant Real_Array (0 .. Last) := R_Crit;
      Q    : Vector_Array (0 .. Last) := [others => Zero];
      V    : Vector_Array (0 .. Last) := [others => Zero];
      Near : Flag_Array (0 .. Last) := [others => False];

      Stop : exception;
      Bad  : Boolean := False;

      type Factor_Kind is (Far, Close_Part, Shell);

      function Far_Factor (R, Rc_Pair : Real) return Real;
      procedure Kick_Pairs
        (H : Real; Kind : Factor_Kind; Level : Natural := 0);
      procedure Sun_Drift (H : Real);
      function Flag (H, Shrink : Real) return Boolean;
      procedure Kepler_Unflagged (H : Real);
      procedure Drift_Flagged (H : Real);
      procedure Kick_Flagged (H : Real);
      procedure Encounter_Drift (H : Real);
      procedure Step_C99 (H : Real);
      procedure Step_Dll98 (H : Real; Level : Natural);

      --  K - r K' of the changeover: the force factor of the far part.
      function Far_Factor (R, Rc_Pair : Real) return Real is
         K : constant E.Result := E.Changeover_Weight (R, Rc_Pair);
      begin
         if K.Kind /= Ok then
            raise Stop;
         end if;
         declare
            D : constant E.Result :=
              E.Changeover_Weight_Derivative (R, Rc_Pair);
         begin
            if D.Kind /= Ok then
               raise Stop;
            end if;
            return K.Values (0) - R * D.Values (0);
         end;
      end Far_Factor;

      --  Close_Part is limited to pairs of flagged bodies. Shell is the
      --  weight K_Level - K_(Level-1).
      procedure Kick_Pairs (H : Real; Kind : Factor_Kind; Level : Natural := 0)
      is
         Outer, Own, Rc_Pair, R, Weight, Upper, Lower : Real;
         D, A                                         : Vector_3;
      begin
         Outer := 1.0;
         for K in 1 .. Level - 1 loop
            Outer := Outer * Nest.Ratio;
         end loop;
         Own := (if Level = 0 then 1.0 else Outer * Nest.Ratio);
         for I in 1 .. Last loop
            for K in I + 1 .. Last loop
               if Kind /= Close_Part or else (Near (I) and then Near (K)) then
                  D := W3.Sub (Q (K), Q (I));
                  R := W3.Norm (D);
                  Rc_Pair := (if RC (I) > RC (K) then RC (I) else RC (K));
                  case Kind is
                     when Far        =>
                        Weight := Far_Factor (R, Rc_Pair);

                     when Close_Part =>
                        Weight := 1.0 - Far_Factor (R, Rc_Pair);

                     when Shell      =>
                        Upper :=
                          (if Level = Natural (Nest.Levels)
                           then 1.0
                           else Far_Factor (R, Rc_Pair * Own));
                        Lower :=
                          (if Level = 0
                           then 0.0
                           else Far_Factor (R, Rc_Pair * Outer));
                        Weight := Upper - Lower;
                  end case;
                  if Weight /= 0.0 then
                     A := W3.Scale (H * Weight / (R * R * R), D);
                     V (I) := W3.Add (V (I), W3.Scale (M (K), A));
                     V (K) := W3.Sub (V (K), W3.Scale (M (I), A));
                  end if;
               end if;
            end loop;
         end loop;
      end Kick_Pairs;

      procedure Sun_Drift (H : Real) is
         P     : Vector_3 := Zero;
         Shift : Vector_3;
      begin
         for I in 1 .. Last loop
            P := W3.Add (P, W3.Scale (M (I), V (I)));
         end loop;
         Shift := W3.Scale (H / Mu0, P);
         for I in 1 .. Last loop
            Q (I) := W3.Add (Q (I), Shift);
         end loop;
      end Sun_Drift;

      --  Flags the bodies of the pairs that come within Shrink R_Crit.
      function Flag (H, Shrink : Real) return Boolean is
         Sign : constant Real := (if H < 0.0 then -1.0 else 1.0);
         Any  : Boolean := False;
      begin
         Near := [others => False];
         for I in 1 .. Last loop
            for K in I + 1 .. Last loop
               declare
                  P : constant E.Result :=
                    E.Linear_Closest_Approach
                      (Q (I),
                       W3.Scale (Sign, V (I)),
                       Q (K),
                       W3.Scale (Sign, V (K)),
                       abs H);
               begin
                  if P.Kind /= Ok then
                     raise Stop;
                  end if;
                  if P.Values (1)
                    < Shrink * (if RC (I) > RC (K) then RC (I) else RC (K))
                  then
                     Any := True;
                     Near (I) := True;
                     Near (K) := True;
                  end if;
               end;
            end loop;
         end loop;
         return Any;
      end Flag;

      procedure Kepler_Unflagged (H : Real) is
      begin
         for I in 1 .. Last loop
            if not Near (I) then
               declare
                  D : constant J.Drift_Result :=
                    J.Kepler_Drift (Mu0, Q (I), V (I), H);
               begin
                  if D.Kind /= Ok then
                     raise Stop;
                  end if;
                  Q (I) := D.Pos;
                  V (I) := D.Vel;
               end;
            end if;
         end loop;
      end Kepler_Unflagged;

      procedure Drift_Flagged (H : Real) is
      begin
         for I in 1 .. Last loop
            if Near (I) then
               Q (I) := W3.Add (Q (I), W3.Scale (H, V (I)));
            end if;
         end loop;
      end Drift_Flagged;

      procedure Kick_Flagged (H : Real) is
         R : Real;
      begin
         for I in 1 .. Last loop
            if Near (I) then
               R := W3.Norm (Q (I));
               V (I) :=
                 W3.Sub (V (I), W3.Scale (H * Mu0 / (R * R * R), Q (I)));
            end if;
         end loop;
         Kick_Pairs (H, Close_Part);
      end Kick_Flagged;

      --  Triple-jump steps of order 4 for the flagged bodies.
      procedure Encounter_Drift (H : Real) is
         Two   : constant Real := 2.0;
         Outer : constant Real := 1.0 / (Two - Cbrt (Two));
         Inner : constant Real := 1.0 - Two * Outer;
         Tau   : constant Real := H / Real (Substeps);
         Parts : constant array (1 .. 3) of Real := [Outer, Inner, Outer];
      begin
         for N in 1 .. Substeps loop
            for W of Parts loop
               Drift_Flagged (0.5 * W * Tau);
               Kick_Flagged (W * Tau);
               Drift_Flagged (0.5 * W * Tau);
            end loop;
         end loop;
      end Encounter_Drift;

      procedure Step_C99 (H : Real) is
         Half : constant Real := 0.5 * H;
         Any  : Boolean;
      begin
         Kick_Pairs (Half, Far);
         Sun_Drift (Half);
         Any := Flag (H, 1.0);
         Kepler_Unflagged (H);
         if Any then
            Encounter_Drift (H);
         end if;
         Sun_Drift (Half);
         Kick_Pairs (Half, Far);
      end Step_C99;

      procedure Step_Dll98 (H : Real; Level : Natural) is
         Half   : constant Real := 0.5 * H;
         Radius : Real := 1.0;
      begin
         Kick_Pairs (Half, Shell, Level);
         if Level = 0 then
            Sun_Drift (Half);
         end if;
         for K in 1 .. Level loop
            Radius := Radius * Nest.Ratio;
         end loop;
         if Level < Natural (Nest.Levels) and then Flag (H, Radius) then
            for N in 1 .. Nest.Substeps loop
               Step_Dll98 (H / Real (Nest.Substeps), Level + 1);
            end loop;
         else
            Near := [others => False];
            Kepler_Unflagged (H);
         end if;
         if Level = 0 then
            Sun_Drift (Half);
         end if;
         Kick_Pairs (Half, Shell, Level);
      end Step_Dll98;

      Total          : Real := 0.0;
      Com, Com_V     : Vector_3 := Zero;
      MQ, MV, Origin : Vector_3 := Zero;
      P              : constant Vector_Array (0 .. Last) := Pos;
      U              : constant Vector_Array (0 .. Last) := Vel;
   begin
      if Steps = 0 or else Dt = 0.0 then
         return (Ok, 0, 0, Good);
      end if;
      for I in 0 .. Last loop
         Total := Total + M (I);
         Com := W3.Add (Com, W3.Scale (M (I), P (I)));
         Com_V := W3.Add (Com_V, W3.Scale (M (I), U (I)));
      end loop;
      Com := W3.Scale (1.0 / Total, Com);
      Com_V := W3.Scale (1.0 / Total, Com_V);
      for I in 1 .. Last loop
         Q (I) := W3.Sub (P (I), P (0));
         V (I) := W3.Sub (U (I), Com_V);
      end loop;
      Q (0) := Com;
      V (0) := Com_V;
      begin
         for N in 1 .. Steps loop
            if C99 then
               Step_C99 (Dt);
            else
               Step_Dll98 (Dt, 0);
            end if;
            Q (0) := W3.Add (Q (0), W3.Scale (Dt, V (0)));
         end loop;
      exception
         when Stop =>
            Bad := True;
      end;
      Work_Q := Q;
      Work_V := V;
      Flags := Near;
      if Bad then
         return Failure (No_Finite);
      end if;
      for I in 1 .. Last loop
         MQ := W3.Add (MQ, W3.Scale (M (I), Q (I)));
         MV := W3.Add (MV, W3.Scale (M (I), V (I)));
      end loop;
      Origin := W3.Sub (Q (0), W3.Scale (1.0 / Total, MQ));
      Pos (Pos'First) := Origin;
      Vel (Vel'First) := W3.Sub (V (0), W3.Scale (1.0 / Mu0, MV));
      for I in 1 .. Last loop
         Pos (Pos'First + I) := W3.Add (Origin, Q (I));
         Vel (Vel'First + I) := W3.Add (V (0), V (I));
      end loop;
      if not Finite_All (Pos) or else not Finite_All (Vel) then
         return Failure (No_Finite);
      end if;
      return (Ok, 0, 0, Good);
   end Run;

   function Hybrid_C99
     (Mu       : Real_Array;
      Pos, Vel : in out Vector_Array;
      R_Crit   : Real_Array;
      Q, V     : in out Vector_Array;
      Close    : in out Flag_Array;
      Dt       : Real;
      Steps    : Step_Count;
      Substeps : Sub_Count) return Result
   is
      C : constant Error :=
        Check_Inputs
          (Mu, Pos, Vel, R_Crit, Q'Length, V'Length, Close'Length, Dt);
   begin
      if C.Kind /= Ok then
         return Failure (C);
      elsif Substeps = 0 or else Substeps > 65_535 then
         return Failure (Invalid ("substeps", "must be in 1 ..= 65535"));
      end if;
      return
        Run
          (Mu,
           Pos,
           Vel,
           R_Crit,
           Q,
           V,
           Close,
           Dt,
           Steps,
           True,
           Substeps,
           (0, 1, 0.5));
   end Hybrid_C99;

   function Hybrid_Dll98
     (Mu       : Real_Array;
      Pos, Vel : in out Vector_Array;
      R_Crit   : Real_Array;
      Q, V     : in out Vector_Array;
      Close    : in out Flag_Array;
      Dt       : Real;
      Steps    : Step_Count;
      Nest     : Shells) return Result
   is
      C : constant Error :=
        Check_Inputs
          (Mu, Pos, Vel, R_Crit, Q'Length, V'Length, Close'Length, Dt);
   begin
      if C.Kind /= Ok then
         return Failure (C);
      elsif Nest.Levels > Max_Levels then
         return Failure (Invalid ("levels", "must be at most 8"));
      elsif Nest.Substeps = 0 then
         return Failure (Invalid ("substeps", "must be at least 1"));
      elsif not (Nest.Ratio > 0.0 and then Nest.Ratio < 1.0) then
         return Failure (Invalid ("ratio", "must be above 0 and below 1"));
      end if;
      return
        Run (Mu, Pos, Vel, R_Crit, Q, V, Close, Dt, Steps, False, 1, Nest);
   end Hybrid_Dll98;
end Ricemath_Nbody.Generic_Real.Hybrid;
