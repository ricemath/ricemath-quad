with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Quad.Generic_Gauss;
with Ricemath_Quad.Generic_Kronrod;
with Ricemath_Quad.Generic_Qags;
with Ricemath_Quad.Long_Float_Helpers;
with Ricemath_Quad.Long_Float_Types;

package body Qagp_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   use type Ricemath_Quad.Status;
   package Types renames Ricemath_Quad.Long_Float_Types;
   package Gauss is new
     Ricemath_Quad.Generic_Gauss
       (Long_Float,
        Types,
        Ricemath_Quad.Long_Float_Helpers);
   package Kronrod is new
     Ricemath_Quad.Generic_Kronrod
       (Long_Float,
        Types,
        Ricemath_Quad.Long_Float_Helpers,
        Gauss);
   package Qags is new
     Ricemath_Quad.Generic_Qags
       (Long_Float,
        Types,
        Ricemath_Quad.Long_Float_Helpers,
        Gauss,
        Kronrod);

   --  The family under test and its parameters (set by the row).
   Kind   : String (1 .. 6) := "smooth";
   Centre : Long_Float := 0.5;
   Power  : Long_Float := 0.0;

   function Infinity return Long_Float;
   function Infinity return Long_Float is
      V : Long_Float := Long_Float'Last;
   begin
      V := V * 2.0;
      return V;
   end Infinity;

   function Func (X : Long_Float) return Long_Float;
   function Func (X : Long_Float) return Long_Float is
      D : constant Long_Float := abs (X - Centre);
   begin
      if Kind = "power " then
         return Ada.Numerics.Long_Elementary_Functions."**" (D, Power);
      elsif Kind = "log   " then
         return Ada.Numerics.Long_Elementary_Functions.Log (D);
      elsif Kind = "jump  " then
         return (if X < Centre then 1.0 else 3.0);
      elsif Kind = "nonfin" then
         return Infinity;
      end if;
      return X * X;
   end Func;

   function Num (Text : String) return Long_Float;
   function Num (Text : String) return Long_Float is
      N : constant Number := Parse (Text);
   begin
      return (if N.Kind = Finite then N.Value else Long_Float'Last);
   end Num;

   --  Given the reference rows of qagp.tsv, when Qagp runs, then the value is
   --  within the tolerance of the row and the status is Converged.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows : Natural := 0;

      procedure Visit (Columns, Data : Row; Line : Positive);
      procedure Visit (Columns, Data : Row; Line : Positive) is
         pragma Unreferenced (Line);
         Family : constant String := Field (Columns, Data, "kind");
         Expect : constant String := Field (Columns, Data, "expect");
      begin
         if Expect /= "converged" then
            return;
         end if;
         Kind := (others => ' ');
         Kind (1 .. Family'Length) := Family;
         Centre := Num (Field (Columns, Data, "c"));
         Power := Num (Field (Columns, Data, "p"));
         declare
            Want : constant Long_Float := Num (Field (Columns, Data, "o"));
            Tol  : constant Long_Float := Num (Field (Columns, Data, "tol"));
            Opts : constant Types.Options :=
              (Epsabs          => Num (Field (Columns, Data, "epsabs")),
               Epsrel          => Num (Field (Columns, Data, "epsrel")),
               Max_Evaluations =>
                 Natural
                   (Long_Float'Floor
                      (Num (Field (Columns, Data, "max_evals")))));
            R    : constant Types.Outcome :=
              Qags.Qagp
                (Func'Access,
                 0.0,
                 1.0,
                 [Num (Field (Columns, Data, "points"))],
                 Opts);
         begin
            Assert (R.Ok, Family & ": error");
            Assert
              (R.Value.Result_Status = Ricemath_Quad.Converged,
               Family & ": status");
            Assert (Within (R.Value.Value, Want, Tol), Family & ": value");
            Assert (R.Value.Evaluations mod 21 = 0, Family & ": evaluations");
            Rows := Rows + 1;
         end;
      end Visit;
   begin
      Assert (Read ("tests/data/qagp.tsv", Visit'Access) > 0, "no rows");
      Assert (Rows = 10, "converged rows");
   end Test_Replay;

   --  Given invalid input, when Qagp runs, then the caller gets the error
   --  value and not an exception.
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Opts : constant Types.Options := Types.Default_Options;
      Inf  : constant Long_Float := Infinity;
   begin
      Kind := "smooth";
      Assert
        (not Qags.Qagp (Func'Access, 0.0, 1.0, [0.25, 0.25], Opts).Ok,
         "repeated point");
      Assert
        (not Qags.Qagp (Func'Access, 0.0, 1.0, [Inf - Inf], Opts).Ok,
         "NaN point");
      Assert
        (not Qags.Qagp (Func'Access, 0.0, 1.0, [1.0], Opts).Ok,
         "point on the limit");
      Assert
        (not Qags.Qagp (Func'Access, 0.0, Inf, [0.5], Opts).Ok,
         "infinite limit");
      Assert
        (not Qags.Qagp (Func'Access, 0.0, 1.0, [0.5], Opts, 1).Ok,
         "capacity too small");
      Kind := "nonfin";
      Assert
        (not Qags.Qagp (Func'Access, 0.0, 1.0, [0.25], Opts).Ok,
         "f not finite");
   end Test_Invalid;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Qagp");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "Replay qagp.tsv");
      Register_Routine (T, Test_Invalid'Access, "Invalid input");
   end Register_Tests;
end Qagp_Tests;
