with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Vector;

package body Ricemath_Nbody.Generic_Real.Timescales
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   package G is new Ricemath_Nbody.Generic_Real.Gravity;
   package V is new Ricemath_Nbody.Generic_Real.Vector;
   Good : constant Error := (Ok, 0, 0);
   Tau  : constant Real := Real (6.283_185_307_179_586);

   function Finite (X : Real) return Boolean
   is (X <= Real'Last and then X >= -Real'Last);

   function Failure (E : Error) return Result
   is ((E.Kind, E.Name_Length, E.Reason_Length, E, others => <>));

   function Not_Finite return Result
   is (Failure (No_Value_Error ("the result is not finite")));

   function Value (X : Real) return Result
   is (if Finite (X) then (Ok, 0, 0, Good, X) else Not_Finite);

   function Sqrt_32 (X : Float) return Float
   with Import, Convention => Intrinsic, External_Name => "sqrtf";
   function Sqrt_64 (X : Long_Float) return Long_Float
   with Import, Convention => Intrinsic, External_Name => "sqrt";
   function Sqrt (X : Real) return Real
   is (if Real'Digits = Float'Digits
       then Real (Sqrt_32 (Float (X)))
       else Real (Sqrt_64 (Long_Float (X))));

   function Check_Pair
     (Mu_Pair : Real; Dr, Dv : Vector_3; Radius : out Real) return Error;
   function Check_Pair
     (Mu_Pair : Real; Dr, Dv : Vector_3; Radius : out Real) return Error
   is
      E0 : constant Error := G.Check_Finite ("mu_pair", Mu_Pair);
   begin
      Radius := 0.0;
      if E0.Kind /= Ok then
         return E0;
      end if;
      if not (Mu_Pair > 0.0) then
         return Invalid ("mu_pair", "must be finite and above 0");
      end if;
      declare
         E1 : constant Error := G.Check_Vectors ("dr", [Dr], 1);
      begin
         if E1.Kind /= Ok then
            return E1;
         end if;
      end;
      if Dr = [0.0, 0.0, 0.0] then
         return Invalid ("dr", "must be finite and nonzero");
      end if;
      declare
         E2 : constant Error := G.Check_Vectors ("dv", [Dv], 1);
      begin
         if E2.Kind /= Ok then
            return E2;
         end if;
      end;
      Radius := V.Norm (Dr);
      if not (Finite (Radius) and then Radius > 0.0) then
         return No_Value_Error ("the pair radius is not finite and above 0");
      end if;
      return Good;
   end Check_Pair;

   function Min_Free_Fall_Time
     (Mu : Real_Array; Pos : Vector_Array) return Result
   is
      E    : constant Error := G.Check_Mu (Mu);
      Best : Real := 0.0;
      Seen : Boolean := False;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      declare
         C : constant Error := G.Check_Vectors ("pos", Pos, Mu'Length);
      begin
         if C.Kind /= Ok then
            return Failure (C);
         end if;
      end;
      for I in 0 .. Mu'Length - 1 loop
         for J in I + 1 .. Mu'Length - 1 loop
            declare
               M : constant Real := Mu (Mu'First + I) + Mu (Mu'First + J);
               D : constant Vector_3 :=
                 V.Sub (Pos (Pos'First + J), Pos (Pos'First + I));
               R : constant Real := Sqrt (V.Dot (D, D));
               T : Real;
            begin
               if M > 0.0 then
                  T := R * Sqrt (R / M);
                  if T /= T then
                     return
                       Failure
                         (No_Value_Error
                            ("the pair free-fall time is not finite"));
                  end if;
                  if not Seen or else T < Best then
                     Best := T;
                  end if;
                  Seen := True;
               end if;
            end;
         end loop;
      end loop;
      if not Seen then
         return Failure (No_Value_Error ("no pair has positive total mass"));
      end if;
      return Value (Best);
   end Min_Free_Fall_Time;

   function Min_Crossing_Time (Pos, Vel : Vector_Array) return Result is
      N    : constant Natural := Pos'Length;
      E    : constant Error := G.Check_Vectors ("pos", Pos, N);
      Best : Real := 0.0;
      Seen : Boolean := False;
   begin
      if N = 0 then
         return Failure (Invalid ("pos", "must hold at least one body"));
      end if;
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      declare
         C : constant Error := G.Check_Vectors ("vel", Vel, N);
      begin
         if C.Kind /= Ok then
            return Failure (C);
         end if;
      end;
      for I in 0 .. N - 1 loop
         for J in I + 1 .. N - 1 loop
            declare
               Dv : constant Vector_3 :=
                 V.Sub (Vel (Vel'First + J), Vel (Vel'First + I));
               W  : constant Real := V.Dot (Dv, Dv);
               Dr : constant Vector_3 :=
                 V.Sub (Pos (Pos'First + J), Pos (Pos'First + I));
               T  : Real;
            begin
               if W > 0.0 then
                  T := Sqrt (V.Dot (Dr, Dr) / W);
                  if T /= T then
                     return
                       Failure
                         (No_Value_Error
                            ("the pair crossing time is not finite"));
                  end if;
                  if not Seen or else T < Best then
                     Best := T;
                  end if;
                  Seen := True;
               end if;
            end;
         end loop;
      end loop;
      if not Seen then
         return
           Failure
             (No_Value_Error ("no pair has positive squared relative speed"));
      end if;
      return Value (Best);
   end Min_Crossing_Time;

   function Virial_Ratio
     (Mu : Real_Array; Pos, Vel : Vector_Array; Softening : Real) return Result
   is
      N      : constant Natural := Mu'Length;
      E      : constant Error := G.Check_Mu (Mu);
      K2, Pt : Real := 0.0;
      E2     : Real;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      declare
         C : constant Error := G.Check_Vectors ("pos", Pos, N);
      begin
         if C.Kind /= Ok then
            return Failure (C);
         end if;
      end;
      declare
         C : constant Error := G.Check_Vectors ("vel", Vel, N);
      begin
         if C.Kind /= Ok then
            return Failure (C);
         end if;
      end;
      declare
         C : constant Error := G.Check_Softening (Softening);
      begin
         if C.Kind /= Ok then
            return Failure (C);
         end if;
      end;
      for I in 0 .. N - 1 loop
         K2 :=
           K2
           + Mu (Mu'First + I)
             * V.Dot (Vel (Vel'First + I), Vel (Vel'First + I));
      end loop;
      E2 := Softening * Softening;
      for I in 0 .. N - 1 loop
         for J in I + 1 .. N - 1 loop
            declare
               D  : constant Vector_3 :=
                 V.Sub (Pos (Pos'First + J), Pos (Pos'First + I));
               D2 : constant Real := V.Dot (D, D) + E2;
            begin
               if not (D2 > 0.0) then
                  return
                    Failure
                      (No_Value_Error
                         ("two bodies at the same position and softening 0"));
               end if;
               Pt := Pt + (Mu (Mu'First + I) * Mu (Mu'First + J)) / Sqrt (D2);
            end;
         end loop;
      end loop;
      if Pt > 0.0 then
         return Value (K2 / Pt);
      end if;
      return Failure (No_Value_Error ("the potential sum is not above 0"));
   end Virial_Ratio;

   function Pair_Semi_Major_Axis
     (Mu_Pair : Real; Dr, Dv : Vector_3) return Result
   is
      R : Real;
      E : constant Error := Check_Pair (Mu_Pair, Dr, Dv, R);
      W : Real;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      W := 2.0 / R - V.Dot (Dv, Dv) / Mu_Pair;
      if not Finite (W) then
         return Not_Finite;
      end if;
      return Value (1.0 / W);
   end Pair_Semi_Major_Axis;

   function Pair_Eccentricity (Mu_Pair : Real; Dr, Dv : Vector_3) return Result
   is
      R      : Real;
      E      : constant Error := Check_Pair (Mu_Pair, Dr, Dv, R);
      S2, Pr : Real;
      Num    : Vector_3;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      S2 := V.Dot (Dv, Dv);
      Pr := V.Dot (Dr, Dv);
      if not (Finite (S2) and then Finite (Pr)) then
         return Not_Finite;
      end if;
      Num := V.Sub (V.Scale (S2 - Mu_Pair / R, Dr), V.Scale (Pr, Dv));
      --  Divide each part: a reciprocal of a small mu can overflow.
      return
        Value
          (V.Norm ([Num (1) / Mu_Pair, Num (2) / Mu_Pair, Num (3) / Mu_Pair]));
   end Pair_Eccentricity;

   function Min_Pair_Period
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result
   is
      N    : constant Natural := Mu'Length;
      E    : constant Error := G.Check_Mu (Mu);
      Best : Real := 0.0;
      Seen : Boolean := False;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      end if;
      declare
         C : constant Error := G.Check_Vectors ("pos", Pos, N);
      begin
         if C.Kind /= Ok then
            return Failure (C);
         end if;
      end;
      declare
         C : constant Error := G.Check_Vectors ("vel", Vel, N);
      begin
         if C.Kind /= Ok then
            return Failure (C);
         end if;
      end;
      for I in 0 .. N - 1 loop
         for J in I + 1 .. N - 1 loop
            declare
               M  : constant Real := Mu (Mu'First + I) + Mu (Mu'First + J);
               Dr : constant Vector_3 :=
                 V.Sub (Pos (Pos'First + J), Pos (Pos'First + I));
               Dv : constant Vector_3 :=
                 V.Sub (Vel (Vel'First + J), Vel (Vel'First + I));
               R  : Real;
               W  : Real;
               A  : Real;
               P  : Real;
            begin
               if not Finite (M) then
                  return Not_Finite;
               end if;
               if M > 0.0 then
                  R := V.Norm (Dr);
                  if not (Finite (R) and then R > 0.0) then
                     return
                       Failure
                         (No_Value_Error
                            ("the pair radius is not finite and above 0"));
                  end if;
                  W := 2.0 / R - V.Dot (Dv, Dv) / M;
                  if not Finite (W) then
                     return Not_Finite;
                  end if;
                  if W > 0.0 then
                     A := 1.0 / W;
                     P := Tau * A * Sqrt (A / M);
                     if not Seen or else P < Best then
                        Best := P;
                     end if;
                     Seen := True;
                  end if;
               end if;
            end;
         end loop;
      end loop;
      if not Seen then
         return
           Failure (No_Value_Error ("no bound pair has positive total mass"));
      end if;
      return Value (Best);
   end Min_Pair_Period;
end Ricemath_Nbody.Generic_Real.Timescales;
