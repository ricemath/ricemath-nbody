with Ada.Text_IO;
with AUnit.Assertions;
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

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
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
