with Ada.Characters.Handling;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Reader is

   Tab : constant Character := Character'Val (9);

   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   Nan_Value : constant Long_Float := From_Bits (16#7FF8_0000_0000_0000#);
   Inf_Value : constant Long_Float := From_Bits (16#7FF0_0000_0000_0000#);

   function Image (N : Natural) return String;
   procedure Fail (R : out Read_Result; Line : Natural; Message : String);

   function Field_Count (Line : String) return Positive is
      N : Positive := 1;
   begin
      for C of Line loop
         if C = Tab then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Field_Count;

   function Field (Line : String; Index : Positive) return String is
      Start : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            if Count = Index then
               return Line (Start .. I - 1);
            end if;
            Count := Count + 1;
            Start := I + 1;
         end if;
      end loop;
      return (if Count = Index then Line (Start .. Line'Last) else "");
   end Field;

   function Column (T : Table; Name : String) return Natural is
      Head : constant String := T.Header.First_Element;
   begin
      for I in 1 .. Field_Count (Head) loop
         if Field (Head, I) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Image (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Image;

   procedure Fail (R : out Read_Result; Line : Natural; Message : String) is
      Last : constant Natural :=
        Natural'Min (Message'Length, R.Message'Length);
   begin
      R :=
        (Ok => False, Line => Line, Message => [others => ' '], Last => Last);
      R.Message (1 .. Last) :=
        Message (Message'First .. Message'First + Last - 1);
   end Fail;

   procedure Read (Path : String; T : out Table; R : out Read_Result) is
      File    : Ada.Text_IO.File_Type;
      Line_No : Natural := 0;
   begin
      T.Header.Clear;
      T.Rows.Clear;
      R := (others => <>);
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Row : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Line_No := Line_No + 1;
            if Row'Length > 0 and then Row (Row'First) = '#' then
               null;
            elsif T.Header.Is_Empty then
               T.Header.Append (Row);
            elsif Field_Count (Row) /= Field_Count (T.Header.First_Element)
            then
               Ada.Text_IO.Close (File);
               Fail
                 (R,
                  Line_No,
                  "fixture line "
                  & Image (Line_No)
                  & ": got "
                  & Image (Field_Count (Row))
                  & " fields, want "
                  & Image (Field_Count (T.Header.First_Element)));
               return;
            else
               T.Rows.Append (Row);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if T.Header.Is_Empty then
         Fail (R, 0, "fixture has no header");
      else
         R.Ok := True;
      end if;
   exception
      when Ada.Text_IO.Name_Error =>
         Fail (R, 0, "open fixture: " & Path);
   end Read;

   function Number (Item : String) return Long_Float is
      Low : constant String := Ada.Characters.Handling.To_Lower (Item);
   begin
      if Low = "-" or else Low = "nan" or else Low = "-nan" then
         return Nan_Value;
      elsif Low = "inf" or else Low = "+inf" then
         return Inf_Value;
      elsif Low = "-inf" then
         return -Inf_Value;
      end if;
      return Long_Float'Value (Item);
   end Number;

   function Within (Y, O, Scale, K, Eps : Long_Float) return Boolean is
      Err : constant Long_Float := abs (Y - O);
   begin
      return not Is_Nan (Err) and then Err <= K * (Eps * Scale);
   end Within;

end Fixture_Reader;
