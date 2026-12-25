with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Gauss;
with Ricemath_Quad.Generic_Types;

--  Port of triangle_sym2, tetrahedron_sym2, triangle_gauss and
--  tetrahedron_gauss of src/cubature.rs: rules on a triangle and a
--  tetrahedron.

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
   with package Gauss is new Ricemath_Quad.Generic_Gauss (Real, Types, Floats);
package Ricemath_Quad.Generic_Simplex with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   type Point is array (Positive range <>) of Real;

   --  The function of the coordinates; it gets 2 values (triangle) or 3
   --  values (tetrahedron).
   type Integrand is not null access function (X : Point) return Real;

   --  The corners: row I holds corner I. 3 rows of 2 values or 4 rows of 3.
   type Corners is array (Positive range <>, Positive range <>) of Real;

   --  Degree 2 rule on a triangle: the middle of each edge, equal weights.
   --  Units: the value has the units of F times area.
   --  Errors: Invalid_Input when the corners are not 3 by 2 or are not
   --  finite; Non_Finite_Value when F returns NaN or an infinite value.
   function Triangle_Sym2
     (F : Integrand; V : Corners) return Gauss.Value_Result;

   --  Degree 2 rule on a tetrahedron: four points with the weights
   --  (1 - 3 s, s, s, s), s = (5 - sqrt 5) / 20. Corners are 4 by 3.
   --  Errors: as Triangle_Sym2.
   function Tetrahedron_Sym2
     (F : Integrand; V : Corners) return Gauss.Value_Result;

   --  Gauss-Legendre rule of the given order mapped onto a triangle.
   --  Errors: as Triangle_Sym2, and Invalid_Input when Order has no table.
   function Triangle_Gauss
     (F : Integrand; V : Corners; Order : Natural) return Gauss.Value_Result;

   --  Gauss-Legendre rule of the given order mapped onto a tetrahedron.
   --  Errors: as Triangle_Gauss.
   function Tetrahedron_Gauss
     (F : Integrand; V : Corners; Order : Natural) return Gauss.Value_Result;
end Ricemath_Quad.Generic_Simplex;
