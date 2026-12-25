with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Nbody;
with Ricemath_Nbody.Generic_Real;
with Ricemath_Nbody.Generic_Real.Encounter;
with Ricemath_Nbody.Generic_Real.Timescales;
with Ricemath_Nbody.Generic_Real.Units;

package body Uncertain_Checks is
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ricemath_Nbody;

   package R is new Ricemath_Nbody.Generic_Real (Long_Float);
   package E is new R.Encounter;
   package U is new R.Units;
   package T is new R.Timescales;
   package F is new Ricemath_Nbody.Generic_Real (Float);
   package FE is new F.Encounter;

   use type R.Note_Kind;

   type Numbers is array (Natural range <>) of Long_Float;

   function Parse (Text : String) return Numbers;
   function Near (Got, Want : Long_Float) return Boolean;
   procedure Compare
     (Name : String; O : R.Measured_Out; Value, Std : Long_Float;
      Grad : Numbers);
   procedure Replay;
   procedure Notes_And_Errors;
   procedure Float_Instance;

   function Parse (Text : String) return Numbers is
      Count : Natural := 1;
      Start : Positive := Text'First;
   begin
      for C of Text loop
         if C = ',' then
            Count := Count + 1;
         end if;
      end loop;
      return Result : Numbers (0 .. Count - 1) do
         Count := 0;
         for I in Text'Range loop
            if Text (I) = ',' or else I = Text'Last then
               Result (Count) :=
                 Number
                   (Text (Start .. (if Text (I) = ',' then I - 1 else I)));
               Count := Count + 1;
               Start := I + 1;
            end if;
         end loop;
      end return;
   end Parse;

   function Near (Got, Want : Long_Float) return Boolean
   is (abs (Got - Want) <= 1.0e-9 * abs Want + 1.0e-300);

   procedure Compare
     (Name : String; O : R.Measured_Out; Value, Std : Long_Float;
      Grad : Numbers) is
   begin
      Assert (Near (O.Value, Value), Name & ": value");
      Assert (Near (O.Std_Dev, Std), Name & ": std_dev");
      for I in Grad'Range loop
         Assert
           (Near (O.Gradient (I), Grad (I))
            or else abs (O.Gradient (I) - Grad (I)) < 1.0e-12,
            Name & ": gradient" & Natural'Image (I));
      end loop;
      Assert (O.Note = R.No_Note, Name & ": no note");
   end Compare;

   --  Given the reference table, when the uncertain calls run, then value,
   --  std_dev and gradient agree with it.
   procedure Replay is
      Tab    : Table;
      Res    : Read_Result;
      Rows   : Natural := 0;
      Corr   : constant R.Real_Array := [];
   begin
      Read ("tests/data/uncertain_reference.tsv", Tab, Res);
      Assert (Res.Ok, "reference table: " & Text (Res));
      for Row of Tab.Rows loop
         declare
            Name  : constant String := Field (Row, 1);
            V     : constant Numbers := Parse (Field (Row, 3));
            S     : constant Numbers := Parse (Field (Row, 4));
            Want  : constant Long_Float := Number (Field (Row, 5));
            Grad  : constant Numbers := Parse (Field (Row, 6));
            Std   : constant Long_Float := Number (Field (Row, 7));
            function M (I : Natural) return R.Measured
            is ((Value => V (I), Std_Dev => S (I)));
         begin
            if Name = "changeover_weight" then
               declare
                  Got : constant E.Result_U :=
                    E.Changeover_Weight (M (0), M (1), Corr);
               begin
                  Assert (Got.Kind = Ok, Name & ": status");
                  Compare (Name, Got.Output, Want, Std, Grad);
                  Assert
                    (Got.Output.Value = E.Changeover_Weight (V (0), V (1))
                       .Values (0),
                     Name & ": same bits as the plain call");
                  Rows := Rows + 1;
               end;
            elsif Name = "changeover_weight_derivative" then
               declare
                  Got : constant E.Result_U :=
                    E.Changeover_Weight_Derivative (M (0), M (1));
               begin
                  Assert (Got.Kind = Ok, Name & ": status");
                  Compare (Name, Got.Output, Want, Std, Grad);
                  Rows := Rows + 1;
               end;
            elsif Name = "mutual_hill_radius" then
               declare
                  Got : constant E.Result_U :=
                    E.Mutual_Hill_Radius (M (0), M (1), M (2), M (3), M (4));
               begin
                  Assert (Got.Kind = Ok, Name & ": status");
                  Compare (Name, Got.Output, Want, Std, Grad);
                  Rows := Rows + 1;
               end;
            elsif Name = "hill_radius" then
               declare
                  Got : constant T.Result_U :=
                    T.Hill_Radius (M (0), M (1), M (2), M (3));
               begin
                  Assert (Got.Kind = Ok, Name & ": status");
                  Compare (Name, Got.Output, Want, Std, Grad);
                  Assert
                    (Got.Output.Value
                     = T.Hill_Radius (V (0), V (1), V (2), V (3)).Value,
                     Name & ": same bits as the plain call");
                  Rows := Rows + 1;
               end;
            elsif Name'Length > 17
              and then Name (Name'First .. Name'First + 16)
                       = "henon_units_hm86_"
            then
               declare
                  Got : constant U.Result_U :=
                    U.Henon_Units_Hm86 (M (0), M (1), M (2));
                  Kind : constant String :=
                    Name (Name'First + 17 .. Name'Last);
               begin
                  Assert (Got.Kind = Ok, Name & ": status");
                  Compare
                    (Name,
                     (if Kind = "length" then Got.Length
                      elsif Kind = "mass" then Got.Mass
                      else Got.Time),
                     Want, Std, Grad);
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Assert (Rows = 14, "rows replayed:" & Natural'Image (Rows));
   end Replay;

   --  Given an input near its limit, when the call runs, then the result is
   --  complete, the status is Ok and the note names the input. Given a bad
   --  std_dev or a nominal value out of range, then the error names it.
   procedure Notes_And_Errors is
      Near_Zero : constant E.Result_U :=
        E.Changeover_Weight ((0.01, 0.01), (1.0, 0.0));
      Bad_Std   : constant E.Result_U :=
        E.Changeover_Weight ((0.5, -1.0), (1.0, 0.0));
      Bad_Nan   : constant E.Result_U :=
        E.Changeover_Weight ((0.5, Number ("nan")), (1.0, 0.0));
      Outside   : constant E.Result_U :=
        E.Changeover_Weight ((-1.0, 0.0), (1.0, 0.0));
      Plain_Err : constant E.Result := E.Changeover_Weight (-1.0, 1.0);
      Exact     : constant E.Result_U :=
        E.Changeover_Weight ((0.5, 0.0), (1.0, 0.0));
      Gone      : constant R.Measured_Out :=
        (Note => R.Unavailable, others => <>);
      Seen      : Boolean := False;
   begin
      Assert (Near_Zero.Kind = Ok, "near_limit: status stays Ok");
      Assert (Near_Zero.Output.Note = R.Near_Limit, "near_limit: note");
      Assert (Near_Zero.Output.Input = 0, "near_limit: names r");
      Assert
        (R.Image (Near_Zero.Output) = "near_limit: input 0",
         "near_limit: image " & R.Image (Near_Zero.Output));
      Assert (Bad_Std.Kind = Invalid_Input, "negative std_dev: error");
      Assert (Bad_Std.State.Name = "std_dev", "negative std_dev: name");
      Assert (Bad_Nan.Kind = Invalid_Input, "NaN std_dev: error");
      Assert (Outside.Kind = Invalid_Input, "out of range: error");
      Assert
        (Text (Outside.State) = Text (Plain_Err.State),
         "out of range: same text as the plain call");
      Assert (Exact.Output.Std_Dev = 0.0, "exact inputs: std_dev 0");
      Assert (R.Image (Exact.Output) = "", "exact inputs: no note");
      begin
         if R.Value_Of (Gone) = 0.0 then
            null;
         end if;
      exception
         when R.Unavailable_Output =>
            Seen := True;
      end;
      Assert (Seen, "unavailable: Value_Of raises");
   end Notes_And_Errors;

   --  Given a Float instance, when plain literal calls and an uncertain
   --  call run, then both compile and agree on the value.
   procedure Float_Instance is
      Plain : constant FE.Result := FE.Changeover_Weight (0.5, 1.0);
      Meas  : constant FE.Result_U :=
        FE.Changeover_Weight ((0.5, 0.01), (1.0, 0.02));
   begin
      Assert (Plain.Kind = Ok and then Meas.Kind = Ok, "float: status");
      Assert (Meas.Output.Value = Plain.Values (0), "float: same bits");
      Assert (Meas.Output.Std_Dev > 0.0, "float: std_dev");
   end Float_Instance;

   procedure Check is
   begin
      Replay;
      Notes_And_Errors;
      Float_Instance;
   end Check;
end Uncertain_Checks;
