package body Ricemath_Quad.Generic_Sampled
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   Empty_Reason  : aliased constant String :=
     "at least one sample is required";
   Finite_Reason : aliased constant String :=
     "samples and spacing must be finite";
   Length_Reason : aliased constant String :=
     "coordinates and samples must have equal lengths";

   --  Null when the values are valid, else the reason.
   function Validate (V : Real_Array) return String_Access;
   function Validate (V : Real_Array) return String_Access is
   begin
      if V'Length = 0 then
         return Empty_Reason'Unchecked_Access;
      end if;
      for E of V loop
         if not Floats.Is_Finite (E) then
            return Finite_Reason'Unchecked_Access;
         end if;
      end loop;
      return null;
   end Validate;

   function Both (Y : Real_Array; Dx : Real) return String_Access;
   function Both (Y : Real_Array; Dx : Real) return String_Access is
      R : constant String_Access := Validate (Y);
   begin
      if R /= null then
         return R;
      end if;
      return Validate (Real_Array'(1 => Dx));
   end Both;

   function Both_Arrays (X, Y : Real_Array) return String_Access;
   function Both_Arrays (X, Y : Real_Array) return String_Access is
      R : constant String_Access := Validate (X);
   begin
      if R /= null then
         return R;
      end if;
      return Validate (Y);
   end Both_Arrays;

   function Reject (R : String_Access) return Sample_Result;
   function Reject (R : String_Access) return Sample_Result
   is (Ok => False, Failure => (Kind => Invalid_Input, Reason => R));

   function Trapezoid (Y : Real_Array; Dx : Real) return Sample_Result is
      Bad : constant String_Access := Both (Y, Dx);
      V   : Real := 0.0;
   begin
      if Bad /= null then
         return Reject (Bad);
      end if;
      for I in Y'First .. Y'Last - 1 loop
         V := V + Dx * (Y (I) + Y (I + 1)) * 0.5;
      end loop;
      return (Ok => True, Value => V);
   end Trapezoid;

   function Trapezoid_X (X, Y : Real_Array) return Sample_Result is
      V : Real := 0.0;
   begin
      if X'Length /= Y'Length then
         return Reject (Length_Reason'Unchecked_Access);
      end if;
      declare
         Bad : constant String_Access := Both_Arrays (X, Y);
      begin
         if Bad /= null then
            return Reject (Bad);
         end if;
      end;
      for K in 0 .. X'Length - 2 loop
         V :=
           V
           + (X (X'First + K + 1) - X (X'First + K))
             * (Y (Y'First + K) + Y (Y'First + K + 1))
             * 0.5;
      end loop;
      return (Ok => True, Value => V);
   end Trapezoid_X;

   function Simpson (Y : Real_Array; Dx : Real) return Sample_Result is
      Base : constant Sample_Result := Trapezoid (Y, Dx);
      N    : constant Natural := Y'Length;
      Sum  : Real := 0.0;
      V    : Real;
      K    : Natural := 0;
   begin
      if not Base.Ok or else N < 3 then
         return Base;
      end if;
      while K + 2 < N loop
         Sum :=
           Sum
           + (Y (Y'First + K)
              + 4.0 * Y (Y'First + K + 1)
              + Y (Y'First + K + 2));
         K := K + 2;
      end loop;
      V := Sum * (Dx / 3.0);
      if N mod 2 = 0 then
         V :=
           V
           + (5.0
              * Dx
              / 12.0
              * Y (Y'Last)
              + 2.0 * Dx / 3.0 * Y (Y'Last - 1)
              - Dx / 12.0 * Y (Y'Last - 2));
      end if;
      return (Ok => True, Value => V);
   end Simpson;

   Few_Reason    : aliased constant String :=
     "at least two coordinates are required";
   X_Fin_Reason  : aliased constant String := "coordinates must be finite";
   Rise_Reason   : aliased constant String := "coordinates must rise strictly";
   Size_Reason   : aliased constant String :=
     "slices must have the lengths that the call requires";
   Samp_Reason   : aliased constant String := "samples must be finite";
   Unc_Reason    : aliased constant String :=
     "uncertainties must be finite and not negative";
   Limit_Reason  : aliased constant String :=
     "limits must satisfy x[0] <= a < b <= x[n-1]";
   Diag_Reason   : aliased constant String :=
     "covariance diagonal must not be negative";
   Psd_Reason    : aliased constant String :=
     "covariance matrix is not positive semidefinite";
   Window_Reason : aliased constant String :=
     "indices or baseline window out of range";

   --  1-based copy bounds are used inside: every public call slides its
   --  arrays to 1 .. Length first.

   function Check_X (X : Real_Array) return String_Access;
   function Check_X (X : Real_Array) return String_Access is
   begin
      if X'Length < 2 then
         return Few_Reason'Unchecked_Access;
      end if;
      for E of X loop
         if not Floats.Is_Finite (E) then
            return X_Fin_Reason'Unchecked_Access;
         end if;
      end loop;
      for I in X'First + 1 .. X'Last loop
         if X (I) <= X (I - 1) then
            return Rise_Reason'Unchecked_Access;
         end if;
      end loop;
      return null;
   end Check_X;

   function Check_Len (A, B : Natural) return String_Access;
   function Check_Len (A, B : Natural) return String_Access
   is (if A = B then null else Size_Reason'Unchecked_Access);

   function Check_Samples (Y : Real_Array) return String_Access;
   function Check_Samples (Y : Real_Array) return String_Access is
   begin
      for E of Y loop
         if not Floats.Is_Finite (E) then
            return Samp_Reason'Unchecked_Access;
         end if;
      end loop;
      return null;
   end Check_Samples;

   function Check_Unc (U : Real_Array) return String_Access;
   function Check_Unc (U : Real_Array) return String_Access is
   begin
      for E of U loop
         if not Floats.Is_Finite (E) or else E < 0.0 then
            return Unc_Reason'Unchecked_Access;
         end if;
      end loop;
      return null;
   end Check_Unc;

   --  The first reason that is not null.
   function First (A, B : String_Access) return String_Access
   is (if A /= null then A else B);

   function Fail_S (R : String_Access) return Status_Result
   is (Ok => False, Failure => (Kind => Invalid_Input, Reason => R));

   function Fail_U (R : String_Access) return Uncertain_Result
   is (Ok => False, Failure => (Kind => Invalid_Input, Reason => R));

   function Fail_V (R : String_Access) return Sample_Result
   is (Ok => False, Failure => (Kind => Invalid_Input, Reason => R));

   function Trap_Weight (X : Real_Array; I : Positive) return Real;
   function Trap_Weight (X : Real_Array; I : Positive) return Real is
      Left  : Real := 0.0;
      Right : Real := 0.0;
   begin
      if I > X'First then
         Left := X (I) - X (I - 1);
      end if;
      if I < X'Last then
         Right := X (I + 1) - X (I);
      end if;
      return (Left + Right) * 0.5;
   end Trap_Weight;

   type Triple is array (1 .. 3) of Real;

   function Head_Weights (H0, H1 : Real) return Triple;
   function Head_Weights (H0, H1 : Real) return Triple is
      S : constant Real := H0 + H1;
      K : constant Real := H0 / 6.0;
   begin
      return
        [K * ((2.0 * H0 + 3.0 * H1) / S),
         K * ((H0 + 3.0 * H1) / H1),
         K * (0.0 - H0 * H0 / (H1 * S))];
   end Head_Weights;

   function Tail_Weights (H0, H1 : Real) return Triple;
   function Tail_Weights (H0, H1 : Real) return Triple is
      S : constant Real := H0 + H1;
      K : constant Real := H1 / 6.0;
   begin
      return
        [K * (0.0 - H1 * H1 / (H0 * S)),
         K * ((H1 + 3.0 * H0) / H0),
         K * ((2.0 * H1 + 3.0 * H0) / S)];
   end Tail_Weights;

   function Pair_Weights (H0, H1 : Real) return Triple;
   function Pair_Weights (H0, H1 : Real) return Triple is
      S : constant Real := H0 + H1;
      K : constant Real := S / 6.0;
   begin
      return
        [K * (2.0 - H1 / H0), K * (S * S / (H0 * H1)), K * (2.0 - H0 / H1)];
   end Pair_Weights;

   --  Weights times Y (First .. First + 2).
   function Dot3 (W : Triple; Y : Real_Array; First : Positive) return Real;
   function Dot3 (W : Triple; Y : Real_Array; First : Positive) return Real is
      Acc : Real := 0.0;
   begin
      for K in 1 .. 3 loop
         if First + K - 1 <= Y'Last then
            Acc := Acc + W (K) * Y (First + K - 1);
         end if;
      end loop;
      return Acc;
   end Dot3;

   procedure Weights_Trapezoid_X
     (X : Real_Array; Weights : out Real_Array; Status : out Status_Result)
   is
      XX  : constant Real_Array (1 .. X'Length) := X;
      Bad : constant String_Access :=
        First (Check_X (XX), Check_Len (X'Length, Weights'Length));
   begin
      Weights := [others => 0.0];
      Status := (Ok => True);
      if Bad /= null then
         Status := Fail_S (Bad);
         return;
      end if;
      declare
         Tmp : Real_Array (1 .. XX'Length);
      begin
         for I in Tmp'Range loop
            Tmp (I) := Trap_Weight (XX, I);
         end loop;
         Weights := Tmp;
      end;
   end Weights_Trapezoid_X;

   procedure Cumulative_Trapezoid_X
     (X, Y : Real_Array; Running : out Real_Array; Status : out Status_Result)
   is
      XX  : constant Real_Array (1 .. X'Length) := X;
      Bad : constant String_Access :=
        First
          (First (Check_X (XX), Check_Len (X'Length, Y'Length)),
           First (Check_Len (X'Length, Running'Length), Check_Samples (Y)));
   begin
      Running := [others => 0.0];
      Status := (Ok => True);
      if Bad /= null then
         Status := Fail_S (Bad);
         return;
      end if;
      declare
         YY  : constant Real_Array (1 .. Y'Length) := Y;
         Tmp : Real_Array (1 .. XX'Length) := [others => 0.0];
         Acc : Real := 0.0;
      begin
         for I in 2 .. XX'Length loop
            Acc := Acc + (XX (I) - XX (I - 1)) * (YY (I - 1) + YY (I)) * 0.5;
            Tmp (I) := Acc;
         end loop;
         Running := Tmp;
      end;
   end Cumulative_Trapezoid_X;

   procedure Cumulative_Trapezoid
     (Y       : Real_Array;
      Dx      : Real;
      Running : out Real_Array;
      Status  : out Status_Result)
   is
      Bad : constant String_Access :=
        First (Both (Y, Dx), Check_Len (Y'Length, Running'Length));
   begin
      Running := [others => 0.0];
      Status := (Ok => True);
      if Bad /= null then
         Status := Fail_S (Bad);
         return;
      end if;
      declare
         YY  : constant Real_Array (1 .. Y'Length) := Y;
         Tmp : Real_Array (1 .. YY'Length) := [others => 0.0];
         Acc : Real := 0.0;
      begin
         for I in 2 .. YY'Length loop
            Acc := Acc + Dx * (YY (I - 1) + YY (I)) * 0.5;
            Tmp (I) := Acc;
         end loop;
         Running := Tmp;
      end;
   end Cumulative_Trapezoid;

   procedure Weights_Simpson_X
     (X : Real_Array; Weights : out Real_Array; Status : out Status_Result)
   is
      XX  : constant Real_Array (1 .. X'Length) := X;
      Bad : constant String_Access :=
        First (Check_X (XX), Check_Len (X'Length, Weights'Length));
   begin
      Weights := [others => 0.0];
      Status := (Ok => True);
      if Bad /= null then
         Status := Fail_S (Bad);
         return;
      end if;
      if XX'Length = 2 then
         Weights_Trapezoid_X (XX, Weights, Status);
         return;
      end if;
      declare
         N         : constant Natural := XX'Length;
         Intervals : constant Natural := N - 1;
         Tmp       : Real_Array (1 .. N) := [others => 0.0];
      begin
         for P in 0 .. Intervals / 2 - 1 loop
            declare
               I : constant Positive := 2 * P + 1;
               W : constant Triple :=
                 Pair_Weights (XX (I + 1) - XX (I), XX (I + 2) - XX (I + 1));
            begin
               for K in 1 .. 3 loop
                  Tmp (I + K - 1) := Tmp (I + K - 1) + W (K);
               end loop;
            end;
         end loop;
         if Intervals mod 2 = 1 then
            declare
               W : constant Triple :=
                 Tail_Weights (XX (N - 1) - XX (N - 2), XX (N) - XX (N - 1));
            begin
               for K in 1 .. 3 loop
                  Tmp (N - 3 + K) := Tmp (N - 3 + K) + W (K);
               end loop;
            end;
         end if;
         Weights := Tmp;
      end;
   end Weights_Simpson_X;

   function Simpson_X (X, Y : Real_Array) return Sample_Result is
      XX  : constant Real_Array (1 .. X'Length) := X;
      Bad : constant String_Access :=
        First
          (Check_X (XX),
           First (Check_Len (X'Length, Y'Length), Check_Samples (Y)));
   begin
      if Bad /= null then
         return Fail_V (Bad);
      end if;
      declare
         YY        : constant Real_Array (1 .. Y'Length) := Y;
         N         : constant Natural := XX'Length;
         Intervals : constant Natural := N - 1;
         Sum       : Real := 0.0;
      begin
         if N = 2 then
            return
              (Ok    => True,
               Value => (XX (2) - XX (1)) * (YY (1) + YY (2)) * 0.5);
         end if;
         for P in 0 .. Intervals / 2 - 1 loop
            declare
               I : constant Positive := 2 * P + 1;
            begin
               Sum :=
                 Sum
                 + Dot3
                     (Pair_Weights
                        (XX (I + 1) - XX (I), XX (I + 2) - XX (I + 1)),
                      YY,
                      I);
            end;
         end loop;
         if Intervals mod 2 = 1 then
            Sum :=
              Sum
              + Dot3
                  (Tail_Weights (XX (N - 1) - XX (N - 2), XX (N) - XX (N - 1)),
                   YY,
                   N - 2);
         end if;
         return (Ok => True, Value => Sum);
      end;
   end Simpson_X;

   procedure Cumulative_Simpson_X
     (X, Y : Real_Array; Running : out Real_Array; Status : out Status_Result)
   is
      XX  : constant Real_Array (1 .. X'Length) := X;
      Bad : constant String_Access :=
        First
          (First (Check_X (XX), Check_Len (X'Length, Y'Length)),
           First (Check_Len (X'Length, Running'Length), Check_Samples (Y)));
   begin
      Running := [others => 0.0];
      Status := (Ok => True);
      if Bad /= null then
         Status := Fail_S (Bad);
         return;
      end if;
      declare
         YY  : constant Real_Array (1 .. Y'Length) := Y;
         N   : constant Natural := XX'Length;
         Tmp : Real_Array (1 .. N) := [others => 0.0];
         Acc : Real := 0.0;
      begin
         for I in 1 .. N - 1 loop
            if N = 2 then
               Acc := Acc + (XX (2) - XX (1)) * (YY (1) + YY (2)) * 0.5;
            elsif I = 1 then
               Acc :=
                 Acc
                 + Dot3
                     (Head_Weights (XX (2) - XX (1), XX (3) - XX (2)), YY, 1);
            else
               Acc :=
                 Acc
                 + Dot3
                     (Tail_Weights (XX (I) - XX (I - 1), XX (I + 1) - XX (I)),
                      YY,
                      I - 1);
            end if;
            Tmp (I + 1) := Acc;
         end loop;
         Running := Tmp;
      end;
   end Cumulative_Simpson_X;

   procedure Weights_Between
     (X       : Real_Array;
      A, B    : Real;
      Weights : out Real_Array;
      Status  : out Status_Result)
   is
      XX  : constant Real_Array (1 .. X'Length) := X;
      Bad : constant String_Access :=
        First (Check_X (XX), Check_Len (X'Length, Weights'Length));
   begin
      Weights := [others => 0.0];
      Status := (Ok => True);
      if Bad /= null then
         Status := Fail_S (Bad);
         return;
      end if;
      if not Floats.Is_Finite (A)
        or else not Floats.Is_Finite (B)
        or else A >= B
        or else A < XX (1)
        or else B > XX (XX'Last)
      then
         Status := Fail_S (Limit_Reason'Unchecked_Access);
         return;
      end if;
      declare
         Tmp : Real_Array (1 .. XX'Length) := [others => 0.0];
      begin
         for I in 1 .. XX'Length - 1 loop
            declare
               Lo : constant Real := Floats.Fmax (A, XX (I));
               Hi : constant Real := Floats.Fmin (B, XX (I + 1));
            begin
               if Lo < Hi then
                  declare
                     H      : constant Real := XX (I + 1) - XX (I);
                     S_Lo   : constant Real := (Lo - XX (I)) / H;
                     S_Hi   : constant Real := (Hi - XX (I)) / H;
                     Half_W : constant Real := (Hi - Lo) * 0.5;
                  begin
                     Tmp (I) :=
                       Tmp (I) + Half_W * ((1.0 - S_Lo) + (1.0 - S_Hi));
                     Tmp (I + 1) := Tmp (I + 1) + Half_W * (S_Lo + S_Hi);
                  end;
               end if;
            end;
         end loop;
         Weights := Tmp;
      end;
   end Weights_Between;

   --  Weighted sum and root of the sum of (w u)^2; arrays have equal length.
   function Weighted (W, Y, U : Real_Array) return Uncertain_Result;
   function Weighted (W, Y, U : Real_Array) return Uncertain_Result is
      Value : Real := 0.0;
      Var   : Real := 0.0;
   begin
      for K in 0 .. W'Length - 1 loop
         declare
            T : constant Real := W (W'First + K) * U (U'First + K);
         begin
            Value := Value + W (W'First + K) * Y (Y'First + K);
            Var := Var + T * T;
         end;
      end loop;
      return (Ok => True, Value => Value, Uncertainty => Floats.Sqrt (Var));
   end Weighted;

   function Trapezoid_X_U (X, Y, U_Y : Real_Array) return Uncertain_Result is
      XX  : constant Real_Array (1 .. X'Length) := X;
      Bad : constant String_Access :=
        First
          (First (Check_X (XX), Check_Len (X'Length, Y'Length)),
           First
             (First (Check_Len (X'Length, U_Y'Length), Check_Samples (Y)),
              Check_Unc (U_Y)));
   begin
      if Bad /= null then
         return Fail_U (Bad);
      end if;
      declare
         W : Real_Array (1 .. XX'Length);
      begin
         for I in W'Range loop
            W (I) := Trap_Weight (XX, I);
         end loop;
         return Weighted (W, Y, U_Y);
      end;
   end Trapezoid_X_U;

   function Simpson_X_U
     (X, Y, U_Y : Real_Array; Work : in out Real_Array) return Uncertain_Result
   is
      Bad : constant String_Access :=
        First
          (First
             (Check_Len (X'Length, Y'Length),
              Check_Len (X'Length, U_Y'Length)),
           First (Check_Samples (Y), Check_Unc (U_Y)));
      St  : Status_Result;
   begin
      if Bad /= null then
         return Fail_U (Bad);
      end if;
      Weights_Simpson_X (X, Work, St);
      if not St.Ok then
         return (Ok => False, Failure => St.Failure);
      end if;
      return Weighted (Work, Y, U_Y);
   end Simpson_X_U;

   function Integral_U_Cov
     (Weights, Y, Cov : Real_Array) return Uncertain_Result
   is
      N   : constant Natural := Weights'Length;
      Bad : constant String_Access :=
        First
          (First (Check_Len (N, Y'Length), Check_Len (N * N, Cov'Length)),
           First
             (Check_Samples (Y),
              First (Check_Samples (Weights), Check_Samples (Cov))));
   begin
      if Bad /= null then
         return Fail_U (Bad);
      end if;
      declare
         W     : constant Real_Array (1 .. N) := Weights;
         YY    : constant Real_Array (1 .. N) := Y;
         C     : constant Real_Array (1 .. N * N) := Cov;
         Value : Real := 0.0;
         Var   : Real := 0.0;
         Scale : Real := 0.0;
      begin
         for I in 1 .. N loop
            if C ((I - 1) * N + I) < 0.0 then
               return Fail_U (Diag_Reason'Unchecked_Access);
            end if;
            Value := Value + W (I) * YY (I);
            declare
               Row : Real := 0.0;
            begin
               for J in 1 .. N loop
                  Row := Row + C ((I - 1) * N + J) * W (J);
                  Scale := Scale + abs (W (I) * C ((I - 1) * N + J) * W (J));
               end loop;
               Var := Var + W (I) * Row;
            end;
         end loop;
         if Var < 0.0 then
            if abs Var > Scale * Floats.Epsilon * 8.0 * Real (N) then
               return Fail_U (Psd_Reason'Unchecked_Access);
            end if;
            Var := 0.0;
         end if;
         return (Ok => True, Value => Value, Uncertainty => Floats.Sqrt (Var));
      end;
   end Integral_U_Cov;

   function Integral_U_With_Common
     (Weights, Y, U_Y : Real_Array; U_Common : Real) return Uncertain_Result
   is
      Bad : constant String_Access :=
        First
          (First
             (Check_Len (Weights'Length, Y'Length),
              Check_Len (Weights'Length, U_Y'Length)),
           First
             (First (Check_Samples (Weights), Check_Samples (Y)),
              First
                (Check_Unc (U_Y), Check_Unc (Real_Array'(1 => U_Common)))));
   begin
      if Bad /= null then
         return Fail_U (Bad);
      end if;
      declare
         R  : constant Uncertain_Result := Weighted (Weights, Y, U_Y);
         Sw : Real := 0.0;
      begin
         for E of Weights loop
            Sw := Sw + E;
         end loop;
         declare
            C : constant Real := U_Common * Sw;
         begin
            return
              (Ok          => True,
               Value       => R.Value,
               Uncertainty =>
                 Floats.Sqrt (R.Uncertainty * R.Uncertainty + C * C));
         end;
      end;
   end Integral_U_With_Common;

   function Trapezoid_XY_U
     (X, U_X, Y, U_Y : Real_Array) return Uncertain_Result
   is
      XX  : constant Real_Array (1 .. X'Length) := X;
      Bad : constant String_Access :=
        First
          (First (Check_X (XX), Check_Len (X'Length, U_X'Length)),
           First
             (First
                (Check_Len (X'Length, Y'Length),
                 Check_Len (X'Length, U_Y'Length)),
              First
                (Check_Samples (Y),
                 First (Check_Unc (U_X), Check_Unc (U_Y)))));
   begin
      if Bad /= null then
         return Fail_U (Bad);
      end if;
      declare
         N     : constant Natural := XX'Length;
         YY    : constant Real_Array (1 .. N) := Y;
         UX    : constant Real_Array (1 .. N) := U_X;
         UY    : constant Real_Array (1 .. N) := U_Y;
         Value : Real := 0.0;
         Var   : Real := 0.0;
      begin
         for I in 1 .. N loop
            declare
               W : constant Real := Trap_Weight (XX, I);
               D : constant Real :=
                 (if I = 1
                  then 0.0 - (YY (1) + YY (2)) * 0.5
                  elsif I = N
                  then (YY (N - 1) + YY (N)) * 0.5
                  else (YY (I - 1) - YY (I + 1)) * 0.5);
               P : constant Real := W * UY (I);
               Q : constant Real := D * UX (I);
            begin
               Value := Value + W * YY (I);
               Var := Var + (P * P + Q * Q);
            end;
         end loop;
         return (Ok => True, Value => Value, Uncertainty => Floats.Sqrt (Var));
      end;
   end Trapezoid_XY_U;

   function Peak_Area_With_Baseline
     (X, Y, U_Y : Real_Array; I_Start, I_End, N_Base : Natural)
      return Uncertain_Result
   is
      XX  : constant Real_Array (1 .. X'Length) := X;
      Bad : constant String_Access :=
        First
          (First (Check_X (XX), Check_Len (X'Length, Y'Length)),
           First
             (Check_Len (X'Length, U_Y'Length),
              First (Check_Samples (Y), Check_Unc (U_Y))));
      N   : constant Natural := X'Length;
   begin
      if Bad /= null then
         return Fail_U (Bad);
      end if;
      if N_Base = 0
        or else I_Start >= I_End
        or else I_End >= N
        or else I_Start + 1 < N_Base
        or else I_End + N_Base > N
      then
         return Fail_U (Window_Reason'Unchecked_Access);
      end if;
      declare
         YY      : constant Real_Array (1 .. N) := Y;
         UY      : constant Real_Array (1 .. N) := U_Y;
         Nb      : constant Real := Real (N_Base);
         First_I : constant Natural := I_Start + 1 - N_Base;
         Last_I  : constant Natural := I_End + N_Base - 1;
         Xa      : Real := 0.0;
         Xb      : Real := 0.0;
         Value   : Real := 0.0;
         Var     : Real := 0.0;
      begin
         for K in 0 .. N_Base - 1 loop
            Xa := Xa + XX (First_I + K + 1);
            Xb := Xb + XX (I_End + K + 1);
         end loop;
         Xa := Xa / Nb;
         Xb := Xb / Nb;
         declare
            Xs      : constant Real := XX (I_Start + 1);
            Xe      : constant Real := XX (I_End + 1);
            Width   : constant Real := Xe - Xs;
            C       : constant Real := ((Xs + Xe) * 0.5 - Xa) / (Xb - Xa);
            G_Start : constant Real := Width * (1.0 - C) / Nb;
            G_End   : constant Real := Width * C / Nb;
         begin
            for I in First_I .. Last_I loop
               declare
                  Left  : constant Real :=
                    (if I > I_Start and then I <= I_End
                     then XX (I + 1) - XX (I)
                     else 0.0);
                  Right : constant Real :=
                    (if I >= I_Start and then I < I_End
                     then XX (I + 2) - XX (I + 1)
                     else 0.0);
                  W     : Real := (Left + Right) * 0.5;
                  T     : Real;
               begin
                  if I <= I_Start then
                     W := W - G_Start;
                  end if;
                  if I >= I_End then
                     W := W - G_End;
                  end if;
                  Value := Value + W * YY (I + 1);
                  T := W * UY (I + 1);
                  Var := Var + T * T;
               end;
            end loop;
         end;
         return (Ok => True, Value => Value, Uncertainty => Floats.Sqrt (Var));
      end;
   end Peak_Area_With_Baseline;
end Ricemath_Quad.Generic_Sampled;
