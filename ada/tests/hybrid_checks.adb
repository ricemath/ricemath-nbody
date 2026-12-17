with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;    use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;         use AUnit.Assertions;
with Interfaces;               use Interfaces;
with Ricemath_Nbody;           use Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real.Hybrid;
with Ricemath_Nbody.Float_Instance;
with Ricemath_Nbody.Long_Float_Instance;

package body Hybrid_Checks is

   --  Written by the gate from the Rust core; the path is from the root.
   Results : constant String := "target/wasm/hybrid_results.tsv";

   function To_Real is new
     Ada.Unchecked_Conversion (Unsigned_64, Long_Float);
   function To_Bits is new
     Ada.Unchecked_Conversion (Long_Float, Unsigned_64);

   type Number_Array is array (Natural range <>) of Long_Float;

   --  Comma-separated hex f64 bits.
   function Numbers (Text : String) return Number_Array;

   function Numbers (Text : String) return Number_Array is
      Count : constant Natural := Ada.Strings.Fixed.Count (Text, ",") + 1;
      Out_N : Number_Array (0 .. Count - 1);
      First : Positive := Text'First;
   begin
      for I in Out_N'Range loop
         Out_N (I) :=
           To_Real
             (Unsigned_64'Value ("16#" & Text (First .. First + 15) & "#"));
         First := First + 17;
      end loop;
      return Out_N;
   end Numbers;

   generic
      type Real is digits <>;
      with
        package Base is new Ricemath_Nbody.Generic_Real (Real => Real);
   procedure Replay (Method : String; Args, Want : Number_Array);

   procedure Replay (Method : String; Args, Want : Number_Array) is
      package H is new Base.Hybrid;
      N      : constant Positive := Positive (Args (0));
      Nested : constant Boolean := Method = "dll98";
      Head   : constant Positive := (if Nested then 6 else 4);
      Mu, RC : Base.Real_Array (0 .. N - 1);
      Pos    : Base.Vector_Array (0 .. N - 1);
      Vel    : Base.Vector_Array (0 .. N - 1);
      Q, V   : Base.Vector_Array (0 .. N - 1) := [others => [0.0, 0.0, 0.0]];
      Close  : H.Flag_Array (0 .. N - 1) := [others => False];
      Dt     : constant Real := Real (Args (1));
      Steps  : constant H.Step_Count := H.Step_Count (Args (2));
      State  : H.Result;
   begin
      for I in 0 .. N - 1 loop
         Mu (I) := Real (Args (Head + I));
         RC (I) := Real (Args (Head + 7 * N + I));
         for K in 1 .. 3 loop
            Pos (I) (K) := Real (Args (Head + N + 3 * I + K - 1));
            Vel (I) (K) := Real (Args (Head + 4 * N + 3 * I + K - 1));
         end loop;
      end loop;
      if Nested then
         State :=
           H.Hybrid_Dll98
             (Mu, Pos, Vel, RC, Q, V, Close, Dt, Steps,
              (H.Byte (Args (3)), H.Byte (Args (4)), Real (Args (5))));
      else
         State :=
           H.Hybrid_C99
             (Mu, Pos, Vel, RC, Q, V, Close, Dt, Steps,
              H.Sub_Count (Args (3)));
      end if;
      Assert (State.Kind = Ok, Method & " fails");
      for I in 0 .. N - 1 loop
         for K in 1 .. 3 loop
            Assert
              (To_Bits (Long_Float (Pos (I) (K)))
               = To_Bits (Want (3 * I + K - 1))
               and then To_Bits (Long_Float (Vel (I) (K)))
                        = To_Bits (Want (3 * (N + I) + K - 1)),
               Method & " bits differ from Rust, digits" & Real'Digits'Image);
         end loop;
      end loop;

      --  Argument errors, in the order of the Rust function.
      State :=
        H.Hybrid_C99 (Mu, Pos, Vel, RC, Q, V, Close, Dt, Steps, 0);
      Assert
        (State.Kind = Invalid_Input and then State.State.Name = "substeps",
         "substeps 0");
      State :=
        H.Hybrid_Dll98
          (Mu, Pos, Vel, RC, Q, V, Close, Dt, Steps, (9, 3, 0.5));
      Assert
        (State.Kind = Invalid_Input and then State.State.Name = "levels",
         "levels 9");
      State :=
        H.Hybrid_Dll98
          (Mu, Pos, Vel, RC, Q, V, Close, Dt, Steps, (2, 3, 1.0));
      Assert
        (State.Kind = Invalid_Input and then State.State.Name = "ratio",
         "ratio 1");
      RC := [others => 0.0];
      State := H.Hybrid_C99 (Mu, Pos, Vel, RC, Q, V, Close, Dt, Steps, 1);
      Assert
        (State.Kind = Invalid_Input and then State.State.Name = "r_crit",
         "r_crit 0");
   end Replay;

   procedure Replay_32 is new
     Replay (Float, Ricemath_Nbody.Float_Instance);
   procedure Replay_64 is new
     Replay (Long_Float, Ricemath_Nbody.Long_Float_Instance);

   procedure Check is
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Results);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Tab    : constant String := [1 => Ada.Characters.Latin_1.HT];
            Field  : array (1 .. 4) of Unbounded_String;
            First  : Positive := Line'First;
            Finish : Natural;
         begin
            for I in Field'Range loop
               Finish := Ada.Strings.Fixed.Index (Line, Tab, First);
               Finish := (if Finish = 0 then Line'Last else Finish - 1);
               Field (I) := To_Unbounded_String (Line (First .. Finish));
               First := Finish + 2;
            end loop;
            declare
               Method : constant String := To_String (Field (1));
               Args   : constant Number_Array :=
                 Numbers (To_String (Field (3)));
               Want   : constant Number_Array :=
                 Numbers (To_String (Field (4)));
            begin
               if To_String (Field (2)) = "f64" then
                  Replay_64 (Method, Args, Want);
               else
                  Replay_32 (Method, Args, Want);
               end if;
               Rows := Rows + 1;
            end;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows = 4, "expected four Rust result rows");
   end Check;

end Hybrid_Checks;
