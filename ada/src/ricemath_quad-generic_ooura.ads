with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Types;

--  Port of src/ooura.rs (double exponential rule of Ooura for Fourier-type
--  integrals over [0, infinity)).

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
package Ricemath_Quad.Generic_Ooura with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   type Integrand is not null access function (X : Real) return Real;

   --  Integral of F (x) sin (Omega x) from 0 to infinity. Omega is in
   --  radians per unit of x and must be finite and above 0. The result and
   --  Epsabs have units of F times x; Epsrel has none. F must be finite at
   --  every node and tend to 0 for large x.
   --  Errors: Invalid_Input (Omega or options); Non_Finite_Value.
   --  Status: Converged, No_Convergence after 8 levels, Bad_Integrand,
   --  or Evaluation_Limit.
   function Ooura_Sin
     (F : Integrand; Omega : Real; Opts : Types.Options)
      return Types.Outcome;

   --  Integral of F (x) cos (Omega x) from 0 to infinity; as Ooura_Sin.
   function Ooura_Cos
     (F : Integrand; Omega : Real; Opts : Types.Options)
      return Types.Outcome;
end Ricemath_Quad.Generic_Ooura;
