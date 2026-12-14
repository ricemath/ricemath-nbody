with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Vector;
with Ricemath_Nbody.Generic_Real.Stages;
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
      use type R.Vector_3;
      use type R.Vector_Array;
      use Fixture_Reader;
      Systems, Cases : Table;
      Res            : Read_Result;
      Eps            : constant Long_Float := Long_Float (Real'Model_Epsilon);

      function Values (Row : String) return R.Vector_Array;
      procedure Units;
      procedure Stage_Replay;
      function Momentum
        (Row : String; Sum : out R.Vector_3; Short : Boolean) return Error;
      procedure Vector_Replay;
      procedure Nonfinite;
      procedure Rounding;
      function Same_Real (A, B : Real) return Boolean;

      function Same_Real (A, B : Real) return Boolean is
         type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8;
         function Bits is new Ada.Unchecked_Conversion (Real, Bytes);
      begin
         return Bits (A) = Bits (B) or else (A /= A and then B /= B);
      end Same_Real;

      function Values (Row : String) return R.Vector_Array is
         N      : constant Natural := Natural'Value (Field (Row, 2));
         Text   : constant String := Field (Row, 3);
         Result : R.Vector_Array (1 .. 2 * N) := [others => [others => 0.0]];
         Start  : Positive := Text'First;
         Part   : Natural := 0;
      begin
         for I in Text'Range loop
            if Text (I) = ',' or else I = Text'Last then
               declare
                  Last       : constant Natural :=
                    (if Text (I) = ',' then I - 1 else I);
                  Item       : constant Long_Float :=
                    Number (Text (Start .. Last));
                  Body_Index : constant Natural := Part / 7;
                  Component  : constant Natural := Part mod 7;
               begin
                  if Component in 1 .. 3 then
                     Result (2 * Body_Index + 1) (Component) := Real (Item);
                  elsif Component in 4 .. 6 then
                     Result (2 * Body_Index + 2) (Component - 3) :=
                       Real (Item);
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
         Last : R.Vector_Array (Natural'Last .. Natural'Last) := [A];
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
         Count : Natural := 0;
         H     : constant Real := -0.25;
      begin
         for Row of Systems.Rows loop
            declare
               Old      : constant R.Vector_Array := Values (Row);
               N        : constant Natural := Old'Length / 2;
               Pos, Vel : R.Vector_Array (1 .. N);
            begin
               for I in 1 .. N loop
                  Pos (I) := Old (2 * I - 1);
                  Vel (I) := Old (2 * I);
               end loop;
               S.Kick (Vel, Pos, H);
               S.Drift (Pos, Old (1 .. 0), H);
               for I in 1 .. N loop
                  for J in 1 .. 3 loop
                     declare
                        P        : constant Real := Old (2 * I - 1) (J);
                        W        : constant Real := Old (2 * I) (J);
                        Expected : constant Real := W + Real (H * P);
                     begin
                        Assert
                          (Same_Real (Vel (I) (J), Expected), "system kick");
                     end;
                  end loop;
               end loop;
               --  The input velocity must be the original velocity.
               for I in 1 .. N loop
                  Vel (I) := Old (2 * I);
               end loop;
               S.Drift (Pos, Vel, H);
               for I in 1 .. N loop
                  for J in 1 .. 3 loop
                     declare
                        Expected : constant Real :=
                          Old (2 * I - 1) (J) + Real (H * Old (2 * I) (J));
                     begin
                        Assert
                          (Same_Real (Pos (I) (J), Expected), "system drift");
                     end;
                  end loop;
               end loop;
               Count := Count + 1;
            end;
         end loop;
         Assert (Count = 17, "all stage systems");
      end Stage_Replay;

      function Momentum
        (Row : String; Sum : out R.Vector_3; Short : Boolean) return Error
      is
         Data  : constant R.Vector_Array := Values (Row);
         Text  : constant String := Field (Row, 3);
         N     : constant Natural := Data'Length / 2;
         Mu    : array (1 .. N) of Real := [others => 0.0];
         Start : Positive := Text'First;
         Part  : Natural := 0;
      begin
         Sum := [others => 0.0];
         if N = 0 then
            return Invalid ("mu", "must hold at least one body");
         end if;
         for I in Text'Range loop
            if Text (I) = ',' or else I = Text'Last then
               if Part mod 7 = 0 then
                  Mu (Part / 7 + 1) :=
                    Real
                      (Number
                         (Text
                            (Start .. (if Text (I) = ',' then I - 1 else I))));
               end if;
               Part := Part + 1;
               Start := I + 1;
            end if;
         end loop;
         for M of Mu loop
            if M < 0.0 or else M /= M or else abs M > Real'Last then
               return
                 Invalid ("mu", "each value must be finite and at least 0");
            end if;
         end loop;
         if Short then
            return Invalid ("vel", "must have one entry for each body");
         end if;
         for I in 1 .. N loop
            for X of Data (2 * I) loop
               if X /= X or else abs X > Real'Last then
                  return Invalid ("vel", "each part must be finite");
               end if;
            end loop;
         end loop;
         for I in 1 .. N loop
            Sum := V.Add (Sum, V.Scale (Mu (I), Data (2 * I)));
         end loop;
         return (Kind => Ok, Name_Length => 0, Reason_Length => 0);
      end Momentum;

      procedure Vector_Replay is
         Rows, Errors, X_Rows : Natural := 0;
      begin
         for Row of Cases.Rows loop
            if Field (Row, 1) = "momentum" then
               declare
                  Sum      : R.Vector_3 := [others => 0.0];
                  function Evaluate return Error;
                  function Evaluate return Error is
                  begin
                     for Sys of Systems.Rows loop
                        if Field (Sys, 1) = Field (Row, 4) then
                           return
                             Momentum (Sys, Sum, Field (Row, 2) = "short_vel");
                        end if;
                     end loop;
                     Assert (False, "missing system");
                     return (Kind => Ok, Name_Length => 0, Reason_Length => 0);
                  end Evaluate;
                  E        : constant Error := Evaluate;
                  Expected : constant String := Field (Row, 6);
               begin
                  if Expected /= "-" then
                     Assert (E.Kind = Invalid_Input, "fixture error kind");
                     Assert
                       ("InvalidInput:" & E.Name = Expected,
                        "fixture error input");
                     Errors := Errors + 1;
                  else
                     Assert (E.Kind = Ok, "fixture success");
                     declare
                        Y     : constant Long_Float :=
                          Long_Float
                            (Sum (Natural'Value (Field (Row, 5)) + 1));
                        O     : constant Long_Float := Number (Field (Row, 7));
                        Scale : constant Long_Float := Number (Field (Row, 8));
                        K     : constant Long_Float := Number (Field (Row, 9));
                        X     : constant Long_Float :=
                          Number (Field (Row, 10));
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
         Assert
           (Rows = 28 and Errors = 4 and X_Rows = 24,
            "all momentum fixture rows");
      end Vector_Replay;
      procedure Rounding is
         E     : constant Real := Real'Model_Epsilon;
         X     : Real := 1.0 + E;
         Y     : Real := 1.0 - E;
         pragma Volatile (X);
         pragma Volatile (Y);
         State : R.Vector_Array (0 .. 0) := [[-1.0, -1.0, -1.0]];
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
         declare
            D : constant Real := V.Dot (A, Z);
            N : constant Real := V.Norm (A);
         begin
            Assert (D /= D and N /= N, "dot and norm IEEE");
         end;
         Assert (V.Norm ([Inf, 0.0, 0.0]) > Real'Last, "norm infinity");
         Assert (V.Norm ([Large, 0.0, 0.0]) > Real'Last, "norm overflow");
         Assert (V.Norm (Z) = 0.0, "norm zero");
         S.Kick (State, [A], 1.0);
         Assert (State (1) (1) > Real'Last, "kick infinity");
         Assert (State (1) (2) /= State (1) (2), "kick NaN");
         State := [Z];
         S.Drift (State, [A], 1.0);
         Assert (State (1) (1) > Real'Last, "drift infinity");
         Assert (State (1) (2) /= State (1) (2), "drift NaN");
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

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Stages_Vector'Access, "Stages and vector replay");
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
