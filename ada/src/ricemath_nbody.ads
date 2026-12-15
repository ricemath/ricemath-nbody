--  Ada port of the ricemath-nbody crate (see src/ in the repository).
--  An error is a value, not an exception.

package Ricemath_Nbody
  with SPARK_Mode => On, Pure
is

   --  The version of the crate: the version of Cargo.toml.
   Version : constant String := "0.1.2";

   --  The variants of the Rust Error enum, and Ok for no error.
   type Status_Kind is (Ok, Invalid_Input, No_Value);

   subtype Text_Length is Natural range 0 .. 999;

   --  An error value. Invalid_Input holds the argument name and the
   --  reason. No_Value holds the reason.
   type Error
     (Kind          : Status_Kind;
      Name_Length   : Text_Length;
      Reason_Length : Text_Length)
   is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Name   : String (1 .. Name_Length);
            Reason : String (1 .. Reason_Length);

         when No_Value =>
            No_Value_Reason : String (1 .. Reason_Length);
      end case;
   end record;

   --  The error of the input Name (Rust: Error::InvalidInput).
   function Invalid (Name, Reason : String) return Error
   with
     Pre  =>
       Name'Length < 1_000
       and then Reason'Length < 1_000
       and then Name'First = 1
       and then Reason'First = 1,
     Post => Invalid'Result.Kind = Invalid_Input;

   --  The error of valid inputs without a value (Rust: Error::NoValue).
   function No_Value_Error (Reason : String) return Error
   with
     Pre  => Reason'Length < 1_000 and then Reason'First = 1,
     Post => No_Value_Error'Result.Kind = No_Value;

   --  The Rust Display text of an error. The text of Ok is empty.
   function Text (E : Error) return String
   with Post => Text'Result'First = 1;

end Ricemath_Nbody;
