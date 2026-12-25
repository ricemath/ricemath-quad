with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Quad.Generic_Filon;
with Ricemath_Quad.Generic_Ooura;
with Ricemath_Quad.Long_Float_Helpers;
with Ricemath_Quad.Long_Float_Types;

package body Oscillating_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   use Ricemath_Quad;
   package H renames Ricemath_Quad.Long_Float_Helpers;
   package Types renames Ricemath_Quad.Long_Float_Types;
   package Ooura is new
     Ricemath_Quad.Generic_Ooura
       (Long_Float,
        Ricemath_Quad.Long_Float_Types,
        Ricemath_Quad.Long_Float_Helpers);
   package Filon is new
     Ricemath_Quad.Generic_Filon
       (Long_Float,
        Ricemath_Quad.Long_Float_Types,
        Ricemath_Quad.Long_Float_Helpers);

   Calls : Natural := 0;

   function Inv_X (X : Long_Float) return Long_Float;
   function Inv_X (X : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      return 1.0 / X;
   end Inv_X;

   function Inv_Sqrt_X (X : Long_Float) return Long_Float;
   function Inv_Sqrt_X (X : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      return 1.0 / H.Sqrt (X);
   end Inv_Sqrt_X;

   function Rational (X : Long_Float) return Long_Float;
   function Rational (X : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      return 1.0 / (1.0 + X * X);
   end Rational;

   function Poly_X (X : Long_Float) return Long_Float;
   function Poly_X (X : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      return X;
   end Poly_X;

   function Poly_Quartic (X : Long_Float) return Long_Float;
   function Poly_Quartic (X : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      return 1.0 - 2.0 * X + 3.0 * X * X + 0.5 * X * X * X * X;
   end Poly_Quartic;

   function Exp_F (X : Long_Float) return Long_Float;
   function Exp_F (X : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      return H.Exp (X);
   end Exp_F;

   function Not_A_Number_F (X : Long_Float) return Long_Float;
   function Not_A_Number_F (X : Long_Float) return Long_Float is
      Inf : Long_Float := Long_Float'Last;
   begin
      Calls := Calls + 1;
      Inf := Inf * 2.0;
      return Inf - Inf + X * 0.0;
   end Not_A_Number_F;

   function Square (X : Long_Float) return Long_Float;
   function Square (X : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      return X * X;
   end Square;

   function Family (Name : String) return Ooura.Integrand;
   function Family (Name : String) return Ooura.Integrand is
   begin
      if Name = "inv_x" then
         return Inv_X'Unrestricted_Access;
      elsif Name = "inv_sqrt_x" then
         return Inv_Sqrt_X'Unrestricted_Access;
      elsif Name = "rational" then
         return Rational'Unrestricted_Access;
      elsif Name = "poly_x" then
         return Poly_X'Unrestricted_Access;
      elsif Name = "poly_quartic" then
         return Poly_Quartic'Unrestricted_Access;
      elsif Name = "exp" then
         return Exp_F'Unrestricted_Access;
      end if;
      raise Constraint_Error with "unknown family " & Name;
   end Family;

   function Num (Text : String) return Long_Float;
   function Num (Text : String) return Long_Float is
      N : constant Number := Parse (Text);
   begin
      return (if N.Kind = Finite then N.Value else Long_Float'Last);
   end Num;

   --  Given the common reference file, when each rule runs, then it converges
   --  within the tolerance of the Rust test (1e-8 relative, at least 1e-8).
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Opts                                               :
        constant Types.Options := (1.0e-11, 1.0e-11, 200_000);
      Sin_Rows, Cos_Rows, Filon_Sin_Rows, Filon_Cos_Rows : Natural := 0;

      procedure Visit (Columns, Data : Row; Line : Positive);
      procedure Visit (Columns, Data : Row; Line : Positive) is
         pragma Unreferenced (Line);
         Name  : constant String := Field (Columns, Data, "family");
         Kind  : constant String := Field (Columns, Data, "kind");
         Omega : constant Long_Float := Num (Field (Columns, Data, "w"));
         Lower : constant Long_Float := Num (Field (Columns, Data, "a"));
         Upper : constant Long_Float := Num (Field (Columns, Data, "b"));
         Want  : constant Long_Float := Num (Field (Columns, Data, "o"));
         F     : constant Ooura.Integrand := Family (Name);
         Half  : constant Boolean := Upper = Long_Float'Last;
         R     : Types.Outcome;
         Tol   : constant Long_Float :=
           1.0e-8 * (if abs Want > 1.0 then abs Want else 1.0);
      begin
         if Half then
            R :=
              (if Kind = "sin"
               then Ooura.Ooura_Sin (F, Omega, Opts)
               else Ooura.Ooura_Cos (F, Omega, Opts));
            if Kind = "sin" then
               Sin_Rows := Sin_Rows + 1;
            else
               Cos_Rows := Cos_Rows + 1;
            end if;
         else
            declare
               G : constant Filon.Integrand := Filon.Integrand (F);
            begin
               R :=
                 (if Kind = "sin"
                  then Filon.Filon_Sin (G, Lower, Upper, Omega, Opts)
                  else Filon.Filon_Cos (G, Lower, Upper, Omega, Opts));
            end;
            if Kind = "sin" then
               Filon_Sin_Rows := Filon_Sin_Rows + 1;
            else
               Filon_Cos_Rows := Filon_Cos_Rows + 1;
            end if;
         end if;
         Assert (R.Ok, Name & " " & Kind & " failed");
         Assert
           (R.Value.Result_Status = Converged,
            Name & " " & Kind & " not converged");
         Assert
           (abs (R.Value.Value - Want) <= Tol,
            Name & " " & Kind & " w=" & Field (Columns, Data, "w"));
      end Visit;
   begin
      Assert
        (Read ("tests/fixtures/oscillatory.tsv", Visit'Access) > 0, "no rows");
      Assert (Sin_Rows >= 14, "ooura_sin rows");
      Assert (Cos_Rows >= 7, "ooura_cos rows");
      Assert (Filon_Sin_Rows >= 20, "filon_sin rows");
      Assert (Filon_Cos_Rows >= 25, "filon_cos rows");
   end Test_Replay;

   --  Given a bad omega, bad limits or a callback that gives NaN, then the
   --  result is an error; the integrand is not called for bad input.
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Opts : constant Types.Options := Types.Default_Options;
      Inf  : Long_Float := Long_Float'Last;
      R    : Types.Outcome;
   begin
      Inf := Inf * 2.0;
      Calls := 0;
      R := Ooura.Ooura_Sin (Poly_X'Unrestricted_Access, 0.0, Opts);
      Assert (not R.Ok and then R.Failure.Kind = Invalid_Input, "omega zero");
      R := Ooura.Ooura_Cos (Poly_X'Unrestricted_Access, -1.0, Opts);
      Assert
        (not R.Ok and then R.Failure.Kind = Invalid_Input, "omega negative");
      R := Ooura.Ooura_Sin (Poly_X'Unrestricted_Access, Inf, Opts);
      Assert
        (not R.Ok and then R.Failure.Kind = Invalid_Input, "omega infinite");
      R := Filon.Filon_Sin (Poly_X'Unrestricted_Access, 0.0, Inf, 1.0, Opts);
      Assert
        (not R.Ok and then R.Failure.Kind = Invalid_Input, "infinite limit");
      R := Filon.Filon_Cos (Poly_X'Unrestricted_Access, 0.0, 1.0, Inf, Opts);
      Assert
        (not R.Ok and then R.Failure.Kind = Invalid_Input, "omega infinite");
      Assert (Calls = 0, "integrand called for bad input");
      R := Ooura.Ooura_Sin (Not_A_Number_F'Unrestricted_Access, 1.0, Opts);
      Assert
        (not R.Ok and then R.Failure.Kind = Non_Finite_Value, "NaN integrand");
      --  Given reversed limits, then the sign changes; equal limits give 0.
      R := Filon.Filon_Cos (Square'Unrestricted_Access, 3.0, 0.0, 0.0, Opts);
      Assert (R.Ok and then abs (R.Value.Value + 9.0) < 1.0e-12, "reversed");
      Calls := 0;
      R := Filon.Filon_Sin (Poly_X'Unrestricted_Access, 1.0, 1.0, 5.0, Opts);
      Assert
        (R.Ok and then R.Value.Value = 0.0 and then Calls = 0, "empty range");
   end Test_Invalid;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Oscillating integrals");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "Replay oscillatory.tsv");
      Register_Routine (T, Test_Invalid'Access, "Invalid input and edges");
   end Register_Tests;
end Oscillating_Tests;
