with Ricemath_Quad.Generated_Tables;
with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Gauss;
with Ricemath_Quad.Generic_Types;

--  Port of src/kronrod.rs.

generic
   type Real is digits <>;
   with package Types is new Ricemath_Quad.Generic_Types (Real);
   with package Floats is new Ricemath_Quad.Generic_Floats (Real);
   with package Gauss is new Ricemath_Quad.Generic_Gauss (Real, Types, Floats);
package Ricemath_Quad.Generic_Kronrod with
    SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   subtype Pair_Id is Generated_Tables.Pair_Id;
   use type Generated_Tables.Pair_Id;

   --  The QUADPACK key of the pair (1 to 6). Units: none. Errors: none.
   function Key (P : Pair_Id) return Positive
   is (Pair_Id'Pos (P) + 1);

   --  The points of the Gauss rule: 5 * key, plus 2 for Gk15.
   function Gauss_Points (P : Pair_Id) return Positive
   is (5 * Key (P) + (if P = Generated_Tables.Gk15 then 2 else 0));

   --  The points of the Kronrod rule: 2 * Gauss_Points + 1. It is the number
   --  of calls of the integrand.
   function Kronrod_Points (P : Pair_Id) return Positive
   is (2 * Gauss_Points (P) + 1);

   --  The fixture name of the pair: "gk15" to "gk61".
   function Name (P : Pair_Id) return String;

   type Rule_Estimate is record
      Result      : Real;
      Abserr      : Real;
      Resabs      : Real;
      Resasc      : Real;
      Evaluations : Natural;
   end record;

   type Estimate_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Rule_Estimate;

         when False =>
            Failure : Types.Error;
      end case;
   end record;

   --  Applies one Gauss-Kronrod pair to F on [A, B] (QUADPACK dqk15 to
   --  dqk61). Formula: result = hlgth * sum (wgk * f) over the Kronrod
   --  nodes, abserr = |(kronrod_sum - gauss_sum) * hlgth|; when resasc and
   --  abserr are not 0, abserr = resasc * min (1, (200 * abserr / resasc)
   --  ** 1.5); when resabs > uflow / (50 * epmach), abserr = max
   --  (50 * epmach * resabs, abserr).
   --  Units: A and B are in the units of x; result and abserr have the units
   --  of f times x.
   --  Errors: Invalid_Input when a limit is not finite; Non_Finite_Value
   --  when F returns NaN or an infinite value. A = B gives zeros and does
   --  not call F.
   function Gauss_Kronrod
     (F : Gauss.Integrand; A, B : Real; P : Pair_Id) return Estimate_Result;
end Ricemath_Quad.Generic_Kronrod;
