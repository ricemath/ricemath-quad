with Ada.Text_IO;
with Ricemath_Quad.Generated_Tables;
with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Gauss;
with Ricemath_Quad.Generic_Kronrod;
with Ricemath_Quad.Generic_Qag;
with Ricemath_Quad.Long_Float_Types;

procedure Quad_Example is
   subtype Real is Long_Float;
   package Types renames Ricemath_Quad.Long_Float_Types;
   package Floats is new Ricemath_Quad.Generic_Floats (Real);
   package Gauss is new Ricemath_Quad.Generic_Gauss (Real, Types, Floats);
   package Kronrod is new
     Ricemath_Quad.Generic_Kronrod (Real, Types, Floats, Gauss);
   package Qag is new
     Ricemath_Quad.Generic_Qag (Real, Types, Floats, Gauss, Kronrod);

   function Square (X : Real) return Real
   is (X * X);
   function Broken (X : Real) return Real
   is (Real'Last * (2.0 + abs X));

   Outcome : Types.Outcome;
   Rule    : Gauss.Value_Result;
begin
   Outcome :=
     Qag.Qag
       (Square'Access,
        0.0,
        3.0,
        Ricemath_Quad.Generated_Tables.Gk21,
        Types.Default_Options);
   Ada.Text_IO.Put_Line
     ("qag: "
      & Types.Image (Outcome.Value.Value)
      & " "
      & Ricemath_Quad.Status'Image (Outcome.Value.Result_Status)
      & " evaluations"
      & Natural'Image (Outcome.Value.Evaluations));
   Rule := Gauss.Gauss_Legendre (Broken'Access, 0.0, 1.0, 5);
   if not Rule.Ok then
      Ada.Text_IO.Put_Line ("error: " & Types.Message (Rule.Failure));
   end if;
end Quad_Example;
