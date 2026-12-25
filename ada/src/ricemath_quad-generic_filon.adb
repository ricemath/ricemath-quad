package body Ricemath_Quad.Generic_Filon
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   use Types;

   Depth      : constant := 64;
   Finite_Msg : aliased constant String := "the limits must be finite";
   Omega_Msg  : aliased constant String := "omega must be finite";

   type Five is array (0 .. 4) of Real;

   --  The moments of x^k cos and x^k sin on [-1, 1] for the angle Theta.
   procedure Moments (Theta : Real; C, S : out Five);
   procedure Moments (Theta : Real; C, S : out Five) is
   begin
      C := [others => 0.0];
      S := [others => 0.0];
      if abs Theta < 4.0 then
         for K in 0 .. 4 loop
            --  term = theta^m / m!; the sign cycle of i^m is (+, +, -, -)
            declare
               Term : Real := 1.0;
            begin
               for M in 0 .. 59 loop
                  if (K + M) mod 2 = 0 then
                     declare
                        Integral : constant Real := 2.0 / Real (K + M + 1);
                        Signed   : constant Real :=
                          (if (M / 2) mod 2 = 0 then Term else -Term);
                     begin
                        if M mod 2 = 0 then
                           C (K) := C (K) + Signed * Integral;
                        else
                           S (K) := S (K) + Signed * Integral;
                        end if;
                     end;
                  end if;
                  Term := Term * Theta / Real (M + 1);
               end loop;
            end;
         end loop;
      else
         --  Integration by parts.
         declare
            Sn     : constant Real := Floats.Sin (Theta);
            Cs     : constant Real := Floats.Cos (Theta);
            Prev_C : Real := 0.0;
            Prev_S : Real := 0.0;
         begin
            for K in 0 .. 4 loop
               if K = 0 then
                  C (K) := 2.0 * Sn / Theta;
               else
                  declare
                     Ratio : constant Real := Real (K) / Theta;
                     Even  : constant Boolean := K mod 2 = 0;
                  begin
                     S (K) :=
                       (if Even then 0.0 else -2.0 * Cs / Theta)
                       + Ratio * Prev_C;
                     C (K) :=
                       (if Even then 2.0 * Sn / Theta else 0.0)
                       - Ratio * Prev_S;
                  end;
               end if;
               Prev_C := C (K);
               Prev_S := S (K);
            end loop;
         end;
      end if;
   end Moments;

   function Mul_Linear (P : Five; Root : Real) return Five;
   function Mul_Linear (P : Five; Root : Real) return Five is
      Result : Five;
   begin
      for I in 0 .. 4 loop
         Result (I) := (if I = 0 then 0.0 else P (I - 1)) - Root * P (I);
      end loop;
      return Result;
   end Mul_Linear;

   function Coefficients (Y, Nodes : Five) return Five;
   function Coefficients (Y, Nodes : Five) return Five is
      Poly : Five := [others => 0.0];
   begin
      for J in 0 .. 4 loop
         declare
            Basis : Five := [0 => Y (J), others => 0.0];
         begin
            for I in 0 .. 4 loop
               if I /= J then
                  Basis := Mul_Linear (Basis, Nodes (I));
                  for B of Basis loop
                     B := B / (Nodes (J) - Nodes (I));
                  end loop;
               end if;
            end loop;
            for I in 0 .. 4 loop
               Poly (I) := Poly (I) + Basis (I);
            end loop;
         end;
      end loop;
      return Poly;
   end Coefficients;

   --  The estimate on one panel from five samples. Failed: F gave NaN or
   --  infinity at Bad_X.
   procedure Panel
     (F            : Integrand;
      Lo, Hi       : Real;
      Omega        : Real;
      Cosine       : Boolean;
      Nodes        : Five;
      Result       : out Real;
      Failed       : out Boolean;
      Bad_X, Bad_V : out Real);
   procedure Panel
     (F            : Integrand;
      Lo, Hi       : Real;
      Omega        : Real;
      Cosine       : Boolean;
      Nodes        : Five;
      Result       : out Real;
      Failed       : out Boolean;
      Bad_X, Bad_V : out Real)
   is
      Centre : constant Real := 0.5 * (Lo + Hi);
      Half   : constant Real := 0.5 * (Hi - Lo);
      Y      : Five := [others => 0.0];
      C, S   : Five;
      Sum    : Real := 0.0;
   begin
      Result := 0.0;
      Failed := False;
      Bad_X := 0.0;
      Bad_V := 0.0;
      for I in 0 .. 4 loop
         declare
            X : constant Real := Centre + Half * Nodes (I);
            V : constant Real := F (X);
         begin
            if not Floats.Is_Finite (V) then
               Failed := True;
               Bad_X := X;
               Bad_V := V;
               return;
            end if;
            Y (I) := V;
         end;
      end loop;
      Moments (Omega * Half, C, S);
      declare
         Poly : constant Five := Coefficients (Y, Nodes);
         Sc   : constant Real := Floats.Sin (Omega * Centre);
         Cc   : constant Real := Floats.Cos (Omega * Centre);
      begin
         for I in 0 .. 4 loop
            Sum :=
              Sum
              + Poly (I)
                * (if Cosine
                   then Cc * C (I) - Sc * S (I)
                   else Sc * C (I) + Cc * S (I));
         end loop;
      end;
      Result := Half * Sum;
   end Panel;

   type Entry_Type is record
      Lo, Hi, Est, Err : Real := 0.0;
   end record;
   type Stack_Type is array (0 .. Depth - 1) of Entry_Type;

   function Filon
     (F : Integrand; A, B, Omega : Real; Opts : Options; Cosine : Boolean)
      return Outcome;
   function Filon
     (F : Integrand; A, B, Omega : Real; Opts : Options; Cosine : Boolean)
      return Outcome
   is
      Bad                     : constant String_Access :=
        Invalid_Options (Opts);
      Result                  : Integral := Blank;
      R                       : constant Real := Real (0.70710678118654752440);
      Nodes                   : constant Five := [1.0, R, 0.0, -R, -1.0];
      Lo, Hi                  : Real;
      Sign                    : Real;
      Total                   : Real;
      First                   : Real;
      Stack                   : Stack_Type;
      Top                     : Natural;
      Done, Done_Err, Pending : Real := 0.0;
      Failed                  : Boolean;
      Bad_X, Bad_V            : Real;

      function Failure return Outcome
      is (Ok      => False,
          Failure => (Kind => Non_Finite_Value, X => Bad_X, Value => Bad_V));
   begin
      if Bad /= null then
         return (Ok => False, Failure => (Invalid_Input, Bad));
      end if;
      if not Floats.Is_Finite (A) or else not Floats.Is_Finite (B) then
         return
           (Ok      => False,
            Failure => (Invalid_Input, Finite_Msg'Unchecked_Access));
      end if;
      if not Floats.Is_Finite (Omega) then
         return
           (Ok      => False,
            Failure => (Invalid_Input, Omega_Msg'Unchecked_Access));
      end if;
      Result.Abserr := 0.0;
      Result.Result_Status := Converged;
      if A = B then
         return (Ok => True, Value => Result);
      end if;
      if A < B then
         Lo := A;
         Hi := B;
         Sign := 1.0;
      else
         Lo := B;
         Hi := A;
         Sign := -1.0;
      end if;
      Total := Hi - Lo;
      Panel (F, Lo, Hi, Omega, Cosine, Nodes, First, Failed, Bad_X, Bad_V);
      if Failed then
         return Failure;
      end if;
      Result.Evaluations := 5;
      Stack (0) := (Lo, Hi, First, abs First);
      Top := 1;
      Pending := First;
      while Top > 0 loop
         Top := Top - 1;
         declare
            L                        : constant Real := Stack (Top).Lo;
            H                        : constant Real := Stack (Top).Hi;
            Est                      : constant Real := Stack (Top).Est;
            Mid                      : Real;
            Left, Right, Diff, Share : Real;
            Tiny, Full               : Boolean;
         begin
            Pending := Pending - Est;
            if Result.Evaluations + 10 > Opts.Max_Evaluations then
               Top := Top + 1;
               Pending := Pending + Est;
               declare
                  Err : Real := Done_Err;
               begin
                  for I in 0 .. Top - 1 loop
                     Err := Err + Stack (I).Err;
                  end loop;
                  Result.Value := Sign * (Done + Pending);
                  Result.Abserr := Err;
               end;
               Result.Result_Status := Evaluation_Limit;
               return (Ok => True, Value => Result);
            end if;
            Mid := 0.5 * (L + H);
            Panel
              (F, L, Mid, Omega, Cosine, Nodes, Left, Failed, Bad_X, Bad_V);
            if Failed then
               return Failure;
            end if;
            Panel
              (F, Mid, H, Omega, Cosine, Nodes, Right, Failed, Bad_X, Bad_V);
            if Failed then
               return Failure;
            end if;
            Result.Evaluations := Result.Evaluations + 10;
            Result.Steps := Result.Steps + 1;
            Diff := abs (Left + Right - Est);
            Share :=
              Tolerance (Opts, Done + Pending + Left + Right)
              * ((H - L) / Total);
            Tiny := Mid <= L or else Mid >= H;
            Full := Top + 2 > Depth;
            if Diff <= Share or else Tiny or else Full then
               Done := Done + (Left + Right);
               Done_Err := Done_Err + Diff;
               if Full and then Diff > Share then
                  Result.Result_Status := Subdivision_Limit;
               end if;
            else
               Stack (Top) := (L, Mid, Left, Diff);
               Stack (Top + 1) := (Mid, H, Right, Diff);
               Top := Top + 2;
               Pending := Pending + (Left + Right);
            end if;
         end;
      end loop;
      Result.Value := Sign * Done;
      Result.Abserr := Done_Err;
      return (Ok => True, Value => Result);
   end Filon;

   function Filon_Sin
     (F : Integrand; A, B, Omega : Real; Opts : Options) return Outcome
   is (Filon (F, A, B, Omega, Opts, False));

   function Filon_Cos
     (F : Integrand; A, B, Omega : Real; Opts : Options) return Outcome
   is (Filon (F, A, B, Omega, Opts, True));
end Ricemath_Quad.Generic_Filon;
