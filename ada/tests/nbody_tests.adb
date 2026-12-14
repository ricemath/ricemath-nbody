with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Nbody;
with Ricemath_Nbody.Float_Instance;
with Ricemath_Nbody.Long_Float_Instance;

package body Nbody_Tests is

   use AUnit.Assertions;
   use Ricemath_Nbody;

   --  Compare at run time, so that the compiler cannot fold the test.
   function Same (A, B : String) return Boolean is (A = B);
   pragma No_Inline (Same);
   function Same_Int (A, B : Integer) return Boolean is (A = B);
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
               return
                 Line (Line'First + Prefix'Length .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Version_Of;

   procedure Test_Version
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Assert (Version = Version_Of ("Cargo.toml"),
              "Version differs from Cargo.toml");
      Assert (Version = Version_Of ("ada/alire.toml"),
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
      Assert (Same (Ricemath_Nbody.Float_Instance.Version, Version),
              "Float instance version");
      Assert
        (Same (Ricemath_Nbody.Long_Float_Instance.Version, Version),
              "Long_Float instance version");
      Assert
        (Same_Int
           (Ricemath_Nbody.Float_Instance.Real_Digits, Float'Digits),
              "Float digits");
      Assert
        (Same_Int
           (Ricemath_Nbody.Long_Float_Instance.Real_Digits,
            Long_Float'Digits),
         "Long_Float digits");
   end Test_Instances;

   --  Row counts of the Go reader: non-comment lines, minus the header.
   procedure Test_Row_Counts
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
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
        (Same (Fixture_Reader.Text (Res),
               "fixture line 4: got 1 fields, want 2"),
         "text of the bad row: " & Fixture_Reader.Text (Res));
      Fixture_Reader.Read ("tests/fixtures/none.tsv", Tab, Res);
      Assert (not Res.Ok, "missing file must fail");
   end Test_Bad_Row;

   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      Eps : constant Long_Float := 2.0 ** (-52);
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

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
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
