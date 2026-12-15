with Ada.Numerics;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Quad.Float_Helpers;
with Ricemath_Quad.Float_Types;
with Ricemath_Quad.Generic_Adaptive_Simpson;
with Ricemath_Quad.Generic_Exp_Sinh;
with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Types;
with Ricemath_Quad.Long_Float_Helpers;
with Ricemath_Quad.Long_Float_Types;

package body Quad_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   use Ricemath_Quad;
   package H renames Ricemath_Quad.Long_Float_Helpers;

   Huge : Long_Float := Long_Float'Last;
   Nan  : Long_Float;

   --  pow of IEEE: a negative base takes an integer exponent.
   function Pow (X, Y : Long_Float) return Long_Float;
   function Pow (X, Y : Long_Float) return Long_Float is
   begin
      if Y = 0.0 then
         return 1.0;
      elsif X < 0.0 and then H.Floor (Y) = Y then
         return
           (if H.Floor (Y / 2.0) * 2.0 = Y
            then H.Powf (-X, Y)
            else -H.Powf (-X, Y));
      end if;
      return H.Powf (X, Y);
   end Pow;

   --  Families after "step" of the fixture integrands (float64 code).
   function Tail (Family : String; P0, X : Long_Float) return Long_Float;
   function Tail (Family : String; P0, X : Long_Float) return Long_Float is
   begin
      if Family = "gammaint" then
         return Pow (X, P0) * H.Exp (-X);
      elsif Family = "invsqrt1px" then
         return 1.0 / ((1.0 + X) * H.Sqrt (X));
      elsif Family = "loglorentz" then
         return H.Ln (X) / (1.0 + X * X);
      elsif Family = "sech" then
         return (if abs X > 700.0 then 0.0 else 1.0 / H.Cosh (X));
      elsif Family = "alg2" then
         return 1.0 / ((1.0 + X) * (1.0 + X));
      elsif Family = "alg4" then
         return 1.0 / (1.0 + X * X * X * X);
      elsif Family = "expcos" then
         return H.Exp (-X) * H.Cos (X);
      elsif Family = "bose" then
         return (if X > 700.0 then 0.0 else X / H.Exp_M1 (X));
      end if;
      return Nan;
   end Tail;

   --  The fixture integrands of tools/oracle/problems.py (float64 code).
   function Catalog
     (Family : String; P0, P1, X : Long_Float) return Long_Float;
   function Catalog (Family : String; P0, P1, X : Long_Float) return Long_Float
   is
   begin
      if Family = "power" then
         return Pow (X, P0);
      elsif Family = "exp" then
         return H.Exp (P0 * X);
      elsif Family = "runge" then
         return 1.0 / (1.0 + P0 * X * X);
      elsif Family = "cos" then
         return H.Cos (P0 * X);
      elsif Family = "xsin" then
         return X * H.Sin (P0 * X);
      elsif Family = "lorentz" then
         return 1.0 / ((X - P0) * (X - P0) + P1 * P1);
      elsif Family = "gpeak" then
         return H.Exp (-(((X - P0) / P1)**2));
      elsif Family = "sqrt1p" then
         return H.Sqrt (1.0 + X);
      elsif Family = "sinc" then
         return H.Sin (X) / X;
      elsif Family = "logabs" then
         return H.Ln (abs (X - P0));
      elsif Family = "absk" then
         return abs (X - P0);
      elsif Family = "invsqrtabs" then
         return 1.0 / H.Sqrt (abs (X - P0));
      elsif Family = "step" then
         return (if X < P0 then 0.0 else 1.0);
      end if;
      return Tail (Family, P0, X);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Nan;
   end Catalog;

   type Problem is record
      Family : String (1 .. 12) := [others => ' '];
      Id     : String (1 .. 24) := [others => ' '];
      P0, P1 : Long_Float := 0.0;
      A, B   : Long_Float := 0.0;
      O      : Long_Float := 0.0;
   end record;
   type Problem_Array is array (1 .. 100) of Problem;

   function Pad (S : String; N : Positive) return String
   is (S & [1 .. N - S'Length => ' ']);

   --  Reads a number; an infinity needs a run-time value.
   function Num (Text : String) return Long_Float;
   function Num (Text : String) return Long_Float is
      N : constant Number := Parse (Text);
   begin
      case N.Kind is
         when Finite            =>
            return N.Value;

         when Positive_Infinity =>
            return Huge;

         when Negative_Infinity =>
            return -Huge;

         when others            =>
            return Nan;
      end case;
   end Num;

   Problems : Problem_Array;
   Count    : Natural := 0;

   procedure Load (Columns, Data : Row; Line : Positive);
   procedure Load (Columns, Data : Row; Line : Positive) is
      pragma Unreferenced (Line);
      Params : constant String := Field (Columns, Data, "params");
      Comma  : Natural := 0;
   begin
      Count := Count + 1;
      for I in Params'Range loop
         if Params (I) = ',' then
            Comma := I;
         end if;
      end loop;
      Problems (Count) :=
        (Family => Pad (Field (Columns, Data, "family"), 12),
         Id     => Pad (Field (Columns, Data, "id"), 24),
         P0     =>
           (if Params = "-"
            then 0.0
            else
              Num
                (Params
                   (Params'First
                    .. (if Comma = 0 then Params'Last else Comma - 1)))),
         P1     =>
           (if Comma = 0
            then 0.0
            else Num (Params (Comma + 1 .. Params'Last))),
         A      => Num (Field (Columns, Data, "a")),
         B      => Num (Field (Columns, Data, "b")),
         O      => Num (Field (Columns, Data, "o")));
   end Load;

   --  The replay and the ported Rust tests, for one float type.
   generic
      type Real is digits <>;
      with package Types is new Ricemath_Quad.Generic_Types (Real);
      with package Floats is new Ricemath_Quad.Generic_Floats (Real);
      Suffix : String;
      Converged_Exp_Sinh : Natural;
   procedure Check_All;

   procedure Check_All is
      package Simpson is new
        Ricemath_Quad.Generic_Adaptive_Simpson (Real, Types, Floats);
      package Exp_Sinh is new
        Ricemath_Quad.Generic_Exp_Sinh (Real, Types, Floats);
      use Types;
      Opts  : Options := Default_Options;
      Calls : Natural := 0;
      Cur   : Problem;
      Rows  : Natural;
      Conv  : Natural;

      function Integrand (X : Real) return Real;
      function Integrand (X : Real) return Real is
      begin
         Calls := Calls + 1;
         return
           Real
             (Catalog
                (Ada.Strings.Fixed.Trim (Cur.Family, Ada.Strings.Right),
                 Cur.P0,
                 Cur.P1,
                 Long_Float (X)));
      end Integrand;

      function Cubic (X : Real) return Real
      is (X * X * X);
      function Boom (X : Real) return Real;
      function Boom (X : Real) return Real is
      begin
         raise Program_Error with "called f";
         return X;
      end Boom;

      function Real_Of (V : Long_Float) return Real;
      function Real_Of (V : Long_Float) return Real is
      begin
         return Real (V);
      exception
         when Constraint_Error =>
            return (if V < 0.0 then -Real'Last else Real'Last);
      end Real_Of;

      procedure Replay_Routine (Routine : String; Want, Want_Conv : Natural);
      procedure Replay_Routine (Routine : String; Want, Want_Conv : Natural) is
         procedure Visit (Columns, Data : Row; Line : Positive);
         procedure Visit (Columns, Data : Row; Line : Positive) is
            pragma Unreferenced (Line);
            Id  : constant String := Field (Columns, Data, "id");
            Tol : constant Long_Float := Num (Field (Columns, Data, "tol"));
            X   : constant Number := Parse (Field (Columns, Data, "x"));
            R   : Outcome;
            Opt : Options;
         begin
            if Field (Columns, Data, "routine") /= Routine then
               return;
            end if;
            Rows := Rows + 1;
            for P of Problems (1 .. Count) loop
               if P.Id = Pad (Id, 24) then
                  Cur := P;
               end if;
            end loop;
            Opt :=
              (Epsabs          =>
                 Real_Of (Num (Field (Columns, Data, "epsabs"))),
               Epsrel          =>
                 Real_Of (Num (Field (Columns, Data, "epsrel"))),
               Max_Evaluations =>
                 Natural (Num (Field (Columns, Data, "max_evals"))));
            Calls := 0;
            R :=
              (if Routine = "exp_sinh"
               then
                 Exp_Sinh.Exp_Sinh
                   (Integrand'Unrestricted_Access,
                    Real_Of (Cur.A),
                    Real_Of (Cur.B),
                    Opt)
               else
                 Simpson.Adaptive_Simpson
                   (Integrand'Unrestricted_Access,
                    Real_Of (Cur.A),
                    Real_Of (Cur.B),
                    Opt));
            Assert (Calls <= Opt.Max_Evaluations, Id & ": call budget");
            if not R.Ok then
               Assert
                 (Field (Columns, Data, "expect") = "any", Id & ": error");
               return;
            end if;
            Assert (R.Value.Evaluations = Calls, Id & ": evaluations");
            Assert (Floats.Is_Finite (R.Value.Value), Id & ": value");
            if Field (Columns, Data, "expect") /= "converged" then
               return;
            end if;
            Conv := Conv + 1;
            declare
               V : constant Long_Float := Long_Float (R.Value.Value);
            begin
               Assert (R.Value.Result_Status = Converged, Id & ": status");
               Assert
                 (Within (V, Cur.O, Tol),
                  Id
                  & ": value vs oracle"
                  & V'Image
                  & Cur.O'Image
                  & Tol'Image
                  & Cur.Family
                  & Cur.A'Image
                  & Cur.B'Image
                  & Calls'Image);
               Assert
                 (R.Value.Abserr <= Tolerance (Opt, R.Value.Value),
                  Id & ": error estimate");
               Assert
                 (X.Kind /= Finite
                  or else Within (V, X.Value, Tol + abs (X.Value - Cur.O)),
                  Id & ": route X");
            end;
         end Visit;
         Total : Natural;
      begin
         Rows := 0;
         Conv := 0;
         Total :=
           Read ("tests/fixtures/cases" & Suffix & ".tsv", Visit'Access);
         Assert (Total > 0, "rows");
         Assert (Rows = Want and Conv = Want_Conv, Routine & ": row counts");
      end Replay_Routine;

      type Budget_List is array (1 .. 4) of Natural;
      Budgets      : constant Budget_List := [1, 13, 30, 60];
      Inf          : Real := Real'Last;
      Out_1, Out_2 : Outcome;
   begin
      Count := 0;
      Assert
        (Read ("tests/fixtures/problems" & Suffix & ".tsv", Load'Access) > 0,
         "problems");
      Inf := Inf * 2.0;
      Replay_Routine ("adaptive_simpson", 48, 22);
      Replay_Routine ("exp_sinh", 19, Converged_Exp_Sinh);
      --  Given x^3 on [0, 2], then the answer is exact in five calls.
      Out_1 :=
        Simpson.Adaptive_Simpson
          (Cubic'Unrestricted_Access, 0.0, 2.0, Default_Options);
      Assert
        (Out_1.Ok
         and then Out_1.Value.Value = 4.0
         and then Out_1.Value.Evaluations = 5
         and then Out_1.Value.Steps = 1,
         "cubic");
      --  Given bad limits or options, then f is never called.
      Out_1 :=
        Simpson.Adaptive_Simpson
          (Boom'Unrestricted_Access, Inf, 1.0, Default_Options);
      Assert
        (not Out_1.Ok and then Out_1.Failure.Kind = Invalid_Input,
         "infinite limit");
      Out_1 :=
        Simpson.Adaptive_Simpson
          (Boom'Unrestricted_Access, 2.0, 2.0, Default_Options);
      Assert (Out_1.Ok and then Out_1.Value.Value = 0.0, "empty interval");
      Opts.Max_Evaluations := 0;
      Out_1 := Exp_Sinh.Exp_Sinh (Boom'Unrestricted_Access, 0.0, Inf, Opts);
      Assert (not Out_1.Ok, "bad options");
      for K in 1 .. 3 loop
         Out_1 :=
           Exp_Sinh.Exp_Sinh
             (Boom'Unrestricted_Access,
              (if K = 2 then -Inf elsif K = 3 then Inf else 0.0),
              (if K = 1 then 1.0 else Inf),
              Default_Options);
         Assert
           (not Out_1.Ok and then Out_1.Failure.Kind = Invalid_Input,
            "limits");
      end loop;
      --  Given a reversed infinite range, then the value is negated.
      Cur.Family := Pad ("exp", 12);
      Cur.P0 := -1.0;
      Out_1 :=
        Exp_Sinh.Exp_Sinh
          (Integrand'Unrestricted_Access, 0.0, Inf, Default_Options);
      Out_2 :=
        Exp_Sinh.Exp_Sinh
          (Integrand'Unrestricted_Access, Inf, 0.0, Default_Options);
      Assert
        (Out_1.Ok
         and then Out_2.Ok
         and then Out_2.Value.Value = -Out_1.Value.Value
         and then Out_2.Value.Evaluations = Out_1.Value.Evaluations,
         "orientation");
      --  Given a small budget, then the status is the evaluation limit.
      Opts := Default_Options;
      Opts.Epsabs := 1.0e-30;
      Opts.Epsrel := 0.0;
      for K in 1 .. 4 loop
         Opts.Max_Evaluations := Budgets (K);
         Calls := 0;
         Out_1 :=
           Exp_Sinh.Exp_Sinh (Integrand'Unrestricted_Access, 0.0, Inf, Opts);
         Assert
           (Out_1.Ok
            and then Out_1.Value.Result_Status = Evaluation_Limit
            and then Out_1.Value.Evaluations = Calls
            and then Calls <= Budgets (K),
            "budget");
      end loop;
   end Check_All;

   procedure Check_Double is new
     Check_All
       (Long_Float,
        Ricemath_Quad.Long_Float_Types,
        Ricemath_Quad.Long_Float_Helpers,
        "",
        18);
   procedure Check_Single is new
     Check_All
       (Float,
        Ricemath_Quad.Float_Types,
        Ricemath_Quad.Float_Helpers,
        "_f32",
        13);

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
      return AUnit.Format ("Adaptive Simpson and exp-sinh");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Double'Access, "Replay and tests, Long_Float");
      Register_Routine (T, Test_Single'Access, "Replay and tests, Float");
   end Register_Tests;
begin
   Huge := Huge * 2.0;
   Nan := Huge - Huge;
end Quad_Tests;
