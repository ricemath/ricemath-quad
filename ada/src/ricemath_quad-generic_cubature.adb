package body Ricemath_Quad.Generic_Cubature
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   Max_Dim : constant := 8;

   Shape_Reason : aliased constant String :=
     "lower and upper need the same length, 2 to 8";
   Limit_Reason : aliased constant String :=
     "a limit is NaN, or a lower limit is +infinity, "
     & "or an upper limit is -infinity";
   Room_Reason  : aliased constant String :=
     "boxes needs room for at least one box";
   Evals_Reason : aliased constant String :=
     "max_evaluations is below one rule application";

   type Axis_Kind is (Finite, Upper_Open, Lower_Open, Whole);
   type Vec is array (1 .. Max_Dim) of Real;
   type Kinds is array (1 .. Max_Dim) of Axis_Kind;

   type Mapping is record
      N    : Natural := 0;
      Kind : Kinds := [others => Finite];
      Base : Vec := [others => 0.0];
   end record;

   type Weights7 is array (1 .. 5) of Real;
   type Weights5 is array (1 .. 4) of Real;

   type Rule is record
      N       : Positive := 2;
      A, B, C : Real := 0.0;
      W7      : Weights7 := [others => 0.0];
      W5      : Weights5 := [others => 0.0];
   end record;

   type Cub_Box is record
      Center : Vec := [others => 0.0];
      Half   : Vec := [others => 0.0];
      Value  : Real := 0.0;
      Error  : Real := 0.0;
      Axis   : Positive := 1;
   end record;

   type Box_List is array (Positive range <>) of Cub_Box;

   --  The first value of F that is not finite, and the number of calls.
   type State is record
      Failed : Boolean := False;
      X      : Real := 0.0;
      Value  : Real := 0.0;
      Calls  : Natural := 0;
   end record;

   function Fail
     (Reason : not null Ricemath_Quad.String_Access) return Types.Outcome
   is (Ok => False, Failure => (Invalid_Input, Reason));

   function Frac (P, Q : Natural) return Real
   is (Real (P) / Real (Q));

   --  The weights of the pair in N dimensions (genz_malik_rule).
   function Make_Rule (N : Positive) return Rule;
   function Make_Rule (N : Positive) return Rule is
      NN       : constant Real := Real (N);
      Vertices : constant Real := Real (2**N);
      A        : constant Real := Frac (9, 70);
      B        : constant Real := Frac (9, 10);
      C        : constant Real := Frac (9, 19);
      Np       : constant Real := 4.0 * (NN - 1.0);
      V5       : constant Real := 1.0 / (27.0 * C * C * C);
      W4       : constant Real :=
        (Frac (1, 9) - 1.0 / (27.0 * C)) / (4.0 * B * B);
      R2       : constant Real := Frac (1, 3) - Np * B * W4 - C * V5;
      R4       : constant Real := Frac (1, 5) - Np * B * B * W4 - C * C * V5;
      Det      : constant Real := A * B * (B - A);
      W2       : constant Real := (R2 * B * B - B * R4) / Det / 2.0;
      W3       : constant Real := (A * R4 - A * A * R2) / Det / 2.0;
      W5v      : constant Real := V5 / Vertices;
      W1       : constant Real :=
        1.0
        - 2.0 * NN * (W2 + W3)
        - 2.0 * NN * (NN - 1.0) * W4
        - Vertices * W5v;
      P4       : constant Real := 1.0 / (36.0 * B * B);
      S2       : constant Real := Frac (1, 3) - Np * B * P4;
      S4       : constant Real := Frac (1, 5) - Np * B * B * P4;
      Q2       : constant Real := (S2 * B * B - B * S4) / Det / 2.0;
      Q3       : constant Real := (A * S4 - A * A * S2) / Det / 2.0;
      Q1       : constant Real :=
        1.0 - 2.0 * NN * (Q2 + Q3) - 2.0 * NN * (NN - 1.0) * P4;
   begin
      return
        (N  => N,
         A  => A,
         B  => B,
         C  => C,
         W7 => [W1, W2, W3, W4, W5v],
         W5 => [Q1, Q2, Q3, P4]);
   end Make_Rule;

   --  The integrand at the parameter point T, times the mapping derivative.
   procedure Eval
     (M : Mapping; F : Integrand; T : Vec; S : in out State; V : out Real);
   procedure Eval
     (M : Mapping; F : Integrand; T : Vec; S : in out State; V : out Real)
   is
      X       : Point (1 .. M.N);
      Jac     : Real := 1.0;
      OneM, D : Real;
   begin
      V := 0.0;
      if S.Failed then
         return;
      end if;
      for I in 1 .. M.N loop
         OneM := 1.0 - T (I);
         case M.Kind (I) is
            when Finite     =>
               X (I) := T (I);

            when Upper_Open =>
               X (I) := M.Base (I) + T (I) / OneM;
               Jac := Jac * (1.0 / (OneM * OneM));

            when Lower_Open =>
               X (I) := M.Base (I) - T (I) / OneM;
               Jac := Jac * (1.0 / (OneM * OneM));

            when Whole      =>
               D := OneM * (1.0 + T (I));
               X (I) := T (I) / D;
               Jac := Jac * ((1.0 + T (I) * T (I)) / (D * D));
         end case;
      end loop;
      S.Calls := S.Calls + 1;
      V := F (X) * Jac;
      if not Floats.Is_Finite (V) then
         S := (Failed => True, X => X (1), Value => V, Calls => S.Calls);
         V := 0.0;
      end if;
   end Eval;

   --  One application of the pair on a box (apply of src/cubature.rs).
   procedure Apply
     (M : Mapping;
      F : Integrand;
      R : Rule;
      B : in out Cub_Box;
      S : in out State);
   procedure Apply
     (M : Mapping;
      F : Integrand;
      R : Rule;
      B : in out Cub_Box;
      S : in out State)
   is
      N                   : constant Positive := R.N;
      R2                  : constant Real := Floats.Sqrt (R.A);
      R3                  : constant Real := Floats.Sqrt (R.B);
      R5                  : constant Real := Floats.Sqrt (R.C);
      Ratio               : constant Real := R.B / R.A;
      P                   : Vec := B.Center;
      Fc, F2, F3, V, Diff : Real;
      S2, S3, S4, S5      : Real := 0.0;
      Best                : Real := -1.0;
      Sgn_I, Sgn_J, Sgn   : Real;
      Vol                 : Real := 1.0;
      I7, I5              : Real;

      --  F at the points centre +- r * half on axis I; their sum.
      procedure Pair (I : Positive; Rad : Real; Sum : out Real);
      procedure Pair (I : Positive; Rad : Real; Sum : out Real) is
         Up, Dn : Real;
      begin
         P (I) := B.Center (I) + Rad * B.Half (I);
         Eval (M, F, P, S, Up);
         P (I) := B.Center (I) - Rad * B.Half (I);
         Eval (M, F, P, S, Dn);
         P (I) := B.Center (I);
         Sum := Up + Dn;
      end Pair;
   begin
      B.Axis := 1;
      Eval (M, F, P, S, Fc);
      for I in 1 .. N loop
         Pair (I, R2, F2);
         Pair (I, R3, F3);
         S2 := S2 + F2;
         S3 := S3 + F3;
         Diff := abs ((F3 - 2.0 * Fc) - Ratio * (F2 - 2.0 * Fc));
         if Diff > Best then
            Best := Diff;
            B.Axis := I;
         end if;
      end loop;
      for I in 1 .. N loop
         for J in I + 1 .. N loop
            for Si in 0 .. 1 loop
               for Sj in 0 .. 1 loop
                  Sgn_I := (if Si = 1 then 1.0 else -1.0);
                  Sgn_J := (if Sj = 1 then 1.0 else -1.0);
                  P (I) := B.Center (I) + Sgn_I * R3 * B.Half (I);
                  P (J) := B.Center (J) + Sgn_J * R3 * B.Half (J);
                  Eval (M, F, P, S, V);
                  S4 := S4 + V;
               end loop;
            end loop;
            P (I) := B.Center (I);
            P (J) := B.Center (J);
         end loop;
      end loop;
      for Mask in 0 .. 2**N - 1 loop
         for I in 1 .. N loop
            Sgn := (if (Mask / 2**(I - 1)) mod 2 = 1 then 1.0 else -1.0);
            P (I) := B.Center (I) + Sgn * R5 * B.Half (I);
         end loop;
         Eval (M, F, P, S, V);
         S5 := S5 + V;
      end loop;
      for I in 1 .. N loop
         Vol := Vol * (2.0 * B.Half (I));
      end loop;
      I7 :=
        R.W7 (1)
        * Fc
        + R.W7 (2) * S2
        + R.W7 (3) * S3
        + R.W7 (4) * S4
        + R.W7 (5) * S5;
      I5 := R.W5 (1) * Fc + R.W5 (2) * S2 + R.W5 (3) * S3 + R.W5 (4) * S4;
      B.Value := Vol * I7;
      B.Error := abs (Vol * (I7 - I5));
   end Apply;

   function Cubature
     (F        : Integrand;
      Lower    : Point;
      Upper    : Point;
      Opts     : Types.Options;
      Capacity : Natural := 200) return Types.Outcome
   is
      Bad      : constant Ricemath_Quad.String_Access :=
        Types.Invalid_Options (Opts);
      N        : constant Natural := Lower'Length;
      M        : Mapping;
      Sign     : Real := 1.0;
      Ctr, Hlf : Vec := [others => 0.0];

      function Map_Axis (I : Positive) return Boolean;
      function Map_Axis (I : Positive) return Boolean is
         Lo     : constant Real := Lower (Lower'First + I - 1);
         Hi     : constant Real := Upper (Upper'First + I - 1);
         Lo_Fin : constant Boolean := Floats.Is_Finite (Lo);
         Hi_Fin : constant Boolean := Floats.Is_Finite (Hi);
      begin
         if Floats.Is_Nan (Lo)
           or else Floats.Is_Nan (Hi)
           or else (not Lo_Fin and then Lo > 0.0)
           or else (not Hi_Fin and then Hi < 0.0)
         then
            return False;
         end if;
         if Lo_Fin and then Hi_Fin then
            if Lo > Hi then
               Sign := -Sign;
            end if;
            Ctr (I) := (Lo + Hi) * 0.5;
            Hlf (I) := abs (Hi - Lo) * 0.5;
         elsif Lo_Fin then
            M.Kind (I) := Upper_Open;
            M.Base (I) := Lo;
            Ctr (I) := 0.5;
            Hlf (I) := 0.5;
         elsif Hi_Fin then
            M.Kind (I) := Lower_Open;
            M.Base (I) := Hi;
            Ctr (I) := 0.5;
            Hlf (I) := 0.5;
         else
            M.Kind (I) := Whole;
            Ctr (I) := 0.0;
            Hlf (I) := 1.0;
         end if;
         return True;
      end Map_Axis;
   begin
      if Bad /= null then
         return Fail (Bad);
      end if;
      if N /= Upper'Length or else N < 2 or else N > Max_Dim then
         return Fail (Shape_Reason'Access);
      end if;
      M.N := N;
      for I in 1 .. N loop
         if not Map_Axis (I) then
            return Fail (Limit_Reason'Access);
         end if;
      end loop;
      if Capacity < 1 then
         return Fail (Room_Reason'Access);
      end if;
      declare
         Per                   : constant Natural :=
           2**N + 2 * N * N + 2 * N + 1;
         Rl                    : constant Rule := Make_Rule (N);
         Boxes                 : Box_List (1 .. Capacity);
         S                     : State;
         Len                   : Positive := 1;
         Evals                 : Natural := Per;
         Status                : Ricemath_Quad.Status;
         Total, Err, Worst_Err : Real;
         Worst                 : Positive;
         Parent, Lo_B, Hi_B    : Cub_Box;
         K                     : Positive;
         NH                    : Real;

         procedure Totals;
         procedure Totals is
         begin
            Total := 0.0;
            Err := 0.0;
            Worst := 1;
            Worst_Err := -1.0;
            for J in 1 .. Len loop
               Total := Total + Boxes (J).Value;
               Err := Err + Boxes (J).Error;
               if Boxes (J).Error > Worst_Err then
                  Worst_Err := Boxes (J).Error;
                  Worst := J;
               end if;
            end loop;
         end Totals;

         procedure Split;
         procedure Split is
         begin
            Parent := Boxes (Worst);
            K := Parent.Axis;
            NH := Parent.Half (K) * 0.5;
            Lo_B := Parent;
            Hi_B := Parent;
            Lo_B.Half (K) := NH;
            Hi_B.Half (K) := NH;
            Lo_B.Center (K) := Parent.Center (K) - NH;
            Hi_B.Center (K) := Parent.Center (K) + NH;
            Apply (M, F, Rl, Lo_B, S);
            Apply (M, F, Rl, Hi_B, S);
         end Split;

         function Failure return Types.Outcome
         is (Ok      => False,
             Failure =>
               (Kind => Non_Finite_Value, X => S.X, Value => S.Value));
      begin
         if Per > Opts.Max_Evaluations then
            return Fail (Evals_Reason'Access);
         end if;
         Boxes (1).Center := Ctr;
         Boxes (1).Half := Hlf;
         Apply (M, F, Rl, Boxes (1), S);
         if S.Failed then
            return Failure;
         end if;
         loop
            Totals;
            if Err <= Types.Tolerance (Opts, Total) then
               Status := Converged;
               exit;
            end if;
            if Len = Capacity then
               Status := Subdivision_Limit;
               exit;
            end if;
            if Evals + 2 * Per > Opts.Max_Evaluations then
               Status := Evaluation_Limit;
               exit;
            end if;
            Split;
            if S.Failed then
               return Failure;
            end if;
            Evals := Evals + 2 * Per;
            Boxes (Worst) := Lo_B;
            Len := Len + 1;
            Boxes (Len) := Hi_B;
         end loop;
         return
           (Ok    => True,
            Value =>
              (Value         => Sign * Total,
               Abserr        => Err,
               Evaluations   => Evals,
               Steps         => Len,
               Result_Status => Status));
      end;
   end Cubature;
end Ricemath_Quad.Generic_Cubature;
