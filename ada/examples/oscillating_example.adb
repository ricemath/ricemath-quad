with Ada.Text_IO;
with Ricemath_Quad.Generic_Filon;
with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Ooura;
with Ricemath_Quad.Long_Float_Types;

procedure Oscillating_Example is
   subtype Real is Long_Float;
   package Types renames Ricemath_Quad.Long_Float_Types;
   package Floats is new Ricemath_Quad.Generic_Floats (Real);
   package Ooura is new Ricemath_Quad.Generic_Ooura (Real, Types, Floats);
   package Filon is new Ricemath_Quad.Generic_Filon (Real, Types, Floats);

   function Inverse (X : Real) return Real
   is (1.0 / X);
   function Lorentz (X : Real) return Real
   is (1.0 / (1.0 + X * X));
   function Ramp (X : Real) return Real
   is (X);
   function One (X : Real) return Real
   is (1.0 + 0.0 * X);

   Opts : constant Types.Options := Types.Default_Options;
   S    : constant Types.Outcome :=
     Ooura.Ooura_Sin (Inverse'Access, 1.0, Opts);
   C    : constant Types.Outcome :=
     Ooura.Ooura_Cos (Lorentz'Access, 1.0, Opts);
   FS   : constant Types.Outcome :=
     Filon.Filon_Sin (Ramp'Access, 0.0, 1.0, 10.0, Opts);
   FC   : constant Types.Outcome :=
     Filon.Filon_Cos (One'Access, 0.0, 1.0, 100.0, Opts);
   Bad  : constant Types.Outcome :=
     Ooura.Ooura_Sin (Inverse'Access, 0.0, Opts);
begin
   if S.Ok and then C.Ok and then FS.Ok and then FC.Ok then
      Ada.Text_IO.Put_Line ("ooura_sin: " & Types.Image (S.Value.Value));
      Ada.Text_IO.Put_Line ("ooura_cos: " & Types.Image (C.Value.Value));
      Ada.Text_IO.Put_Line ("filon_sin: " & Types.Image (FS.Value.Value));
      Ada.Text_IO.Put_Line ("filon_cos: " & Types.Image (FC.Value.Value));
   end if;
   if not Bad.Ok then
      Ada.Text_IO.Put_Line ("error: " & Types.Message (Bad.Failure));
   end if;
end Oscillating_Example;
