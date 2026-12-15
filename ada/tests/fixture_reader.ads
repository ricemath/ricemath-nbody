--  Reader for the .tsv fixture files of tests/fixtures/ and the replay
--  comparison of tests/common/. Test code only.
with Ada.Containers.Indefinite_Vectors;

package Fixture_Reader is

   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   --  The header is one line; every row is one line of tab-separated fields.
   --  Comment lines (first character #) are not kept.
   type Table is record
      Header : Line_Vectors.Vector;
      Rows   : Line_Vectors.Vector;
   end record;

   --  An error is a value. Line is the number of the file line (0: none).
   type Read_Result is record
      Ok      : Boolean := False;
      Line    : Natural := 0;
      Message : String (1 .. 80) := [others => ' '];
      Last    : Natural := 0;
   end record;

   function Text (R : Read_Result) return String
   is (R.Message (1 .. R.Last));

   --  Reads a whole file. A row with another width than the header gives
   --  Ok = False and the line number, as the Go reader does.
   procedure Read (Path : String; T : out Table; R : out Read_Result);

   --  The number of tab-separated fields of a line.
   function Field_Count (Line : String) return Positive;

   --  The Index-th field (1-based) of a line.
   function Field (Line : String; Index : Positive) return String;

   --  The column of a name in the header, or 0.
   function Column (T : Table; Name : String) return Natural;

   --  A numeric field as the Rust reader parses it: "-" is NaN, and nan,
   --  inf, +inf, -inf are accepted in any case.
   function Number (Item : String) return Long_Float;
   function Is_Nan (X : Long_Float) return Boolean
   is (X /= X);

   --  The comparison of tests/common/: the row passes when the error is not
   --  NaN and at most K * Eps * Scale, where Eps is the epsilon of the type.
   function Within (Y, O, Scale, K, Eps : Long_Float) return Boolean;

end Fixture_Reader;
