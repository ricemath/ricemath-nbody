with Ricemath_Nbody.Generic_Real.Vector;

package body Ricemath_Nbody.Generic_Real.Encounter
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   package V is new Ricemath_Nbody.Generic_Real.Vector;
   Good : constant Error := (Ok, 0, 0);
   function Finite (X : Real) return Boolean
   is (X <= Real'Last and then X >= -Real'Last);
   function Failure (E : Error) return Result
   is ((Kind          => E.Kind,
        Name_Length   => E.Name_Length,
        Reason_Length => E.Reason_Length,
        State         => E,
        others        => <>));
   function Vector_Check (Name : String; A : Vector_3) return Error;
   function Scalar_Check
     (Name : String; X : Real; Positive_Only : Boolean := False) return Error;
   function Path_Check (R1, V1, R2, V2 : Vector_3) return Error;
   function Value (X : Real) return Result;
   function Changeover
     (Radius, R_Crit : Real; Derivative : Boolean) return Result;
   function Cube_Root (X : Real) return Real;
   function Failure_U (Plain : Result; Status : Integer) return Result_U;
   function Uncertain
     (Id       : Function_Id;
      Plain    : Result;
      Inputs   : Real_Array;
      Std_Devs : Real_Array;
      Corr     : Real_Array) return Result_U;
   function Vector_Check (Name : String; A : Vector_3) return Error is
   begin
      for X of A loop
         if not Finite (X) then
            return Invalid (Name, "each part must be finite");
         end if;
      end loop;
      return Good;
   end Vector_Check;
   function Scalar_Check
     (Name : String; X : Real; Positive_Only : Boolean := False) return Error
   is
   begin
      if not Finite (X) then
         return Invalid (Name, "must be finite");
      elsif Positive_Only and then X <= 0.0 then
         return Invalid (Name, "must be above 0");
      elsif X < 0.0 then
         return Invalid (Name, "must be at least 0");
      end if;
      return Good;
   end Scalar_Check;
   function Path_Check (R1, V1, R2, V2 : Vector_3) return Error is
      Checks : constant array (1 .. 4) of Vector_3 := [R1, V1, R2, V2];
      Names  : constant array (1 .. 4) of String (1 .. 2) :=
        ["r1", "v1", "r2", "v2"];
   begin
      for I in Checks'Range loop
         declare
            E : constant Error := Vector_Check (Names (I), Checks (I));
         begin
            if E.Kind /= Ok then
               return E;
            end if;
         end;
      end loop;
      return Good;
   end Path_Check;
   function Value (X : Real) return Result is
      Answer : Result := (State => Good, others => <>);
   begin
      if not Finite (X) then
         return
           Failure (No_Value_Error ("the encounter quantity is not finite"));
      end if;
      Answer.Values (0) := X;
      return Answer;
   end Value;
   function Sqrt_32 (X : Float) return Float
   with Import, Convention => Intrinsic, External_Name => "sqrtf";
   function Sqrt_64 (X : Long_Float) return Long_Float
   with Import, Convention => Intrinsic, External_Name => "sqrt";
   function Sqrt (X : Real) return Real
   is (if Real'Digits = Float'Digits
       then Real (Sqrt_32 (Float (X)))
       else Real (Sqrt_64 (Long_Float (X))));
   function Closest_Pair (Pos : Vector_Array) return Result is
      Answer : Result := (State => Good, others => <>);
      Best   : Real := 0.0;
      Found  : Boolean := False;
   begin
      for P of Pos loop
         declare
            E : constant Error := Vector_Check ("pos", P);
         begin
            if E.Kind /= Ok then
               return Failure (E);
            end if;
         end;
      end loop;
      if Pos'Length < 2 then
         return Failure (Invalid ("pos", "must hold at least two bodies"));
      end if;
      for I in 0 .. Pos'Length - 2 loop
         for J in I + 1 .. Pos'Length - 1 loop
            declare
               D  : constant Vector_3 :=
                 V.Sub (Pos (Pos'First + J), Pos (Pos'First + I));
               D2 : constant Real := V.Dot (D, D);
            begin
               if not Found or else D2 < Best then
                  Found := True;
                  Best := D2;
                  Answer.First := I;
                  Answer.Second := J;
               end if;
            end;
         end loop;
      end loop;
      Answer.Values (2) := Sqrt (Best);
      if not Finite (Answer.Values (2)) then
         return
           Failure
             (No_Value_Error ("the minimum pair distance is not finite"));
      end if;
      Answer.Values (0) := Real (Answer.First);
      Answer.Values (1) := Real (Answer.Second);
      return Answer;
   end Closest_Pair;
   function Linear_Closest_Approach
     (R1, V1, R2, V2 : Vector_3; Dt : Real) return Result
   is
      E              : constant Error := Path_Check (R1, V1, R2, V2);
      D              : constant Error := Scalar_Check ("dt", Dt);
      Dr, Dv         : Vector_3;
      W, T, Distance : Real := 0.0;
      Answer         : Result := (State => Good, others => <>);
   begin
      if E.Kind /= Ok then
         return Failure (E);
      elsif D.Kind /= Ok then
         return Failure (D);
      end if;
      Dr := V.Sub (R2, R1);
      Dv := V.Sub (V2, V1);
      W := V.Dot (Dv, Dv);
      if W > 0.0 then
         T := -V.Dot (Dr, Dv) / W;
         if T < 0.0 then
            T := 0.0;
         end if;
         if T > Dt then
            T := Dt;
         end if;
      end if;
      if T > 0.0 and then T < Dt then
         Distance := V.Norm (V.Cross (Dr, Dv)) / Sqrt (W);
      else
         Distance := V.Norm (V.Add (Dr, V.Scale (T, Dv)));
      end if;
      if not Finite (T) or else not Finite (Distance) then
         return
           Failure
             (No_Value_Error
                ("the closest approach time or distance is not finite"));
      end if;
      Answer.Values (0) := T;
      Answer.Values (1) := Distance;
      return Answer;
   end Linear_Closest_Approach;
   function Linear_Collision_Time
     (R1, V1, R2, V2 : Vector_3; Radius_Sum, Dt : Real) return Result
   is
      E                   : constant Error := Path_Check (R1, V1, R2, V2);
      Radius_Error        : constant Error :=
        Scalar_Check ("radius_sum", Radius_Sum);
      Dt_Error            : constant Error := Scalar_Check ("dt", Dt);
      Dr, Dv              : Vector_3;
      D, C, A, B, Disc, T : Real;
      Answer              : Result := (State => Good, others => <>);
   begin
      if E.Kind /= Ok then
         return Failure (E);
      elsif Radius_Error.Kind /= Ok then
         return Failure (Radius_Error);
      elsif Dt_Error.Kind /= Ok then
         return Failure (Dt_Error);
      end if;
      Dr := V.Sub (R2, R1);
      Dv := V.Sub (V2, V1);
      D := V.Norm (Dr);
      C := (D - Radius_Sum) * (D + Radius_Sum);
      if C <= 0.0 then
         return Answer;
      end if;
      Answer.Present := False;
      A := V.Dot (Dv, Dv);
      B := V.Dot (Dr, Dv);
      if B >= 0.0 or else A = 0.0 then
         return Answer;
      end if;
      Disc := B * B - A * C;
      if Disc < 0.0 then
         --  Lagrange identity: b^2 - a*c = a*radius_sum^2 - |dr x dv|^2.
         --  A path that only touches the spheres has a double root; this
         --  form decides it without the rounding of d.
         declare
            Cr : constant Vector_3 := V.Cross (Dr, Dv);
         begin
            Disc := A * Radius_Sum * Radius_Sum - V.Dot (Cr, Cr);
         end;
         if Disc < 0.0 then
            return Answer;
         end if;
         C := V.Dot (Dr, Dr) - Radius_Sum * Radius_Sum;
         if C <= 0.0 then
            Answer.Present := True;
            return Answer;
         end if;
      end if;
      T := C / (-B + Sqrt (Disc));
      if not Finite (T) then
         return Failure (No_Value_Error ("the collision time is not finite"));
      end if;
      Answer.Present := T <= Dt;
      Answer.Values (0) := T;
      return Answer;
   end Linear_Collision_Time;
   function Merge_Pair
     (Mu1 : Real; R1, V1 : Vector_3; Mu2 : Real; R2, V2 : Vector_3)
      return Result
   is
      E1     : constant Error := Scalar_Check ("mu1", Mu1);
      E2     : constant Error := Scalar_Check ("mu2", Mu2);
      P1     : constant Error := Vector_Check ("r1", R1);
      U1     : constant Error := Vector_Check ("v1", V1);
      P2     : constant Error := Vector_Check ("r2", R2);
      U2     : constant Error := Vector_Check ("v2", V2);
      Mu, W  : Real;
      P, U   : Vector_3;
      Answer : Result := (State => Good, others => <>);
   begin
      if E1.Kind /= Ok then
         return Failure (E1);
      elsif P1.Kind /= Ok then
         return Failure (P1);
      elsif U1.Kind /= Ok then
         return Failure (U1);
      elsif E2.Kind /= Ok then
         return Failure (E2);
      elsif P2.Kind /= Ok then
         return Failure (P2);
      elsif U2.Kind /= Ok then
         return Failure (U2);
      end if;
      Mu := Mu1 + Mu2;
      if Mu = 0.0 or else not Finite (Mu) then
         return
           Failure
             (No_Value_Error
                ("the combined mass parameter is not finite and positive"));
      end if;
      W := Mu2 / Mu;
      P := V.Add (R1, V.Scale (W, V.Sub (R2, R1)));
      U := V.Add (V1, V.Scale (W, V.Sub (V2, V1)));
      Answer.Values := [Mu, P (1), P (2), P (3), U (1), U (2), U (3)];
      return Answer;
   end Merge_Pair;
   function Changeover
     (Radius, R_Crit : Real; Derivative : Boolean) return Result
   is
      E : constant Error := Scalar_Check ("r", Radius);
      C : constant Error := Scalar_Check ("r_crit", R_Crit, True);
      Y : Real;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      elsif C.Kind /= Ok then
         return Failure (C);
      end if;
      Y := (Radius - R_Crit / 10.0) / (R_Crit * 9.0 / 10.0);
      if Y <= 0.0 then
         return Value (0.0);
      elsif Y >= 1.0 then
         return Value (if Derivative then 0.0 else 1.0);
      elsif Derivative then
         return
           Value
             ((30.0 * Y * Y - 60.0 * Y * Y * Y + 30.0 * Y * Y * Y * Y)
              / (R_Crit * 9.0 / 10.0));
      else
         return Value (Y * Y * Y * (10.0 + Y * (6.0 * Y - 15.0)));
      end if;
   end Changeover;
   function Changeover_Weight (Radius, R_Crit : Real) return Result
   is (Changeover (Radius, R_Crit, False));
   function Changeover_Weight_Derivative (Radius, R_Crit : Real) return Result
   is (Changeover (Radius, R_Crit, True));
   --  Scale by powers of eight, then solve u^3=x by Newton iteration.
   --  The scaled argument lies in [1,8); no power or logarithm is needed.
   function Cube_Root (X : Real) return Real is
      Scaled : Real := X;
      Factor : Real := 1.0;
      U      : Real := 2.0;
   begin
      if X = 0.0 or else not Finite (X) then
         return X;
      end if;
      while Scaled >= 8.0 loop
         Scaled := Scaled / 8.0;
         Factor := Factor * 2.0;
      end loop;
      while Scaled < 1.0 loop
         Scaled := Scaled * 8.0;
         Factor := Factor / 2.0;
      end loop;
      for I in 1 .. 9 loop
         U := (2.0 * U + Scaled / (U * U)) / 3.0;
      end loop;
      return U * Factor;
   end Cube_Root;
   function Mutual_Hill_Radius
     (A1, A2, Mu1, Mu2, Mu_Central : Real) return Result
   is
      Values  : constant array (1 .. 5) of Real :=
        [A1, A2, Mu1, Mu2, Mu_Central];
      Names   : constant array (1 .. 5) of String (1 .. 10) :=
        ["a1        ", "a2        ", "mu1       ", "mu2       ", "mu_central"];
      Lengths : constant array (1 .. 5) of Positive := [2, 2, 3, 3, 10];
   begin
      for I in Values'Range loop
         declare
            E : constant Error :=
              Scalar_Check
                (Names (I) (1 .. Lengths (I)), Values (I), I in 1 | 2 | 5);
         begin
            if E.Kind /= Ok then
               return Failure (E);
            end if;
         end;
      end loop;
      return
        Value
          (Cube_Root ((Mu1 + Mu2) / (3.0 * Mu_Central)) * ((A1 + A2) / 2.0));
   end Mutual_Hill_Radius;

   --  The error of a failed uncertain call. The plain call gives the errors
   --  of kind 1 and 2, so the texts are the same.
   function Failure_U (Plain : Result; Status : Integer) return Result_U is
      Kind : constant Integer := Status mod 256;
      E    : constant Error :=
        (if Plain.Kind /= Ok
         then Plain.State
         elsif Kind = 6
         then Invalid ("std_dev", "must be finite and not negative")
         elsif Kind = 7
         then Invalid ("corr", "is not a valid correlation matrix")
         else No_Value_Error ("the output has no valid std_dev"));
   begin
      return
        (Kind          => E.Kind,
         Name_Length   => E.Name_Length,
         Reason_Length => E.Reason_Length,
         State         => E,
         Output        => <>);
   end Failure_U;

   function Uncertain
     (Id       : Function_Id;
      Plain    : Result;
      Inputs   : Real_Array;
      Std_Devs : Real_Array;
      Corr     : Real_Array) return Result_U
   is
      Outputs : Measured_Outs (0 .. 0);
      Status  : Integer;
   begin
      if Plain.Kind /= Ok then
         return Failure_U (Plain, 0);
      end if;
      Propagate (Id, Inputs, Std_Devs, Corr, Outputs, Status);
      if Status /= 0 then
         return Failure_U (Plain, Status);
      end if;
      --  The value of the plain Ada call: same bits as the plain result.
      Outputs (0).Value := Plain.Values (0);
      return (State => Good, Output => Outputs (0), others => <>);
   end Uncertain;

   function Changeover_Weight
     (Radius, R_Crit : Measured; Corr : Real_Array := No_Corr) return Result_U
   is (Uncertain
         (Changeover_Weight_Id,
          Changeover_Weight (Radius.Value, R_Crit.Value),
          [Radius.Value, R_Crit.Value],
          [Radius.Std_Dev, R_Crit.Std_Dev],
          Corr));

   function Changeover_Weight_Derivative
     (Radius, R_Crit : Measured; Corr : Real_Array := No_Corr) return Result_U
   is (Uncertain
         (Changeover_Weight_Derivative_Id,
          Changeover_Weight_Derivative (Radius.Value, R_Crit.Value),
          [Radius.Value, R_Crit.Value],
          [Radius.Std_Dev, R_Crit.Std_Dev],
          Corr));

   function Mutual_Hill_Radius
     (A1, A2, Mu1, Mu2, Mu_Central : Measured; Corr : Real_Array := No_Corr)
      return Result_U
   is (Uncertain
         (Mutual_Hill_Radius_Id,
          Mutual_Hill_Radius
            (A1.Value, A2.Value, Mu1.Value, Mu2.Value, Mu_Central.Value),
          [A1.Value, A2.Value, Mu1.Value, Mu2.Value, Mu_Central.Value],
          [A1.Std_Dev,
           A2.Std_Dev,
           Mu1.Std_Dev,
           Mu2.Std_Dev,
           Mu_Central.Std_Dev],
          Corr));
end Ricemath_Nbody.Generic_Real.Encounter;
