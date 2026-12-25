with Ada.Text_IO;
with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Sampled;
with Ricemath_Quad.Long_Float_Types;

procedure Sampled_Example is
   subtype Real is Long_Float;
   package Types renames Ricemath_Quad.Long_Float_Types;
   package Floats is new Ricemath_Quad.Generic_Floats (Real);
   package Sampled is new
     Ricemath_Quad.Generic_Sampled (Real, Types, Floats);
   use Sampled;

   Area : constant Uncertain_Result :=
     Trapezoid_X_U ([0.0, 1.0, 3.0], [1.0, 2.0, 4.0], [0.1, 0.1, 0.1]);
   Bad  : constant Sample_Result :=
     Simpson_X ([0.0, 1.0, 1.0], [1.0, 1.0, 1.0]);
begin
   if Area.Ok then
      Ada.Text_IO.Put_Line
        ("trapezoid_x_u: "
         & Types.Image (Area.Value)
         & " "
         & Types.Image (Area.Uncertainty));
   end if;
   if not Bad.Ok then
      Ada.Text_IO.Put_Line ("error: " & Types.Message (Bad.Failure));
   end if;
end Sampled_Example;
