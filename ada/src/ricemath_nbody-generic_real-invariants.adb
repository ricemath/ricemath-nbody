with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Vector;

package body Ricemath_Nbody.Generic_Real.Invariants
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   package G is new Ricemath_Nbody.Generic_Real.Gravity;
   package V is new Ricemath_Nbody.Generic_Real.Vector;
   Good : constant Error := (Ok, 0, 0);
   function Failure (E : Error) return Result
   is ((Kind          => E.Kind,
        Name_Length   => E.Name_Length,
        Reason_Length => E.Reason_Length,
        State         => E,
        others        => <>));
   function Check_System
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Error;
   function Check_System
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Error
   is
      E : constant Error := G.Check_Mu (Mu);
      P : constant Error :=
        (if E.Kind = Ok then G.Check_Vectors ("pos", Pos, Mu'Length) else E);
   begin
      if P.Kind /= Ok then
         return P;
      end if;
      return G.Check_Vectors ("vel", Vel, Mu'Length);
   end Check_System;
   function Weighted (Mu : Real_Array; X : Vector_Array) return Vector_3;
   function Weighted (Mu : Real_Array; X : Vector_Array) return Vector_3 is
      Sum : Vector_3 := [others => 0.0];
   begin
      for I in 0 .. Mu'Length - 1 loop
         Sum := V.Add (Sum, V.Scale (Mu (Mu'First + I), X (X'First + I)));
      end loop;
      return Sum;
   end Weighted;
   function Momentum (Mu : Real_Array; Vel : Vector_Array) return Result is
      E : constant Error := G.Check_Mu (Mu);
      P : Result :=
        Failure
          ((if E.Kind = Ok
            then G.Check_Vectors ("vel", Vel, Mu'Length)
            else E));
   begin
      if P.Kind = Ok then
         P.Value (1) := Weighted (Mu, Vel);
      end if;
      return P;
   end Momentum;
   function Angular_Momentum
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result
   is
      H : Result := Failure (Check_System (Mu, Pos, Vel));
   begin
      if H.Kind /= Ok then
         return H;
      end if;
      H.Value (1) :=
        Weighted
          (Mu,
           [for I in 0 .. Mu'Length - 1 =>
              V.Cross (Pos (Pos'First + I), Vel (Vel'First + I))]);
      return H;
   end Angular_Momentum;
   function Center_Of_Mass
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result
   is
      C     : Result := Failure (Check_System (Mu, Pos, Vel));
      Total : Real := 0.0;
   begin
      if C.Kind /= Ok then
         return C;
      end if;
      for M of Mu loop
         Total := Total + M;
      end loop;
      if Total = 0.0 then
         return Failure (No_Value_Error ("the total mass is zero"));
      end if;
      C.Value (1) := Weighted (Mu, Pos);
      C.Value (2) := Weighted (Mu, Vel);
      for J in 1 .. 3 loop
         C.Value (1) (J) := C.Value (1) (J) / Total;
         C.Value (2) (J) := C.Value (2) (J) / Total;
      end loop;
      return C;
   end Center_Of_Mass;
   function To_Center_Of_Mass_Frame
     (Mu : Real_Array; Pos, Vel : in out Vector_Array) return Result
   is
      C : constant Result := Center_Of_Mass (Mu, Pos, Vel);
   begin
      if C.Kind /= Ok then
         return C;
      end if;
      for I in 0 .. Mu'Length - 1 loop
         Pos (Pos'First + I) := V.Sub (Pos (Pos'First + I), C.Value (1));
         Vel (Vel'First + I) := V.Sub (Vel (Vel'First + I), C.Value (2));
      end loop;
      return (State => Good, others => <>);
   end To_Center_Of_Mass_Frame;
   function Centered_Product
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result;
   function Centered_Product
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result
   is
      C   : constant Result := Center_Of_Mass (Mu, Pos, Vel);
      Sum : Real := 0.0;
   begin
      if C.Kind /= Ok then
         return C;
      end if;
      for I in 0 .. Mu'Length - 1 loop
         Sum :=
           Sum
           + Mu (Mu'First + I)
             * V.Dot
                 (V.Sub (Pos (Pos'First + I), C.Value (1)),
                  V.Sub (Vel (Vel'First + I), C.Value (2)));
      end loop;
      return (State => Good, Scalar => Sum, others => <>);
   end Centered_Product;
   function Moment_Of_Inertia
     (Mu : Real_Array; Pos : Vector_Array) return Result
   is (Centered_Product (Mu, Pos, Pos));
   function Moment_Of_Inertia_Rate
     (Mu : Real_Array; Pos, Vel : Vector_Array) return Result
   is
      C : Result := Centered_Product (Mu, Pos, Vel);
   begin
      C.Scalar := 2.0 * C.Scalar;
      return C;
   end Moment_Of_Inertia_Rate;
   function Inertia_Tensor (Mu : Real_Array; Pos : Vector_Array) return Result
   is
      C : constant Result := Center_Of_Mass (Mu, Pos, Pos);
      T : Result;
   begin
      if C.Kind /= Ok then
         return C;
      end if;
      for I in 0 .. Mu'Length - 1 loop
         declare
            D  : constant Vector_3 := V.Sub (Pos (Pos'First + I), C.Value (1));
            D2 : constant Real := V.Dot (D, D);
         begin
            for A in 1 .. 3 loop
               for B in 1 .. 3 loop
                  T.Value (A) (B) :=
                    T.Value (A) (B)
                    + Mu (Mu'First + I)
                      * ((if A = B then D2 else 0.0) - D (A) * D (B));
               end loop;
            end loop;
         end;
      end loop;
      return T;
   end Inertia_Tensor;
end Ricemath_Nbody.Generic_Real.Invariants;
