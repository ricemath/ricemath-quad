with Ricemath_Quad.Generated_Tables;

package body Ricemath_Quad.Generic_Qags
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   use Types;
   use Kronrod;

   Max : constant Real := Floats.Max_Value;

   ---------------------------------------------------------------------
   --  The condensed epsilon table of dqelg (zero-based indices).
   ---------------------------------------------------------------------

   type Table_Values is array (0 .. 51) of Real;

   type Epsilon_Table is record
      Epstab : Table_Values := [others => 0.0];
      Res3la : Table_Values := [others => 0.0];
      N      : Natural := 0;
      Nres   : Natural := 0;
   end record;

   type Extrapolation is record
      Value, Abserr : Real;
   end record;

   procedure Append (T : in out Epsilon_Table; V : Real);
   procedure Append (T : in out Epsilon_Table; V : Real) is
   begin
      if T.N = 50 then
         for I in 0 .. 47 loop
            T.Epstab (I) := T.Epstab (I + 2);
         end loop;
         T.N := 48;
      end if;
      T.Epstab (T.N) := V;
      T.N := T.N + 1;
   end Append;

   function Estimate (V, Abserr : Real) return Extrapolation;
   function Estimate (V, Abserr : Real) return Extrapolation
   is ((V, Floats.Fmax (Abserr, 5.0 * Floats.Epsilon * abs V)));

   procedure Diagonal
     (T         : in out Epsilon_Table;
      V         : Real;
      Result    : out Real;
      Abserr    : out Real;
      Converged : out Boolean);
   procedure Diagonal
     (T         : in out Epsilon_Table;
      V         : Real;
      Result    : out Real;
      Abserr    : out Real;
      Converged : out Boolean)
   is
      Newelm : constant Natural := (T.N - 1) / 2;
      K1     : Integer := T.N - 1;
      I      : Natural := 1;
   begin
      Result := V;
      Abserr := Max;
      Converged := False;
      T.Epstab (T.N + 1) := T.Epstab (T.N - 1);
      T.Epstab (T.N - 1) := Max;
      while I <= Newelm loop
         declare
            K2     : constant Integer := K1 - 1;
            K3     : constant Integer := K1 - 2;
            Res    : Real := T.Epstab (K1 + 2);
            E0     : constant Real := T.Epstab (K3);
            E1     : constant Real := T.Epstab (K2);
            E2     : constant Real := Res;
            E1abs  : constant Real := abs E1;
            Delta2 : constant Real := E2 - E1;
            Err2   : constant Real := abs Delta2;
            Tol2   : constant Real :=
              Floats.Fmax (abs E2, E1abs) * Floats.Epsilon;
            Delta3 : constant Real := E1 - E0;
            Err3   : constant Real := abs Delta3;
            Tol3   : constant Real :=
              Floats.Fmax (E1abs, abs E0) * Floats.Epsilon;
            E3     : Real;
            Delta1 : Real;
            Err1   : Real;
            Tol1   : Real;
            Ss     : Real;
            Error  : Real;
         begin
            if Err2 <= Tol2 and then Err3 <= Tol3 then
               Result := Res;
               Abserr := Err2 + Err3;
               T.Epstab (K1) := E1;
               T.N := I + I - 1;
               Converged := True;
               exit;
            end if;
            E3 := T.Epstab (K1);
            T.Epstab (K1) := E1;
            Delta1 := E1 - E3;
            Err1 := abs Delta1;
            Tol1 := Floats.Fmax (E1abs, abs E3) * Floats.Epsilon;
            if Err1 <= Tol1 or else Err2 <= Tol2 or else Err3 <= Tol3 then
               T.N := I + I - 1;
               exit;
            end if;
            Ss := (1.0 / Delta1 + 1.0 / Delta2) - 1.0 / Delta3;
            if abs (Ss * E1) <= 0.0001 then
               T.N := I + I - 1;
               exit;
            end if;
            Res := E1 + 1.0 / Ss;
            T.Epstab (K1) := Res;
            K1 := K1 - 2;
            Error := Err2 + abs (Res - E2) + Err3;
            if Error <= Abserr then
               Abserr := Error;
               Result := Res;
            end if;
            I := I + 1;
         end;
      end loop;
   end Diagonal;

   procedure Compact (T : in out Epsilon_Table; Num : Natural);
   procedure Compact (T : in out Epsilon_Table; Num : Natural) is
      Newelm : constant Natural := (Num - 1) / 2;
      Ib     : Natural := (if Num mod 2 = 0 then 1 else 0);
   begin
      if T.N = 50 then
         T.N := 49;
      end if;
      for K in 0 .. Newelm loop
         T.Epstab (Ib) := T.Epstab (Ib + 2);
         Ib := Ib + 2;
      end loop;
      if Num /= T.N then
         declare
            Offset : constant Natural := Num - T.N;
         begin
            for K in 0 .. T.N - 1 loop
               T.Epstab (K) := T.Epstab (Offset + K);
            end loop;
         end;
      end if;
   end Compact;

   function Push (T : in out Epsilon_Table; V : Real) return Extrapolation;
   function Push (T : in out Epsilon_Table; V : Real) return Extrapolation is
      Num       : Natural;
      Result    : Real;
      Abserr    : Real;
      Converged : Boolean;
   begin
      Append (T, V);
      T.Nres := T.Nres + 1;
      if T.N < 3 then
         return Estimate (V, Max);
      end if;
      Num := T.N;
      Diagonal (T, V, Result, Abserr, Converged);
      Compact (T, Num);
      if Converged then
         return Estimate (Result, Abserr);
      end if;
      if T.Nres < 4 then
         T.Res3la (T.Nres - 1) := Result;
         Abserr := Max;
      else
         Abserr :=
           abs (Result - T.Res3la (2))
           + abs (Result - T.Res3la (1))
           + abs (Result - T.Res3la (0));
         T.Res3la (0) := T.Res3la (1);
         T.Res3la (1) := T.Res3la (2);
         T.Res3la (2) := Result;
      end if;
      return Estimate (Result, Abserr);
   end Push;

   ---------------------------------------------------------------------
   --  The rules: Gk21 on a finite interval, the 15-point rule of dqk15i.
   ---------------------------------------------------------------------

   type Rule_Kind is record
      F     : Gauss.Integrand;
      Gk21  : Boolean;
      Bound : Real;
      Inf   : Integer;
   end record;

   function Rule15i (K : Rule_Kind; A, B : Real) return Estimate_Result;
   function Rule15i (K : Rule_Kind; A, B : Real) return Estimate_Result is
      Tab : constant Generated_Tables.Pair :=
        Generated_Tables.Gauss_Kronrod (Generated_Tables.Gk15);
      function Xgk (J : Natural) return Real
      is (Real (Tab.Xgk (Tab.Xgk'First + J)));
      function Wgk (J : Natural) return Real
      is (Real (Tab.Wgk (Tab.Wgk'First + J)));
      function Wg (J : Natural) return Real
      is (Real (Tab.Wg (Tab.Wg'First + J)));

      Failed         : Boolean := False;
      Fail_X, Fail_V : Real := 0.0;
      Dinf           : constant Real := (if K.Inf < 0 then -1.0 else 1.0);
      Centr          : constant Real := 0.5 * (A + B);
      Hlgth          : constant Real := 0.5 * (B - A);

      procedure Eval (X : Real; V : out Real);
      procedure Eval (X : Real; V : out Real) is
      begin
         V := 0.0;
         if not Failed then
            V := K.F (X);
            if not Floats.Is_Finite (V) then
               Failed := True;
               Fail_X := X;
               Fail_V := V;
            end if;
         end if;
      end Eval;

      Tabsc, Fval, Fc, Gauss_Sum, Kronrod_Sum, Resabs, Reskh : Real;
      Resasc, Abserr, Epmach50, Result                       : Real;
      Fv1, Fv2                                               :
        array (0 .. 6) of Real := [others => 0.0];
   begin
      Tabsc := K.Bound + Dinf * (1.0 - Centr) / Centr;
      Eval (Tabsc, Fval);
      if K.Inf = 2 then
         declare
            Extra : Real;
         begin
            Eval (-Tabsc, Extra);
            Fval := Fval + Extra;
         end;
      end if;
      Fc := (Fval / Centr) / Centr;
      Gauss_Sum := Wg (3) * Fc;
      Kronrod_Sum := Wgk (7) * Fc;
      Resabs := abs Kronrod_Sum;
      for J in 0 .. 6 loop
         declare
            Absc                : constant Real := Hlgth * Xgk (J);
            Absc1               : constant Real := Centr - Absc;
            Absc2               : constant Real := Centr + Absc;
            Tabsc1              : constant Real :=
              K.Bound + Dinf * (1.0 - Absc1) / Absc1;
            Tabsc2              : constant Real :=
              K.Bound + Dinf * (1.0 - Absc2) / Absc2;
            Fval1, Fval2, Extra : Real;
            Wgj                 : constant Real :=
              (if J mod 2 = 1 then Wg (J / 2) else 0.0);
         begin
            Eval (Tabsc1, Fval1);
            Eval (Tabsc2, Fval2);
            if K.Inf = 2 then
               Eval (-Tabsc1, Extra);
               Fval1 := Fval1 + Extra;
               Eval (-Tabsc2, Extra);
               Fval2 := Fval2 + Extra;
            end if;
            Fval1 := (Fval1 / Absc1) / Absc1;
            Fval2 := (Fval2 / Absc2) / Absc2;
            Fv1 (J) := Fval1;
            Fv2 (J) := Fval2;
            Gauss_Sum := Gauss_Sum + Wgj * (Fval1 + Fval2);
            Kronrod_Sum := Kronrod_Sum + Wgk (J) * (Fval1 + Fval2);
            Resabs := Resabs + Wgk (J) * (abs Fval1 + abs Fval2);
         end;
      end loop;
      if Failed then
         return
           (Ok      => False,
            Failure =>
              (Kind => Non_Finite_Value, X => Fail_X, Value => Fail_V));
      end if;
      Reskh := Kronrod_Sum * 0.5;
      Resasc := Wgk (7) * abs (Fc - Reskh);
      for J in 0 .. 6 loop
         Resasc :=
           Resasc + Wgk (J) * (abs (Fv1 (J) - Reskh) + abs (Fv2 (J) - Reskh));
      end loop;
      Result := Kronrod_Sum * Hlgth;
      Resabs := Resabs * Hlgth;
      Resasc := Resasc * Hlgth;
      Abserr := abs ((Kronrod_Sum - Gauss_Sum) * Hlgth);
      if Resasc /= 0.0 and then Abserr /= 0.0 then
         Abserr :=
           Resasc
           * Floats.Fmin (1.0, Floats.Powf (200.0 * Abserr / Resasc, 1.5));
      end if;
      Epmach50 := 50.0 * Floats.Epsilon;
      if Resabs > Floats.Min_Positive / Epmach50 then
         Abserr := Floats.Fmax (Epmach50 * Resabs, Abserr);
      end if;
      return
        (Ok    => True,
         Value =>
           (Result, Abserr, Resabs, Resasc, (if K.Inf = 2 then 30 else 15)));
   end Rule15i;

   function Apply (K : Rule_Kind; A, B : Real) return Estimate_Result;
   function Apply (K : Rule_Kind; A, B : Real) return Estimate_Result
   is (if K.Gk21
       then Gauss_Kronrod (K.F, A, B, Generated_Tables.Gk21)
       else Rule15i (K, A, B));

   ---------------------------------------------------------------------
   --  The adaptive loop of dqagse.
   ---------------------------------------------------------------------

   type Segment is record
      A, B, Result, Abserr : Real;
      Level                : Natural;
   end record;

   type Segment_Array is array (Natural range <>) of Segment;
   type Index_Array is array (Natural range <>) of Natural;

   type Control is (Stop, Go_On, Do_Extrapolate);

   type State (N : Natural) is record
      Segs                     : Segment_Array (0 .. N) :=
        [others => (0.0, 0.0, 0.0, 0.0, 0)];
      Len                      : Natural := 0;
      Order                    : Index_Array (0 .. N) := [others => 0];
      Table                    : Epsilon_Table;
      Out_Value, Out_Abserr    : Real := 0.0;
      Evaluations, Steps       : Natural := 0;
      Stat                     : Ricemath_Quad.Status := Converged;
      Area, Errsum, Errbnd     : Real := 0.0;
      Small, Erlarg, Ertest    : Real := 0.0;
      Correc                   : Real := 0.0;
      Has_Level                : Boolean := False;
      Level_Max                : Natural := 0;
      Extrap, Noext, Ierro     : Boolean := False;
      Iroff1, Iroff2, Iroff3   : Natural := 0;
      Ktmin                    : Natural := 0;
      Positive_Sel, Direct_Sel : Boolean := False;
      Rank, Index              : Natural := 0;
   end record;

   function Large (S : State; Seg : Segment) return Boolean;
   function Large (S : State; Seg : Segment) return Boolean
   is (if S.Has_Level
       then Seg.Level < S.Level_Max
       else abs (Seg.B - Seg.A) > S.Small);

   function Largest_Error (S : State) return Natural;
   function Largest_Error (S : State) return Natural is
      Best : Natural := 0;
   begin
      for I in 1 .. S.Len - 1 loop
         if S.Segs (I).Abserr > S.Segs (Best).Abserr then
            Best := I;
         end if;
      end loop;
      return Best;
   end Largest_Error;

   procedure Sums (S : State; R, E : out Real);
   procedure Sums (S : State; R, E : out Real) is
   begin
      R := 0.0;
      E := 0.0;
      for I in 0 .. S.Len - 1 loop
         R := R + S.Segs (I).Result;
         E := E + S.Segs (I).Abserr;
      end loop;
   end Sums;

   --  dqpsrt: keep the error ranking without moving the segments.
   procedure Sort (S : in out State);
   procedure Sort (S : in out State) is
      Tmp : Natural;
      J   : Integer;
   begin
      for I in 1 .. S.Len - 1 loop
         J := I;
         while J > 0
           and then S.Segs (S.Order (J)).Abserr
                    > S.Segs (S.Order (J - 1)).Abserr
         loop
            Tmp := S.Order (J);
            S.Order (J) := S.Order (J - 1);
            S.Order (J - 1) := Tmp;
            J := J - 1;
         end loop;
      end loop;
      S.Index := S.Order (S.Rank);
   end Sort;

   function Initial_Value (Stat : Ricemath_Quad.Status) return Integral;
   function Initial_Value (Stat : Ricemath_Quad.Status) return Integral
   is ((Value         => 0.0,
        Abserr        => Max,
        Evaluations   => 0,
        Steps         => 0,
        Result_Status => Stat));

   procedure Start (S : in out State; First : Rule_Estimate; A, B : Real);
   procedure Start (S : in out State; First : Rule_Estimate; A, B : Real) is
   begin
      S.Table.Epstab (0) := First.Result;
      S.Table.N := 1;
      S.Area := First.Result;
      S.Errsum := First.Abserr;
      S.Out_Abserr := Max;
      S.Small := abs (B - A) * 0.375;
      S.Erlarg := S.Errsum;
      S.Ertest := S.Errbnd;
      S.Positive_Sel :=
        abs First.Result >= (1.0 - 50.0 * Floats.Epsilon) * First.Resabs;
   end Start;

   procedure Roundoff_Count
     (S              : in out State;
      Old            : Segment;
      L, R           : Rule_Estimate;
      Area12, Erro12 : Real);
   procedure Roundoff_Count
     (S              : in out State;
      Old            : Segment;
      L, R           : Rule_Estimate;
      Area12, Erro12 : Real) is
   begin
      if L.Resasc /= L.Abserr and then R.Resasc /= R.Abserr then
         if abs (Old.Result - Area12) <= 1.0e-5 * abs Area12
           and then Erro12 >= 0.99 * Old.Abserr
         then
            if S.Extrap then
               S.Iroff2 := S.Iroff2 + 1;
            else
               S.Iroff1 := S.Iroff1 + 1;
            end if;
         end if;
         if S.Len + 1 > 10 and then Erro12 > Old.Abserr then
            S.Iroff3 := S.Iroff3 + 1;
         end if;
      end if;
   end Roundoff_Count;

   procedure Bisect
     (K       : Rule_Kind;
      Points  : Natural;
      Opts    : Types.Options;
      S       : in out State;
      Old     : out Segment;
      Mid     : out Real;
      Erro12  : out Real;
      Ok      : out Boolean;
      Failure : out Types.Error);
   procedure Bisect
     (K       : Rule_Kind;
      Points  : Natural;
      Opts    : Types.Options;
      S       : in out State;
      Old     : out Segment;
      Mid     : out Real;
      Erro12  : out Real;
      Ok      : out Boolean;
      Failure : out Types.Error)
   is
      Area12 : Real;
   begin
      Ok := False;
      Failure := Gauss.Limits_Error;
      Old := S.Segs (S.Index);
      Mid := (Old.A + Old.B) * 0.5;
      Erro12 := 0.0;
      declare
         L      : constant Estimate_Result := Apply (K, Old.A, Mid);
         R      : constant Estimate_Result :=
           (if L.Ok then Apply (K, Mid, Old.B) else L);
         S1, S2 : Segment;
      begin
         if not L.Ok then
            Failure := L.Failure;
            return;
         elsif not R.Ok then
            Failure := R.Failure;
            return;
         end if;
         Ok := True;
         S.Evaluations := S.Evaluations + 2 * Points;
         Area12 := L.Value.Result + R.Value.Result;
         Erro12 := L.Value.Abserr + R.Value.Abserr;
         S.Errsum := (S.Errsum + Erro12) - Old.Abserr;
         S.Area := (S.Area + Area12) - Old.Result;
         Roundoff_Count (S, Old, L.Value, R.Value, Area12, Erro12);
         S1 := (Old.A, Mid, L.Value.Result, L.Value.Abserr, Old.Level + 1);
         S2 := (Mid, Old.B, R.Value.Result, R.Value.Abserr, Old.Level + 1);
         if R.Value.Abserr > L.Value.Abserr then
            S.Segs (S.Index) := S2;
            S.Segs (S.Len) := S1;
         else
            S.Segs (S.Index) := S1;
            S.Segs (S.Len) := S2;
         end if;
         S.Order (S.Len) := S.Len;
         S.Len := S.Len + 1;
         S.Errbnd := Tolerance (Opts, S.Area);
         if S.Iroff1 + S.Iroff2 >= 10 or else S.Iroff3 >= 20 then
            S.Stat := Roundoff;
         end if;
         if S.Iroff2 >= 5 then
            S.Ierro := True;
         end if;
         if S.Len = S.N then
            S.Stat := Subdivision_Limit;
         end if;
         if Floats.Fmax (abs Old.A, abs Old.B)
           <= (1.0 + 100.0 * Floats.Epsilon)
              * (abs Mid + 1000.0 * Floats.Min_Positive)
         then
            S.Stat := Bad_Integrand;
         end if;
         Sort (S);
      end;
   end Bisect;

   function Prepare
     (S : in out State; Old : Segment; Mid, Erro12 : Real) return Control;
   function Prepare
     (S : in out State; Old : Segment; Mid, Erro12 : Real) return Control
   is
      Upper : Natural;
   begin
      if S.Errsum <= S.Errbnd then
         S.Direct_Sel := True;
         return Stop;
      end if;
      if S.Stat /= Converged then
         return Stop;
      end if;
      if S.Len = 2 and then not S.Has_Level then
         S.Erlarg := S.Errsum;
         S.Ertest := S.Errbnd;
         Append (S.Table, S.Area);
         return Go_On;
      end if;
      if S.Noext then
         return Go_On;
      end if;
      S.Erlarg := S.Erlarg - Old.Abserr;
      if (if S.Has_Level
          then Old.Level + 1 < S.Level_Max
          else abs (Mid - Old.A) > S.Small)
      then
         S.Erlarg := S.Erlarg + Erro12;
      end if;
      if not S.Extrap then
         if Large (S, S.Segs (S.Index)) then
            return Go_On;
         end if;
         S.Extrap := True;
         S.Rank := 1;
      end if;
      if not S.Ierro and then S.Erlarg > S.Ertest then
         Upper := (if S.Len > 2 + S.N / 2 then S.N + 3 - S.Len else S.Len);
         while S.Rank < Upper loop
            S.Index := S.Order (S.Rank);
            if Large (S, S.Segs (S.Index)) then
               return Go_On;
            end if;
            S.Rank := S.Rank + 1;
         end loop;
      end if;
      return Do_Extrapolate;
   end Prepare;

   procedure Extrapolate
     (S : in out State; Opts : Types.Options; Done : out Boolean);
   procedure Extrapolate
     (S : in out State; Opts : Types.Options; Done : out Boolean)
   is
      Est : constant Extrapolation := Push (S.Table, S.Area);
   begin
      Done := True;
      S.Ktmin := S.Ktmin + 1;
      if S.Ktmin > 5 and then S.Out_Abserr < 0.001 * S.Errsum then
         S.Stat := No_Convergence;
      end if;
      if Est.Abserr < S.Out_Abserr then
         S.Ktmin := 0;
         S.Out_Abserr := Est.Abserr;
         S.Out_Value := Est.Value;
         S.Correc := S.Erlarg;
         S.Ertest := Tolerance (Opts, Est.Value);
         if S.Out_Abserr <= S.Ertest then
            return;
         end if;
      end if;
      if S.Table.N = 1 then
         S.Noext := True;
      end if;
      if S.Stat = No_Convergence then
         return;
      end if;
      S.Index := Largest_Error (S);
      S.Rank := 0;
      S.Extrap := False;
      S.Small := S.Small * 0.5;
      if S.Has_Level then
         S.Level_Max := S.Level_Max + 1;
      end if;
      S.Erlarg := S.Errsum;
      Done := False;
   end Extrapolate;

   procedure Finish (S : in out State; First : Rule_Estimate);
   procedure Finish (S : in out State; First : Rule_Estimate) is
      Direct_R, Direct_E : Real;
      Use_Direct         : Boolean;
   begin
      Sums (S, Direct_R, Direct_E);
      if S.Direct_Sel or else S.Out_Abserr = Max then
         S.Out_Value := Direct_R;
         S.Out_Abserr := S.Errsum;
      else
         if S.Stat /= Converged or else S.Ierro then
            if S.Ierro then
               S.Out_Abserr := S.Out_Abserr + S.Correc;
            end if;
            if S.Stat = Converged then
               S.Stat := Roundoff;
            end if;
            if S.Out_Value /= 0.0 and then S.Area /= 0.0 then
               Use_Direct :=
                 S.Out_Abserr / abs S.Out_Value > S.Errsum / abs S.Area;
            else
               Use_Direct := S.Out_Abserr > S.Errsum;
            end if;
            if Use_Direct then
               S.Out_Value := Direct_R;
               S.Out_Abserr := S.Errsum;
               S.Direct_Sel := True;
            elsif S.Area = 0.0 then
               S.Direct_Sel := True;
            end if;
         end if;
         if S.Stat /= Evaluation_Limit
           and then not S.Direct_Sel
           and then (S.Positive_Sel
                     or else Floats.Fmax (abs S.Out_Value, abs S.Area)
                             > 0.01 * First.Resabs)
           and then (S.Out_Value / S.Area < 0.01
                     or else S.Out_Value / S.Area > 100.0
                     or else S.Errsum > abs S.Area)
         then
            S.Stat := Divergent;
         end if;
      end if;
      if S.Out_Abserr < 0.0 then
         S.Out_Abserr := Direct_E;
      end if;
      S.Steps := S.Len;
   end Finish;

   function Adaptive
     (K        : Rule_Kind;
      A, B     : Real;
      Points   : Natural;
      Opts     : Types.Options;
      Capacity : Natural) return Types.Outcome;
   function Adaptive
     (K        : Rule_Kind;
      A, B     : Real;
      Points   : Natural;
      Opts     : Types.Options;
      Capacity : Natural) return Types.Outcome
   is
      S      : State (Capacity);
      Result : Integral := Initial_Value (Converged);
      Ok     : Boolean;
      Fail   : Types.Error;
      Old    : Segment;
      Mid    : Real;
      Erro12 : Real;
      Done   : Boolean;
      First  : Rule_Estimate;

      function Final return Types.Outcome;
      function Final return Types.Outcome is
      begin
         Finish (S, First);
         return
           (Ok    => True,
            Value =>
              (Value         => S.Out_Value,
               Abserr        => S.Out_Abserr,
               Evaluations   => S.Evaluations,
               Steps         => S.Steps,
               Result_Status => S.Stat));
      end Final;
   begin
      if Capacity = 0 or else Points > Opts.Max_Evaluations then
         Result.Result_Status :=
           (if Capacity = 0 then Subdivision_Limit else Evaluation_Limit);
         return (Ok => True, Value => Result);
      end if;
      declare
         R : constant Estimate_Result := Apply (K, A, B);
      begin
         if not R.Ok then
            return (Ok => False, Failure => R.Failure);
         end if;
         First := R.Value;
      end;
      S.Evaluations := Points;
      S.Segs (0) := (A, B, First.Result, First.Abserr, 0);
      S.Len := 1;
      S.Errbnd := Tolerance (Opts, First.Result);
      if First.Abserr <= 100.0 * Floats.Epsilon * First.Resabs
        and then First.Abserr > S.Errbnd
      then
         S.Stat := Roundoff;
      end if;
      if Capacity = 1 then
         S.Stat := Subdivision_Limit;
      end if;
      if S.Stat /= Converged
        or else (First.Abserr <= S.Errbnd
                 and then First.Abserr /= First.Resasc)
        or else First.Abserr = 0.0
      then
         return
           (Ok    => True,
            Value =>
              (Value         => First.Result,
               Abserr        => First.Abserr,
               Evaluations   => Points,
               Steps         => 1,
               Result_Status => S.Stat));
      end if;
      Start (S, First, A, B);
      while S.Len < S.N loop
         if 2 * Points > Opts.Max_Evaluations - S.Evaluations then
            S.Stat := Evaluation_Limit;
            exit;
         end if;
         Bisect (K, Points, Opts, S, Old, Mid, Erro12, Ok, Fail);
         if not Ok then
            return (Ok => False, Failure => Fail);
         end if;
         case Prepare (S, Old, Mid, Erro12) is
            when Stop           =>
               exit;

            when Go_On          =>
               null;

            when Do_Extrapolate =>
               Extrapolate (S, Opts, Done);
               exit when Done;
         end case;
      end loop;
      return Final;
   end Adaptive;

   function Qags
     (F        : Gauss.Integrand;
      A, B     : Real;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome
   is
      Bad : constant String_Access := Invalid_Options (Opts);
   begin
      if Bad /= null then
         return (Ok => False, Failure => (Invalid_Input, Bad));
      elsif not Floats.Is_Finite (A) or else not Floats.Is_Finite (B) then
         return (Ok => False, Failure => Gauss.Limits_Error);
      elsif A = B then
         return (Ok => True, Value => Blank);
      end if;
      return Adaptive ((F, True, 0.0, 0), A, B, 21, Opts, Capacity);
   end Qags;

   Qagp_Points : aliased constant String := "points";

   function Qagp
     (F        : Gauss.Integrand;
      A, B     : Real;
      Points   : Real_Vector;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome
   is
      Bad     : constant String_Access := Invalid_Options (Opts);
      Ordered : Boolean;
      K       : constant Rule_Kind := (F, True, 0.0, 0);
      Count   : Natural;
      S       : State (Capacity);
      First   : Rule_Estimate :=
        (Result      => 0.0,
         Abserr      => 0.0,
         Resabs      => 0.0,
         Resasc      => 0.0,
         Evaluations => 0);
      Lo      : Real;
      Hi      : Real;
      Result  : constant Integral := Initial_Value (Evaluation_Limit);
      Ok      : Boolean;
      Fail    : Types.Error;
      Old     : Segment;
      Mid     : Real;
      Erro12  : Real;
      Done    : Boolean := False;
      Bound   : Real;
      Err_Sum : Real;
      Res_Sum : Real;

      function Final return Types.Outcome;
      function Final return Types.Outcome is
      begin
         Finish (S, First);
         return
           (Ok    => True,
            Value =>
              (Value         => S.Out_Value,
               Abserr        => S.Out_Abserr,
               Evaluations   => S.Evaluations,
               Steps         => S.Steps,
               Result_Status => S.Stat));
      end Final;
      function Points_Ordered return Boolean;
      function Points_Ordered return Boolean is
         Good : Boolean := True;
         Last : Real := A;
      begin
         for P of Points loop
            if not ((A < B and then Last < P and then P < B)
                    or else (A > B and then Last > P and then P > B))
            then
               Good := False;
            end if;
            Last := P;
         end loop;
         return Good;
      end Points_Ordered;

      function Seed return Boolean;
      function Seed return Boolean is
      begin
         Lo := A;
         for I in 1 .. Count loop
            Hi := (if I = Count then B else Points (Points'First + I - 1));
            declare
               R : constant Estimate_Result := Apply (K, Lo, Hi);
            begin
               if not R.Ok then
                  Fail := R.Failure;
                  return False;
               end if;
               First.Result := First.Result + R.Value.Result;
               First.Abserr := First.Abserr + R.Value.Abserr;
               First.Resabs := First.Resabs + R.Value.Resabs;
               S.Segs (S.Len) :=
                 (Lo,
                  Hi,
                  R.Value.Result,
                  R.Value.Abserr,
                  (if R.Value.Abserr /= 0.0
                     and then R.Value.Abserr = R.Value.Resasc
                   then 1
                   else 0));
               S.Len := S.Len + 1;
            end;
            Lo := Hi;
         end loop;
         return True;
      end Seed;

      function Refine return Boolean;
      function Refine return Boolean is
      begin
         while S.Len < S.N loop
            if 2 * 21 > Opts.Max_Evaluations - S.Evaluations then
               S.Stat := Evaluation_Limit;
               exit;
            end if;
            Bisect (K, 21, Opts, S, Old, Mid, Erro12, Ok, Fail);
            if not Ok then
               return False;
            end if;
            case Prepare (S, Old, Mid, Erro12) is
               when Stop           =>
                  exit;

               when Go_On          =>
                  null;

               when Do_Extrapolate =>
                  Extrapolate (S, Opts, Done);
                  exit when Done;
            end case;
         end loop;
         return True;
      end Refine;
   begin
      if Bad /= null then
         return (Ok => False, Failure => (Invalid_Input, Bad));
      elsif not Floats.Is_Finite (A) or else not Floats.Is_Finite (B) then
         return (Ok => False, Failure => Gauss.Limits_Error);
      end if;
      Ordered := Points_Ordered;
      if Points'Length >= Capacity or else not Ordered then
         return
           (Ok      => False,
            Failure => (Invalid_Input, Qagp_Points'Unchecked_Access));
      elsif Points'Length = 0 then
         return Qags (F, A, B, Opts, Capacity);
      end if;
      Count := Points'Length + 1;
      if Count > Opts.Max_Evaluations / 21 then
         return (Ok => True, Value => Result);
      end if;
      if not Seed then
         return (Ok => False, Failure => Fail);
      end if;
      S.Evaluations := 21 * Count;
      S.Errbnd := Tolerance (Opts, First.Result);
      Bound := S.Errbnd;
      if First.Abserr <= 100.0 * Floats.Epsilon * First.Resabs
        and then First.Abserr > Bound
      then
         S.Stat := Roundoff;
      end if;
      if First.Abserr <= Bound or else S.Stat /= Converged then
         return
           (Ok    => True,
            Value =>
              (Value         => First.Result,
               Abserr        => First.Abserr,
               Evaluations   => 21 * Count,
               Steps         => Count,
               Result_Status => S.Stat));
      end if;
      for I in 0 .. S.Len - 1 loop
         if S.Segs (I).Level /= 0 then
            S.Segs (I).Abserr := First.Abserr;
         end if;
         S.Segs (I).Level := 0;
      end loop;
      Sums (S, Res_Sum, Err_Sum);
      First.Abserr := Err_Sum;
      if S.Len = Capacity then
         return
           (Ok    => True,
            Value =>
              (Value         => First.Result,
               Abserr        => First.Abserr,
               Evaluations   => 21 * Count,
               Steps         => Count,
               Result_Status => Subdivision_Limit));
      end if;
      Start (S, First, A, B);
      S.Has_Level := True;
      S.Level_Max := 1;
      for I in 0 .. S.Len - 1 loop
         S.Order (I) := I;
      end loop;
      Sort (S);
      if not Refine then
         return (Ok => False, Failure => Fail);
      end if;
      return Final;
   end Qagp;

   Qagi_Limits : aliased constant String :=
     "qagi requires distinct limits with at least one infinite limit";

   function Qagi
     (F        : Gauss.Integrand;
      A, B     : Real;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome
   is
      Bad      : constant String_Access := Invalid_Options (Opts);
      Reversed : Boolean;
      Lo, Hi   : Real;
      Bound    : Real;
      Inf      : Integer;
      Result   : Types.Outcome;
   begin
      if Bad /= null then
         return (Ok => False, Failure => (Invalid_Input, Bad));
      elsif Floats.Is_Nan (A)
        or else Floats.Is_Nan (B)
        or else A = B
        or else (Floats.Is_Finite (A) and then Floats.Is_Finite (B))
      then
         return
           (Ok      => False,
            Failure => (Invalid_Input, Qagi_Limits'Unchecked_Access));
      end if;
      Reversed := B < A;
      Lo := (if Reversed then B else A);
      Hi := (if Reversed then A else B);
      if Floats.Is_Finite (Lo) then
         Bound := Lo;
         Inf := 1;
      elsif Floats.Is_Finite (Hi) then
         Bound := Hi;
         Inf := -1;
      else
         Bound := 0.0;
         Inf := 2;
      end if;
      Result :=
        Adaptive
          ((F, False, Bound, Inf),
           0.0,
           1.0,
           (if Inf = 2 then 30 else 15),
           Opts,
           Capacity);
      if Reversed and then Result.Ok then
         Result.Value.Value := -Result.Value.Value;
      end if;
      return Result;
   end Qagi;
end Ricemath_Quad.Generic_Qags;
