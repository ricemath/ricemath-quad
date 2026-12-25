package body Ricemath_Quad.Generic_Principal_Value
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   use Types;

   Noise_Factor : constant Real := 1000.0;
   Inf          : Real := Real'Last;

   Bad_Finite : aliased constant String :=
     "cauchy_pv requires finite a, b and c";
   Bad_Order  : aliased constant String := "cauchy_pv requires a < b";
   Bad_Pole   : aliased constant String :=
     "the principal value does not exist when c equals a limit";
   Bad_C      : aliased constant String :=
     "cauchy_pv_infinite requires a finite c";

   function Noise_Level (Scale : Real) return Real
   is (Noise_Factor * Floats.Epsilon * Scale);

   function With_Floor
     (O : Options; Level : Real; Used, Per_Call : Natural) return Options;
   function With_Floor
     (O : Options; Level : Real; Used, Per_Call : Natural) return Options
   is
      R    : Options := O;
      Left : constant Natural :=
        (if O.Max_Evaluations > Used then O.Max_Evaluations - Used else 0);
   begin
      R.Epsabs := Floats.Fmax (O.Epsabs, Level);
      R.Max_Evaluations := Natural'Max (Left / Per_Call, 1);
      return R;
   end With_Floor;

   function Fail (Reason : String_Access) return Outcome;
   function Fail (Reason : String_Access) return Outcome
   is ((Ok => False, Failure => (Invalid_Input, Reason)));

   function Cauchy_Pv
     (F        : Gauss.Integrand;
      A, B, C  : Real;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome
   is
      Bad   : constant String_Access := Invalid_Options (Opts);
      Calls : Natural := 0;

      function Quotient (X : Real) return Real;
      function Quotient (X : Real) return Real
      is (F (X) / (X - C));

      function Difference_D (T : Real) return Real;
      D : Real;
      function Difference_D (T : Real) return Real is
      begin
         Calls := Calls + 2;
         return (F (C + T) - F (C - T)) / T;
      end Difference_D;

      FC, FL, FR   : Real;
      Scale, Level : Real;
      Sym, Rest    : Outcome;
      Total        : Integral;
      Lo, Hi       : Real;

      procedure Check
        (X, V : Real; Bad_Point : out Boolean; Out_1 : in out Outcome);
      procedure Check
        (X, V : Real; Bad_Point : out Boolean; Out_1 : in out Outcome) is
      begin
         Bad_Point := not Floats.Is_Finite (V);
         if Bad_Point then
            Out_1 := (Ok => False, Failure => (Non_Finite_Value, X, V));
         end if;
      end Check;

      Is_Bad : Boolean;
      Err    : Outcome;
   begin
      if Bad /= null then
         return Fail (Bad);
      elsif not Floats.Is_Finite (A)
        or else not Floats.Is_Finite (B)
        or else not Floats.Is_Finite (C)
      then
         return Fail (Bad_Finite'Access);
      elsif A >= B then
         return Fail (Bad_Order'Access);
      elsif C = A or else C = B then
         return Fail (Bad_Pole'Access);
      elsif C < A or else C > B then
         return
           Qags_Pkg.Qags (Quotient'Unrestricted_Access, A, B, Opts, Capacity);
      end if;
      D := Floats.Fmin (C - A, B - C);
      FC := F (C);
      FL := F (C - D);
      FR := F (C + D);
      Check (C, FC, Is_Bad, Err);
      if Is_Bad then
         return Err;
      end if;
      Check (C - D, FL, Is_Bad, Err);
      if Is_Bad then
         return Err;
      end if;
      Check (C + D, FR, Is_Bad, Err);
      if Is_Bad then
         return Err;
      end if;
      Scale := Floats.Fmax (Floats.Fmax (abs FC, abs FL), abs FR);
      Level := Noise_Level (Scale);
      Calls := 3;
      Sym :=
        Qags_Pkg.Qags
          (Difference_D'Unrestricted_Access,
           0.0,
           D,
           With_Floor (Opts, Level, 3, 2),
           Capacity);
      if not Sym.Ok then
         return Sym;
      end if;
      Total :=
        (Value         => Sym.Value.Value,
         Abserr        =>
           Sym.Value.Abserr
           + Level
           + Floats.Epsilon
             * Floats.Fmax (Floats.Fmax (abs A, abs B), abs C)
             * Scale
             / D,
         Evaluations   => Calls,
         Steps         => Sym.Value.Steps,
         Result_Status => Sym.Value.Result_Status);
      if C - D > A then
         Lo := A;
         Hi := C - D;
      elsif C + D < B then
         Lo := C + D;
         Hi := B;
      else
         return (Ok => True, Value => Total);
      end if;
      Rest :=
        Qags_Pkg.Qags
          (Quotient'Unrestricted_Access,
           Lo,
           Hi,
           With_Floor (Opts, 0.0, Total.Evaluations, 1),
           Capacity);
      if not Rest.Ok then
         return Rest;
      end if;
      Total.Value := Total.Value + Rest.Value.Value;
      Total.Abserr := Total.Abserr + Rest.Value.Abserr;
      Total.Evaluations := Total.Evaluations + Rest.Value.Evaluations;
      Total.Steps := Total.Steps + Rest.Value.Steps;
      if Total.Result_Status = Converged then
         Total.Result_Status := Rest.Value.Result_Status;
      end if;
      return (Ok => True, Value => Total);
   end Cauchy_Pv;

   function Cauchy_Pv_Infinite
     (F        : Gauss.Integrand;
      C        : Real;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome
   is
      Bad : constant String_Access := Invalid_Options (Opts);
      FC  : Real;

      function Difference (T : Real) return Real;
      function Difference (T : Real) return Real
      is ((F (C + T) - F (C - T)) / T);

      Level : Real;
      R     : Outcome;
   begin
      if Bad /= null then
         return Fail (Bad);
      elsif not Floats.Is_Finite (C) then
         return Fail (Bad_C'Access);
      end if;
      FC := F (C);
      if not Floats.Is_Finite (FC) then
         return (Ok => False, Failure => (Non_Finite_Value, C, FC));
      end if;
      Level := Noise_Level (abs FC);
      R :=
        Qags_Pkg.Qagi
          (Difference'Unrestricted_Access,
           0.0,
           Inf,
           With_Floor (Opts, Level, 1, 2),
           Capacity);
      if not R.Ok then
         return R;
      end if;
      R.Value.Abserr := R.Value.Abserr + Level;
      R.Value.Evaluations := 2 * R.Value.Evaluations + 1;
      return R;
   end Cauchy_Pv_Infinite;
begin
   Inf := Inf * 2.0;
end Ricemath_Quad.Generic_Principal_Value;
