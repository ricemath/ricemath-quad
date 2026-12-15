package body Ricemath_Quad.Generic_Kronrod
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   function Name (P : Pair_Id) return String is
      Text : constant String := Natural'Image (Kronrod_Points (P));
   begin
      return "gk" & Text (Text'First + 1 .. Text'Last);
   end Name;

   type Values is array (0 .. 30) of Real;

   function Gauss_Kronrod
     (F : Gauss.Integrand; A, B : Real; P : Pair_Id) return Estimate_Result
   is
      T      : constant Generated_Tables.Pair :=
        Generated_Tables.Gauss_Kronrod (P);
      M      : constant Natural := T.Xgk'Length;
      Failed : Boolean := False;
      Fail_X : Real := 0.0;
      Fail_V : Real := 0.0;
      Fv1    : Values := [others => 0.0];
      Fv2    : Values := [others => 0.0];

      function Xgk (J : Natural) return Real
      is (Real (T.Xgk (T.Xgk'First + J)));
      function Wgk (J : Natural) return Real
      is (Real (T.Wgk (T.Wgk'First + J)));
      function Wg (J : Natural) return Real
      is (Real (T.Wg (T.Wg'First + J)));

      procedure Eval (X : Real; V : out Real);
      procedure Eval (X : Real; V : out Real) is
      begin
         V := 0.0;
         if not Failed then
            V := F (X);
            if not Floats.Is_Finite (V) then
               Failed := True;
               Fail_X := X;
               Fail_V := V;
            end if;
         end if;
      end Eval;

      Centr, Hlgth, Dhlgth, Fc : Real;
      Gauss_Sum, Kronrod_Sum   : Real;
      Resabs, Resasc, Reskh    : Real;
      Abserr, Ratio, Epmach50  : Real;
      Absc, Fval1, Fval2, Fsum : Real;

      --  One pair of nodes J: both values go to Fv1 and Fv2.
      procedure Node (J : Natural);
      procedure Node (J : Natural) is
      begin
         Absc := Hlgth * Xgk (J);
         Eval (Centr - Absc, Fval1);
         Eval (Centr + Absc, Fval2);
         Fv1 (J) := Fval1;
         Fv2 (J) := Fval2;
         Fsum := Fval1 + Fval2;
         Kronrod_Sum := Kronrod_Sum + Wgk (J) * Fsum;
         Resabs := Resabs + Wgk (J) * (abs Fval1 + abs Fval2);
      end Node;
   begin
      if not (Floats.Is_Finite (A) and then Floats.Is_Finite (B)) then
         return (Ok => False, Failure => Gauss.Limits_Error);
      elsif A = B then
         return (Ok => True, Value => (0.0, 0.0, 0.0, 0.0, 0));
      end if;
      Centr := Gauss.Midpoint (A, B);
      Hlgth := 0.5 * (B - A);
      Dhlgth := abs Hlgth;
      Eval (Centr, Fc);
      Gauss_Sum :=
        (if Gauss_Points (P) mod 2 = 1
         then Wg (T.Wg'Length - 1) * Fc
         else 0.0);
      Kronrod_Sum := Wgk (M - 1) * Fc;
      Resabs := abs Kronrod_Sum;
      for J in 0 .. (M - 3) / 2 loop
         Node (2 * J + 1);
         Gauss_Sum := Gauss_Sum + Wg (J) * Fsum;
      end loop;
      for J in 0 .. (M - 2) / 2 loop
         Node (2 * J);
      end loop;
      if Failed then
         return
           (Ok      => False,
            Failure =>
              (Kind => Non_Finite_Value, X => Fail_X, Value => Fail_V));
      end if;
      Reskh := Kronrod_Sum * 0.5;
      Resasc := Wgk (M - 1) * abs (Fc - Reskh);
      for J in 0 .. M - 2 loop
         Resasc :=
           Resasc + Wgk (J) * (abs (Fv1 (J) - Reskh) + abs (Fv2 (J) - Reskh));
      end loop;
      Resabs := Resabs * Dhlgth;
      Resasc := Resasc * Dhlgth;
      Abserr := abs ((Kronrod_Sum - Gauss_Sum) * Hlgth);
      if Resasc /= 0.0 and then Abserr /= 0.0 then
         Ratio := 200.0 * Abserr / Resasc;
         Abserr := Resasc * Floats.Fmin (1.0, Floats.Powf (Ratio, 1.5));
      end if;
      Epmach50 := Floats.Epsilon * 50.0;
      if Resabs > Floats.Min_Positive / Epmach50 then
         Abserr := Floats.Fmax (Epmach50 * Resabs, Abserr);
      end if;
      return
        (Ok    => True,
         Value =>
           (Result      => Kronrod_Sum * Hlgth,
            Abserr      => Abserr,
            Resabs      => Resabs,
            Resasc      => Resasc,
            Evaluations => Kronrod_Points (P)));
   end Gauss_Kronrod;
end Ricemath_Quad.Generic_Kronrod;
