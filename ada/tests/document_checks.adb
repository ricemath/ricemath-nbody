with Ada.Text_IO;
with AUnit.Assertions;
with Nbody_Example;

package body Document_Checks is
   use Ada.Text_IO;
   use AUnit.Assertions;

   --  Given a document block, when compared, then each source line matches.
   procedure Compare (Marker, Path : String);
   procedure Compare (Marker, Path : String) is
      Doc, Source : File_Type;
      Found       : Boolean := False;
      Line_Number : Natural := 0;
   begin
      Open (Doc, In_File, "docs/ada.md");
      Open (Source, In_File, Path);
      while not End_Of_File (Doc) loop
         declare
            Line : constant String := Get_Line (Doc);
         begin
            Line_Number := Line_Number + 1;
            if Line = Marker then
               Found := True;
               exit;
            end if;
         end;
      end loop;
      Assert (Found, "docs/ada.md: missing " & Marker);
      Skip_Line (Doc);
      while not End_Of_File (Source) loop
         declare
            Want : constant String := Get_Line (Source);
         begin
            Line_Number := Line_Number + 1;
            Assert (not End_Of_File (Doc), "docs/ada.md: short block");
            Assert
              (Get_Line (Doc) = Want,
               "docs/ada.md:" & Natural'Image (Line_Number + 1)
               & ": differs from " & Path);
         end;
      end loop;
      Assert (Get_Line (Doc) = "```", "docs/ada.md: extra block line");
      Close (Source);
      Close (Doc);
   end Compare;

   --  Given the example, when run, then its code and output match the page.
   procedure Check is
      Output : File_Type;
   begin
      Create (Output, Out_File, "target/ada/example-output.txt");
      Set_Output (Output);
      begin
         Nbody_Example;
      exception
         when others =>
            Set_Output (Standard_Output);
            Close (Output);
            raise;
      end;
      Set_Output (Standard_Output);
      Close (Output);
      Compare ("<!-- example code -->", "ada/examples/nbody_example.adb");
      Compare ("<!-- example output -->", "target/ada/example-output.txt");
   end Check;
end Document_Checks;
