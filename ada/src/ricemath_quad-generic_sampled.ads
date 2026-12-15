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

   --  Integrates equally spaced samples: sum dx * (y(i) + y(i+1)) / 2.
   --  Units: Dx is in coordinate units; the value has sample units times
   --  coordinate units. Zero and negative Dx are allowed; one sample gives 0.
   --  Errors: Invalid_Input for empty samples, a non-finite sample or a
   --  non-finite Dx.
   function Trapezoid (Y : Real_Array; Dx : Real) return Sample_Result;

   --  Integrates samples at given coordinates:
   --  sum (x(i+1) - x(i)) * (y(i) + y(i+1)) / 2. The coordinates keep their
   --  order. Units: X in coordinate units; the value has sample units times
   --  coordinate units. One pair gives 0.
   --  Errors: Invalid_Input for slices of unequal length, empty slices, or a
   --  non-finite coordinate or sample. The length is checked first.
   function Trapezoid_X (X, Y : Real_Array) return Sample_Result;

   --  Integrates equally spaced samples with Simpson's rule: panels of three
   --  samples give sum (y0 + 4 y1 + y2) * dx / 3. An even count adds the
   --  scipy 1.16.3 correction for the last interval
   --  5 dx / 12 y(n) + 2 dx / 3 y(n-1) - dx / 12 y(n-2). Fewer than three
   --  samples use the trapezoid rule. Units as for Trapezoid.
   --  Errors: Invalid_Input as for Trapezoid.
   function Simpson (Y : Real_Array; Dx : Real) return Sample_Result;
end Ricemath_Quad.Generic_Sampled;
