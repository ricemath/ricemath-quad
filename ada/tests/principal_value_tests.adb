with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Quad.Generic_Gauss;
with Ricemath_Quad.Generic_Kronrod;
with Ricemath_Quad.Generic_Principal_Value;
with Ricemath_Quad.Generic_Qags;
with Ricemath_Quad.Long_Float_Helpers;
with Ricemath_Quad.Long_Float_Types;

package body Principal_Value_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   use Ricemath_Quad;
   package H renames Ricemath_Quad.Long_Float_Helpers;
   package Types renames Ricemath_Quad.Long_Float_Types;
   package Gauss is new Ricemath_Quad.Generic_Gauss (Long_Float, Types, H);
   package Kronrod is new
     Ricemath_Quad.Generic_Kronrod (Long_Float, Types, H, Gauss);
   package Qags_Pkg is new
     Ricemath_Quad.Generic_Qags (Long_Float, Types, H, Gauss, Kronrod);
   package Pv is new
     Ricemath_Quad.Generic_Principal_Value
       (Long_Float,
        Types,
        H,
        Gauss,
        Kronrod,
        Qags_Pkg);

   package Long_Float_IO is new Ada.Text_IO.Float_IO (Long_Float);

   Kind : Natural := 0; --  0 const, 1 pow, 2 exp, else rational
   Pow  : Long_Float := 0.0;

   function Integrand (X : Long_Float) return Long_Float;
   function Integrand (X : Long_Float) return Long_Float is
   begin
      if Kind = 0 then
         return 1.0;
      elsif Kind = 1 then
         return H.Powf (X, Pow);
      elsif Kind = 2 then
         return H.Exp (X);
      end if;
      return 1.0 / (1.0 + X * X);
   end Integrand;

   function Nan_Integrand (X : Long_Float) return Long_Float;
   function Nan_Integrand (X : Long_Float) return Long_Float is
      Zero : constant Long_Float := X - X;
   begin
      return Zero / Zero;
   end Nan_Integrand;

   function Num (Text : String) return Long_Float;
   function Num (Text : String) return Long_Float is
      N   : constant Number := Parse (Text);
      Inf : Long_Float := Long_Float'Last;
   begin
      Inf := Inf * 2.0;
      case N.Kind is
         when Finite            =>
            return N.Value;

         when Positive_Infinity =>
            return Inf;

         when Negative_Infinity =>
            return -Inf;

         when others            =>
            return Inf - Inf;
      end case;
   end Num;

   --  The rows of principal_value.tsv with the tolerance of the Rust test.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Valid, Invalid : Natural := 0;

      procedure Visit (Columns, Data : Row; Line : Positive);
      procedure Visit (Columns, Data : Row; Line : Positive) is
         pragma Unreferenced (Line);
         function F (Name : String) return String
         is (Field (Columns, Data, Name));
         Name : constant String := F ("kind");
         O    : constant Long_Float := Num (F ("o"));
         Opt  : constant Types.Options :=
           (Epsabs          => Num (F ("epsabs")),
            Epsrel          => Num (F ("epsrel")),
            Max_Evaluations => Default_Max_Evaluations);
         R    : Types.Outcome;
         Err  : Long_Float;
      begin
         Kind :=
           (if Name = "const"
            then 0
            elsif Name = "pow"
            then 1
            elsif Name = "exp"
            then 2
            else 3);
         Pow := Num (F ("n"));
         if F ("routine") = "cpv" then
            R :=
              Pv.Cauchy_Pv
                (Integrand'Unrestricted_Access,
                 Num (F ("a")),
                 Num (F ("b")),
                 Num (F ("c")),
                 Opt,
                 200);
         else
            R :=
              Pv.Cauchy_Pv_Infinite
                (Integrand'Unrestricted_Access, Num (F ("c")), Opt, 200);
         end if;
         if F ("expect") = "invalid" then
            Assert
              (not R.Ok and then R.Failure.Kind = Invalid_Input, "invalid");
            Invalid := Invalid + 1;
            return;
         end if;
         Assert (R.Ok, "row failed");
         Err := abs (R.Value.Value - O);
         Assert (R.Value.Result_Status = Converged, "status");
         Assert
           (Err
            <= 4.0 * Types.Tolerance (Opt, O) + 1.0e-12 * H.Fmax (abs O, 1.0),
            "value");
         Assert (R.Value.Abserr >= Err, "abserr below the error");
         Assert (R.Value.Evaluations > 0, "evaluations");
         Valid := Valid + 1;
      end Visit;
   begin
      Kind := 0;
      Assert
        (Read ("tests/fixtures/principal_value.tsv", Visit'Access) > 0,
         "no rows");
      Assert (Valid >= 30, "valid rows");
      Assert (Invalid = 5, "invalid rows");
   end Test_Replay;

   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Opts : constant Types.Options := Types.Default_Options;
      R    : Types.Outcome;
      Inf  : Long_Float := Long_Float'Last;
   begin
      Inf := Inf * 2.0;
      Kind := 0;
      R := Pv.Cauchy_Pv (Integrand'Unrestricted_Access, 0.0, 1.0, 0.0, Opts);
      Assert (not R.Ok and then R.Failure.Kind = Invalid_Input, "c = a");
      R := Pv.Cauchy_Pv (Integrand'Unrestricted_Access, 1.0, 0.0, 0.5, Opts);
      Assert (not R.Ok and then R.Failure.Kind = Invalid_Input, "a > b");
      R := Pv.Cauchy_Pv (Integrand'Unrestricted_Access, 0.0, Inf, 0.5, Opts);
      Assert (not R.Ok and then R.Failure.Kind = Invalid_Input, "b inf");
      R := Pv.Cauchy_Pv_Infinite (Integrand'Unrestricted_Access, Inf, Opts);
      Assert (not R.Ok and then R.Failure.Kind = Invalid_Input, "c inf");
      R :=
        Pv.Cauchy_Pv (Nan_Integrand'Unrestricted_Access, 0.0, 1.0, 0.5, Opts);
      Assert
        (not R.Ok and then R.Failure.Kind = Non_Finite_Value, "NaN integrand");
      R := Pv.Cauchy_Pv (Integrand'Unrestricted_Access, 0.0, 4.0, 1.0, Opts);
      Assert
        (R.Ok and then abs (R.Value.Value - H.Ln (3.0)) < 1.0e-8, "log 3");
   end Test_Invalid;

   function One (X : Long_Float) return Long_Float;
   function One (X : Long_Float) return Long_Float is
      pragma Unreferenced (X);
   begin
      return 1.0;
   end One;

   --  The example of docs/ada.md: the page shows the output of the call.
   procedure Test_Doc (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Doc (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R     : constant Types.Outcome :=
        Pv.Cauchy_Pv (One'Access, 0.0, 1.0, 0.25, Types.Default_Options);
      Image : String (1 .. 20);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Assert (R.Ok and then R.Value.Result_Status = Converged, "example");
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "docs/ada.md");
      Long_Float_IO.Put (Image, R.Value.Value, Aft => 9, Exp => 0);
      declare
         Want : constant String :=
           "Cauchy_Pv: "
           & Ada.Strings.Fixed.Trim (Image, Ada.Strings.Both)
           & " Converged";
      begin
         while not Ada.Text_IO.End_Of_File (File) loop
            if Ada.Text_IO.Get_Line (File) = Want then
               Found := True;
            end if;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "docs/ada.md does not show: " & Want);
      end;
   end Test_Doc;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Cauchy principal value");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "Replay principal_value.tsv");
      Register_Routine (T, Test_Invalid'Access, "Invalid input and edges");
      Register_Routine (T, Test_Doc'Access, "Example equals the page");
   end Register_Tests;
end Principal_Value_Tests;
