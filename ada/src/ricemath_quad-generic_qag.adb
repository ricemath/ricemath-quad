package body Ricemath_Quad.Generic_Qag
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   use Types;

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

   function Qag
     (F        : Gauss.Integrand;
      A, B     : Real;
      P        : Kronrod.Pair_Id;
      Opts     : Types.Options;
      Capacity : Natural := Default_Capacity) return Types.Outcome
   is
      use Kronrod;
      Bad                  : constant String_Access := Invalid_Options (Opts);
      Points               : constant Natural := Kronrod_Points (P);
      Segs                 : Segment_Array (1 .. Capacity + 1);
      Len                  : Natural := 0;
      Res                  : Integral := Blank;
      Status               : Ricemath_Quad.Status := Converged;
      Area, Errsum, Errbnd : Real;
      Iroff1, Iroff2       : Natural := 0;
      Fail                 : Types.Error (Invalid_Input);
      Failed               : Boolean := False;

      function Apply (X, Y : Real) return Rule_Estimate;
      function Apply (X, Y : Real) return Rule_Estimate is
         E : constant Estimate_Result := Gauss_Kronrod (F, X, Y, P);
      begin
         if E.Ok then
            return E.Value;
         end if;
         Failed := True;
         Fail := (Invalid_Input, null);
         return (0.0, 0.0, 0.0, 0.0, 0);
      end Apply;
   begin
      if Bad /= null then
         return (Ok => False, Failure => (Invalid_Input, Bad));
      elsif not Floats.Is_Finite (A) or else not Floats.Is_Finite (B) then
         return (Ok => False, Failure => Gauss.Limits_Error);
      elsif A = B then
         return (Ok => True, Value => Res);
      elsif Capacity = 0 or else Points > Opts.Max_Evaluations then
         Res.Abserr := Real'Last * 2.0;
         Res.Result_Status :=
           (if Capacity = 0 then Subdivision_Limit else Evaluation_Limit);
         return (Ok => True, Value => Res);
      end if;
      declare
         First : constant Estimate_Result := Gauss_Kronrod (F, A, B, P);
         Done  : Boolean;
      begin
         if not First.Ok then
            return (Ok => False, Failure => First.Failure);
         end if;
         Res.Evaluations := First.Value.Evaluations;
         Segs (1) := (A, B, First.Value.Result, First.Value.Abserr);
         Len := 1;
         Area := First.Value.Result;
         Errsum := First.Value.Abserr;
         Errbnd := Tolerance (Opts, Area);
         if First.Value.Abserr <= 50.0 * Floats.Epsilon * First.Value.Resabs
           and then First.Value.Abserr > Errbnd
         then
            Status := Roundoff;
         end if;
         if Capacity = 1 then
            Status := Subdivision_Limit;
         end if;
         Done :=
           Status /= Converged
           or else (First.Value.Abserr <= Errbnd
                    and then First.Value.Abserr /= First.Value.Resasc)
           or else First.Value.Abserr = 0.0;
         while not Done loop
            if 2 * Points > Opts.Max_Evaluations - Res.Evaluations then
               Status := Evaluation_Limit;
               exit;
            end if;
            declare
               I              : constant Natural := Largest (Segs, Len);
               Old            : constant Segment := Segs (I);
               Mid            : constant Real := (Old.A + Old.B) * 0.5;
               Left           : constant Rule_Estimate := Apply (Old.A, Mid);
               Right          : constant Rule_Estimate := Apply (Mid, Old.B);
               Area12, Erro12 : Real;
            begin
               if Failed then
                  return (Ok => False, Failure => Fail);
               end if;
               Res.Evaluations :=
                 Res.Evaluations + Left.Evaluations + Right.Evaluations;
               Area12 := Left.Result + Right.Result;
               Erro12 := Left.Abserr + Right.Abserr;
               Errsum := Errsum + (Erro12 - Old.Abserr);
               Area := Area + (Area12 - Old.Result);
               if Left.Resasc /= Left.Abserr
                 and then Right.Resasc /= Right.Abserr
               then
                  if abs (Old.Result - Area12) <= 1.0e-5 * abs Area12
                    and then Erro12 >= 0.99 * Old.Abserr
                  then
                     Iroff1 := Iroff1 + 1;
                  end if;
                  if Len + 1 > 10 and then Erro12 > Old.Abserr then
                     Iroff2 := Iroff2 + 1;
                  end if;
               end if;
               if Right.Abserr > Left.Abserr then
                  Segs (I) := (Mid, Old.B, Right.Result, Right.Abserr);
                  Segs (Len + 1) := (Old.A, Mid, Left.Result, Left.Abserr);
               else
                  Segs (I) := (Old.A, Mid, Left.Result, Left.Abserr);
                  Segs (Len + 1) := (Mid, Old.B, Right.Result, Right.Abserr);
               end if;
               Len := Len + 1;
               Errbnd := Tolerance (Opts, Area);
               if Errsum > Errbnd then
                  if Iroff1 >= 6 or else Iroff2 >= 20 then
                     Status := Roundoff;
                  end if;
                  if Len = Capacity then
                     Status := Subdivision_Limit;
                  end if;
                  if Floats.Fmax (abs Old.A, abs Old.B)
                    <= (1.0 + 100.0 * Floats.Epsilon)
                       * (abs Mid + 1000.0 * Floats.Min_Positive)
                  then
                     Status := Bad_Integrand;
                  end if;
               end if;
               Done := Status /= Converged or else Errsum <= Errbnd;
            end;
         end loop;
      end;
      Res.Value := 0.0;
      Res.Abserr := 0.0;
      for I in 1 .. Len loop
         Res.Value := Res.Value + Segs (I).Result;
         Res.Abserr := Res.Abserr + Segs (I).Abserr;
      end loop;
      Res.Steps := Len;
      Res.Result_Status := Status;
      return (Ok => True, Value => Res);
   end Qag;
end Ricemath_Quad.Generic_Qag;
