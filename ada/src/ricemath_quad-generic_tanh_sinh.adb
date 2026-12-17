package body Ricemath_Quad.Generic_Tanh_Sinh
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   use Types;

   Pi_64      : constant Long_Float := 3.14159265358979323846;
   Pi_Real    : constant Real := Real (Pi_64);
   Finite_Msg : aliased constant String := "the limits must be finite";

   type Real_3 is record
      X, Y, Z : Real;
   end record;
   type Anchor_Array is array (0 .. 1) of Real_3;
   type Tail_Array is array (0 .. 1) of Tail;

   --  Rust gives -inf for ln 0 and NaN for ln of a negative number.
   function Safe_Ln (X : Real) return Real;
   function Safe_Ln (X : Real) return Real is
      Inf : Real := Real'Last;
   begin
      if X > 0.0 then
         return Floats.Ln (X);
      end if;
      Inf := Inf * 2.0;
      return (if X = 0.0 then -Inf else Inf - Inf);
   end Safe_Ln;

   function Covers (T : Tail; Distance : Real) return Boolean
   is (Distance < T.Radius);

   function Anchor_Usable (X, Y, Z, Endpoint, Lo, Hi : Real) return Boolean
   is (Endpoint /= 0.0
       and then X > Lo
       and then X < Hi
       and then Y > Lo
       and then Y < Hi
       and then Z > Lo
       and then Z < Hi
       and then X /= Y);

   function Node
     (Lo, Hi, Half, Pi, T : Real; Left, Right, Weight, Distance : out Real)
      return Boolean
   is
      --  exp (-2u) form: avoids the overflow of exp (u) * cosh (u).
      Q           : constant Real := Floats.Exp (-Pi * Floats.Sinh (T));
      Denominator : constant Real := 1.0 + Q;
   begin
      Distance := Half * ((Q + Q) / Denominator);
      Weight :=
        Half * ((Pi + Pi) * Floats.Cosh (T) * Q / (Denominator * Denominator));
      Left := Lo + Distance;
      Right := Hi - Distance;
      return not (Distance = 0.0 or else Weight < Floats.Min_Positive);
   end Node;

   procedure Fit
     (F                 : Integrand;
      X, Y, Z, Endpoint : Real;
      Result            : out Tail;
      Failed            : out Boolean;
      Bad_X, Bad_V      : out Real)
   is
      Value, Outer, Far, Radius, Ratio, Power, Outer_Power : Real;
      Root_Eps                                             : constant Real :=
        Floats.Sqrt (Floats.Epsilon);

      procedure Call (At_X : Real; V : out Real);
      procedure Call (At_X : Real; V : out Real) is
      begin
         V := 0.0;
         if not Failed then
            V := F (At_X);
            if not Floats.Is_Finite (V) then
               Failed := True;
               Bad_X := At_X;
               Bad_V := V;
            end if;
         end if;
      end Call;
   begin
      Result := (others => 0.0);
      Failed := False;
      Bad_X := 0.0;
      Bad_V := 0.0;
      Call (X, Value);
      Call (Y, Outer);
      Call (Z, Far);
      if Failed then
         return;
      end if;
      Radius := abs (X - Endpoint);
      Ratio := Outer / Value;
      if not (Ratio > 0.0) then
         return;
      end if;
      Power := Floats.Ln (Ratio) / Safe_Ln (abs (Y - Endpoint) / Radius);
      Outer_Power := Safe_Ln (Far / Outer) / Floats.Ln (2.0);
      --  Continue only a power that agrees across two adjacent scales.
      if Power < -Root_Eps
        and then Power > -1.0
        and then abs (Power - Outer_Power) <= 64.0 * Root_Eps
      then
         Result := (Radius => Radius, Value => Value, Power => Power);
      end if;
   end Fit;

   function Tanh_Sinh
     (F : Integrand; A, B : Real; Opts : Types.Options) return Types.Outcome
   is
      Bad    : constant String_Access := Invalid_Options (Opts);
      Result : Integral := Blank;
      Lo     : constant Real := (if A < B then A else B);
      Hi     : constant Real := (if A < B then B else A);
      Sign   : constant Real := (if A < B then 1.0 else -1.0);
      Half   : constant Real := Hi * 0.5 - Lo * 0.5;
      Center : constant Real := Lo * 0.5 + Hi * 0.5;
      Radius : constant Real := Half * Floats.Sqrt (Floats.Epsilon);
      Tails  : Tail_Array;
      Anchor : Anchor_Array;
      Probes : Natural := 0;
      Step   : Real := 1.0;
      Stride : Positive := 1;
      Failed : Boolean := False;
      Fail_X : Real := 0.0;
      Fail_V : Real := 0.0;

      function Usable (S : Natural) return Boolean
      is (Anchor_Usable
            (Anchor (S).X,
             Anchor (S).Y,
             Anchor (S).Z,
             (if S = 0 then Lo else Hi),
             Lo,
             Hi));

      procedure Eval (X : Real; V : out Real);
      procedure Eval (X : Real; V : out Real) is
      begin
         V := F (X);
         if not Floats.Is_Finite (V) then
            Failed := True;
            Fail_X := X;
            Fail_V := V;
         end if;
      end Eval;

      --  Counts the calls of a level before any is made.
      function Needed_Calls
        (Start : Natural; Budget : Natural; Over : out Boolean) return Natural;
      function Needed_Calls
        (Start : Natural; Budget : Natural; Over : out Boolean) return Natural
      is
         Needed     : Natural := Start;
         J          : Natural := 1;
         L, R, W, D : Real;
      begin
         Over := False;
         while Node (Lo, Hi, Half, Pi_Real, Real (J) * Step, L, R, W, D) loop
            if not Covers (Tails (0), D) and then L > Lo and then L < Hi then
               Needed := Needed + 1;
            end if;
            if not Covers (Tails (1), D) and then R > Lo and then R < Hi then
               Needed := Needed + 1;
            end if;
            if Needed > Budget then
               Over := True;
               return Needed;
            end if;
            J := J + Stride;
         end loop;
         return Needed;
      end Needed_Calls;

      --  The weighted sum of the new nodes; adds the calls made to Calls.
      procedure Level_Sum (Sum : in out Real; Calls : in out Natural);
      procedure Level_Sum (Sum : in out Real; Calls : in out Natural) is
         J          : Natural := 1;
         L, R, W, D : Real;
         V          : Real;
      begin
         while not Failed
           and then Node (Lo, Hi, Half, Pi_Real, Real (J) * Step, L, R, W, D)
         loop
            for S in 0 .. 1 loop
               declare
                  X : constant Real := (if S = 0 then L else R);
                  T : Tail renames Tails (S);
               begin
                  if Covers (T, D) then
                     --  Logarithms avoid an overflowing extrapolated f.
                     Sum :=
                       Sum
                       + T.Value
                         * Floats.Exp
                             (T.Power
                              * (Safe_Ln (D) - Safe_Ln (T.Radius))
                              + Safe_Ln (W));
                  elsif X > Lo and then X < Hi then
                     Eval (X, V);
                     if Failed then
                        return;
                     end if;
                     Sum := Sum + V * W;
                     Calls := Calls + 1;
                  end if;
               end;
            end loop;
            J := J + Stride;
         end loop;
      end Level_Sum;

      --  The three-point fits of the first level; adds 3 calls for each fit.
      procedure Fit_Tails (Calls : in out Natural);
      procedure Fit_Tails (Calls : in out Natural) is
         Fit_Failed : Boolean;
         Bx, By     : Real;
      begin
         for S in 0 .. 1 loop
            if Usable (S) then
               Fit
                 (F,
                  Anchor (S).X,
                  Anchor (S).Y,
                  Anchor (S).Z,
                  (if S = 0 then Lo else Hi),
                  Tails (S),
                  Fit_Failed,
                  Bx,
                  By);
               if Fit_Failed then
                  Failed := True;
                  Fail_X := Bx;
                  Fail_V := By;
                  return;
               end if;
               Calls := Calls + 3;
            end if;
         end loop;
      end Fit_Tails;

      --  One level: Value is the new signed value, Calls the calls made.
      procedure Level (First : Boolean; Value : out Real; Calls : out Natural);
      procedure Level (First : Boolean; Value : out Real; Calls : out Natural)
      is
         Sum : Real := 0.0;
         V   : Real;
      begin
         Calls := 0;
         Value := 0.0;
         if First then
            Fit_Tails (Calls);
            if Failed then
               return;
            end if;
            if Center > Lo and then Center < Hi then
               Eval (Center, V);
               if Failed then
                  return;
               end if;
               Sum := V * Half * (Pi_Real * 0.5);
               Calls := Calls + 1;
            end if;
         end if;
         Level_Sum (Sum, Calls);
         Value :=
           (if First then Sum else Result.Value * Sign * 0.5 + Step * Sum);
      end Level;

      procedure Init_Anchors;
      procedure Init_Anchors is
      begin
         for S in 0 .. 1 loop
            declare
               Dir       : constant Real := (if S = 0 then 1.0 else -1.0);
               End_Point : constant Real := (if S = 0 then Lo else Hi);
               X         : constant Real := End_Point + Dir * Radius;
               Y         : constant Real := End_Point + Dir * Radius * 2.0;
            begin
               Anchor (S) :=
                 (X => X, Y => Y, Z => End_Point + (Y - End_Point) * 2.0);
            end;
            if Usable (S) then
               Probes := Probes + 3;
            end if;
         end loop;
      end Init_Anchors;

      Value, Abserr : Real;
      Calls, Needed : Natural;
      Over          : Boolean;
      First         : Boolean;
   begin
      if Bad /= null then
         return (Ok => False, Failure => (Invalid_Input, Bad));
      end if;
      if not Floats.Is_Finite (A) or else not Floats.Is_Finite (B) then
         return
           (Ok      => False,
            Failure => (Invalid_Input, Finite_Msg'Unchecked_Access));
      end if;
      Result.Abserr := Floats.Max_Value;
      Result.Result_Status := Evaluation_Limit;
      if A = B then
         Result.Abserr := 0.0;
         Result.Result_Status := Converged;
         return (Ok => True, Value => Result);
      end if;
      Init_Anchors;
      loop
         First := Result.Steps = 0;
         Stride := (if First then 1 else 2);
         Needed :=
           Needed_Calls
             ((if First and then Center > Lo and then Center < Hi
               then 1
               else 0)
              + (if First then Probes else 0),
              Opts.Max_Evaluations - Result.Evaluations,
              Over);
         if Over or else Needed > Opts.Max_Evaluations - Result.Evaluations
         then
            return (Ok => True, Value => Result);
         end if;
         Level (First, Value, Calls);
         if Failed then
            return
              (Ok      => False,
               Failure =>
                 (Kind => Non_Finite_Value, X => Fail_X, Value => Fail_V));
         end if;
         Abserr :=
           (if First
            then Floats.Max_Value
            else abs (Value * Sign - Result.Value));
         Result.Value := Value * Sign;
         Result.Abserr := Abserr;
         Result.Evaluations := Result.Evaluations + Calls;
         Result.Steps := Result.Steps + 1;
         if not First and then Abserr <= Tolerance (Opts, Result.Value) then
            Result.Result_Status := Converged;
            return (Ok => True, Value => Result);
         end if;
         Step := Step * 0.5;
      end loop;
   end Tanh_Sinh;
end Ricemath_Quad.Generic_Tanh_Sinh;
