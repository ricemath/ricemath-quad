with Ada.Numerics.Generic_Elementary_Functions;

generic
   type Real is digits <>;
package Ricemath_Quad.Generic_Floats with
    SPARK_Mode => Off --  Native floating point math is not proved in SPARK.
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Epsilon      : constant Real := Real'Model_Epsilon;
   Min_Positive : constant Real := Real'Model_Small;
   Max_Value    : constant Real := Real'Last;
   function Sqrt (X : Real) return Real renames Math.Sqrt;
   function Exp (X : Real) return Real renames Math.Exp;
   function Ln (X : Real) return Real renames Math.Log;
   function Sin (X : Real) return Real renames Math.Sin;
   function Cos (X : Real) return Real renames Math.Cos;
   function Sinh (X : Real) return Real renames Math.Sinh;
   function Cosh (X : Real) return Real renames Math.Cosh;
   function Tanh (X : Real) return Real renames Math.Tanh;
   function Floor (X : Real) return Real
   is (Real'Floor (X));
   function Ceil (X : Real) return Real
   is (Real'Ceiling (X));
   function Copy_Sign (X, Y : Real) return Real
   is (Real'Copy_Sign (X, Y));
   function Is_Nan (X : Real) return Boolean
   is (X /= X);
   function Is_Finite (X : Real) return Boolean
   is (abs X <= Real'Last);
   function Fmin (X, Y : Real) return Real
   is (if X < Y or else Is_Nan (Y) then X else Y);
   function Fmax (X, Y : Real) return Real
   is (if X > Y or else Is_Nan (Y) then X else Y);
   function Powf (X, Y : Real) return Real renames Math."**";
   function Exp_M1 (X : Real) return Real;
   function Ln_1p (X : Real) return Real;
end Ricemath_Quad.Generic_Floats;
