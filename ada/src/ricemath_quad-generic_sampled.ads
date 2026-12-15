with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Types;

--  Port of src/sampled.rs.

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
package Ricemath_Quad.Generic_Sampled with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   type Real_Array is array (Positive range <>) of Real;

   --  A value or an error, never an exception.
   type Sample_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real;

         when False =>
            Failure : Types.Error;
      end case;
   end record;

   --  Formula: sum dx * (y(i) + y(i+1)) / 2. Units: Dx in coordinate units;
   --  value in sample units times coordinate units. One sample gives 0.
   --  Errors: Invalid_Input for no samples, or a non-finite sample or Dx.
   function Trapezoid (Y : Real_Array; Dx : Real) return Sample_Result;

   --  Formula: sum (x(i+1) - x(i)) * (y(i) + y(i+1)) / 2. Units as above.
   --  Errors: Invalid_Input for unequal lengths (checked first), no samples,
   --  or a non-finite coordinate or sample.
   function Trapezoid_X (X, Y : Real_Array) return Sample_Result;

   --  Formula: sum (y0 + 4 y1 + y2) dx / 3; an even count adds
   --  5 dx / 12 y(n) + 2 dx / 3 y(n-1) - dx / 12 y(n-2) (scipy 1.16.3).
   --  Fewer than three samples use Trapezoid. Units as for Trapezoid.
   --  Errors: Invalid_Input as for Trapezoid.
   function Simpson (Y : Real_Array; Dx : Real) return Sample_Result;
end Ricemath_Quad.Generic_Sampled;
