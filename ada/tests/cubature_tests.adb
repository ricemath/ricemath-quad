with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Quad.Generic_Cubature;
with Ricemath_Quad.Long_Float_Helpers;
with Ricemath_Quad.Long_Float_Types;

package body Cubature_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   use type Ricemath_Quad.Status;
   package H renames Ricemath_Quad.Long_Float_Helpers;
   package Cub is new
     Ricemath_Quad.Generic_Cubature
       (Long_Float,
        Ricemath_Quad.Long_Float_Types,
        Ricemath_Quad.Long_Float_Helpers);

   function Exp_Sum (P : Cub.Point) return Long_Float;
   function Exp_Sum (P : Cub.Point) return Long_Float is
      S : Long_Float := 0.0;
   begin
      for V of P loop
         S := S + V;
      end loop;
      return H.Exp (S);
   end Exp_Sum;

   function Peak (P : Cub.Point) return Long_Float;
   function Peak (P : Cub.Point) return Long_Float is
      R : Long_Float := 1.0;
   begin
      for V of P loop
         R := R * H.Exp (-25.0 * (V - 0.5) * (V - 0.5));
      end loop;
      return R;
   end Peak;

   function Gauss_Bell (P : Cub.Point) return Long_Float;
   function Gauss_Bell (P : Cub.Point) return Long_Float is
   begin
      return H.Exp (-(P (1) * P (1)) - P (2) * P (2));
   end Gauss_Bell;

   function Not_Finite (P : Cub.Point) return Long_Float;
   function Not_Finite (P : Cub.Point) return Long_Float is
      Inf : Long_Float := Long_Float'Last;
   begin
      Inf := Inf * 2.0;
      return Inf + P (1) * 0.0;
   end Not_Finite;

   function Opts
     (Rel : Long_Float) return Ricemath_Quad.Long_Float_Types.Options
   is (Epsabs => 0.0, Epsrel => Rel, Max_Evaluations => 10_000_000);

   function Num (Text : String) return Long_Float;
   function Num (Text : String) return Long_Float is
      N : constant Number := Parse (Text);
   begin
      return (if N.Kind = Finite then N.Value else Long_Float'Last);
   end Num;

   --  Given the reference rows exp_sum and peak of cubature.tsv, when
   --  Cubature runs in 2 and 3 dimensions, then it converges and the true
   --  error is below the estimate (the check of the Rust test).
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows : Natural := 0;

      procedure Visit (Columns, Data : Row; Line : Positive);
      procedure Visit (Columns, Data : Row; Line : Positive) is
         pragma Unreferenced (Line);
         Key  : constant String := Field (Columns, Data, "key");
         Dim  : constant Natural := Natural (Num (Field (Columns, Data, "n")));
         Want : constant Long_Float := Num (Field (Columns, Data, "o"));
      begin
         if Dim in 2 .. 3 and then (Key = "exp_sum" or else Key = "peak") then
            declare
               Lo : constant Cub.Point (1 .. Dim) := [others => 0.0];
               Hi : constant Cub.Point (1 .. Dim) := [others => 1.0];
               R  : constant Ricemath_Quad.Long_Float_Types.Outcome :=
                 Cub.Cubature
                   ((if Key = "peak" then Peak'Access else Exp_Sum'Access),
                    Lo,
                    Hi,
                    Opts (1.0e-6),
                    3_000);
            begin
               Assert (R.Ok, Key & " failed");
               Assert
                 (R.Value.Result_Status = Ricemath_Quad.Converged,
                  Key & " not converged");
               Assert (abs (R.Value.Value - Want) <= R.Value.Abserr, Key);
               Rows := Rows + 1;
            end;
         end if;
      end Visit;
   begin
      Assert
        (Read ("tests/fixtures/cubature.tsv", Visit'Access) > 0, "no rows");
      Assert (Rows = 4, "expected 4 box rows");
   end Test_Replay;

   --  Given infinite limits and reversed limits, when Cubature runs, then the
   --  value is pi and the negative of the forward value.
   procedure Test_Limits (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Limits (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Inf             : Long_Float := Long_Float'Last;
      Fwd, Rev, Whole : Ricemath_Quad.Long_Float_Types.Outcome;
   begin
      Inf := Inf * 2.0;
      Fwd :=
        Cub.Cubature
          (Exp_Sum'Access, [0.0, 0.0], [1.0, 1.0], Opts (1.0e-8), 3_000);
      Rev :=
        Cub.Cubature
          (Exp_Sum'Access, [1.0, 0.0], [0.0, 1.0], Opts (1.0e-8), 3_000);
      Assert (Fwd.Ok and then Rev.Ok, "finite box");
      Assert (abs (Fwd.Value.Value + Rev.Value.Value) < 1.0e-12, "sign");
      Whole :=
        Cub.Cubature
          (Gauss_Bell'Access, [-Inf, -Inf], [Inf, Inf], Opts (1.0e-6), 3_000);
      Assert (Whole.Ok, "whole plane");
      Assert
        (abs (Whole.Value.Value - 3.141_592_653_589_793) <= 1.0e-4,
         "integral of exp(-x^2-y^2)");
   end Test_Limits;

   --  Given invalid input, when Cubature runs, then the caller gets the error
   --  value and not an exception.
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Huge : Long_Float := Long_Float'Last;
      Nan  : Long_Float;
      O    : constant Ricemath_Quad.Long_Float_Types.Options := Opts (1.0e-6);
   begin
      Huge := Huge * 2.0;
      Nan := Huge - Huge;
      Assert
        (not Cub.Cubature (Exp_Sum'Access, [0.0], [1.0], O).Ok,
         "one dimension");
      Assert
        (not Cub.Cubature (Exp_Sum'Access, [0.0, 0.0], [1.0, 1.0, 1.0], O).Ok,
         "lengths differ");
      Assert
        (not Cub.Cubature (Exp_Sum'Access, [0.0, Nan], [1.0, 1.0], O).Ok,
         "NaN limit");
      Assert
        (not Cub.Cubature (Exp_Sum'Access, [Huge, 0.0], [1.0, 1.0], O).Ok,
         "lower limit +infinity");
      Assert
        (not Cub.Cubature (Exp_Sum'Access, [0.0, 0.0], [1.0, 1.0], O, 0).Ok,
         "no room for a box");
      Assert
        (not Cub.Cubature
               (Exp_Sum'Access,
                [0.0, 0.0],
                [1.0, 1.0],
                (Epsabs => 0.0, Epsrel => 1.0e-6, Max_Evaluations => 5))
               .Ok,
         "max_evaluations below one rule application");
      Assert
        (not Cub.Cubature
               (Exp_Sum'Access,
                [0.0, 0.0],
                [1.0, 1.0],
                (Epsabs => -1.0, Epsrel => 1.0e-6, Max_Evaluations => 1000))
               .Ok,
         "negative epsabs");
      Assert
        (not Cub.Cubature (Not_Finite'Access, [0.0, 0.0], [1.0, 1.0], O).Ok,
         "f not finite");
   end Test_Invalid;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Adaptive cubature over a box");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "Replay cubature.tsv");
      Register_Routine (T, Test_Limits'Access, "Infinite and reversed limits");
      Register_Routine (T, Test_Invalid'Access, "Invalid input");
   end Register_Tests;
end Cubature_Tests;
