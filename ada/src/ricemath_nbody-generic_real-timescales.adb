with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Vector;

package body Ricemath_Nbody.Generic_Real.Timescales
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   package G is new Ricemath_Nbody.Generic_Real.Gravity;
   package V is new Ricemath_Nbody.Generic_Real.Vector;
   package EF is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Finite (X : Real) return Boolean
   is (X <= Real'Last and then X >= -Real'Last);
   function Fail (E : Error) return Result
   is ((E.Kind, E.Name_Length, E.Reason_Length, E, 0.0));
   function Missing (Reason : String) return Result
   is (Fail (No_Value_Error (Reason)));
   function Value (X : Real) return Result
   is (if Finite (X)
       then (Ok, 0, 0, (Ok, 0, 0), X)
       else Missing ("the result is not finite"));
   function Minimum
     (Mu : Real_Array; Pos, Vel : Vector_Array; Crossing : Boolean)
      return Result;
   function Minimum
     (Mu : Real_Array; Pos, Vel : Vector_Array; Crossing : Boolean)
      return Result
   is
      E               : Result := Fail ((Ok, 0, 0));
      Best            : Real := Real'Last;
      Found           : Boolean := False;
      M, Radius, Time : Real;
   begin
      if Crossing then
         if Pos'Length = 0 then
            return Fail (Invalid ("pos", "must hold at least one body"));
         end if;
      else
         E := Fail (G.Check_Mu (Mu));
      end if;
      if E.Kind = Ok then
         E :=
           Fail
             (G.Check_Vectors
                ("pos", Pos, (if Crossing then Pos'Length else Mu'Length)));
      end if;
      if E.Kind = Ok and Crossing then
         E := Fail (G.Check_Vectors ("vel", Vel, Pos'Length));
      end if;
      if E.Kind /= Ok then
         return E;
      end if;
      for I in 0 .. Pos'Length - 1 loop
         for J in I + 1 .. Pos'Length - 1 loop
            M :=
              (if Crossing
               then
                 V.Dot
                   (V.Sub (Vel (Vel'First + J), Vel (Vel'First + I)),
                    V.Sub (Vel (Vel'First + J), Vel (Vel'First + I)))
               else Mu (Mu'First + I) + Mu (Mu'First + J));
            if M > 0.0 then
               Radius :=
                 V.Dot
                   (V.Sub (Pos (Pos'First + J), Pos (Pos'First + I)),
                    V.Sub (Pos (Pos'First + J), Pos (Pos'First + I)));
               if Crossing then
                  Time := EF.Sqrt (Radius / M);
               else
                  Radius := EF.Sqrt (Radius);
                  Time := Radius * EF.Sqrt (Radius / M);
               end if;
               if Time /= Time then
                  return
                    Missing
                      (if Crossing
                       then "the pair crossing time is not finite"
                       else "the pair free-fall time is not finite");
               end if;
               Best := (if Found then Real'Min (Best, Time) else Time);
               Found := True;
            end if;
         end loop;
      end loop;
      return
        (if Found
         then Value (Best)
         else
           Missing
             (if Crossing
              then "no pair has positive squared relative speed"
              else "no pair has positive total mass"));
   end Minimum;
   function Min_Free_Fall_Time
     (Mu : Real_Array; Pos : Vector_Array) return Result
   is (Minimum (Mu, Pos, [], False));
   function Min_Crossing_Time (Pos, Vel : Vector_Array) return Result
   is (Minimum ([], Pos, Vel, True));
   function Hill_Radius (A, E, Mu_Body, Mu_Central : Real) return Result is
      Q : Real;
   begin
      if not (Finite (A) and then A > 0.0) then
         return Fail (Invalid ("a", "must be finite and above 0"));
      elsif not (Finite (E) and then E >= 0.0 and then E < 1.0) then
         return Fail (Invalid ("e", "must be finite, at least 0 and below 1"));
      elsif not (Finite (Mu_Body) and then Mu_Body >= 0.0) then
         return Fail (Invalid ("mu_body", "must be finite and at least 0"));
      elsif not (Finite (Mu_Central) and then Mu_Central > 0.0) then
         return Fail (Invalid ("mu_central", "must be finite and above 0"));
      end if;
      Q := Mu_Body / (3.0 * Mu_Central);
      if Q = 0.0 or else not Finite (Q) then
         return Value ((A * (1.0 - E)) * Q);
      end if;
      return Value ((A * (1.0 - E)) * EF."**" (Q, 1.0 / 3.0));
   end Hill_Radius;
   function Virial_Ratio
     (Mu : Real_Array; Pos, Vel : Vector_Array; Softening : Real) return Result
   is
      E       : Result := Fail (G.Check_Mu (Mu));
      K2, Pot : Real := 0.0;
      D2      : Real;
      E2      : constant Real := Softening * Softening;
   begin
      if E.Kind = Ok then
         E := Fail (G.Check_Vectors ("pos", Pos, Mu'Length));
      end if;
      if E.Kind = Ok then
         E := Fail (G.Check_Vectors ("vel", Vel, Mu'Length));
      end if;
      if E.Kind = Ok then
         E := Fail (G.Check_Softening (Softening));
      end if;
      if E.Kind /= Ok then
         return E;
      end if;
      for I in 0 .. Mu'Length - 1 loop
         K2 :=
           K2
           + Mu (Mu'First + I)
             * V.Dot (Vel (Vel'First + I), Vel (Vel'First + I));
         for J in I + 1 .. Mu'Length - 1 loop
            D2 :=
              V.Dot
                (V.Sub (Pos (Pos'First + J), Pos (Pos'First + I)),
                 V.Sub (Pos (Pos'First + J), Pos (Pos'First + I)))
              + E2;
            if not (D2 > 0.0) then
               return
                 Missing ("two bodies at the same position and softening 0");
            end if;
            Pot :=
              Pot + (Mu (Mu'First + I) * Mu (Mu'First + J)) / EF.Sqrt (D2);
         end loop;
      end loop;
      return
        (if Pot > 0.0
         then Value (K2 / Pot)
         else Missing ("the potential sum is not above 0"));
   end Virial_Ratio;
end Ricemath_Nbody.Generic_Real.Timescales;
