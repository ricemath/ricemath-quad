with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Suites;
with Interfaces;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with AUnit.Test_Fixtures;
with Ricemath_Quad;

procedure Run_Tests with SPARK_Mode => Off is
   --  AUnit allocates its suite and reports test failures.
   package Single is new Ricemath_Quad.Numerics (Float);
   package Double is new Ricemath_Quad.Numerics (Long_Float);
   package API_Tests is
      type Fixture is new AUnit.Test_Fixtures.Test_Fixture with null record;
      procedure Check_API (Test : in out Fixture);
   end API_Tests;
   package body API_Tests is
      generic
         type Real is digits <>;
         with package Quad is new Ricemath_Quad.Numerics (Real);
      procedure Check_Type;
      procedure Check_Type is
         use Quad;
         package K renames Ricemath_Quad;
         use type Status;
         use AUnit.Assertions;
         use type Interfaces.Unsigned_32;
         function To_Float is new
           Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
         Opt      : constant Options := Default_Options;
         C64      : constant Long_Float :=
           (if Real'Machine_Mantissa = 53 then 1.49E-8 else 3.45E-4);
         Actual   : constant Real_Array :=
           [Zero,
            One,
            Half,
            Epsilon,
            Min_Positive,
            Max,
            Opt.Epsabs,
            Opt.Epsrel];
         Expected : constant Real_Array :=
           [0.0,
            1.0,
            0.5,
            2.0**(1 - Real'Machine_Mantissa),
            2.0**(Real'Machine_Emin - 1),
            Real'Last,
            Real (C64),
            Real (C64)];
         procedure Text (X, Value : Real; Expected : String);
         procedure Text (X, Value : Real; Expected : String) is
         begin
            Assert
              (Display ((Non_Finite_Value, 0, X, Value))
               = "the integrand returned " & Expected,
               Expected);
         end Text;
      begin
         Assert
           (Ricemath_Quad.Version = Ada.Command_Line.Argument (1),
            "Version equals Cargo.toml");
         Assert
           (Display ((Invalid_Input, 1, "x")) = "invalid input: x",
            "invalid input text");
         Assert
           (Display ((Invalid_Input, 0, "")) = "invalid input: ",
            "empty reason text");
         Text (1.0, Infinity, "inf at x = 1");
         Text (-0.0, -Infinity, "-inf at x = -0");
         Text (1.0, Real (To_Float (16#7FC0_0000#)), "NaN at x = 1");
         Text (-1.25, Infinity, "inf at x = -1.25");
         Text (0.00001, Infinity, "inf at x = 0.00001");
         Text (1.0E20, Infinity, "inf at x = 100000000000000000000");
         Assert (Actual = Expected, "Rust float constants and defaults");
         Assert
           (Infinity > Max and Opt.Max_Evaluations = 100_000,
            "infinity and budget");
         Assert (Mantissa_Digits = Real'Machine_Mantissa, "mantissa");
         for S in Status loop
            Assert
              (K.Ier (S)
               = (if S = K.Evaluation_Limit then 1 else Status'Pos (S)),
               "status code");
         end loop;
         for P of All_Pairs loop
            Assert
              (K.Kronrod_Points (P) = 2 * K.Gauss_Points (P) + 1,
               "pair points");
         end loop;
      end Check_Type;

      procedure Check_API (Test : in out Fixture) is
         pragma Unreferenced (Test);
         procedure Check_Float is new Check_Type (Float, Single);
         procedure Check_Long is new Check_Type (Long_Float, Double);
      begin
         Check_Float;
         Check_Long;
      end Check_API;
   end API_Tests;
   package Caller is new AUnit.Test_Caller (API_Tests.Fixture);
   function Suite return AUnit.Test_Suites.Access_Test_Suite;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test
        (Caller.Create
           ("Given Rust API when Ada is read then values agree",
            API_Tests.Check_API'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
