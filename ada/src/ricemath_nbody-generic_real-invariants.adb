with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Vector;

package body Ricemath_Nbody.Generic_Real.Invariants
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   package G is new Ricemath_Nbody.Generic_Real.Gravity;
   package V is new Ricemath_Nbody.Generic_Real.Vector;
   type Quantity is (Linear, Angular, Center, Inertia, Rate, Tensor);
   Good : constant Error := (Ok, 0, 0);
   function Failure (E : Error) return Result
   is ((E.Kind, E.Name_Length, E.Reason_Length, E, others => <>));
   function Measure
     (Mu : Real_Array; Pos, Vel : Vector_Array; Q : Quantity) return Result;
   function Finite (X : Real) return Boolean
   is (X <= Real'Last and then X >= -Real'Last);
   function Finite_Rows (X : Vector_Array) return Boolean
   is (for all Row of X => (for all C of Row => Finite (C)));
   procedure Centered
     (M : Real_Array; P, W : Vector_Array; Q : Quantity; R : in out Result);
   procedure Centered
     (M : Real_Array; P, W : Vector_Array; Q : Quantity; R : in out Result)
   is
      C    : constant Vector_Array := R.Value;
      D, U : Vector_3;
      D2   : Real;
   begin
      R := Failure (Good);
      for I in 0 .. M'Length - 1 loop
         D := V.Sub (P (P'First + I), C (1));
         U := (if Q = Rate then V.Sub (W (W'First + I), C (2)) else D);
         D2 := V.Dot (D, D);
         if Q = Tensor then
            for A in 1 .. 3 loop
               for B in 1 .. 3 loop
                  R.Value (A) (B) :=
                    R.Value (A) (B)
                    + M (M'First + I)
                      * ((if A = B then D2 else 0.0) - D (A) * D (B));
               end loop;
            end loop;
         else
            R.Scalar := R.Scalar + M (M'First + I) * V.Dot (D, U);
         end if;
      end loop;
      if Q = Rate then
         R.Scalar := 2.0 * R.Scalar;
      end if;
   end Centered;
   function Measure
     (Mu : Real_Array; Pos, Vel : Vector_Array; Q : Quantity) return Result
   is
      E     : constant Error := G.Check_Mu (Mu);
      P     : constant Error :=
        (if E.Kind = Ok
         then
           G.Check_Vectors
             ((if Q = Linear then "vel" else "pos"), Pos, Mu'Length)
         else E);
      F     : constant Error :=
        (if P.Kind = Ok and then Q in Angular | Center | Rate
         then G.Check_Vectors ("vel", Vel, Mu'Length)
         else P);
      R     : Result;
      Total : Real := 0.0;
   begin
      if F.Kind /= Ok then
         return Failure (F);
      end if;
      if Q not in Linear | Angular then
         for M of Mu loop
            Total := Total + M;
         end loop;
         if Total = 0.0 then
            return Failure (No_Value_Error ("the total mass is zero"));
         end if;
      end if;
      for I in 0 .. Mu'Length - 1 loop
         R.Value (1) :=
           V.Add
             (R.Value (1),
              V.Scale
                (Mu (Mu'First + I),
                 (if Q = Angular
                  then V.Cross (Pos (Pos'First + I), Vel (Vel'First + I))
                  else Pos (Pos'First + I))));
         if Q in Center | Rate then
            R.Value (2) :=
              V.Add
                (R.Value (2),
                 V.Scale (Mu (Mu'First + I), Vel (Vel'First + I)));
         end if;
      end loop;
      if Q not in Linear | Angular then
         for J in 1 .. 3 loop
            R.Value (1) (J) := R.Value (1) (J) / Total;
            R.Value (2) (J) := R.Value (2) (J) / Total;
         end loop;
      end if;
      if Q in Inertia | Rate | Tensor then
         Centered (Mu, Pos, Vel, Q, R);
      end if;
      if not (if Q in Inertia | Rate
              then Finite (R.Scalar)
              else
                Finite_Rows
                  (R.Value
                     (1
                      .. (if Q = Tensor
                          then 3
                          elsif Q = Center
                          then 2
                          else 1))))
      then
         return Failure (No_Value_Error ("the result is not finite"));
      end if;
      return R;
   end Measure;
   function Momentum (Mu : Real_Array; Vel : Vector_Array) return Result
   is (Measure (Mu, Vel, Vel, Linear));
   function Angular_Momentum
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result
   is (Measure (Mu, Pos, Vel, Angular));
   function Center_Of_Mass
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result
   is (Measure (Mu, Pos, Vel, Center));
   function Moment_Of_Inertia
     (Mu : Real_Array; Pos : Vector_Array) return Result
   is (Measure (Mu, Pos, Pos, Inertia));
   function Moment_Of_Inertia_Rate
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result
   is (Measure (Mu, Pos, Vel, Rate));
   function Inertia_Tensor (Mu : Real_Array; Pos : Vector_Array) return Result
   is (Measure (Mu, Pos, Pos, Tensor));
   function To_Center_Of_Mass_Frame
     (Mu : Real_Array; Pos, Vel : in out Vector_Array) return Result
   is
      C : constant Result := Center_Of_Mass (Mu, Pos, Vel);
   begin
      if C.Kind /= Ok then
         return C;
      end if;
      for I in 0 .. Mu'Length - 1 loop
         if not Finite_Rows
                  ([V.Sub (Pos (Pos'First + I), C.Value (1)),
                    V.Sub (Vel (Vel'First + I), C.Value (2))])
         then
            return Failure (No_Value_Error ("a shifted value is not finite"));
         end if;
      end loop;
      for I in 0 .. Mu'Length - 1 loop
         Pos (Pos'First + I) := V.Sub (Pos (Pos'First + I), C.Value (1));
         Vel (Vel'First + I) := V.Sub (Vel (Vel'First + I), C.Value (2));
      end loop;
      return Failure (Good);
   end To_Center_Of_Mass_Frame;
end Ricemath_Nbody.Generic_Real.Invariants;
