package Ricemath_Quad_Kinds
  with SPARK_Mode => On
is
   type Status is
     (Converged,
      Subdivision_Limit,
      Roundoff,
      Bad_Integrand,
      No_Convergence,
      Divergent,
      Evaluation_Limit);
   type Pair is (Gk15, Gk21, Gk31, Gk41, Gk51, Gk61);
   function Ier (Value : Status) return Natural
   is (if Value = Evaluation_Limit then 1 else Status'Pos (Value));
   function Key (Value : Pair) return Positive
   is (Pair'Pos (Value) + 1);
   function Gauss_Points (Value : Pair) return Positive
   is (5 * Key (Value) + (if Value = Gk15 then 2 else 0));
   function Kronrod_Points (Value : Pair) return Positive
   is (2 * Gauss_Points (Value) + 1);
end Ricemath_Quad_Kinds;
