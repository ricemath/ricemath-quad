package body Ricemath_Quad.Generic_Qag
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   use Types;
   use Kronrod;

   type Segment is record
      A, B, Result, Abserr : Real;
   end record;

   type Segment_Array is array (Positive range <>) of Segment;

   function Largest (S : Segment_Array; Len : Natural) return Natural;
   function Largest (S : Segment_Array; Len : Natural) return Natural is
      Best : Natural := 0;
   begin
      for I in 1 .. Len loop
         if Best = 0 or else S (I).Abserr > S (Best).Abserr then
            Best := I;
         end if;
      end loop;
      return Best;
   end Largest;

   type State (Cap : Natural) is record
      Segs                 : Segment_Array (1 .. Cap);
      Len, Iroff1, Iroff2  : Natural := 0;
      Res                  : Integral := Blank;
      Stat                 : Ricemath_Quad.Status := Converged;
      Area, Errsum, Errbnd : Real := 0.0;
   end record;

   procedure Start
     (S : in out State; V : Rule_Estimate; A, B : Real; Opts : Types.Options);
   procedure Start
     (S : in out State; V : Rule_Estimate; A, B : Real; Opts : Types.Options)
   is
   begin
      S.Res.Evaluations := V.Evaluations;
      S.Segs (1) := (A, B, V.Result, V.Abserr);
      S.Len := 1;
      S.Area := V.Result;
      S.Errsum := V.Abserr;
      S.Errbnd := Tolerance (Opts, S.Area);
      if V.Abserr <= 50.0 * Floats.Epsilon * V.Resabs
        and then V.Abserr > S.Errbnd
      then
         S.Stat := Roundoff;
      end if;
      if S.Cap = 2 then
         S.Stat := Subdivision_Limit;
      end if;
   end Start;

   function First_Done (S : State; V : Rule_Estimate) return Boolean;
   function First_Done (S : State; V : Rule_Estimate) return Boolean
   is (S.Stat /= Converged
       or else (V.Abserr <= S.Errbnd and then V.Abserr /= V.Resasc)
       or else V.Abserr = 0.0);

   procedure Count_Roundoff
     (S : in out State; Old : Segment; L, R : Rule_Estimate; Area12 : Real);
   procedure Count_Roundoff
     (S : in out State; Old : Segment; L, R : Rule_Estimate; Area12 : Real)
   is
      Erro12 : constant Real := L.Abserr + R.Abserr;
   begin
      if L.Resasc /= L.Abserr and then R.Resasc /= R.Abserr then
         if abs (Old.Result - Area12) <= 1.0e-5 * abs Area12
           and then Erro12 >= 0.99 * Old.Abserr
         then
            S.Iroff1 := S.Iroff1 + 1;
         end if;
         if S.Len + 1 > 10 and then Erro12 > Old.Abserr then
            S.Iroff2 := S.Iroff2 + 1;
         end if;
      end if;
   end Count_Roundoff;

   procedure Check_Limits (S : in out State; Old : Segment; Mid : Real);
   procedure Check_Limits (S : in out State; Old : Segment; Mid : Real) is
   begin
      if S.Errsum > S.Errbnd then
         if S.Iroff1 >= 6 or else S.Iroff2 >= 20 then
            S.Stat := Roundoff;
         end if;
         if S.Len + 1 = S.Cap then
            S.Stat := Subdivision_Limit;
         end if;
         if Floats.Fmax (abs Old.A, abs Old.B)
           <= (1.0 + 100.0 * Floats.Epsilon)
              * (abs Mid + 1000.0 * Floats.Min_Positive)
         then
            S.Stat := Bad_Integrand;
         end if;
      end if;
   end Check_Limits;

   procedure Bisect
     (F       : Gauss.Integrand;
      P       : Kronrod.Pair_Id;
      Opts    : Types.Options;
      S       : in out State;
      Ok      : out Boolean;
      Failure : out Types.Error);
   procedure Bisect
     (F       : Gauss.Integrand;
      P       : Kronrod.Pair_Id;
      Opts    : Types.Options;
      S       : in out State;
      Ok      : out Boolean;
      Failure : out Types.Error)
   is
      I      : constant Natural := Largest (S.Segs, S.Len);
      Old    : constant Segment := S.Segs (I);
      Mid    : constant Real := (Old.A + Old.B) * 0.5;
      L      : constant Estimate_Result :=
        Kronrod.Gauss_Kronrod (F, Old.A, Mid, P);
      R      : constant Estimate_Result :=
        Kronrod.Gauss_Kronrod (F, Mid, Old.B, P);
      Area12 : Real;
   begin
      Ok := False;
      Failure := Gauss.Limits_Error;
      if not L.Ok then
         Failure := L.Failure;
         return;
      elsif not R.Ok then
         Failure := R.Failure;
         return;
      end if;
      Ok := True;
      S.Res.Evaluations :=
        S.Res.Evaluations + L.Value.Evaluations + R.Value.Evaluations;
      Area12 := L.Value.Result + R.Value.Result;
      S.Errsum := S.Errsum + ((L.Value.Abserr + R.Value.Abserr) - Old.Abserr);
      S.Area := S.Area + (Area12 - Old.Result);
      Count_Roundoff (S, Old, L.Value, R.Value, Area12);
      if R.Value.Abserr > L.Value.Abserr then
         S.Segs (I) := (Mid, Old.B, R.Value.Result, R.Value.Abserr);
         S.Segs (S.Len + 1) := (Old.A, Mid, L.Value.Result, L.Value.Abserr);
      else
         S.Segs (I) := (Old.A, Mid, L.Value.Result, L.Value.Abserr);
         S.Segs (S.Len + 1) := (Mid, Old.B, R.Value.Result, R.Value.Abserr);
      end if;
      S.Len := S.Len + 1;
      S.Errbnd := Tolerance (Opts, S.Area);
      Check_Limits (S, Old, Mid);
   end Bisect;

   function Qag
     (F        : Gauss.Integrand;
      A, B     : Real;
      P        : Kronrod.Pair_Id;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome
   is
      Bad    : constant String_Access := Invalid_Options (Opts);
      Points : constant Natural := Kronrod_Points (P);
      S      : State (Capacity + 1);
      Ok     : Boolean;
      Fail   : Types.Error;
   begin
      if Bad /= null then
         return (Ok => False, Failure => (Invalid_Input, Bad));
      elsif not Floats.Is_Finite (A) or else not Floats.Is_Finite (B) then
         return (Ok => False, Failure => Gauss.Limits_Error);
      elsif A = B then
         return (Ok => True, Value => Blank);
      elsif Capacity = 0 or else Points > Opts.Max_Evaluations then
         S.Res.Abserr := Floats.Max_Value;
         S.Res.Result_Status :=
           (if Capacity = 0 then Subdivision_Limit else Evaluation_Limit);
         return (Ok => True, Value => S.Res);
      end if;
      declare
         First : constant Estimate_Result := Gauss_Kronrod (F, A, B, P);
         Done  : Boolean;
      begin
         if not First.Ok then
            return (Ok => False, Failure => First.Failure);
         end if;
         Start (S, First.Value, A, B, Opts);
         Done := First_Done (S, First.Value);
         while not Done loop
            if 2 * Points > Opts.Max_Evaluations - S.Res.Evaluations then
               S.Stat := Evaluation_Limit;
               exit;
            end if;
            Bisect (F, P, Opts, S, Ok, Fail);
            if not Ok then
               return (Ok => False, Failure => Fail);
            end if;
            Done := S.Stat /= Converged or else S.Errsum <= S.Errbnd;
         end loop;
      end;
      S.Res.Value := 0.0;
      S.Res.Abserr := 0.0;
      for I in 1 .. S.Len loop
         S.Res.Value := S.Res.Value + S.Segs (I).Result;
         S.Res.Abserr := S.Res.Abserr + S.Segs (I).Abserr;
      end loop;
      S.Res.Steps := S.Len;
      S.Res.Result_Status := S.Stat;
      return (Ok => True, Value => S.Res);
   end Qag;
end Ricemath_Quad.Generic_Qag;
