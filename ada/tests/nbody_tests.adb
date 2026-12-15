with Encounter_Checks;
with Gravity_Checks;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Vector;
with Ricemath_Nbody.Generic_Real.Stages;
with Ricemath_Nbody.Generic_Real.Invariants;
with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Float_Instance;
with Ricemath_Nbody.Long_Float_Instance;

package body Nbody_Tests is
   use AUnit.Assertions;
   use Ricemath_Nbody;
   --  Compare at run time, so that the compiler cannot fold the test.
   function Same (A, B : String) return Boolean
   is (A = B);
   pragma No_Inline (Same);
   function Same_Int (A, B : Integer) return Boolean
   is (A = B);
   pragma No_Inline (Same_Int);
   function Version_Of (Path : String) return String;
   --  Returns the value of the first line "version = ""x""" of a file.
   function Version_Of (Path : String) return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Prefix : constant String := "version = """;
         begin
            if Line'Length > Prefix'Length
              and then Line (Line'First .. Line'First + Prefix'Length - 1)
                       = Prefix
            then
               Ada.Text_IO.Close (File);
               return Line (Line'First + Prefix'Length .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Version_Of;
   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Version = Version_Of ("Cargo.toml"),
         "Version differs from Cargo.toml");
      Assert
        (Version = Version_Of ("ada/alire.toml"),
         "Version differs from alire.toml");
   end Test_Version;
   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Text (Invalid ("mu", "must be finite"))
         = "invalid input mu: must be finite",
         "InvalidInput text");
      Assert
        (Text (Invalid ("pos", "wrong length"))
         = "invalid input pos: wrong length",
         "InvalidInput text, other values");
      Assert
        (Text (No_Value_Error ("result above the largest value"))
         = "no value: result above the largest value",
         "NoValue text");
      Assert (Text (No_Value_Error ("")) = "no value: ", "empty reason");
   end Test_Texts;
   procedure Test_Kinds (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Invalid ("a", "b").Kind = Invalid_Input, "kind of Invalid");
      Assert (No_Value_Error ("b").Kind = No_Value, "kind of No_Value");
      Assert
        (Text ((Kind => Ok, Name_Length => 0, Reason_Length => 0)) = "",
         "Ok has no text");
   end Test_Kinds;
   procedure Test_Instances (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Same (Ricemath_Nbody.Float_Instance.Version, Version),
         "Float instance version");
      Assert
        (Same (Ricemath_Nbody.Long_Float_Instance.Version, Version),
         "Long_Float instance version");
      Assert
        (Same_Int (Ricemath_Nbody.Float_Instance.Real_Digits, Float'Digits),
         "Float digits");
      Assert
        (Same_Int
           (Ricemath_Nbody.Long_Float_Instance.Real_Digits, Long_Float'Digits),
         "Long_Float digits");
   end Test_Instances;
   --  Row counts of the Go reader: non-comment lines, minus the header.
   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : Fixture_Reader.Table;
      Res : Fixture_Reader.Read_Result;
   begin
      Fixture_Reader.Read ("tests/fixtures/cases.tsv", Tab, Res);
      Assert (Res.Ok, "cases.tsv: " & Fixture_Reader.Text (Res));
      Assert (Same_Int (Integer (Tab.Rows.Length), 1638), "cases rows");
      Assert (Fixture_Reader.Column (Tab, "scale") = 8, "column scale");
      Fixture_Reader.Read ("tests/fixtures/cases_f32.tsv", Tab, Res);
      Assert (Res.Ok, "cases_f32.tsv: " & Fixture_Reader.Text (Res));
      Assert (Same_Int (Integer (Tab.Rows.Length), 1638), "cases_f32 rows");
      Fixture_Reader.Read ("tests/fixtures/systems.tsv", Tab, Res);
      Assert (Res.Ok, "systems.tsv: " & Fixture_Reader.Text (Res));
      Assert (Same_Int (Integer (Tab.Rows.Length), 17), "systems rows");
   end Test_Row_Counts;
   --  A row of the wrong width gives an error that names the line.
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Path : constant String := "target/ada/bad_fixture.tsv";
      File : Ada.Text_IO.File_Type;
      Tab  : Fixture_Reader.Table;
      Res  : Fixture_Reader.Read_Result;
      HT   : constant Character := Character'Val (9);
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      Fixture_Reader.Read (Path, Tab, Res);
      Assert (not Res.Ok, "bad row must fail");
      Assert (Same_Int (Res.Line, 4), "line of the bad row");
      Assert
        (Same
           (Fixture_Reader.Text (Res), "fixture line 4: got 1 fields, want 2"),
         "text of the bad row: " & Fixture_Reader.Text (Res));
      Fixture_Reader.Read ("tests/fixtures/none.tsv", Tab, Res);
      Assert (not Res.Ok, "missing file must fail");
   end Test_Bad_Row;
   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      Eps : constant Long_Float := 2.0**(-52);
   begin
      Assert (Is_Nan (Number ("-")), "dash is NaN");
      Assert (Is_Nan (Number ("nan")), "nan");
      Assert (Number ("inf") > Long_Float'Last, "inf");
      Assert (Number ("-inf") < -Long_Float'Last, "-inf");
      Assert (Number ("0.001") = 0.001, "decimal");
      Assert (Within (1.0 + Eps, 1.0, 1.0, 1.0, Eps), "within the bound");
      Assert (not Within (1.0 + 4.0 * Eps, 1.0, 1.0, 1.0, Eps), "outside");
      Assert (not Within (Number ("nan"), 1.0, 1.0, 1.0, Eps), "NaN fails");
      Assert (Within (0.0, 0.0, 0.0, 16.0, Eps), "scale 0 is exact");
   end Test_Numbers;
   --  Given Rust unit cases and generated systems, when both real types run,
   --  then the vector and stage results keep the Rust operation order.
   generic
      type Real is digits <>;
   package Real_Tests is
      procedure Check (Path : String);
   end Real_Tests;
   package body Real_Tests is
      package R is new Ricemath_Nbody.Generic_Real (Real);
      package V is new R.Vector;
      package S is new R.Stages;
      package Inv is new R.Invariants;
      package G is new R.Gravity;
      use type R.Vector_3;
      use type R.Vector_Array;
      use Fixture_Reader;
      Systems, Cases : Table;
      Res            : Read_Result;
      Eps            : constant Long_Float := Long_Float (Real'Model_Epsilon);
      type Body_Data is record
         Mu       : Real := 0.0;
         Pos, Vel : R.Vector_3 := [others => 0.0];
      end record;
      type System_Data is array (Positive range <>) of Body_Data;
      function Values (Row : String) return System_Data;
      procedure Units;
      procedure Stage_Replay;
      function Run_Invariant
        (Sys, Row : String; Sum : out Real) return Error;
      procedure Inertia_Replay (Path : String);
      procedure Invariant_Properties;
      procedure Invariant_Edges;
      procedure Vector_Replay;
      procedure Nonfinite;
      procedure Rounding;
      type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8;
      function Bits is new Ada.Unchecked_Conversion (Real, Bytes);
      function Same_Real (A, B : Real) return Boolean
      is (Bits (A) = Bits (B) or else (A /= A and then B /= B));
      function Values (Row : String) return System_Data is
         N      : constant Natural := Natural'Value (Field (Row, 2));
         Text   : constant String := Field (Row, 3);
         Result : System_Data (1 .. N);
         Start  : Positive := Text'First;
         Part   : Natural := 0;
      begin
         if N = 0 then
            return Result;
         end if;
         for I in Text'Range loop
            if Text (I) = ',' or else I = Text'Last then
               declare
                  Item       : constant Real :=
                    Real
                      (Number
                         (Text
                            (Start .. (if Text (I) = ',' then I - 1 else I))));
                  Body_Index : constant Positive := Part / 7 + 1;
                  Component  : constant Natural := Part mod 7;
               begin
                  if Component = 0 then
                     Result (Body_Index).Mu := Item;
                  elsif Component in 1 .. 3 then
                     Result (Body_Index).Pos (Component) := Item;
                  else
                     Result (Body_Index).Vel (Component - 3) := Item;
                  end if;
                  Part := Part + 1;
                  Start := I + 1;
               end;
            end if;
         end loop;
         return Result;
      end Values;
      procedure Units is
         A     : constant R.Vector_3 := [1.0, 2.0, 3.0];
         B     : constant R.Vector_3 := [-2.0, 0.5, 4.0];
         Vel   : R.Vector_Array (3 .. 4) := [A, [others => 0.0]];
         Pos   : R.Vector_Array (7 .. 7) := [[0.0, 1.0, 2.0]];
         Empty : R.Vector_Array (1 .. 0);
         Last  : R.Vector_Array (Natural'Last .. Natural'Last) := [A];
      begin
         Assert (V.Add (A, B) = [-1.0, 2.5, 7.0], "add");
         Assert (V.Sub (A, B) = [3.0, 1.5, -1.0], "sub");
         Assert (V.Scale (2.0, A) = [2.0, 4.0, 6.0], "scale");
         Assert (V.Dot (A, B) = 11.0, "dot");
         Assert (V.Cross (A, B) = [6.5, -10.0, 4.5], "cross");
         Assert (V.Norm ([3.0, 4.0, 0.0]) = 5.0, "norm");
         S.Kick (Vel, [[2.0, 0.0, -2.0], [1.0, 1.0, 1.0]], 0.5);
         Assert (Vel = [[2.0, 2.0, 2.0], [0.5, 0.5, 0.5]], "kick");
         S.Drift (Pos, [[4.0, 4.0, -4.0]], 0.25);
         Assert (Pos = [[1.0, 2.0, 1.0]], "drift");
         S.Kick (Vel, Empty, 1.0);
         S.Drift (Empty, Vel, 1.0);
         S.Kick (Vel, [[-2.0, -2.0, -2.0]], 1.0);
         Assert (Vel = [[0.0, 0.0, 0.0], [0.5, 0.5, 0.5]], "short kick");
         S.Drift (Pos, [[1.0, 2.0, 1.0], [9.0, 9.0, 9.0]], -1.0);
         Assert (Pos = [[0.0, 0.0, 0.0]], "short drift, negative step");
         S.Kick (Last, [A], 0.0);
         Assert (Last (Natural'Last) = A, "last array bound");
      end Units;
      procedure Stage_Replay is
         H : constant Real := -0.25;
      begin
         for Row of Systems.Rows loop
            declare
               Old : constant System_Data := Values (Row);
               Acc : constant R.Vector_Array (Old'Range) :=
                 [for I in Old'Range => Old (I).Pos];
               Pos : R.Vector_Array := Acc;
               Vel : R.Vector_Array (Old'Range) :=
                 [for I in Old'Range => Old (I).Vel];
            begin
               S.Drift (Pos, Vel, H);
               S.Kick (Vel, Acc, H);
               for I in Old'Range loop
                  for J in 1 .. 3 loop
                     Assert
                       (Same_Real
                          (Vel (I) (J),
                           Old (I).Vel (J) + Real (H * Old (I).Pos (J))),
                        "system kick");
                     Assert
                       (Same_Real
                          (Pos (I) (J),
                           Old (I).Pos (J) + Real (H * Old (I).Vel (J))),
                        "system drift");
                  end loop;
               end loop;
            end;
         end loop;
      end Stage_Replay;
      function Run_Invariant
        (Sys, Row : String; Sum : out Real) return Error
      is
         Data : constant System_Data := Values (Sys);
         Mu : constant R.Real_Array (Data'Range) :=
           [for I in Data'Range => Data (I).Mu];
         P : R.Vector_Array (Data'Range) :=
           [for I in Data'Range => Data (I).Pos];
         W : R.Vector_Array (Data'Range) :=
           [for I in Data'Range => Data (I).Vel];
         PN : constant Natural := P'Last -
           (if Field (Row, 2) = "short_pos" then 1 else 0);
         WN : constant Natural := W'Last -
           (if Field (Row, 2) = "short_vel" then 1 else 0);
         Name : constant String := Field (Row, 1);
         I : constant Natural := Natural'Value (Field (Row, 5));
         Got : Inv.Result;
      begin
         Sum := 0.0;
         if Name = "momentum" then
            Got := Inv.Momentum (Mu, W (1 .. WN));
         elsif Name = "angular_momentum" then
            Got := Inv.Angular_Momentum (Mu, P (1 .. PN), W (1 .. WN));
         elsif Name = "center_of_mass" then
            Got := Inv.Center_Of_Mass (Mu, P (1 .. PN), W (1 .. WN));
         else
            Got := Inv.To_Center_Of_Mass_Frame (Mu, P (1 .. PN), W (1 .. WN));
         end if;
         if Got.Kind = Ok then
            Sum := (if Name = "to_center_of_mass_frame" then
              (if I mod 6 < 3 then P (I / 6 + 1) (I mod 6 + 1)
               else W (I / 6 + 1) (I mod 6 - 2))
              else Got.Value (I / 3 + 1) (I mod 3 + 1));
         end if;
         return Got.State;
      end Run_Invariant;
      procedure Vector_Replay is
         Rows, Errors, X_Rows : Natural := 0;
      begin
         for Sys of Systems.Rows loop
            for Row of Cases.Rows loop
               if Field (Row, 1) in "momentum" | "angular_momentum"
                 | "center_of_mass" | "to_center_of_mass_frame"
                 and then Field (Sys, 1) = Field (Row, 4)
               then
                  declare
                     Sum      : Real;
                     E        : constant Error :=
                       Run_Invariant (Sys, Row, Sum);
                     Expected : constant String := Field (Row, 6);
                     O        : constant Long_Float := Number (Field (Row, 7));
                     Scale    : constant Long_Float := Number (Field (Row, 8));
                     K        : constant Long_Float := Number (Field (Row, 9));
                     X        : constant Long_Float :=
                       Number (Field (Row, 10));
                  begin
                     if Expected /= "-" then
                        Assert
                          ((if E.Kind = No_Value then "NoValue"
                            elsif E.Kind = Invalid_Input then
                              "InvalidInput:" & E.Name else "-") = Expected,
                           "fixture error input");
                        Errors := Errors + 1;
                     else
                        Assert (E.Kind = Ok, "fixture success");
                        declare
                           Y : constant Long_Float := Long_Float (Sum);
                        begin
                           Assert
                             (Within (Y, O, Scale, K, Eps), "vector route O");
                           if not Is_Nan (X) then
                              Assert
                                (abs (Y - X) <= K * Eps * Scale + abs (X - O),
                                 "vector route X");
                              X_Rows := X_Rows + 1;
                           end if;
                        end;
                     end if;
                     Rows := Rows + 1;
                  end;
               end if;
            end loop;
         end loop;
         Assert
           (Rows = 222 and Errors = 24 and X_Rows = 198,
            "all invariant fixture rows");
      end Vector_Replay;
      type Numbers is array (Positive range <>) of Long_Float;
      function Parse (Text : String) return Numbers;
      function Parse (Text : String) return Numbers is
         Line : String := Text;
      begin
         for C of Line loop
            C := (if C = ',' then Character'Val (9) else C);
         end loop;
         if Text = "-" then
            return [];
         end if;
         return [for I in 1 .. Field_Count (Line) =>
                   Number (Field (Line, I))];
      end Parse;
      procedure Inertia_Replay (Path : String) is
         Rows : Table;
      begin
         Read (Path, Rows, Res);
         Assert (Res.Ok, Text (Res));
         for Row of Rows.Rows loop
            declare
               Name : constant String := Field (Row, 1);
               M : constant Numbers := Parse (Field (Row, 3));
               A : constant Numbers := Parse (Field (Row, 4));
               B : constant Numbers := Parse (Field (Row, 5));
               O : constant Numbers := Parse (Field (Row, 7));
               Scales : constant Numbers := Parse (Field (Row, 8));
               X : constant Numbers := Parse (Field (Row, 10));
               Mu : constant R.Real_Array (M'Range) :=
                 [for I in M'Range => Real (M (I))];
               P : constant R.Vector_Array (1 .. A'Length / 3) :=
                 [for I in 1 .. A'Length / 3 =>
                   [for J in 1 .. 3 => Real (A (3 * I - 3 + J))]];
               W : constant R.Vector_Array (1 .. B'Length / 3) :=
                 [for I in 1 .. B'Length / 3 =>
                   [for J in 1 .. 3 => Real (B (3 * I - 3 + J))]];
               PN : constant Natural := P'Length -
                 (if Field (Row, 2) = "short_pos" then 1 else 0);
               WN : constant Natural := W'Length -
                 (if Field (Row, 2) = "short_vel" then 1 else 0);
               Got : constant Inv.Result :=
                 (if Name = "moment_of_inertia" then
                    Inv.Moment_Of_Inertia (Mu, P (1 .. PN))
                  elsif Name = "moment_of_inertia_rate" then
                    Inv.Moment_Of_Inertia_Rate (Mu, P (1 .. PN), W (1 .. WN))
                  else Inv.Inertia_Tensor (Mu, P (1 .. PN)));
               K : constant Long_Float := Number (Field (Row, 9));
               Y : Long_Float;
            begin
               Assert ((case Got.Kind is
                  when Ok => "-", when No_Value => "NoValue",
                  when Invalid_Input => "InvalidInput:" & Got.State.Name)
                  = Field (Row, 6), Name & " error kind and input");
               for I in O'Range loop
                  Y := Long_Float ((if Name = "inertia_tensor" then
                    Got.Value ((I - 1) / 3 + 1) ((I - 1) mod 3 + 1)
                    else Got.Scalar));
                  Assert (Within (Y, O (I), Scales (I), K, Eps), Name & " O");
                  Assert (abs (Y - X (I)) <=
                    Long_Float'Max (K * Eps, 1.0E-12) * Scales (I),
                    Name & " X");
               end loop;
               if Name = "inertia_tensor" and then Got.Kind = Ok then
                  Y := Long_Float (Inv.Moment_Of_Inertia (Mu, P).Scalar);
                  Assert (abs (Long_Float ((Got.Value (1) (1) +
                    Got.Value (2) (2)) + Got.Value (3) (3)) - 2.0 * Y)
                    <= 16.0 * K * Eps * abs Y, "trace");
                  for I in 1 .. 3 loop
                     for J in 1 .. 3 loop
                        Assert (Same_Real (Got.Value (I) (J),
                          Got.Value (J) (I)), "symmetry");
                     end loop;
                  end loop;
               end if;
            end;
         end loop;
         Assert (Integer (Rows.Rows.Length) = 63, "inertia rows");
      end Inertia_Replay;
      --  Given Rust property cases, when both precisions run, then shifts,
      --  centered derivatives, error atomicity and conservation hold.
      procedure Invariant_Properties is
         Mu : constant R.Real_Array := [1.0, 2.0, 1.0, 0.0];
         P : constant R.Vector_Array := [[-2.0, 1.0, 0.5], [1.0, -1.0, 2.0],
           [0.0, 3.0, -1.0], [8.0, 8.0, 8.0]];
         W : constant R.Vector_Array := [[0.5, -1.0, 0.0], [1.0, 0.5, -0.5],
           [-1.0, 0.0, 1.0], [4.0, 4.0, 4.0]];
         Pos : R.Vector_Array := P;
         Vel : R.Vector_Array := W;
         Acc : R.Vector_Array (P'Range);
         C : constant Inv.Result := Inv.Center_Of_Mass (Mu, P, W);
         Lin : constant Inv.Result := Inv.Momentum (Mu, W);
         Ang : constant Inv.Result := Inv.Angular_Momentum (Mu, P, W);
         Moment : constant Real := Inv.Moment_Of_Inertia (Mu, P).Scalar;
         Rate : constant Real := Inv.Moment_Of_Inertia_Rate (Mu, P, W).Scalar;
         Got : Inv.Result;
         Force : G.Result;
         Plus, Minus : Real;
      begin
         for Item of Pos loop
            Item := V.Add (Item, [16.0, 16.0, 16.0]);
         end loop;
         Got := Inv.Center_Of_Mass (Mu, Pos, Vel);
         for J in 1 .. 3 loop
            Assert (Same_Real (Got.Value (2) (J), C.Value (2) (J)),
              "bulk bits");
            Assert (Same_Real (Inv.Momentum (Mu, Vel).Value (1) (J),
              Lin.Value (1) (J)), "momentum bits");
         end loop;
         Assert (abs (Inv.Moment_Of_Inertia (Mu, Pos).Scalar - Moment)
           <= Real (16.0 * Eps) * Moment, "translated inertia");
         Got := Inv.To_Center_Of_Mass_Frame (Mu, Pos, Vel);
         Assert (Got.Kind = Ok, "frame");
         Got := Inv.Center_Of_Mass (Mu, Pos, Vel);
         for J in 1 .. 3 loop
            Assert (abs Got.Value (1) (J) <= Real (64.0 * Eps) and then
              abs Got.Value (2) (J) <= Real (64.0 * Eps) and then
              abs Inv.Momentum (Mu, Vel).Value (1) (J) <= Real (64.0 * Eps),
              "frame residuals");
         end loop;
         Pos := P;
         Vel := W;
         Got := Inv.To_Center_Of_Mass_Frame ([0.0, 0.0, 0.0, 0.0], Pos, Vel);
         Assert (Got.Kind = No_Value and then Pos = P and then Vel = W,
           "zero mass preserves state");
         for Tau of R.Real_Array'([0.25, 1.0, 2.0]) loop
            for I in P'Range loop
               Pos (I) := V.Add (P (I), V.Scale (Tau, W (I)));
               Vel (I) := V.Add (P (I), V.Scale (-Tau, W (I)));
            end loop;
            Plus := Inv.Moment_Of_Inertia (Mu, Pos).Scalar;
            Minus := Inv.Moment_Of_Inertia (Mu, Vel).Scalar;
            Assert (abs ((Plus - Minus) / (2.0 * Tau) - Rate) <=
              Real (64.0 * Eps) * (abs Plus + abs Minus + abs Rate), "rate");
         end loop;
         Pos := P;
         Vel := W;
         for Step in 1 .. 2 loop
            Force := G.Accelerations (Mu, Pos, 0.0, Acc);
            Assert (Force.State.Kind = Ok, "force");
            S.Kick (Vel, Acc, Real (Long_Float'(0.005)));
            if Step = 1 then
               S.Drift (Pos, Vel, Real (Long_Float'(0.01)));
            end if;
         end loop;
         Got := Inv.Angular_Momentum (Mu, Pos, Vel);
         for J in 1 .. 3 loop
            Assert (abs (Inv.Momentum (Mu, Vel).Value (1) (J) -
              Lin.Value (1) (J)) <= Real (512.0 * Eps), "linear conservation");
            Assert (abs (Got.Value (1) (J) - Ang.Value (1) (J)) <=
              Real (512.0 * Eps) * Moment, "angular conservation");
         end loop;
      end Invariant_Properties;
      --  Given invalid frames, when converted, then all input bits survive.
      --  Given distinct bounds, when centered, then one body's inertia is zero.
      procedure Invariant_Edges is
         Mu : constant R.Real_Array (Natural'Last .. Natural'Last) := [2.0];
         P : R.Vector_Array (7 .. 7) := [[-0.0, -4.0, 5.0]];
         W : R.Vector_Array (11 .. 11) := [[1.0, -0.0, 3.0]];
         Got : Inv.Result;
      begin
         Got := Inv.Center_Of_Mass ([], [], []);
         Assert (Got.State.Name = "mu", "mass checked first");
         Got := Inv.Center_Of_Mass ([0.0], [], []);
         Assert (Got.State.Name = "pos", "position before velocity and mass");
         for Case_Id in 1 .. 5 loop
            if Case_Id = 5 then
               W (11) (1) := Real (Number ("nan"));
            end if;
            declare
               Old_P : constant R.Vector_Array := P;
               Old_W : constant R.Vector_Array := W;
            begin
               Got := (case Case_Id is
                 when 1 => Inv.To_Center_Of_Mass_Frame ([0.0], P, W),
                 when 2 => Inv.To_Center_Of_Mass_Frame ([-1.0], P, W),
                 when 3 => Inv.To_Center_Of_Mass_Frame (Mu, P (7 .. 6), W),
                 when 4 => Inv.To_Center_Of_Mass_Frame (Mu, P, W (11 .. 10)),
                 when others => Inv.To_Center_Of_Mass_Frame (Mu, P, W));
               Assert (Got.Kind = (if Case_Id = 1 then No_Value
                 else Invalid_Input), "frame error kind");
               if Case_Id > 1 then
                  Assert (Got.State.Name = (case Case_Id is
                    when 2 => "mu", when 3 => "pos", when others => "vel"),
                    "frame error input");
               end if;
               for J in 1 .. 3 loop
                  Assert (Bits (P (7) (J)) = Bits (Old_P (7) (J)) and then
                    Bits (W (11) (J)) = Bits (Old_W (11) (J)), "atomicity");
               end loop;
            end;
         end loop;
         W (11) (1) := 1.0;
         Got := Inv.Inertia_Tensor (Mu, P);
         Assert (Got.Kind = Ok, "single body tensor");
         for Row of Got.Value loop
            for X of Row loop
               Assert (Bits (X) = Bits (Real'(0.0)), "single body tensor zero");
            end loop;
         end loop;
         Assert (Bits (Inv.Moment_Of_Inertia (Mu, P).Scalar) =
           Bits (Real'(0.0)) and then
           Bits (Inv.Moment_Of_Inertia_Rate (Mu, P, W).Scalar) =
           Bits (Real'(0.0)), "single body scalars zero");
      end Invariant_Edges;
      procedure Rounding is
         E      : constant Real := Real'Model_Epsilon;
         X, Y   : Real;
         pragma Volatile (X);
         pragma Volatile (Y);
         State  : R.Vector_Array (0 .. 0) := [[-1.0, -1.0, -1.0]];
         Zero   : constant Real := Real (Number ("0"));
         Tiny   : constant Real := Real'Model_Small;
         Neg    : constant Real := -Zero;
         A      : constant R.Vector_3 := [Neg, Neg, Neg];
         Tail   : R.Vector_Array (5 .. 6) := [A, [1.0, 2.0, 3.0]];
         Source : constant R.Vector_Array (0 .. 0) := [A];
      begin
         X := 1.0 + E;
         Y := 1.0 - E;
         Assert
           (V.Dot ([X, -1.0, 0.0], [Y, 1.0, 0.0]) = 0.0,
            "dot rounds products before sums");
         Assert
           (V.Cross ([X, 1.0, 0.0], [1.0, Y, 0.0]) (3) = 0.0,
            "cross rounds products before subtraction");
         Assert
           (V.Dot ([1.0, 1.0, 1.0], [1.0 / E, -1.0 / E, E]) = E,
            "dot sums from the left");
         S.Kick (State, [[X, X, X]], Y);
         Assert (State (0) = [0.0, 0.0, 0.0], "kick rounds product");
         State := [[-1.0, -1.0, -1.0]];
         S.Drift (State, [[X, X, X]], Y);
         Assert (State (0) = [0.0, 0.0, 0.0], "drift rounds product");
         Assert (not Same_Real (Zero, Neg), "zero sign test control");
         Assert (Same_Real (V.Add (A, A) (1), Neg), "add negative zero");
         Assert
           (Same_Real (V.Sub (A, [others => Zero]) (1), Neg),
            "sub negative zero");
         Assert
           (Same_Real (V.Scale (-1.0, [others => Zero]) (1), Neg),
            "scale negative zero");
         Assert
           (Same_Real (V.Dot (A, [1.0, 1.0, 1.0]), Neg), "dot negative zero");
         Assert (Same_Real (V.Norm (A), Zero), "norm positive zero");
         Assert
           (Same_Real (V.Norm ([Tiny, Zero, Zero]), Zero),
            "norm squares underflow before sqrt");
         S.Kick (Tail, Source, 1.0);
         Assert (Same_Real (Tail (5) (1), Neg), "kick negative zero");
         S.Drift (Tail, Source, 1.0);
         Assert (Same_Real (Tail (5) (1), Neg), "drift negative zero");
         Assert (Tail (6) = [1.0, 2.0, 3.0], "drift keeps unpaired tail");
      end Rounding;
      --  Unchecked helpers must return IEEE values rather than errors.
      procedure Nonfinite is
         Inf   : constant Real := Real (Number ("inf"));
         Nan   : constant Real := Real (Number ("nan"));
         A     : constant R.Vector_3 := [Inf, Nan, 0.0];
         Z     : constant R.Vector_3 := [others => 0.0];
         B     : R.Vector_3;
         State : R.Vector_Array (1 .. 1) := [Z];
         Large : Real;
         pragma Volatile (Large);
      begin
         Large := Real'Last;
         B := V.Add (A, Z);
         Assert (B (1) > Real'Last and B (2) /= B (2), "add IEEE");
         B := V.Sub (A, A);
         Assert (B (1) /= B (1) and B (2) /= B (2), "sub IEEE");
         B := V.Scale (0.0, A);
         Assert (B (1) /= B (1), "scale IEEE");
         B := V.Cross (A, Z);
         Assert (B (1) /= B (1), "cross IEEE");
         B := [V.Dot (A, Z), V.Norm (A), 0.0];
         Assert (B (1) /= B (1) and B (2) /= B (2), "dot and norm IEEE");
         Assert (V.Norm ([Inf, 0.0, 0.0]) > Real'Last, "norm infinity");
         Assert (V.Norm ([Large, 0.0, 0.0]) > Real'Last, "norm overflow");
         S.Kick (State, [A], 1.0);
         Assert
           (State (1) (1) > Real'Last and State (1) (2) /= State (1) (2),
            "kick IEEE");
         State := [Z];
         S.Drift (State, [A], 1.0);
         Assert
           (State (1) (1) > Real'Last and State (1) (2) /= State (1) (2),
            "drift IEEE");
         State := [[Large, 0.0, 0.0]];
         S.Kick (State, [[Large, 0.0, 0.0]], 2.0);
         Assert (State (1) (1) > Real'Last, "stage overflow");
      end Nonfinite;
      procedure Check (Path : String) is
      begin
         Units;
         Rounding;
         Nonfinite;
         Read ("tests/fixtures/systems.tsv", Systems, Res);
         Assert (Res.Ok, "systems: " & Fixture_Reader.Text (Res));
         Read (Path, Cases, Res);
         Assert (Res.Ok, "cases: " & Fixture_Reader.Text (Res));
         Stage_Replay;
         Vector_Replay;
         Inertia_Replay
           (if Real'Digits = Float'Digits then "tests/data/inertia_f32.tsv"
            else "tests/data/inertia.tsv");
         Invariant_Properties;
         Invariant_Edges;
      end Check;
   end Real_Tests;
   procedure Test_Stages_Vector (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      package Check_32 is new Real_Tests (Float);
      package Check_64 is new Real_Tests (Long_Float);
   begin
      Check_32.Check ("tests/fixtures/cases_f32.tsv");
      Check_64.Check ("tests/fixtures/cases.tsv");
   end Test_Stages_Vector;
   procedure Test_Gravity (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Gravity_Checks.Check;
   end Test_Gravity;
   procedure Test_Encounter (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Encounter_Checks.Check;
   end Test_Encounter;
   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Encounter'Access, "Encounter replay and properties");
      Register_Routine
        (T, Test_Gravity'Access, "Gravity and composition replay");
      Register_Routine
        (T, Test_Stages_Vector'Access, "Stages, vectors and invariants");
      Register_Routine (T, Test_Row_Counts'Access, "Fixture row counts");
      Register_Routine (T, Test_Bad_Row'Access, "Bad row names the line");
      Register_Routine (T, Test_Numbers'Access, "Fixture numbers, replay");
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Texts'Access, "Error texts equal Rust");
      Register_Routine (T, Test_Kinds'Access, "Error kinds");
      Register_Routine
        (T, Test_Instances'Access, "Float and Long_Float instances");
   end Register_Tests;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Nbody");
   end Name;

end Nbody_Tests;
