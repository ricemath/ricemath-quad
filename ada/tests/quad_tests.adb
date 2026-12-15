with Ada.Numerics;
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

   Pi_Over_4 : constant Long_Float := 0.785398163397448309615660845819875721;
   pragma Unreferenced (Pi_Over_4);

   --  The fixture integrands of tools/oracle/problems.py (float64 code).
   function Catalog
     (Family : String; P0, P1, X : Long_Float) return Long_Float;
   function Catalog
     (Family : String; P0, P1, X : Long_Float) return Long_Float is
   begin
      if Family = "power" then
         return (if P0 = 0.0 then 1.0 else H.Powf (X, P0));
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
         return H.Exp (-(((X - P0) / P1) ** 2));
      elsif Family = "sqrtends" then
         return H.Sqrt (X * (1.0 - X));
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
      else
         return Tail (Family, P0, X);
      end if;
   end Catalog;
begin
   null;
end Quad_Tests;
