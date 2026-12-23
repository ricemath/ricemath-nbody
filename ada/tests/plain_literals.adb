--  Plain calls with literals. They compile without a qualified expression
--  although the uncertain overloads have the same names.
with Ada.Text_IO;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Encounter;
with Ricemath_Nbody.Generic_Real.Units;

procedure Plain_Literals is
   package R is new Ricemath_Nbody.Generic_Real (Long_Float);
   package E is new R.Encounter;
   package U is new R.Units;
   use type Ricemath_Nbody.Status_Kind;
   Weight : constant E.Result := E.Changeover_Weight (0.5, 1.0);
   Slope  : constant E.Result := E.Changeover_Weight_Derivative (0.5, 1.0);
   Hill   : constant E.Result :=
     E.Mutual_Hill_Radius (1.0, 1.1, 0.0003, 0.0002, 1.3);
   Henon  : constant U.Result := U.Henon_Units_Hm86 (2.0, 3.0, 1.0);
begin
   if Weight.Kind /= Ricemath_Nbody.Ok
     or else Slope.Kind /= Ricemath_Nbody.Ok
     or else Hill.Kind /= Ricemath_Nbody.Ok
     or else Henon.Kind /= Ricemath_Nbody.Ok
   then
      raise Program_Error;
   end if;
   Ada.Text_IO.Put_Line ("plain literal calls: ok");
end Plain_Literals;
