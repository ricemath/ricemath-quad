package body Ricemath_Quad.Generic_Romberg
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   use Types;

   Limits_Reason : aliased constant String := "the limits must be finite";

   type Table is array (0 .. 19) of Real;

   --  Sum of the new midpoints of a level; Bad_X and Bad_V receive the
   --  first point where F is not finite.
   procedure Midpoints
     (F       : Integrand;
      A, H    : Real;
      Count   : Natural;
      Sum     : out Real;
      Failure : out Boolean;
      Bad_X   : out Real;
      Bad_V   : out Real);
   procedure Midpoints
     (F       : Integrand;
      A, H    : Real;
      Count   : Natural;
      Sum     : out Real;
      Failure : out Boolean;
      Bad_X   : out Real;
      Bad_V   : out Real)
   is
      V : Real;
      X : Real;
   begin
      Sum := 0.0;
      Bad_X := 0.0;
      Bad_V := 0.0;
      Failure := False;
      for I in 0 .. Count - 1 loop
         X := A + Real (2 * I + 1) * H;
         V := F (X);
         if not Floats.Is_Finite (V) then
            Failure := True;
            Bad_X := X;
            Bad_V := V;
            return;
         end if;
         Sum := Sum + V;
      end loop;
   end Midpoints;

   --  One Richardson row update after the trapezoid of level K.
   procedure Extrapolate
     (T : in out Table; K : Positive; Sum, H : Real; Newest : out Real);
   procedure Extrapolate
     (T : in out Table; K : Positive; Sum, H : Real; Newest : out Real)
   is
      Previous : Real := T (0);
      Power    : Real := 1.0;
      Old      : Real;
   begin
      T (0) := 0.5 * T (0) + H * Sum;
      Newest := T (0);
      for J in 1 .. K loop
         Power := Power * 4.0;
         Old := T (J);
         T (J) := Newest + (Newest - Previous) / (Power - 1.0);
         Previous := Old;
         Newest := T (J);
      end loop;
   end Extrapolate;

   function Romberg
     (F : Integrand; A, B : Real; Opts : Types.Options) return Types.Outcome
   is
      Bad    : constant String_Access := Invalid_Options (Opts);
      Result : Integral := Blank;
      T      : Table := [others => 0.0];
      Width  : Real;
      F1, F2 : Real;
      Sum    : Real;
      Bad_X  : Real;
      Bad_V  : Real;
      Newest : Real;
      H      : Real;
      Points : Natural;
      Fail   : Boolean;
   begin
      if Bad /= null then
         return (Ok => False, Failure => (Invalid_Input, Bad));
      elsif not Floats.Is_Finite (A) or else not Floats.Is_Finite (B) then
         return
           (Ok      => False,
            Failure => (Invalid_Input, Limits_Reason'Access));
      elsif A = B then
         return (Ok => True, Value => Result);
      end if;
      Result.Abserr := Floats.Max_Value;
      Result.Result_Status := Evaluation_Limit;
      if Opts.Max_Evaluations < 2 then
         return (Ok => True, Value => Result);
      end if;
      Width := B - A;
      F1 := F (A);
      if not Floats.Is_Finite (F1) then
         return (Ok => False, Failure => (Non_Finite_Value, A, F1));
      end if;
      F2 := F (B);
      if not Floats.Is_Finite (F2) then
         return (Ok => False, Failure => (Non_Finite_Value, B, F2));
      end if;
      T (0) := Width * 0.5 * (F1 + F2);
      Result.Value := T (0);
      Result.Evaluations := 2;
      Result.Steps := 1;
      for K in 1 .. 19 loop
         Points := 2 ** (K - 1);
         if Points > Opts.Max_Evaluations - Result.Evaluations then
            return (Ok => True, Value => Result);
         end if;
         H := Width / Real (2 ** K);
         Midpoints (F, A, H, Points, Sum, Fail, Bad_X, Bad_V);
         if Fail then
            return
              (Ok => False, Failure => (Non_Finite_Value, Bad_X, Bad_V));
         end if;
         Extrapolate (T, K, Sum, H, Newest);
         Result.Abserr := abs (Newest - Result.Value);
         Result.Value := Newest;
         Result.Evaluations := Result.Evaluations + Points;
         Result.Steps := Result.Steps + 1;
         if K >= 5 and then Result.Abserr <= Tolerance (Opts, Result.Value)
         then
            Result.Result_Status := Converged;
            return (Ok => True, Value => Result);
         end if;
      end loop;
      Result.Result_Status := No_Convergence;
      return (Ok => True, Value => Result);
   end Romberg;
end Ricemath_Quad.Generic_Romberg;
