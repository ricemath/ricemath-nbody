with Ricemath_Nbody.Generic_Real.Vector;

package body Ricemath_Nbody.Generic_Real.Gravity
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

   function Sqrt_32 (X : Float) return Float
   with Import, Convention => Intrinsic, External_Name => "sqrtf";
   function Sqrt_64 (X : Long_Float) return Long_Float
   with Import, Convention => Intrinsic, External_Name => "sqrt";
   function Sqrt (X : Real) return Real
   is (if Real'Digits = Float'Digits
       then Real (Sqrt_32 (Float (X)))
       else Real (Sqrt_64 (Long_Float (X))));

   function Check_Finite (Name : String; X : Real) return Error
   is (if Finite (X) then Good else Invalid (Name, "must be finite"));

   function Check_Mu (Mu : Real_Array) return Error is
   begin
      if Mu'Length = 0 then
         return Invalid ("mu", "must hold at least one body");
      end if;
      for M of Mu loop
         if not (Finite (M) and then M >= 0.0) then
            return Invalid ("mu", "each value must be finite and at least 0");
         end if;
      end loop;
      return Good;
   end Check_Mu;

   function Check_Len (Name : String; Len, N : Natural) return Error
   is (if Len = N
       then Good
       else Invalid (Name, "must have one entry for each body"));

   function Check_Vectors
     (Name : String; V : Vector_Array; N : Natural) return Error is
   begin
      if V'Length /= N then
         return Invalid (Name, "must have one entry for each body");
      end if;
      for Item of V loop
         for X of Item loop
            if not Finite (X) then
               return Invalid (Name, "each part must be finite");
            end if;
         end loop;
      end loop;
      return Good;
   end Check_Vectors;

   function Check_Softening (Softening : Real) return Error is
      E : constant Error := Check_Finite ("softening", Softening);
   begin
      if E.Kind /= Ok then
         return E;
      elsif Softening >= 0.0 then
         return Good;
      end if;
      return Invalid ("softening", "must be at least 0");
   end Check_Softening;

   function Same_Place return Result
   is (Failure
         (No_Value_Error ("two bodies at the same position and softening 0")));

   function Accelerations
     (Mu        : Real_Array;
      Pos       : Vector_Array;
      Softening : Real;
      Acc       : in out Vector_Array) return Result
   is
      N  : constant Natural := Mu'Length;
      E  : Result;
      E2 : Real;
   begin
      E := Failure (Check_Mu (Mu));
      if E.Kind = Ok then
         E := Failure (Check_Vectors ("pos", Pos, N));
      end if;
      if E.Kind = Ok then
         E := Failure (Check_Len ("acc", Acc'Length, N));
      end if;
      if E.Kind = Ok then
         E := Failure (Check_Softening (Softening));
      end if;
      if E.Kind /= Ok then
         return E;
      end if;
      Acc := [others => [others => 0.0]];
      E2 := Softening * Softening;
      for I in 0 .. N - 1 loop
         for J in I + 1 .. N - 1 loop
            declare
               PI : constant Vector_3 := Pos (Pos'First + I);
               PJ : constant Vector_3 := Pos (Pos'First + J);
               D  : constant Vector_3 := V.Sub (PJ, PI);
               D2 : constant Real := V.Dot (D, D) + E2;
            begin
               if not (D2 > 0.0) then
                  return Same_Place;
               end if;
               declare
                  F  : constant Real := 1.0 / (D2 * Sqrt (D2));
                  FI : constant Real := Mu (Mu'First + J) * F;
                  FJ : constant Real := Mu (Mu'First + I) * F;
                  AI : Vector_3 renames Acc (Acc'First + I);
                  AJ : Vector_3 renames Acc (Acc'First + J);
               begin
                  for C in 1 .. 3 loop
                     AI (C) := AI (C) + FI * D (C);
                     AJ (C) := AJ (C) - FJ * D (C);
                  end loop;
               end;
            end;
         end loop;
      end loop;
      for Item of Acc loop
         for X of Item loop
            if not Finite (X) then
               return
                 Failure
                   (No_Value_Error
                      ("an acceleration is above the largest value "
                       & "of the type"));
            end if;
         end loop;
      end loop;
      return (State => Good, others => <>);
   end Accelerations;

   function Energy
     (Mu : Real_Array; Pos, Vel : Vector_Array; Softening : Real) return Result
   is
      N        : constant Natural := Mu'Length;
      E        : Result;
      Kin, Pot : Real := 0.0;
      E2       : Real;
   begin
      E := Failure (Check_Mu (Mu));
      if E.Kind = Ok then
         E := Failure (Check_Vectors ("pos", Pos, N));
      end if;
      if E.Kind = Ok then
         E := Failure (Check_Vectors ("vel", Vel, N));
      end if;
      if E.Kind = Ok then
         E := Failure (Check_Softening (Softening));
      end if;
      if E.Kind /= Ok then
         return E;
      end if;
      for I in 0 .. N - 1 loop
         declare
            Vi : constant Vector_3 := Vel (Vel'First + I);
         begin
            Kin := Kin + Mu (Mu'First + I) * V.Dot (Vi, Vi);
         end;
      end loop;
      Kin := Kin * 0.5;
      E2 := Softening * Softening;
      for I in 0 .. N - 1 loop
         for J in I + 1 .. N - 1 loop
            declare
               D  : constant Vector_3 :=
                 V.Sub (Pos (Pos'First + J), Pos (Pos'First + I));
               D2 : constant Real := V.Dot (D, D) + E2;
            begin
               if not (D2 > 0.0) then
                  return Same_Place;
               end if;
               Pot :=
                 Pot + (Mu (Mu'First + I) * Mu (Mu'First + J)) / Sqrt (D2);
            end;
         end loop;
      end loop;
      if not Finite (Kin - Pot) then
         return
           Failure
             (No_Value_Error
                ("the energy is above the largest value of the type"));
      end if;
      return (State => Good, Value => Kin - Pot, others => <>);
   end Energy;
end Ricemath_Nbody.Generic_Real.Gravity;
