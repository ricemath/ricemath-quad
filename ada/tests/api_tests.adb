with Interfaces;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Quad;
with Ricemath_Quad_Float;
with Ricemath_Quad_Long_Float;

package body API_Tests is
   procedure Check_API (Test : in out Fixture) is
      pragma Unreferenced (Test);
      use AUnit.Assertions;
      use type Interfaces.Unsigned_32;
      generic
         type Real is digits <>;
         with package Quad is new Ricemath_Quad (Real);
      procedure Check_Type;
      procedure Check_Type is
         use Quad;
         Bad       : constant Error :=
           (Kind => Invalid_Input, Reason_Length => 1, Reason => "x");
         Nonfinite : constant Error :=
           (Kind          => Non_Finite_Value,
            Reason_Length => 0,
            X             => 1.0,
            Value         => Infinity);
         Opt       : constant Options := Default_Options;
         C64       : constant Long_Float :=
           (if Real'Machine_Mantissa = 53 then 1.49E-8 else 3.45E-4);
         File      : Ada.Text_IO.File_Type;
         Found     : Boolean := False;
         procedure Equal (Actual, Expected : Real; Message : String);
         procedure Equal (Actual, Expected : Real; Message : String) is
         begin
            Assert (Actual = Expected, Message);
         end Equal;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
         while not Ada.Text_IO.End_Of_File (File) loop
            if Ada.Text_IO.Get_Line (File) = "version = """ & Version & """"
            then
               Found := True;
            end if;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Found, "Version equals Cargo.toml");
         Assert (Display (Bad) = "invalid input: x", "invalid input text");
         Assert
           (Display (Nonfinite) = "the integrand returned inf at x = 1",
            "infinity text");
         Equal (Zero, 0.0, "zero");
         Equal (One, 1.0, "one");
         Equal (Half, 0.5, "half");
         Assert (Epsilon = 2.0**(1 - Real'Machine_Mantissa), "epsilon");
         Assert (Min_Positive = 2.0**(Real'Machine_Emin - 1), "normal min");
         Assert (Max = Real'Last and Infinity > Max, "max and infinity");
         Assert (Mantissa_Digits = Real'Machine_Mantissa, "mantissa");
         Assert
           (Opt.Epsabs = Real (C64)
            and Opt.Epsrel = Real (C64)
            and Opt.Max_Evaluations = 100_000,
            "default options");
         Assert
           (Ier (Evaluation_Limit) = 1 and Ier (Divergent) = 5,
            "status codes");
      end Check_Type;
      procedure Check_Float is new Check_Type (Float, Ricemath_Quad_Float);
      procedure Check_Long is new
        Check_Type (Long_Float, Ricemath_Quad_Long_Float);
   begin
      Check_Float;
      Check_Long;
   end Check_API;
end API_Tests;
