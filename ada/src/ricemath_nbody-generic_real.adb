with Interfaces.C;
with System;

package body Ricemath_Nbody.Generic_Real
  with SPARK_Mode => Off  --  Calls of the C library are not proved.
is
   use type Interfaces.C.int;

   function Image (Item : Measured_Out) return String is
      Number : constant String := Natural'Image (Item.Input);
   begin
      case Item.Note is
         when No_Note     =>
            return "";

         when Near_Limit  =>
            return "near_limit: input" & Number;

         when Unavailable =>
            return "unavailable: no valid std_dev at a jump";
      end case;
   end Image;

   function Value_Of (Item : Measured_Out) return Real is
   begin
      if Item.Note = Unavailable then
         raise Unavailable_Output with "output is unavailable";
      end if;
      return Item.Value;
   end Value_Of;

   --  The eight C functions: Address arguments, as in the C header.
   function Cw_64
     (V, S, C, OV, OS, ON, OG, D : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_nbody_changeover_weight_propagate";
   function Cw_32
     (V, S, C, OV, OS, ON, OG, D : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_nbody_changeover_weight_f32_propagate";
   function Cd_64
     (V, S, C, OV, OS, ON, OG, D : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_nbody_changeover_weight_derivative_propagate";
   function Cd_32
     (V, S, C, OV, OS, ON, OG, D : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_nbody_changeover_weight_derivative_f32_propagate";
   function Mh_64
     (V, S, C, OV, OS, ON, OG, D : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_nbody_mutual_hill_radius_propagate";
   function Mh_32
     (V, S, C, OV, OS, ON, OG, D : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_nbody_mutual_hill_radius_f32_propagate";
   function Hr_64
     (V, S, C, OV, OS, ON, OG, D : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_nbody_hill_radius_propagate";
   function Hr_32
     (V, S, C, OV, OS, ON, OG, D : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_nbody_hill_radius_f32_propagate";
   function Hu_64
     (V, S, C, OV, OS, ON, OG, D : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_nbody_henon_units_hm86_propagate";
   function Hu_32
     (V, S, C, OV, OS, ON, OG, D : System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_nbody_henon_units_hm86_f32_propagate";

   type Doubles is array (Natural range <>) of aliased Long_Float;
   type Singles is array (Natural range <>) of aliased Float;
   type Notes is array (Natural range <>) of aliased Interfaces.C.int;

   --  One instance of the call for a float type of the C library.
   generic
      type Item is digits <>;
      type Item_Array is array (Natural range <>) of aliased Item;
      with
        function Call
          (V, S, C, OV, OS, ON, OG, D : System.Address)
           return Interfaces.C.int;
   procedure Run
     (Values, Std_Devs, Corr : Real_Array;
      Outputs                : out Measured_Outs;
      Status                 : out Integer);

   procedure Run
     (Values, Std_Devs, Corr : Real_Array;
      Outputs                : out Measured_Outs;
      Status                 : out Integer)
   is
      N      : constant Natural := Values'Length;
      M      : constant Natural := Outputs'Length;
      V      : Item_Array (0 .. N - 1);
      S      : Item_Array (0 .. N - 1);
      C      : Item_Array (0 .. Natural'Max (Corr'Length, 1) - 1) :=
        [others => 0.0];
      OV     : Item_Array (0 .. M - 1) := [others => 0.0];
      OS     : Item_Array (0 .. M - 1) := [others => 0.0];
      OG     : Item_Array (0 .. M * N - 1) := [others => 0.0];
      ON     : Notes (0 .. M - 1) := [others => 0];
      C_Addr : System.Address := System.Null_Address;
      Code   : Interfaces.C.int;
   begin
      for I in 0 .. N - 1 loop
         V (I) := Item (Values (Values'First + I));
         S (I) := Item (Std_Devs (Std_Devs'First + I));
      end loop;
      if Corr'Length > 0 then
         for I in 0 .. Corr'Length - 1 loop
            C (I) := Item (Corr (Corr'First + I));
         end loop;
         C_Addr := C (0)'Address;
      end if;
      Code :=
        Call
          (V (0)'Address,
           S (0)'Address,
           C_Addr,
           OV (0)'Address,
           OS (0)'Address,
           ON (0)'Address,
           OG (0)'Address,
           System.Null_Address);
      Status := Integer (Code);
      if Code /= 0 then
         return;
      end if;
      for K in 0 .. M - 1 loop
         declare
            Note : constant Integer := Integer (ON (K));
            Kind : constant Integer := Note mod 256;
         begin
            Outputs (Outputs'First + K) :=
              (Value    => Real (OV (K)),
               Std_Dev  => Real (OS (K)),
               Note     =>
                 (if Kind = 1
                  then Near_Limit
                  elsif Kind = 2
                  then Unavailable
                  else No_Note),
               Input    => (if Kind = 0 then 0 else Note / 256 - 1),
               Gradient => [others => 0.0]);
            for J in 0 .. N - 1 loop
               Outputs (Outputs'First + K).Gradient (J) :=
                 Real (OG (K * N + J));
            end loop;
         end;
      end loop;
   end Run;

   procedure Run_64 is new Run (Long_Float, Doubles, Cw_64);
   procedure Run_32 is new Run (Float, Singles, Cw_32);

   procedure Propagate
     (Id       : Function_Id;
      Values   : Real_Array;
      Std_Devs : Real_Array;
      Corr     : Real_Array;
      Outputs  : out Measured_Outs;
      Status   : out Integer)
   is
      procedure Cd_Run_64 is new Run (Long_Float, Doubles, Cd_64);
      procedure Cd_Run_32 is new Run (Float, Singles, Cd_32);
      procedure Mh_Run_64 is new Run (Long_Float, Doubles, Mh_64);
      procedure Mh_Run_32 is new Run (Float, Singles, Mh_32);
      procedure Hr_Run_64 is new Run (Long_Float, Doubles, Hr_64);
      procedure Hr_Run_32 is new Run (Float, Singles, Hr_32);
      procedure Hu_Run_64 is new Run (Long_Float, Doubles, Hu_64);
      procedure Hu_Run_32 is new Run (Float, Singles, Hu_32);
      Single : constant Boolean := Real'Digits <= Float'Digits;
   begin
      case Id is
         when Changeover_Weight_Id            =>
            if Single then
               Run_32 (Values, Std_Devs, Corr, Outputs, Status);
            else
               Run_64 (Values, Std_Devs, Corr, Outputs, Status);
            end if;

         when Changeover_Weight_Derivative_Id =>
            if Single then
               Cd_Run_32 (Values, Std_Devs, Corr, Outputs, Status);
            else
               Cd_Run_64 (Values, Std_Devs, Corr, Outputs, Status);
            end if;

         when Hill_Radius_Id                  =>
            if Single then
               Hr_Run_32 (Values, Std_Devs, Corr, Outputs, Status);
            else
               Hr_Run_64 (Values, Std_Devs, Corr, Outputs, Status);
            end if;

         when Mutual_Hill_Radius_Id           =>
            if Single then
               Mh_Run_32 (Values, Std_Devs, Corr, Outputs, Status);
            else
               Mh_Run_64 (Values, Std_Devs, Corr, Outputs, Status);
            end if;

         when Henon_Units_Hm86_Id             =>
            if Single then
               Hu_Run_32 (Values, Std_Devs, Corr, Outputs, Status);
            else
               Hu_Run_64 (Values, Std_Devs, Corr, Outputs, Status);
            end if;
      end case;
   end Propagate;
end Ricemath_Nbody.Generic_Real;
