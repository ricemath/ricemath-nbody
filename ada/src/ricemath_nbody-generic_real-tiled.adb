with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Vector;

package body Ricemath_Nbody.Generic_Real.Tiled
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   package G is new Ricemath_Nbody.Generic_Real.Gravity;
   package V is new Ricemath_Nbody.Generic_Real.Vector;
   Good : constant Error := (Ok, 0, 0);

   function Finite (X : Real) return Boolean
   is (X <= Real'Last and then X >= -Real'Last);

   function Failure (E : Error) return Result
   is ((Kind          => E.Kind,
        Name_Length   => E.Name_Length,
        Reason_Length => E.Reason_Length,
        State         => E));

   function Sqrt_32 (X : Float) return Float
   with Import, Convention => Intrinsic, External_Name => "sqrtf";
   function Sqrt_64 (X : Long_Float) return Long_Float
   with Import, Convention => Intrinsic, External_Name => "sqrt";
   function Sqrt (X : Real) return Real
   is (if Real'Digits = Float'Digits
       then Real (Sqrt_32 (Float (X)))
       else Real (Sqrt_64 (Long_Float (X))));

   function Accelerations_Tiled_Nhp07
     (Mu        : Real_Array;
      Pos       : Vector_Array;
      Softening : Real;
      Tile      : Natural;
      Acc       : in out Vector_Array) return Result
   is
      N  : constant Natural := Mu'Length;
      E  : Result;
      E2 : Real;
   begin
      E := Failure (G.Check_Mu (Mu));
      if E.Kind = Ok then
         E := Failure (G.Check_Vectors ("pos", Pos, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Len ("acc", Acc'Length, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Softening (Softening));
      end if;
      if E.Kind = Ok and then Tile = 0 then
         E := Failure (Invalid ("tile", "must be at least 1"));
      end if;
      if E.Kind /= Ok then
         return E;
      end if;
      E2 := Softening * Softening;
      for I in 0 .. N - 1 loop
         declare
            PI    : constant Vector_3 := Pos (Pos'First + I);
            Total : Vector_3 := [others => 0.0];
            Start : Natural := 0;
         begin
            while Start < N loop
               declare
                  Part : Vector_3 := [others => 0.0];
               begin
                  for J in Start .. Natural'Min (Start + Tile, N) - 1 loop
                     if J /= I then
                        declare
                           D  : constant Vector_3 :=
                             V.Sub (Pos (Pos'First + J), PI);
                           D2 : constant Real := V.Dot (D, D) + E2;
                        begin
                           if not (D2 > 0.0) then
                              return
                                Failure
                                  (No_Value_Error
                                     ("two bodies at the same position "
                                      & "and softening 0"));
                           end if;
                           declare
                              F : constant Real :=
                                Mu (Mu'First + J) / (D2 * Sqrt (D2));
                           begin
                              for C in 1 .. 3 loop
                                 Part (C) := Part (C) + F * D (C);
                              end loop;
                           end;
                        end;
                     end if;
                  end loop;
                  for C in 1 .. 3 loop
                     Total (C) := Total (C) + Part (C);
                  end loop;
               end;
               Start := Start + Tile;
            end loop;
            for X of Total loop
               if not Finite (X) then
                  return
                    Failure (No_Value_Error ("acceleration is not finite"));
               end if;
            end loop;
            Acc (Acc'First + I) := Total;
         end;
      end loop;
      return (State => Good, others => <>);
   end Accelerations_Tiled_Nhp07;
end Ricemath_Nbody.Generic_Real.Tiled;
