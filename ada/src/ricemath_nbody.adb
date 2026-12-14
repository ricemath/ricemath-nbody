package body Ricemath_Nbody
  with SPARK_Mode => On
is

   function Invalid (Name, Reason : String) return Error is
   begin
      return
        (Kind          => Invalid_Input,
         Name_Length   => Name'Length,
         Reason_Length => Reason'Length,
         Name          => Name,
         Reason        => Reason);
   end Invalid;

   function No_Value_Error (Reason : String) return Error is
   begin
      return
        (Kind            => No_Value,
         Name_Length     => 0,
         Reason_Length   => Reason'Length,
         No_Value_Reason => Reason);
   end No_Value_Error;

   function Text (E : Error) return String is
   begin
      case E.Kind is
         when Ok            =>
            return "";

         when Invalid_Input =>
            return "invalid input " & E.Name & ": " & E.Reason;

         when No_Value      =>
            return "no value: " & E.No_Value_Reason;
      end case;
   end Text;

end Ricemath_Nbody;
