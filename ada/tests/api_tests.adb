with Interfaces;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Ricemath_Quad;
with Ricemath_Quad_Float;
with Ricemath_Quad_Long_Float;

package body API_Tests is
   generic
      type Real is digits <>;
      with package Quad is new Ricemath_Quad (Real);
   procedure Check_Type;
   procedure Check_Type is
      use Quad;
      use type Status;
      use AUnit.Assertions;
      use type Interfaces.Unsigned_32;
      function To_Float is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
      Opt   : constant Options := Default_Options;
      C64   : constant Long_Float :=
        (if Real'Machine_Mantissa = 53 then 1.49E-8 else 3.45E-4);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
      procedure Equal (Actual, Expected : Real; Message : String);
      procedure Equal (Actual, Expected : Real; Message : String) is
      begin
         Assert (Actual = Expected, Message);
      end Equal;
      procedure Text (X, Value : Real; Expected : String);
      procedure Text (X, Value : Real; Expected : String) is
      begin
         Assert
           (Display ((Non_Finite_Value, 0, X, Value))
            = "the integrand returned " & Expected,
            Expected);
      end Text;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         if Ada.Text_IO.Get_Line (File) = "version = """ & Version & """" then
            Found := True;
         end if;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version equals Cargo.toml");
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
      Equal (Zero, 0.0, "zero");
      Equal (One, 1.0, "one");
      Equal (Half, 0.5, "half");
      Equal (Epsilon, 2.0**(1 - Real'Machine_Mantissa), "epsilon");
      Equal (Min_Positive, 2.0**(Real'Machine_Emin - 1), "normal min");
      Equal (Max, Real'Last, "max");
      Assert (Infinity > Max, "infinity");
      Assert (Mantissa_Digits = Real'Machine_Mantissa, "mantissa");
      Equal (Opt.Epsabs, Real (C64), "absolute tolerance");
      Equal (Opt.Epsrel, Real (C64), "relative tolerance");
      Assert (Opt.Max_Evaluations = 100_000, "evaluation budget");
      for S in Status loop
         Assert
           (Ier (S) = (if S = Evaluation_Limit then 1 else Status'Pos (S)),
            "status code");
      end loop;
      for P of All_Pairs loop
         Assert (Kronrod_Points (P) = 2 * Gauss_Points (P) + 1, "pair points");
      end loop;
   end Check_Type;

   procedure Check_API (Test : in out Fixture) is
      pragma Unreferenced (Test);
      procedure Check_Float is new Check_Type (Float, Ricemath_Quad_Float);
      procedure Check_Long is new
        Check_Type (Long_Float, Ricemath_Quad_Long_Float);
   begin
      Check_Float;
      Check_Long;
   end Check_API;
end API_Tests;
