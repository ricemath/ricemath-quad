with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Ada.Text_IO.Unbounded_IO;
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

   --  Replay of tests/data/sampled_cases.tsv (the reference file of the Rust
   --  tests, read in place) with the tolerance 1e-13 of the Rust test.
   generic
      type Real is digits <>;
      with package Types is new Ricemath_Quad.Generic_Types (Real);
      with package Floats is new Ricemath_Quad.Generic_Floats (Real);
   procedure Check_Uncertain;

   procedure Check_Uncertain is
      package S is new Ricemath_Quad.Generic_Sampled (Real, Types, Floats);
      use S;

      function Num (Text : String) return Long_Float;
      function Num (Text : String) return Long_Float is
         N : constant Number := Parse (Text);
      begin
         return (if N.Kind = Finite then N.Value else 0.0);
      end Num;

      function List (Text : String) return Real_Array;
      function List (Text : String) return Real_Array is
         Count : Natural := 0;
      begin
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

      function Near
        (Got : Real; Want : Long_Float; Scale : Long_Float) return Boolean
      is (abs (Long_Float (Got) - Want) <= 1.0E-13 * Scale);

      function Near_All
        (Got : Real_Array; Want : Real_Array; Scale : Long_Float)
         return Boolean;
      function Near_All
        (Got : Real_Array; Want : Real_Array; Scale : Long_Float)
         return Boolean is
      begin
         if Got'Length /= Want'Length then
            return False;
         end if;
         for K in 0 .. Got'Length - 1 loop
            if not Near
                     (Got (Got'First + K),
                      Long_Float (Want (Want'First + K)),
                      Scale)
            then
               return False;
            end if;
         end loop;
         return True;
      end Near_All;

      function Max_Abs (V : Real_Array) return Long_Float;
      function Max_Abs (V : Real_Array) return Long_Float is
         M : Long_Float := 0.0;
      begin
         for E of V loop
            M := Long_Float'Max (M, abs Long_Float (E));
         end loop;
         return M;
      end Max_Abs;

      procedure Case_Row (R : Fields.Vector);
      procedure Case_Row (R : Fields.Vector) is
         Name  : constant String := R.Element (2);
         X     : constant Real_Array := List (R.Element (3));
         Y     : constant Real_Array := List (R.Element (4));
         Uy    : constant Real_Array := List (R.Element (5));
         Ux    : constant Real_Array := List (R.Element (6));
         W_T   : constant Real_Array := List (R.Element (8));
         Cum_T : constant Real_Array := List (R.Element (9));
         W_S   : constant Real_Array := List (R.Element (10));
         Cum_S : constant Real_Array := List (R.Element (12));
         Scale : constant Long_Float := Num (R.Element (13));
         N     : constant Natural := X'Length;
         W     : Real_Array (1 .. N);
         Out_C : Real_Array (1 .. N);
         St    : Status_Result;
         Sr    : Sample_Result;
         U     : Uncertain_Result;
      begin
         Weights_Trapezoid_X (X, W, St);
         Assert
           (St.Ok and then Near_All (W, W_T, Max_Abs (W_T)), Name & " wt");
         Weights_Simpson_X (X, W, St);
         Assert
           (St.Ok and then Near_All (W, W_S, Max_Abs (W_S)), Name & " ws");
         Sr := Simpson_X (X, Y);
         Assert
           (Sr.Ok and then Near (Sr.Value, Num (R.Element (11)), Scale),
            Name & " s");
         Cumulative_Trapezoid_X (X, Y, Out_C, St);
         Assert (St.Ok and then Near_All (Out_C, Cum_T, Scale), Name & " ct");
         Cumulative_Simpson_X (X, Y, Out_C, St);
         Assert (St.Ok and then Near_All (Out_C, Cum_S, Scale), Name & " cs");
         U := Trapezoid_X_U (X, Y, Uy);
         Assert
           (U.Ok
            and then Near
                       (U.Uncertainty,
                        Num (R.Element (14)),
                        Num (R.Element (14))),
            Name & " tu");
         U := Simpson_X_U (X, Y, Uy, W);
         Assert
           (U.Ok
            and then Near (U.Value, Num (R.Element (11)), Scale)
            and then Near
                       (U.Uncertainty,
                        Num (R.Element (15)),
                        Num (R.Element (15))),
            Name & " su");
         U := Trapezoid_XY_U (X, Ux, Y, Uy);
         Assert
           (U.Ok
            and then Near
                       (U.Uncertainty,
                        Num (R.Element (18)),
                        Num (R.Element (18))),
            Name & " xyu");
         Weights_Trapezoid_X (X, W, St);
         U := Integral_U_With_Common (W, Y, Uy, 0.05);
         Assert
           (U.Ok
            and then Near
                       (U.Uncertainty,
                        Num (R.Element (17)),
                        Num (R.Element (17))),
            Name & " common");
         if R.Element (7) /= "-" then
            U := Integral_U_Cov (W, Y, List (R.Element (7)));
            Assert
              (U.Ok
               and then Near
                          (U.Uncertainty,
                           Num (R.Element (16)),
                           Long_Float'Max (Num (R.Element (16)), 1.0E-3)),
               Name & " cov");
         end if;
      end Case_Row;

      procedure Peak_Row (R : Fields.Vector);
      procedure Peak_Row (R : Fields.Vector) is
         X : constant Real_Array := List (R.Element (3));
         U : constant Uncertain_Result :=
           Peak_Area_With_Baseline
             (X,
              List (R.Element (4)),
              List (R.Element (5)),
              Natural'Value (R.Element (6)),
              Natural'Value (R.Element (7)),
              Natural'Value (R.Element (8)));
      begin
         Assert
           (U.Ok
            and then Near (U.Value, Num (R.Element (9)), Num (R.Element (10)))
            and then Near
                       (U.Uncertainty,
                        Num (R.Element (11)),
                        Num (R.Element (11))),
            R.Element (2) & " peak");
      end Peak_Row;

      procedure Between_Row (R : Fields.Vector);
      procedure Between_Row (R : Fields.Vector) is
         X    : constant Real_Array := List (R.Element (3));
         Want : constant Real_Array := List (R.Element (6));
         W    : Real_Array (1 .. X'Length);
         St   : Status_Result;
      begin
         Weights_Between
           (X, Real (Num (R.Element (4))), Real (Num (R.Element (5))), W, St);
         Assert
           (St.Ok and then Near_All (W, Want, Max_Abs (Want)),
            R.Element (2) & " between");
      end Between_Row;

      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/sampled_cases.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String :=
              Ada.Strings.Unbounded.To_String
                (Ada.Text_IO.Unbounded_IO.Get_Line (File));
            R    : Fields.Vector;
            From : Positive := 1;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for I in Line'Range loop
                  if Line (I) = ASCII.HT then
                     R.Append (Line (From .. I - 1));
                     From := I + 1;
                  end if;
               end loop;
               R.Append (Line (From .. Line'Last));
               if R.Element (1) = "case" then
                  Case_Row (R);
                  Rows := Rows + 1;
               elsif R.Element (1) = "peak" then
                  Peak_Row (R);
                  Rows := Rows + 1;
               elsif R.Element (1) = "between" then
                  Between_Row (R);
                  Rows := Rows + 1;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows = 60, "row count");

      --  Given positions that do not rise, when a function runs, then it
      --  returns Invalid_Input and does not raise.
      declare
         X  : constant Real_Array := [0.0, 1.0, 1.0];
         Y  : constant Real_Array := [1.0, 1.0, 1.0];
         R  : constant Sample_Result := Simpson_X (X, Y);
         W  : Real_Array (1 .. 3);
         St : Status_Result;
      begin
         Assert
           (not R.Ok
            and then R.Failure.Kind = Invalid_Input
            and then R.Failure.Reason.all = "coordinates must rise strictly",
            "simpson_x invalid");
         Weights_Trapezoid_X (X, W, St);
         Assert (not St.Ok, "weights invalid");
         Cumulative_Trapezoid_X ([0.0, 1.0, 3.0], [1.0, 2.0, 4.0], W, St);
         Assert (St.Ok and then W (3) = 7.5, "hand cumulative");
      end;
   end Check_Uncertain;

   procedure Check_Uncertain_Double is new
     Check_Uncertain
       (Long_Float,
        Ricemath_Quad.Long_Float_Types,
        Ricemath_Quad.Long_Float_Helpers);

   procedure Test_Uncertain (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Uncertain (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Uncertain_Double;
   end Test_Uncertain;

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
      Register_Routine
        (T, Test_Uncertain'Access, "Sampled data with uncertainty replay");
   end Register_Tests;
end Sampled_Tests;
