package body Ricemath_Quad.Generic_Exp_Sinh
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   use Types;

   Half_Pi_64 : constant Long_Float := 1.5707963267948966;
   Half_Pi    : constant Real := Real (Half_Pi_64);
   One_Reason : aliased constant String :=
     "exactly one limit must be infinite";

   function Exp_Sinh
     (F : Integrand; A, B : Real; Opts : Types.Options) return Types.Outcome
   is
      Bad       : constant String_Access := Invalid_Options (Opts);
      Sign      : constant Real := (if B < A then -1.0 else 1.0);
      Endpoint  : constant Real := (if Floats.Is_Finite (A) then A else B);
      Infinite  : constant Real := (if Floats.Is_Finite (A) then B else A);
      Direction : constant Real := (if Infinite > 0.0 then 1.0 else -1.0);
      Result    : Integral := Blank;
      H         : Real := 1.0;
      Failed    : Boolean := False;
      Fail_X    : Real := 0.0;
      Fail_V    : Real := 0.0;

      function Node (T : Real; X, W : out Real) return Boolean;
      function Node (T : Real; X, W : out Real) return Boolean is
         Distance : constant Real := Floats.Exp (Half_Pi * Floats.Sinh (T));
      begin
         X := Endpoint + Direction * Distance;
         W := Half_Pi * Floats.Cosh (T) * Distance;
         return
           not (X = Endpoint
                or else not Floats.Is_Finite (X)
                or else not Floats.Is_Finite (W));
      end Node;

      function Point (Side : Real; I : Natural) return Real
      is (Side * Real (I) * H);

      --  True when the new nodes of a level fit in the budget.
      function Fits (Stride : Positive; First : Boolean) return Boolean;
      function Fits (Stride : Positive; First : Boolean) return Boolean is
         Budget : constant Natural :=
           Opts.Max_Evaluations - Result.Evaluations;
         Needed : Natural := 0;
         X, W   : Real;
      begin
         if First and then Node (0.0, X, W) then
            Needed := 1;
         end if;
         for Side in 0 .. 1 loop
            declare
               S : constant Real := (if Side = 0 then -1.0 else 1.0);
               I : Natural := 1;
            begin
               while Node (Point (S, I), X, W) loop
                  if Needed >= Budget then
                     return False;
                  end if;
                  Needed := Needed + 1;
                  I := I + Stride;
               end loop;
            end;
         end loop;
         return Needed <= Budget;
      end Fits;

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

      --  Adds the nodes of one side; True when the sum became non-finite.
      procedure Side_Sum
        (S       : Real;
         Stride  : Positive;
         Sum     : in out Real;
         Bad_Sum : out Boolean);
      procedure Side_Sum
        (S : Real; Stride : Positive; Sum : in out Real; Bad_Sum : out Boolean)
      is
         I    : Natural := 1;
         X, W : Real;
         V    : Real;
      begin
         Bad_Sum := False;
         while Node (Point (S, I), X, W) loop
            Eval (X, V);
            exit when Failed;
            declare
               Term : constant Real := W * V;
            begin
               Result.Evaluations := Result.Evaluations + 1;
               Sum := Sum + H * Term;
               if not Floats.Is_Finite (Sum) then
                  Bad_Sum := True;
                  return;
               end if;
               exit when abs Term <= Floats.Epsilon * abs (Sum / H);
            end;
            I := I + Stride;
         end loop;
      end Side_Sum;

      --  One trapezoid level; the new value is in Value.
      procedure Level (Value : out Real; Bad_Sum : out Boolean);
      procedure Level (Value : out Real; Bad_Sum : out Boolean) is
         First  : constant Boolean := Result.Steps = 0;
         Stride : constant Positive := (if First then 1 else 2);
         Sum    : Real := Sign * (if First then 0.0 else Result.Value * 0.5);
         X, W   : Real;
         V      : Real;
      begin
         Bad_Sum := False;
         if First and then Node (0.0, X, W) then
            Eval (X, V);
            Sum := W * V;
            Result.Evaluations := Result.Evaluations + 1;
         end if;
         Side_Sum (-1.0, Stride, Sum, Bad_Sum);
         if not Bad_Sum and then not Failed then
            Side_Sum (1.0, Stride, Sum, Bad_Sum);
         end if;
         Value := Sign * Sum;
      end Level;

      Value, Abserr : Real;
      Bad_Sum       : Boolean;
   begin
      if Bad /= null then
         return (Ok => False, Failure => (Invalid_Input, Bad));
      elsif A /= A
        or else B /= B
        or else Floats.Is_Finite (A) = Floats.Is_Finite (B)
      then
         return
           (Ok      => False,
            Failure => (Invalid_Input, One_Reason'Unchecked_Access));
      end if;
      Result.Abserr := Floats.Max_Value;
      Result.Result_Status := Evaluation_Limit;
      loop
         if not Fits ((if Result.Steps = 0 then 1 else 2), Result.Steps = 0)
         then
            return (Ok => True, Value => Result);
         end if;
         Level (Value, Bad_Sum);
         if Failed then
            return
              (Ok      => False,
               Failure =>
                 (Kind => Non_Finite_Value, X => Fail_X, Value => Fail_V));
         elsif Bad_Sum then
            Result.Result_Status := Bad_Integrand;
            return (Ok => True, Value => Result);
         end if;
         Abserr :=
           (if Result.Steps = 0
            then Floats.Max_Value
            else abs (Value - Result.Value));
         Result.Value := Value;
         Result.Abserr := Abserr;
         Result.Steps := Result.Steps + 1;
         if Abserr <= Tolerance (Opts, Value) then
            Result.Result_Status := Converged;
            return (Ok => True, Value => Result);
         end if;
         H := H * 0.5;
      end loop;
   end Exp_Sinh;
end Ricemath_Quad.Generic_Exp_Sinh;
