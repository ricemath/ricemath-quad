package body Ricemath_Quad.Generic_Ooura
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   use Types;

   Pi_64     : constant Long_Float := 3.14159265358979323846;
   Pi_Real   : constant Real := Real (Pi_64);
   Omega_Msg : aliased constant String := "omega must be finite and above 0";
   Max       : constant Real := Floats.Max_Value;

   type Map_Point is record
      P, Dp, Q : Real;
      Ok       : Boolean;
   end record;

   --  The map p (t) and its derivative for t /= 0; Ok is False when the map
   --  under- or overflows.
   function Map (T, A, B : Real) return Map_Point;
   function Map (T, A, B : Real) return Map_Point is
      Two : constant Real := 2.0;
      Q   : constant Real :=
        Two * T - A * Floats.Exp_M1 (-T) + B * Floats.Exp_M1 (T);
      E   : constant Real := -Floats.Exp_M1 (-Q);
      Cap : constant Real := Floats.Sqrt (Floats.Sqrt (Max));
      Dq  : Real;
      P   : Real;
      Dp  : Real;
   begin
      if not Floats.Is_Finite (Q)
        or else not Floats.Is_Finite (E)
        or else abs E > Cap
        or else E = 0.0
      then
         return (0.0, 0.0, 0.0, False);
      end if;
      Dq := Two + A * Floats.Exp (-T) + B * Floats.Exp (T);
      P := T / E;
      Dp := (E - T * (1.0 - E) * Dq) / (E * E);
      return (P, Dp, Q, Floats.Is_Finite (P) and then Floats.Is_Finite (Dp));
   end Map;

   --  One level with step H: the plain sum of the terms, the calls made,
   --  and whether the evaluation budget stopped it. Failed is True when F
   --  gave NaN or infinity at Bad_X.
   procedure Level
     (F            : Integrand;
      Omega        : Real;
      Opts         : Options;
      Cosine       : Boolean;
      H            : Real;
      Before       : Natural;
      Sum          : out Real;
      Used         : out Natural;
      Hit_Limit    : out Boolean;
      Failed       : out Boolean;
      Bad_X, Bad_V : out Real);
   procedure Level
     (F            : Integrand;
      Omega        : Real;
      Opts         : Options;
      Cosine       : Boolean;
      H            : Real;
      Before       : Natural;
      Sum          : out Real;
      Used         : out Natural;
      Hit_Limit    : out Boolean;
      Failed       : out Boolean;
      Bad_X, Bad_V : out Real)
   is
      B     : constant Real := 0.25;
      Q_Max : constant Real := 0.7 * Real (Real'Machine_Mantissa) + 3.0;
      Shift : constant Real := (if Cosine then 0.5 else 0.0);
      Wh    : constant Real := Omega * H;
      M     : constant Real := Pi_Real / Wh;
      A     : constant Real :=
        B / Floats.Sqrt (1.0 + Floats.Ln (1.0 + M) / (4.0 * Wh));
      C0    : constant Real := 2.0 + A + B;
   begin
      Sum := 0.0;
      Used := 0;
      Hit_Limit := False;
      Failed := False;
      Bad_X := 0.0;
      Bad_V := 0.0;
      for Side in reverse 0 .. 1 loop
         declare
            Step  : constant Integer := (if Side = 1 then 1 else -1);
            N     : Integer := (if Side = 1 then 0 else -1);
            Small : Natural := 0;
         begin
            loop
               declare
                  Count : constant Real := Real (abs N);
                  T     : constant Real :=
                    ((if N < 0 then -Count else Count) + Shift) * H;
                  Node  : constant Map_Point :=
                    (if T = 0.0
                     then
                       (1.0 / C0,
                        (C0 * C0 - (B - A)) / (2.0 * C0 * C0),
                        0.0,
                        True)
                     else Map (T, A, B));
                  X     : Real;
                  V     : Real;
                  Term  : Real;
               begin
                  exit when not Node.Ok;
                  exit when Side = 1 and then Node.Q > Q_Max;
                  if Before + Used >= Opts.Max_Evaluations then
                     Hit_Limit := True;
                     return;
                  end if;
                  X := M * Node.P;
                  V := F (X);
                  if not Floats.Is_Finite (V) then
                     Failed := True;
                     Bad_X := X;
                     Bad_V := V;
                     return;
                  end if;
                  Term :=
                    V
                    * (if Cosine
                       then Floats.Cos (Omega * X)
                       else Floats.Sin (Omega * X))
                    * Node.Dp;
                  Used := Used + 1;
                  Sum := Sum + Term;
                  if abs Term <= Floats.Epsilon * abs Sum then
                     Small := Small + 1;
                     exit when Small >= 2;
                  else
                     Small := 0;
                  end if;
                  N := N + Step;
               end;
            end loop;
         end;
      end loop;
   end Level;

   function Ooura
     (F : Integrand; Omega : Real; Opts : Options; Cosine : Boolean)
      return Outcome;
   function Ooura
     (F : Integrand; Omega : Real; Opts : Options; Cosine : Boolean)
      return Outcome
   is
      Bad                      : constant String_Access :=
        Invalid_Options (Opts);
      Result                   : Integral := Blank;
      H                        : Real := 0.4;
      Sum, Value, Bad_X, Bad_V : Real;
      Used                     : Natural;
      Hit, Failed              : Boolean;
   begin
      if Bad /= null then
         return (Ok => False, Failure => (Invalid_Input, Bad));
      end if;
      if not Floats.Is_Finite (Omega) or else Omega <= 0.0 then
         return
           (Ok      => False,
            Failure => (Invalid_Input, Omega_Msg'Unchecked_Access));
      end if;
      Result.Abserr := Max;
      Result.Result_Status := Evaluation_Limit;
      loop
         Level
           (F,
            Omega,
            Opts,
            Cosine,
            H,
            Result.Evaluations,
            Sum,
            Used,
            Hit,
            Failed,
            Bad_X,
            Bad_V);
         if Failed then
            return
              (Ok      => False,
               Failure =>
                 (Kind => Non_Finite_Value, X => Bad_X, Value => Bad_V));
         end if;
         Result.Evaluations := Result.Evaluations + Used;
         if Hit then
            return (Ok => True, Value => Result);
         end if;
         Value := Sum * Pi_Real / Omega;
         if not Floats.Is_Finite (Value) then
            Result.Result_Status := Bad_Integrand;
            return (Ok => True, Value => Result);
         end if;
         Result.Abserr :=
           (if Result.Steps = 0 then Max else abs (Value - Result.Value));
         Result.Value := Value;
         Result.Steps := Result.Steps + 1;
         if Result.Abserr <= Tolerance (Opts, Value) then
            Result.Result_Status := Converged;
            return (Ok => True, Value => Result);
         end if;
         if Result.Steps >= 8 then
            Result.Result_Status := No_Convergence;
            return (Ok => True, Value => Result);
         end if;
         H := H * 0.5;
      end loop;
   end Ooura;

   function Ooura_Sin
     (F : Integrand; Omega : Real; Opts : Options) return Outcome
   is (Ooura (F, Omega, Opts, False));

   function Ooura_Cos
     (F : Integrand; Omega : Real; Opts : Options) return Outcome
   is (Ooura (F, Omega, Opts, True));
end Ricemath_Quad.Generic_Ooura;
