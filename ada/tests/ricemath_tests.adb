with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Quad;
with Ricemath_Quad.Float_Types;
with Ricemath_Quad.Long_Float_Types;
with Ada.Text_IO;
with Doc_Tests;
with Quad_Tests;
with Oscillating_Tests;
with Qagp_Tests;
with Simplex_Tests;
with Cubature_Tests;
with Principal_Value_Tests;
with Sampled_Tests;
with Tables_Tests;
with Test_Support;

package body Ricemath_Tests is
   use AUnit.Assertions;
   use Ricemath_Quad;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Case_Type);

   Reason : aliased constant String := "the limits must be finite";
   Arg    : aliased constant String := "a";
   Huge   : Long_Float := 1.0;

   procedure Check (Got, Want : Natural; Msg : String);
   pragma No_Inline (Check);

   procedure Check (Got, Want : Natural; Msg : String) is
   begin
      Assert (Got = Want, Msg);
   end Check;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class);
   function Cargo_Version return String;

   --  Reads the version line of Cargo.toml (path from the project root).
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if L'Length > 11 and then L (L'First .. L'First + 9) = "version = "
            then
               Ada.Text_IO.Close (File);
               return L (L'First + 11 .. L'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Inf : Long_Float;
   begin
      Huge := Long_Float'Last;
      Inf := Huge * 2.0;
      Assert
        (Ricemath_Quad.Long_Float_Types.Message
           ((Kind => Invalid_Input, Reason => Reason'Access))
         = "invalid input: the limits must be finite",
         "invalid input");
      Assert
        (Ricemath_Quad.Long_Float_Types.Message
           ((Kind => Non_Finite_Value, X => 0.5, Value => Inf))
         = "the integrand returned inf at x = 0.5",
         "inf");
      Assert
        (Ricemath_Quad.Long_Float_Types.Message
           ((Kind => Non_Finite_Value, X => -1.25e-7, Value => 1.0e21))
         = "the integrand returned 1000000000000000000000 at x = "
           & "-0.000000125",
         "plain notation");
      Assert
        (Ricemath_Quad.Float_Types.Message
           ((Kind => Non_Finite_Value, X => 0.1, Value => 3.0))
         = "the integrand returned 3 at x = 0.1",
         "float shortest");
      Assert
        (Ricemath_Quad.Long_Float_Types.Message
           ((Kind => Non_Finite_Value, X => 0.1, Value => 123.456))
         = "the integrand returned 123.456 at x = 0.1",
         "decimal");
      Assert
        (Ricemath_Quad.Message
           ((Kind     => Length_Mismatch,
             Argument => Arg'Access,
             Expected => 3,
             Found    => 2))
         = "a: expected 3 lanes, found 2",
         "length mismatch");
      Assert
        (Ricemath_Quad.Message ((Kind => Sample_Layout, Len => 7, Series => 2))
         = "cannot divide 7 samples into 2 series",
         "sample layout");
   end Test_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function D return Ricemath_Quad.Long_Float_Types.Options
      renames Ricemath_Quad.Long_Float_Types.Default_Options;
      function F return Ricemath_Quad.Float_Types.Options
      renames Ricemath_Quad.Float_Types.Default_Options;
   begin
      Check (Batch_Chunk, 64, "Batch_Chunk");
      Check (Default_Capacity, 50, "capacity");
      Check (Gauss_Legendre_Orders'Length, 27, "orders");
      Check (Gauss_Legendre_Orders (27), 128, "last order");
      Assert (D.Epsabs = 1.49e-8, "double epsabs");
      Assert (D.Epsrel = 1.49e-8, "double epsrel");
      Assert (F.Epsabs = Float (3.45e-4 * 1.0), "single tolerance");
      Check (D.Max_Evaluations, 100_000, "double max evaluations");
      Check (F.Max_Evaluations, 100_000, "single max evaluations");
      Check (Ier (Evaluation_Limit), 1, "ier 1");
      Check (Ier (Divergent), 5, "ier 5");
   end Test_Constants;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Quad");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Support.Run'Access, "Fixture and float support");
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Texts'Access, "Error texts");
      Register_Routine (T, Test_Constants'Access, "Constants");
   end Register_Tests;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      pragma Warnings (Off, "anonymous access type allocator");
   begin
      S.Add_Test (new Case_Type);
      S.Add_Test (new Tables_Tests.Case_Type);
      S.Add_Test (new Doc_Tests.Case_Type);
      S.Add_Test (new Quad_Tests.Case_Type);
      S.Add_Test (new Sampled_Tests.Case_Type);
      S.Add_Test (new Oscillating_Tests.Case_Type);
      S.Add_Test (new Simplex_Tests.Case_Type);
      S.Add_Test (new Cubature_Tests.Case_Type);
      S.Add_Test (new Qagp_Tests.Case_Type);
      S.Add_Test (new Principal_Value_Tests.Case_Type);
      return S;
   end Suite;
end Ricemath_Tests;
