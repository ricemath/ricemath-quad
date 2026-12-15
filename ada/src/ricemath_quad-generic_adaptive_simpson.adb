package body Ricemath_Quad.Generic_Adaptive_Simpson
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   use Types;

   type Panel is record
      A, B, Fa, Fm, Fb, Value, Tol : Real;
      Depth                        : Natural;
   end record;

   type Panel_Stack is array (0 .. 49) of Panel;

   Limits_Reason : aliased constant String := "the limits must be finite";

   function Simpson (A, B, Fa, Fm, Fb : Real) return Real
   is ((B - A) / 6.0 * (Fa + 4.0 * Fm + Fb));

   function Mid (A, B : Real) return Real
   is (0.5 * A + 0.5 * B);

   --  The result when the evaluation budget ends the run.
   function Budget_Result
     (Result   : Integral;
      Previous : Integral;
      Have     : Boolean;
      Current  : Panel;
      Stack    : Panel_Stack;
      Pending  : Natural) return Integral;

   function Budget_Result
     (Result   : Integral;
      Previous : Integral;
      Have     : Boolean;
      Current  : Panel;
      Stack    : Panel_Stack;
      Pending  : Natural) return Integral
   is
      R : Integral := Result;
   begin
      if Have then
         R := Previous;
         R.Evaluations := Result.Evaluations;
         R.Result_Status := Evaluation_Limit;
         return R;
      end if;
      R.Value := R.Value + Current.Value;
      for I in 0 .. Pending - 1 loop
         R.Value := R.Value + Stack (I).Value;
      end loop;
      R.Abserr := Floats.Max_Value;
      R.Result_Status := Evaluation_Limit;
      return R;
   end Budget_Result;

   function Adaptive_Simpson
     (F : Integrand; A, B : Real; Opts : Types.Options) return Types.Outcome
   is
      Bad        : constant String_Access := Invalid_Options (Opts);
      Result     : Integral := Blank;
      Previous   : Integral := Blank;
      Have       : Boolean := False;
      Failed     : Boolean := False;
      Fail_X     : Real := 0.0;
      Fail_V     : Real := 0.0;
      Current    : Panel;
      Root       : Panel;
      Stack      : Panel_Stack :=
        [others => (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0)];
      Pending    : Natural := 0;
      Fa, Fb, Fm : Real;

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

      function Fail return Outcome
      is (Ok      => False,
          Failure => (Kind => Non_Finite_Value, X => Fail_X, Value => Fail_V));

      --  One refinement step of the panel; True when it is accepted.
      procedure Step (Left_Done : out Boolean);
      procedure Step (Left_Done : out Boolean) is
         P      : constant Panel := Current;
         M      : constant Real := Mid (P.A, P.B);
         Fl, Fr : Real;
      begin
         Eval (Mid (P.A, M), Fl);
         Eval (Mid (M, P.B), Fr);
         Result.Evaluations := Result.Evaluations + 2;
         declare
            Left    : constant Real := Simpson (P.A, M, P.Fa, Fl, P.Fm);
            Right   : constant Real := Simpson (M, P.B, P.Fm, Fr, P.Fb);
            Delta_V : constant Real := Left + Right - P.Value;
         begin
            Left_Done := abs Delta_V <= 15.0 * P.Tol or else P.Depth = 50;
            if Left_Done then
               Result.Value := Result.Value + (Left + Right + Delta_V / 15.0);
               Result.Abserr := Result.Abserr + abs Delta_V / 15.0;
               Result.Steps := Result.Steps + 1;
               if P.Depth = 50 then
                  Result.Result_Status := Subdivision_Limit;
               end if;
            else
               Stack (Pending) :=
                 (M, P.B, P.Fm, Fr, P.Fb, Right, P.Tol * 0.5, P.Depth + 1);
               Pending := Pending + 1;
               Current :=
                 (P.A, M, P.Fa, Fl, P.Fm, Left, P.Tol * 0.5, P.Depth + 1);
            end if;
         end;
      end Step;

      Done : Boolean;
   begin
      if Bad /= null then
         return (Ok => False, Failure => (Invalid_Input, Bad));
      elsif not Floats.Is_Finite (A) or else not Floats.Is_Finite (B) then
         return
           (Ok      => False,
            Failure => (Invalid_Input, Limits_Reason'Unchecked_Access));
      elsif A = B then
         return (Ok => True, Value => Result);
      elsif Opts.Max_Evaluations < 3 then
         Result.Abserr := Floats.Max_Value;
         Result.Result_Status := Evaluation_Limit;
         return (Ok => True, Value => Result);
      end if;
      Eval (A, Fa);
      Eval (B, Fb);
      Eval (Mid (A, B), Fm);
      if Failed then
         return Fail;
      end if;
      declare
         V : constant Real := Simpson (A, B, Fa, Fm, Fb);
      begin
         Current := (A, B, Fa, Fm, Fb, V, Tolerance (Opts, V), 1);
      end;
      Root := Current;
      Result.Evaluations := 3;
      loop
         if Opts.Max_Evaluations - Result.Evaluations < 2 then
            return
              (Ok    => True,
               Value =>
                 Budget_Result
                   (Result, Previous, Have, Current, Stack, Pending));
         end if;
         Step (Done);
         if Failed then
            return Fail;
         end if;
         if Done and then Pending > 0 then
            Pending := Pending - 1;
            Current := Stack (Pending);
         elsif Done then
            if Result.Result_Status /= Converged
              or else Result.Abserr <= Tolerance (Opts, Result.Value)
            then
               return (Ok => True, Value => Result);
            end if;
            --  Cancellation can make the initial relative tolerance too
            --  large. Refine again with a smaller tolerance.
            Previous := Result;
            Have := True;
            Root.Tol := Root.Tol * 0.5;
            Current := Root;
            Result.Value := 0.0;
            Result.Abserr := 0.0;
            Result.Steps := 0;
         end if;
      end loop;
   end Adaptive_Simpson;
end Ricemath_Quad.Generic_Adaptive_Simpson;
