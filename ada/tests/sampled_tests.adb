with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Quad.Float_Helpers;
with Ricemath_Quad.Float_Types;
with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Sampled;
with Ricemath_Quad.Generic_Types;
with Ricemath_Quad.Long_Float_Helpers;
with Ricemath_Quad.Long_Float_Types;

package body Sampled_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   use Ricemath_Quad;

   --  The replay of samples.tsv and the ports of tests/sampled.rs.
   generic
      type Real is digits <>;
      with package Types is new Ricemath_Quad.Generic_Types (Real);
      with package Floats is new Ricemath_Quad.Generic_Floats (Real);
      Suffix : String;
   procedure Check_All;

   procedure Check_All is
      package S is new Ricemath_Quad.Generic_Sampled (Real, Types, Floats);
      use S;

      function Num (Text : String) return Long_Float;
      function Num (Text : String) return Long_Float is
         N : constant Number := Parse (Text);
      begin
         return (if N.Kind = Finite then N.Value else 0.0);
      end Num;

      --  The numbers of a comma list ("-" gives no number).
      function List (Text : String) return Real_Array;
      function List (Text : String) return Real_Array is
         Count : Natural := 0;
      begin
         if Text = "-" then
            return Real_Array'(1 .. 0 => 0.0);
         end if;
         for C of Text loop
            if C = ',' then
               Count := Count + 1;
            end if;
         end loop;
         declare
            Items : Real_Array (1 .. Count + 1) := [others => 0.0];
            From  : Positive := Text'First;
            K     : Positive := 1;
         begin
            for I in Text'Range loop
               if Text (I) = ',' then
                  Items (K) := Real (Num (Text (From .. I - 1)));
                  K := K + 1;
                  From := I + 1;
               end if;
            end loop;
            Items (K) := Real (Num (Text (From .. Text'Last)));
            return Items;
         end;
      end List;

      function Reversed (V : Real_Array) return Real_Array;
      function Reversed (V : Real_Array) return Real_Array is
         R : Real_Array (V'Range) := V;
      begin
         for I in V'Range loop
            R (I) := V (V'Last - (I - V'First));
         end loop;
         return R;
      end Reversed;

      function Run
        (Rule : String; X, Y : Real_Array; Dx : Real) return Sample_Result
      is (if Rule = "trapezoid"
          then Trapezoid (Y, Dx)
          elsif Rule = "trapezoid_x"
          then Trapezoid_X (X, Y)
          else Simpson (Y, Dx));

      --  The exact value of the problem with this id (problems.tsv).
      function Problem_O (Id : String) return Long_Float;
      function Problem_O (Id : String) return Long_Float is
         Found : Long_Float := 0.0;
         procedure Visit (Columns, Data : Row; Line : Positive);
         procedure Visit (Columns, Data : Row; Line : Positive) is
            pragma Unreferenced (Line);
         begin
            if Field (Columns, Data, "id") = Id then
               Found := Num (Field (Columns, Data, "o"));
            end if;
         end Visit;
         Total : constant Natural :=
           Read ("tests/fixtures/problems" & Suffix & ".tsv", Visit'Access);
      begin
         Assert (Total > 0, "problems");
         return Found;
      end Problem_O;

      Rows : Natural;

      procedure Replay_Rule (Rule : String; Want : Natural);
      procedure Replay_Rule (Rule : String; Want : Natural) is
         procedure Visit (Columns, Data : Row; Line : Positive);
         procedure Visit (Columns, Data : Row; Line : Positive) is
            pragma Unreferenced (Line);
            Id  : constant String := Field (Columns, Data, "id");
            At_ : constant String := Rule & " " & Id;
            Y   : constant Real_Array := List (Field (Columns, Data, "ys"));
            X   : constant Real_Array := List (Field (Columns, Data, "xs"));
            Dx  : constant Real :=
              (if Rule = "trapezoid_x"
               then 0.0
               else Real (Num (Field (Columns, Data, "dx"))));
            O   : constant Long_Float := Num (Field (Columns, Data, "o"));
            Sci : constant Long_Float := Num (Field (Columns, Data, "x"));
            Tol : constant Long_Float := Num (Field (Columns, Data, "tol"));
            R   : Sample_Result;
         begin
            if Field (Columns, Data, "rule") /= Rule then
               return;
            end if;
            Rows := Rows + 1;
            R := Run (Rule, X, Y, Dx);
            Assert (R.Ok, At_ & ": error");
            declare
               V : constant Long_Float := Long_Float (R.Value);
            begin
               Assert (Within (V, O, Tol), At_ & ": value vs oracle");
               Assert
                 (Within (V, Sci, Tol + abs (Sci - O)), At_ & ": route X");
               if Field (Columns, Data, "exact_poly") = "1" then
                  Assert
                    (Within (V, Problem_O (Id), Tol), At_ & ": exact data");
               end if;
            end;
            if Rule /= "simpson" or else Y'Length mod 2 = 1 then
               R := Run (Rule, Reversed (X), Reversed (Y), -Dx);
               Assert
                 (R.Ok and then abs (Long_Float (R.Value) + O) <= Tol,
                  At_ & ": reversed data");
            end if;
         end Visit;
         Total : constant Natural :=
           Read ("tests/fixtures/samples" & Suffix & ".tsv", Visit'Access);
      begin
         Assert (Total > 0, "rows");
         Assert (Rows = Want, Rule & ": row counts");
      end Replay_Rule;

      Zero : constant Real := 0.0;
      One  : constant Real := 1.0;
      Inf  : Real := Real'Last;
      Nan  : Real;

      procedure Invalid (R : Sample_Result; Why : String);
      procedure Invalid (R : Sample_Result; Why : String) is
      begin
         Assert
           (not R.Ok and then R.Failure.Kind = Invalid_Input, Why);
      end Invalid;

      function Reason (R : Sample_Result) return String
      is (if R.Ok or else R.Failure.Kind /= Invalid_Input
          then ""
          else R.Failure.Reason.all);

      function Is_Value (R : Sample_Result; V : Real) return Boolean
      is (R.Ok and then R.Value = V);

      Empty : constant Real_Array (1 .. 0) := [];

      procedure Check_Bad (Bad : Real);
      procedure Check_Bad (Bad : Real) is
         Ys : constant array (1 .. 3) of Real_Array (1 .. 2) :=
           [[Bad, One], [One, Bad], [Bad, Bad]];
         Bx : constant Real_Array := [Zero, One];
      begin
         --  Every position is checked, including a single sample.
         Invalid (Trapezoid ([Bad], One), "single trapezoid");
         Invalid (Simpson ([Bad], One), "single simpson");
         Invalid (Trapezoid_X ([Zero], [Bad]), "single x y");
         for Y of Ys loop
            Invalid (Trapezoid (Y, One), "trapezoid sample");
            Invalid (Simpson (Y, One), "simpson sample");
            Invalid (Trapezoid_X (Bx, Y), "trapezoid_x sample");
         end loop;
         Invalid (Trapezoid_X ([Bad], [One]), "trapezoid_x single x");
         Invalid (Trapezoid_X ([Zero, Bad], [One, One]), "x last");
         Invalid (Trapezoid_X ([Bad, One], [One, One]), "x first");
         Invalid (Trapezoid ([One], Bad), "trapezoid dx");
         Invalid (Simpson ([One], Bad), "simpson dx");
      end Check_Bad;

   begin
      Inf := Inf * 2.0;
      Nan := Inf - Inf;
      Rows := 0;
      Replay_Rule ("trapezoid", 64);
      Rows := 0;
      Replay_Rule ("trapezoid_x", 40);
      Rows := 0;
      Replay_Rule ("simpson", 64);
      --  Given empty or unequal inputs, then the error has the Rust text.
      Invalid (Trapezoid (Empty, One), "empty trapezoid");
      Invalid (Trapezoid_X (Empty, Empty), "empty trapezoid_x");
      Invalid (Simpson (Empty, One), "empty simpson");
      Invalid (Trapezoid_X ([Zero], [One, One]), "length 1 2");
      Invalid (Trapezoid_X ([Zero, One], [One]), "length 2 1");
      Assert
        (Reason (Trapezoid (Empty, One)) = "at least one sample is required",
         "empty text");
      Assert
        (Reason (Trapezoid ([Nan], One))
         = "samples and spacing must be finite",
         "finite text");
      --  Given a length mismatch and a bad value, then the length is first.
      Assert
        (Reason (Trapezoid_X ([Nan], [One, One]))
         = "coordinates and samples must have equal lengths",
         "length first");
      Check_Bad (Nan);
      Check_Bad (Inf);
      Check_Bad (-Inf);
      --  Given one sample, then the value is zero; zero spacing gives zero.
      Assert (Is_Value (Trapezoid ([One], One), Zero), "one sample");
      Assert (Is_Value (Trapezoid_X ([Zero], [One]), Zero), "one pair");
      Assert (Is_Value (Simpson ([One], One), Zero), "one simpson");
      Assert (Is_Value (Trapezoid ([One, One], Zero), Zero), "zero dx");
      Assert (Is_Value (Simpson ([One, One], Zero), Zero), "simpson zero");
      Assert (Is_Value (Simpson ([One, One], -One), -One), "simpson neg");
      Assert
        (Is_Value (Trapezoid_X ([One, Zero, One], [One, One, One]), Zero),
         "back and forth");
      Assert
        (Is_Value (Simpson ([0.0, 1.0, 4.0], One), Real (8.0 / 3.0)),
         "simpson example");
   end Check_All;

   procedure Check_Double is new
     Check_All
       (Long_Float,
        Ricemath_Quad.Long_Float_Types,
        Ricemath_Quad.Long_Float_Helpers,
        "");
   procedure Check_Single is new
     Check_All
       (Float,
        Ricemath_Quad.Float_Types,
        Ricemath_Quad.Float_Helpers,
        "_f32");

   procedure Test_Double (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Double (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Double;
   end Test_Double;

   procedure Test_Single (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Single (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Single;
   end Test_Single;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Sampled data");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Double'Access, "Replay and tests, Long_Float");
      Register_Routine (T, Test_Single'Access, "Replay and tests, Float");
   end Register_Tests;
end Sampled_Tests;
