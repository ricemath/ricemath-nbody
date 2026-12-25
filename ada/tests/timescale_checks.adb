with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Timescales;

package body Timescale_Checks is
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ricemath_Nbody;

   generic
      type Real is digits <>;
   package Real_Checks is
      procedure Check (Suffix : String);
   end Real_Checks;

   package body Real_Checks is
      package R is new Ricemath_Nbody.Generic_Real (Real);
      package T is new R.Timescales;

      Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);

      function Parse (Text : String) return R.Real_Array;
      function Parse_Vectors (Text : String) return R.Vector_Array;
      function Error_Text (E : Error) return String;
      procedure Compare (Label : String; Row : String; Got : T.Result);
      procedure Cases (Path : String; Systems : Table);
      procedure Pairs (Path : String);
      procedure Invalid_Inputs;

      function Parse (Text : String) return R.Real_Array is
         Count : Natural := 1;
         Start : Positive := Text'First;
      begin
         if Text = "-" then
            return [];
         end if;
         for Ch of Text loop
            if Ch = ',' then
               Count := Count + 1;
            end if;
         end loop;
         return Result : R.Real_Array (0 .. Count - 1) do
            Count := 0;
            for I in Text'Range loop
               if Text (I) = ',' or else I = Text'Last then
                  Result (Count) :=
                    Real
                      (Number
                         (Text
                            (Start .. (if Text (I) = ',' then I - 1 else I))));
                  Count := Count + 1;
                  Start := I + 1;
               end if;
            end loop;
         end return;
      end Parse;

      --  Vectors are separated by ';', parts by ','.
      function Parse_Vectors (Text : String) return R.Vector_Array is
         Count : Natural := 1;
         Start : Positive := Text'First;
      begin
         for Ch of Text loop
            if Ch = ';' then
               Count := Count + 1;
            end if;
         end loop;
         return Result : R.Vector_Array (0 .. Count - 1) do
            Count := 0;
            for I in Text'Range loop
               if Text (I) = ';' or else I = Text'Last then
                  declare
                     P : constant R.Real_Array :=
                       Parse
                         (Text
                            (Start .. (if Text (I) = ';' then I - 1 else I)));
                  begin
                     Result (Count) := [P (0), P (1), P (2)];
                  end;
                  Count := Count + 1;
                  Start := I + 1;
               end if;
            end loop;
         end return;
      end Parse_Vectors;

      function Error_Text (E : Error) return String
      is (case E.Kind is
            when Ok            => "-",
            when No_Value      => "NoValue",
            when Invalid_Input => "InvalidInput:" & E.Name);

      procedure Compare (Label : String; Row : String; Got : T.Result) is
         Expected : constant String := Field (Row, 6);
      begin
         Assert (Error_Text (Got.State) = Expected, Label & " error");
         if Expected = "-" then
            declare
               Oracle : constant Long_Float := Number (Field (Row, 7));
               Scale  : constant Long_Float := Number (Field (Row, 8));
               K      : constant Long_Float := Number (Field (Row, 9));
               X      : constant Long_Float := Number (Field (Row, 10));
               Y      : constant Long_Float := Long_Float (Got.Value);
            begin
               Assert (Within (Y, Oracle, Scale, K, Eps), Label);
               Assert
                 (abs (Y - X) <= K * (Eps * Scale) + abs (X - Oracle),
                  Label & " route X");
            end;
         end if;
      end Compare;

      procedure Cases (Path : String; Systems : Table) is
         Tab  : Table;
         Res  : Read_Result;
         Seen : Natural := 0;
      begin
         Read (Path, Tab, Res);
         Assert (Res.Ok, Text (Res));
         for Row of Tab.Rows loop
            if Field (Row, 1) = "hill_radius" then
               declare
                  P : constant R.Real_Array := Parse (Field (Row, 3));
               begin
                  Seen := Seen + 1;
                  Compare
                    ("hill_radius:" & Field (Row, 2),
                     Row,
                     T.Hill_Radius (P (0), P (1), P (2), P (3)));
               end;
            elsif Field (Row, 1)
               in "min_free_fall_time" | "min_crossing_time" | "virial_ratio"
            then
               declare
                  Name  : constant String := Field (Row, 1);
                  Label : constant String := Field (Row, 2);
                  Soft  : constant R.Real_Array := Parse (Field (Row, 3));
                  Vals  : R.Real_Array (0 .. 255) := [others => 0.0];
                  N     : Natural := 0;
               begin
                  for Sys of Systems.Rows loop
                     if Field (Sys, 1) = Field (Row, 4) then
                        declare
                           P : constant R.Real_Array :=
                             Parse (Field (Sys, 3));
                        begin
                           N := Natural'Value (Field (Sys, 2));
                           Vals (0 .. P'Length - 1) := P;
                        end;
                     end if;
                  end loop;
                  declare
                     Pos_N : constant Natural :=
                       N - (if Label = "short_pos" and then N > 0 then 1
                            else 0);
                     Vel_N : constant Natural :=
                       N - (if Label = "short_vel" and then N > 0 then 1
                            else 0);
                     Mu    : R.Real_Array (0 .. N - 1);
                     Pos   : R.Vector_Array (0 .. Pos_N - 1);
                     Vel   : R.Vector_Array (0 .. Vel_N - 1);
                  begin
                     for I in Mu'Range loop
                        Mu (I) := Vals (7 * I);
                     end loop;
                     for I in Pos'Range loop
                        Pos (I) :=
                          [Vals (7 * I + 1),
                           Vals (7 * I + 2),
                           Vals (7 * I + 3)];
                     end loop;
                     for I in Vel'Range loop
                        Vel (I) :=
                          [Vals (7 * I + 4),
                           Vals (7 * I + 5),
                           Vals (7 * I + 6)];
                     end loop;
                     Seen := Seen + 1;
                     Compare
                       (Name & ":" & Label,
                        Row,
                        (if Name = "min_free_fall_time"
                         then T.Min_Free_Fall_Time (Mu, Pos)
                         elsif Name = "min_crossing_time"
                         then T.Min_Crossing_Time (Pos, Vel)
                         else
                           T.Virial_Ratio
                             (Mu,
                              Pos,
                              Vel,
                              (if Soft'Length = 0 then 0.0 else Soft (0)))));
                  end;
               end;
            end if;
         end loop;
         Assert (Seen >= 40, Path & " row count");
      end Cases;

      procedure Pairs (Path : String) is
         Tab  : Table;
         Res  : Read_Result;
         Seen : Natural := 0;
      begin
         Read (Path, Tab, Res);
         Assert (Res.Ok, Text (Res));
         for Row of Tab.Rows loop
            declare
               Name  : constant String := Field (Row, 1);
               Label : constant String := Name & ":" & Field (Row, 2);
               Mu    : constant R.Real_Array := Parse (Field (Row, 3));
               Pos   : constant R.Vector_Array :=
                 Parse_Vectors (Field (Row, 4));
               Vel   : constant R.Vector_Array :=
                 Parse_Vectors (Field (Row, 5));
            begin
               Seen := Seen + 1;
               Compare
                 (Label,
                  Row,
                  (if Name = "pair_semi_major_axis"
                   then T.Pair_Semi_Major_Axis (Mu (0), Pos (0), Vel (0))
                   elsif Name = "pair_eccentricity"
                   then T.Pair_Eccentricity (Mu (0), Pos (0), Vel (0))
                   else T.Min_Pair_Period (Mu, Pos, Vel)));
            end;
         end loop;
         Assert (Seen >= 30, Path & " row count");
      end Pairs;

      --  Given one invalid input to each function, when it runs, then the
      --  error names the input and no exception crosses the call.
      procedure Invalid_Inputs is
         Zero : constant R.Vector_3 := [0.0, 0.0, 0.0];
         One  : constant R.Vector_3 := [1.0, 0.0, 0.0];
         Nan  : constant Real := Real (Number ("nan"));
      begin
         Assert
           (Error_Text (T.Hill_Radius (1.0, 1.0, 0.001, 1.0).State)
            = "InvalidInput:e",
            "hill_radius e");
         Assert
           (Error_Text (T.Min_Free_Fall_Time ([1.0, -1.0], [Zero, One]).State)
            = "InvalidInput:mu",
            "free-fall mu");
         Assert
           (Error_Text (T.Min_Crossing_Time ([], []).State)
            = "InvalidInput:pos",
            "crossing empty");
         Assert
           (Error_Text (T.Virial_Ratio ([1.0], [Zero], [Zero], Nan).State)
            = "InvalidInput:softening",
            "virial softening");
         Assert
           (Error_Text (T.Pair_Semi_Major_Axis (0.0, One, Zero).State)
            = "InvalidInput:mu_pair",
            "semi-major mu_pair");
         Assert
           (Error_Text (T.Pair_Eccentricity (1.0, Zero, One).State)
            = "InvalidInput:dr",
            "eccentricity dr");
         Assert
           (Error_Text (T.Min_Pair_Period ([1.0, 1.0], [Zero], [Zero]).State)
            = "InvalidInput:pos",
            "period pos");
      end Invalid_Inputs;

      procedure Check (Suffix : String) is
         Systems : Table;
         Res     : Read_Result;
      begin
         Read ("tests/fixtures/systems.tsv", Systems, Res);
         Assert (Res.Ok, Text (Res));
         Cases ("tests/fixtures/cases" & Suffix, Systems);
         Pairs ("tests/data/pair_elements" & Suffix);
         Invalid_Inputs;
      end Check;
   end Real_Checks;

   package Check_32 is new Real_Checks (Float);
   package Check_64 is new Real_Checks (Long_Float);

   procedure Check is
   begin
      Check_32.Check ("_f32.tsv");
      Check_64.Check (".tsv");
   end Check;
end Timescale_Checks;
