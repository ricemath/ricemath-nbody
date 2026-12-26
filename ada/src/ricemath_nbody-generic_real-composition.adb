with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Stages;

package body Ricemath_Nbody.Generic_Real.Composition
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   package G is new Ricemath_Nbody.Generic_Real.Gravity;
   package S is new Ricemath_Nbody.Generic_Real.Stages;
   use type Interfaces.Unsigned_32;

   --  The weights are Long_Float constants, as the f64 constants of Rust.
   type Weights is array (Positive range <>) of Long_Float;

   W4 : constant Weights :=
     [1.351_207_191_959_657_5,
      -1.702_414_383_919_315_3,
      1.351_207_191_959_657_5];
   W6 : constant Weights :=
     [1.587_224_927_722_243,
      -1.999_778_097_355_122_5,
      1.587_224_927_722_243,
      -1.823_242_663_484_828_2,
      2.297_141_810_790_93,
      -1.823_242_663_484_828_2,
      1.587_224_927_722_243,
      -1.999_778_097_355_122_5,
      1.587_224_927_722_243];
   W8 : constant Weights :=
     [1.771_633_385_195_536_1,
      -2.232_118_194_704_368,
      1.771_633_385_195_536_1,
      -2.035_072_355_231_940_7,
      2.564_030_498_415_859,
      -2.035_072_355_231_940_7,
      1.771_633_385_195_536_1,
      -2.232_118_194_704_368,
      1.771_633_385_195_536_1,
      -1.956_041_842_668_829_3,
      2.464_458_292_053_613_8,
      -1.956_041_842_668_829_3,
      2.246_902_046_979_053_5,
      -2.830_919_186_040_788_7,
      2.246_902_046_979_053_5,
      -1.956_041_842_668_829_3,
      2.464_458_292_053_613_8,
      -1.956_041_842_668_829_3,
      1.771_633_385_195_536_1,
      -2.232_118_194_704_368,
      1.771_633_385_195_536_1,
      -2.035_072_355_231_940_7,
      2.564_030_498_415_859,
      -2.035_072_355_231_940_7,
      1.771_633_385_195_536_1,
      -2.232_118_194_704_368,
      1.771_633_385_195_536_1];

   --  Yoshida 1990, solution A: w3, w2, w1, w0, w1, w2, w3, sum 1.
   Y6 : constant Weights :=
     [0.784_513_610_477_560,
      0.235_573_213_359_357,
      -1.177_679_984_178_87,
      1.315_186_320_683_906,
      -1.177_679_984_178_87,
      0.235_573_213_359_357,
      0.784_513_610_477_560];

   S4_P : constant Long_Float := 0.414_490_771_794_375_7;
   S4   : constant Weights := [S4_P, S4_P, -0.657_963_087_177_503, S4_P, S4_P];
   A    : constant Long_Float := 0.154_632_342_867_271_87;
   B    : constant Long_Float := -0.245_463_543_735_814_7;
   C    : constant Long_Float := -0.204_038_599_674_711_77;
   D    : constant Long_Float := 0.323_891_087_765_755_8;
   S6   : constant Weights :=
     [A,
      A,
      B,
      A,
      A,
      A,
      A,
      B,
      A,
      A,
      C,
      C,
      D,
      C,
      C,
      A,
      A,
      B,
      A,
      A,
      A,
      A,
      B,
      A,
      A];

   function Failure (E : Error) return Result
   is ((Kind          => E.Kind,
        Name_Length   => E.Name_Length,
        Reason_Length => E.Reason_Length,
        State         => E));

   function Compose
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count;
      W         : Weights) return Result;

   function Finite_Rows (X : Vector_Array) return Boolean
   is (for all Row of X =>
         (for all C of Row => C <= Real'Last and then C >= -Real'Last));

   function Advance
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count;
      W         : Weights) return Result;

   --  Checks the inputs in the order of the module doc, then runs the steps.
   function Compose
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count;
      W         : Weights) return Result
   is
      N : constant Natural := Mu'Length;
      E : Result;
   begin
      E := Failure (G.Check_Mu (Mu));
      if E.Kind = Ok then
         E := Failure (G.Check_Vectors ("pos", Pos, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Vectors ("vel", Vel, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Len ("acc", Acc'Length, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Softening (Softening));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Finite ("dt", Dt));
      end if;
      if E.Kind /= Ok then
         return E;
      end if;
      if Dt = 0.0 or else Steps = 0 then
         return Failure ((Ok, 0, 0));
      end if;
      declare
         P0     : constant Vector_Array := Pos;
         V0     : constant Vector_Array := Vel;
         A0     : constant Vector_Array := Acc;
         Answer : constant Result :=
           Advance (Mu, Pos, Vel, Acc, Softening, Dt, Steps, W);
      begin
         if Answer.Kind /= Ok then
            --  An overflow of a valid input is No_Value, and nothing changes.
            Pos := P0;
            Vel := V0;
            Acc := A0;
            return
              (if Answer.State.Kind = Invalid_Input
               then Failure (No_Value_Error ("a step overflowed the range"))
               else Answer);
         end if;
         return Answer;
      end;
   end Compose;

   function Advance
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count;
      W         : Weights) return Result is
   begin
      for Step in 1 .. Steps loop
         S.Drift (Pos, Vel, (Real (W (W'First)) * 0.5) * Dt);
         for K in W'Range loop
            declare
               Wk    : constant Real := Real (W (K));
               Force : constant G.Result :=
                 G.Accelerations (Mu, Pos, Softening, Acc);
            begin
               if Force.State.Kind /= Ok then
                  return Failure (Force.State);
               end if;
               S.Kick (Vel, Acc, Wk * Dt);
               S.Drift
                 (Pos,
                  Vel,
                  (if K < W'Last
                   then ((Wk + Real (W (K + 1))) * 0.5) * Dt
                   else (Wk * 0.5) * Dt));
            end;
         end loop;
      end loop;
      if not Finite_Rows (Pos) or else not Finite_Rows (Vel) then
         return Failure (No_Value_Error ("a step overflowed the range"));
      end if;
      return Failure ((Ok, 0, 0));
   end Advance;

   function Yoshida4
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count) return Result
   is (Compose (Mu, Pos, Vel, Acc, Softening, Dt, Steps, W4));

   function Triple_Jump6
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count) return Result
   is (Compose (Mu, Pos, Vel, Acc, Softening, Dt, Steps, W6));

   function Yoshida6
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count) return Result
   is (Compose (Mu, Pos, Vel, Acc, Softening, Dt, Steps, Y6));

   function Triple_Jump8
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count) return Result
   is (Compose (Mu, Pos, Vel, Acc, Softening, Dt, Steps, W8));

   function Suzuki4
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count) return Result
   is (Compose (Mu, Pos, Vel, Acc, Softening, Dt, Steps, S4));

   function Suzuki6
     (Mu        : Real_Array;
      Pos, Vel  : in out Vector_Array;
      Acc       : in out Vector_Array;
      Softening : Real;
      Dt        : Real;
      Steps     : Step_Count) return Result
   is (Compose (Mu, Pos, Vel, Acc, Softening, Dt, Steps, S6));
end Ricemath_Nbody.Generic_Real.Composition;
