with Ricemath_Nbody.Generic_Real.Gravity;
with Ricemath_Nbody.Generic_Real.Vector;

package body Ricemath_Nbody.Generic_Real.Tree
  with SPARK_Mode => Off  --  Floating arithmetic is not proved.
is
   package G is new Ricemath_Nbody.Generic_Real.Gravity;
   package V is new Ricemath_Nbody.Generic_Real.Vector;
   Good      : constant Error := (Ok, 0, 0);
   Max_Depth : constant := 64;

   function Finite (X : Real) return Boolean
   is (X <= Real'Last and then X >= -Real'Last);

   function Failure (E : Error) return Result
   is ((Kind          => E.Kind,
        Name_Length   => E.Name_Length,
        Reason_Length => E.Reason_Length,
        State         => E));

   function Too_Small return Result
   is (Failure (Invalid ("nodes", "too small for the tree")));

   function Sqrt_32 (X : Float) return Float
   with Import, Convention => Intrinsic, External_Name => "sqrtf";
   function Sqrt_64 (X : Long_Float) return Long_Float
   with Import, Convention => Intrinsic, External_Name => "sqrt";
   function Sqrt (X : Real) return Real
   is (if Real'Digits = Float'Digits
       then Real (Sqrt_32 (Float (X)))
       else Real (Sqrt_64 (Long_Float (X))));

   function Octant (P, C : Vector_3) return Natural;
   function Root (Pos : Vector_Array) return Node;
   function Weigh
     (N     : in out Node;
      Mu    : Real_Array;
      Pos   : Vector_Array;
      Order : Index_Array) return Boolean;
   procedure Split
     (N     : in out Node;
      Pos   : Vector_Array;
      Nodes : in out Node_Array;
      Order : in out Index_Array;
      Used  : in out Natural;
      Fits  : out Boolean);
   function Build
     (Mu    : Real_Array;
      Pos   : Vector_Array;
      Nodes : in out Node_Array;
      Order : in out Index_Array) return Boolean;
   procedure Pull
     (A    : in out Vector_3;
      M    : Real;
      D    : Vector_3;
      E2   : Real;
      Fine : in out Boolean);
   function Walk
     (Mu        : Real_Array;
      Pos       : Vector_Array;
      Nodes     : Node_Array;
      Order     : Index_Array;
      I, K      : Natural;
      E2, Theta : Real;
      A         : out Vector_3) return Boolean;

   --  The octant of P about C: bit 0 is x, bit 1 is y, bit 2 is z.
   function Octant (P, C : Vector_3) return Natural is
      O : Natural := 0;
   begin
      for K in reverse 1 .. 3 loop
         O := O * 2 + (if P (K) >= C (K) then 1 else 0);
      end loop;
      return O;
   end Octant;

   --  The root cell: the smallest cube around the middle of the box.
   function Root (Pos : Vector_Array) return Node is
      Lo : Vector_3 := [others => Real'Last];
      Hi : Vector_3 := [others => -Real'Last];
      N  : Node;
   begin
      for P of Pos loop
         for K in 1 .. 3 loop
            Lo (K) := Real'Min (Lo (K), P (K));
            Hi (K) := Real'Max (Hi (K), P (K));
         end loop;
      end loop;
      for K in 1 .. 3 loop
         N.Center (K) := Lo (K) * 0.5 + Hi (K) * 0.5;
         N.Half := Real'Max (N.Half, Hi (K) * 0.5 - Lo (K) * 0.5);
      end loop;
      N.Last := Pos'Length;
      return N;
   end Root;

   --  Sets the mass and the center of mass of a cell; returns whether it
   --  must be split.
   function Weigh
     (N     : in out Node;
      Mu    : Real_Array;
      Pos   : Vector_Array;
      Order : Index_Array) return Boolean
   is
      Total  : Real := 0.0;
      Moment : Vector_3 := [others => 0.0];
      Spread : Boolean := False;
      First  : constant Vector_3 :=
        Pos (Pos'First + Order (Order'First + N.First));
   begin
      for K in N.First .. N.Last - 1 loop
         declare
            I : constant Natural := Order (Order'First + K);
            M : constant Real := Mu (Mu'First + I);
            P : constant Vector_3 := Pos (Pos'First + I);
            D : constant Vector_3 := V.Sub (P, N.Center);
         begin
            Spread := Spread or else P /= First;
            Total := Total + M;
            for C in 1 .. 3 loop
               Moment (C) := Moment (C) + M * D (C);
            end loop;
         end;
      end loop;
      N.Mu := Total;
      N.Com := N.Center;
      if Total > 0.0 then
         for C in 1 .. 3 loop
            N.Com (C) := N.Com (C) + Moment (C) / Total;
         end loop;
      end if;
      return Spread and then N.Depth < Max_Depth;
   end Weigh;

   --  Appends the children of a cell at Used; Fits is False when the
   --  nodes run out.
   procedure Split
     (N     : in out Node;
      Pos   : Vector_Array;
      Nodes : in out Node_Array;
      Order : in out Index_Array;
      Used  : in out Natural;
      Fits  : out Boolean)
   is
      type Counts is array (0 .. 8) of Natural;
      Count    : Counts := [others => 0];
      Begins   : Counts := [others => 0];
      Cursor   : Counts;
      Half     : constant Real := N.Half * 0.5;
      First    : constant Natural := Used;
      Begin_At : Natural;
      function Key (K : Natural) return Natural
      is (Octant (Pos (Pos'First + Order (Order'First + K)), N.Center));
      procedure Swap (A, B : Natural);
      procedure Swap (A, B : Natural) is
         T : constant Natural := Order (Order'First + A);
      begin
         Order (Order'First + A) := Order (Order'First + B);
         Order (Order'First + B) := T;
      end Swap;
   begin
      Fits := True;
      for K in N.First .. N.Last - 1 loop
         Count (Key (K)) := Count (Key (K)) + 1;
      end loop;
      Begins (0) := N.First;
      for B in 0 .. 7 loop
         Begins (B + 1) := Begins (B) + Count (B);
      end loop;
      Cursor := Begins;
      for B in 0 .. 7 loop
         while Cursor (B) < Begins (B + 1) loop
            declare
               KV : constant Natural := Key (Cursor (B));
            begin
               if KV = B then
                  Cursor (B) := Cursor (B) + 1;
               else
                  Swap (Cursor (B), Cursor (KV));
                  Cursor (KV) := Cursor (KV) + 1;
               end if;
            end;
         end loop;
      end loop;
      for B in 0 .. 7 loop
         if Count (B) > 0 then
            if Used >= Nodes'Length then
               Fits := False;
               return;
            end if;
            Begin_At := Begins (B);
            declare
               Child : Node :=
                 (Half   => Half,
                  First  => Begin_At,
                  Last   => Begin_At + Count (B),
                  Next   => Used + 1,
                  Depth  => N.Depth + 1,
                  others => <>);
            begin
               for C in 1 .. 3 loop
                  Child.Center (C) :=
                    N.Center (C)
                    + (if (B / 2**(C - 1)) mod 2 = 0 then -Half else Half);
               end loop;
               Nodes (Nodes'First + Used) := Child;
            end;
            Used := Used + 1;
         end if;
      end loop;
      Nodes (Nodes'First + Used - 1).Next := N.Next;
      N.Child := First;
   end Split;

   --  Builds the tree breadth first. Each child links to the next cell of
   --  the walk.
   function Build
     (Mu    : Real_Array;
      Pos   : Vector_Array;
      Nodes : in out Node_Array;
      Order : in out Index_Array) return Boolean
   is
      Used : Natural := 1;
      Here : Natural := 0;
      Fits : Boolean;
   begin
      for K in 0 .. Order'Length - 1 loop
         Order (Order'First + K) := K;
      end loop;
      if Nodes'Length = 0 then
         return False;
      end if;
      Nodes (Nodes'First) := Root (Pos);
      while Here < Used loop
         declare
            N : Node := Nodes (Nodes'First + Here);
         begin
            if Weigh (N, Mu, Pos, Order) then
               Split (N, Pos, Nodes, Order, Used, Fits);
               if not Fits then
                  return False;
               end if;
            end if;
            Nodes (Nodes'First + Here) := N;
         end;
         Here := Here + 1;
      end loop;
      return True;
   end Build;

   --  Adds the pull of a point mass at offset D; Fine becomes False when
   --  D2 is not above 0.
   procedure Pull
     (A    : in out Vector_3;
      M    : Real;
      D    : Vector_3;
      E2   : Real;
      Fine : in out Boolean)
   is
      D2 : constant Real := V.Dot (D, D) + E2;
   begin
      if not (D2 > 0.0) then
         Fine := False;
         return;
      end if;
      declare
         F : constant Real := M / (D2 * Sqrt (D2));
      begin
         for C in 1 .. 3 loop
            A (C) := A (C) + F * D (C);
         end loop;
      end;
   end Pull;

   --  The acceleration of body I, at place K of Order, from one walk.
   function Walk
     (Mu        : Real_Array;
      Pos       : Vector_Array;
      Nodes     : Node_Array;
      Order     : Index_Array;
      I, K      : Natural;
      E2, Theta : Real;
      A         : out Vector_3) return Boolean
   is
      P    : constant Vector_3 := Pos (Pos'First + I);
      At_N : Integer := 0;
      Fine : Boolean := True;
   begin
      A := [others => 0.0];
      while At_N /= None and then At_N < Nodes'Length loop
         declare
            N : constant Node := Nodes (Nodes'First + At_N);
            D : constant Vector_3 := V.Sub (N.Com, P);
         begin
            if not (K in N.First .. N.Last - 1)
              and then N.Half + N.Half < Theta * Sqrt (V.Dot (D, D))
            then
               Pull (A, N.Mu, D, E2, Fine);
               At_N := N.Next;
            elsif N.Child /= None then
               At_N := N.Child;
            else
               for Place in N.First .. N.Last - 1 loop
                  declare
                     J : constant Natural := Order (Order'First + Place);
                  begin
                     if J /= I then
                        Pull
                          (A,
                           Mu (Mu'First + J),
                           V.Sub (Pos (Pos'First + J), P),
                           E2,
                           Fine);
                     end if;
                  end;
               end loop;
               At_N := N.Next;
            end if;
         end;
      end loop;
      for X of A loop
         Fine := Fine and then Finite (X);
      end loop;
      return Fine;
   end Walk;

   function Accelerations_Tree_Bh86
     (Mu        : Real_Array;
      Pos       : Vector_Array;
      Softening : Real;
      Theta     : Real;
      Nodes     : in out Node_Array;
      Order     : in out Index_Array;
      Acc       : in out Vector_Array) return Result
   is
      N : constant Natural := Mu'Length;
      E : Result;
      A : Vector_3;
   begin
      E := Failure (G.Check_Mu (Mu));
      if E.Kind = Ok then
         E := Failure (G.Check_Vectors ("pos", Pos, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Softening (Softening));
      end if;
      if E.Kind = Ok and then not (Finite (Theta) and then Theta >= 0.0) then
         E := Failure (Invalid ("theta", "must be finite and at least 0"));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Len ("order", Order'Length, N));
      end if;
      if E.Kind = Ok then
         E := Failure (G.Check_Len ("acc", Acc'Length, N));
      end if;
      if E.Kind /= Ok then
         return E;
      end if;
      if not Build (Mu, Pos, Nodes, Order) then
         return Too_Small;
      end if;
      for K in 0 .. N - 1 loop
         declare
            I : constant Natural := Order (Order'First + K);
         begin
            if not Walk
                     (Mu,
                      Pos,
                      Nodes,
                      Order,
                      I,
                      K,
                      Softening * Softening,
                      Theta,
                      A)
            then
               return
                 Failure
                   (No_Value_Error
                      ("coincident bodies with softening 0, or not finite"));
            end if;
            Acc (Acc'First + I) := A;
         end;
      end loop;
      return (State => Good, others => <>);
   end Accelerations_Tree_Bh86;
end Ricemath_Nbody.Generic_Real.Tree;
