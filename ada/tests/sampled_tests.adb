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

      Rows : Natural := 0;

      procedure Replay_Rule (Rule : String; Want : Natural);
      procedure Replay_Rule (Rule : String; Want : Natural) is
         procedure Visit (Columns, Data : Row; Line : Positive);
         procedure Visit (Columns, Data : Row; Line : Positive) is
            pragma Unreferenced (Line);
            Y   : constant Real_Array := List (Field (Columns, Data, "ys"));
            X   : constant Real_Array := List (Field (Columns, Data, "xs"));
            Dx  : constant Real :=
              (if Rule = "trapezoid_x"
               then 0.0
               else Real (Num (Field (Columns, Data, "dx"))));
            O   : constant Long_Float := Num (Field (Columns, Data, "o"));
            Tol : constant Long_Float := Num (Field (Columns, Data, "tol"));
            R   : Sample_Result;
         begin
            if Field (Columns, Data, "rule") /= Rule then
               return;
            end if;
            Rows := Rows + 1;
            R :=
              (if Rule = "trapezoid"
               then Trapezoid (Y, Dx)
               elsif Rule = "trapezoid_x"
               then Trapezoid_X (X, Y)
               else Simpson (Y, Dx));
            Assert
              (R.Ok, Rule & " " & Field (Columns, Data, "id") & ": error");
            Assert
              (Within (Long_Float (R.Value), O, Tol),
               Rule & " " & Field (Columns, Data, "id") & ": value");
         end Visit;
      begin
         Rows := 0;
         Assert
           (Read ("tests/fixtures/samples" & Suffix & ".tsv", Visit'Access)
            > 0,
            "rows");
         Assert (Rows = Want, Rule & ": row counts");
      end Replay_Rule;

      Zero  : constant Real := 0.0;
      One   : constant Real := 1.0;
      Inf   : Real := Real'Last;
      Nan   : Real;
      Empty : constant Real_Array (1 .. 0) := [];

      function Reason (R : Sample_Result) return String
      is (if R.Ok or else R.Failure.Kind /= Invalid_Input
          then ""
          else R.Failure.Reason.all);

      function Is_Value (R : Sample_Result; V : Real) return Boolean
      is (R.Ok and then R.Value = V);

      procedure Check_Bad (Bad : Real);
      procedure Check_Bad (Bad : Real) is
         Why : constant String := "samples and spacing must be finite";
      begin
         --  Every position is checked, including a single sample.
         Assert (Reason (Trapezoid ([Bad], One)) = Why, "single");
         Assert (Reason (Simpson ([One, Bad], One)) = Why, "simpson");
         Assert (Reason (Trapezoid_X ([Zero], [Bad])) = Why, "x single y");
         Assert
           (Reason (Trapezoid_X ([Zero, Bad], [One, One])) = Why, "x last");
         Assert
           (Reason (Trapezoid_X ([Bad, One], [One, One])) = Why, "x first");
         Assert (Reason (Trapezoid ([One], Bad)) = Why, "dx");
      end Check_Bad;
   begin
      Inf := Inf * 2.0;
      Nan := Inf - Inf;
      Replay_Rule ("trapezoid", 64);
      Replay_Rule ("trapezoid_x", 40);
      Replay_Rule ("simpson", 64);
      Assert
        (Reason (Trapezoid (Empty, One)) = "at least one sample is required",
         "empty text");
      Assert
        (Reason (Trapezoid_X (Empty, Empty))
         = "at least one sample is required",
         "empty x");
      --  Given a length mismatch and a bad value, then the length is first.
      Assert
        (Reason (Trapezoid_X ([Nan], [One, One]))
         = "coordinates and samples must have equal lengths",
         "length first");
      Check_Bad (Nan);
      Check_Bad (Inf);
      Check_Bad (-Inf);
      --  Given one sample or zero spacing, then the value is zero.
      Assert (Is_Value (Trapezoid ([One], One), Zero), "one sample");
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
