with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Types;

--  Port of cubature of src/cubature.rs: adaptive integral over a box of 2 to
--  8 dimensions with the pair of degree 7 and 5 of Genz and Malik.

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
package Ricemath_Quad.Generic_Cubature with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   type Point is array (Positive range <>) of Real;

   --  The function of the coordinates; it gets one value for each dimension.
   type Integrand is not null access function (X : Point) return Real;

   --  Integrates F over the box from Lower to Upper (counted from 1, 2 to 8
   --  entries each). Formula: apply the pair to the box with the largest
   --  error estimate, split it along the axis with the largest fourth
   --  difference, and stop when the sum of the estimates |I7 - I5| is at
   --  most max (epsabs, epsrel * |V|). A limit may be infinite; a reversed
   --  pair of limits gives the negative value. Capacity is the number of
   --  boxes (Rust: the length of the slice of CubBox).
   --  Units: the value has the units of F times the volume of the box.
   --  Errors: Invalid_Input for bad options, lengths that differ or are not 2
   --  to 8, a NaN limit, Capacity below 1, or Max_Evaluations below one rule
   --  application; Non_Finite_Value when F is not finite. The status is
   --  Converged, Subdivision_Limit or Evaluation_Limit.
   function Cubature
     (F        : Integrand;
      Lower    : Point;
      Upper    : Point;
      Opts     : Types.Options;
      Capacity : Natural := 200) return Types.Outcome;
end Ricemath_Quad.Generic_Cubature;
