with Ada.Numerics;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Quad.Float_Helpers;
with Ricemath_Quad.Float_Types;
with Ricemath_Quad.Generic_Adaptive_Simpson;
with Ricemath_Quad.Generic_Exp_Sinh;
with Ricemath_Quad.Generated_Tables;
with Ricemath_Quad.Generic_Floats;
with Ricemath_Quad.Generic_Gauss;
with Ricemath_Quad.Generic_Kronrod;
with Ricemath_Quad.Generic_Qag;
with Ricemath_Quad.Generic_Romberg;
with Ricemath_Quad.Generic_Sinh_Sinh;
with Ricemath_Quad.Generic_Tanh_Sinh;
with Ricemath_Quad.Generic_Types;
with Ricemath_Quad.Long_Float_Helpers;
with Ricemath_Quad.Long_Float_Types;

package body Quad_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   use Ricemath_Quad;
   package H renames Ricemath_Quad.Long_Float_Helpers;

   Huge : Long_Float := Long_Float'Last;
   Nan  : Long_Float;

   --  pow of IEEE: a negative base takes an integer exponent.
   function Pow (X, Y : Long_Float) return Long_Float;
   function Pow (X, Y : Long_Float) return Long_Float is
   begin
      if Y = 0.0 then
         return 1.0;
      elsif X < 0.0 and then H.Floor (Y) = Y then
         return
           (if H.Floor (Y / 2.0) * 2.0 = Y
            then H.Powf (-X, Y)
            else -H.Powf (-X, Y));
      end if;
      return H.Powf (X, Y);
   end Pow;

   --  Families after "step" of the fixture integrands (float64 code).
   function Tail (Family : String; P0, X : Long_Float) return Long_Float;
   function Tail (Family : String; P0, X : Long_Float) return Long_Float is
   begin
      if Family = "xlog" then
         return Pow (X, P0) * H.Ln (X);
      elsif Family = "chebw" then
         return 1.0 / H.Sqrt ((1.0 - X) * (1.0 + X));
      elsif Family = "sqrtends" then
         return H.Sqrt (X * (1.0 - X));
      elsif Family = "logratio" then
         return H.Ln (X) / (1.0 + X);
      elsif Family = "gammaint" then
         return Pow (X, P0) * H.Exp (-X);
      elsif Family = "invsqrt1px" then
         return 1.0 / ((1.0 + X) * H.Sqrt (X));
      elsif Family = "loglorentz" then
         return H.Ln (X) / (1.0 + X * X);
      elsif Family = "sech" then
         return (if abs X > 700.0 then 0.0 else 1.0 / H.Cosh (X));
      elsif Family = "alg2" then
         return 1.0 / ((1.0 + X) * (1.0 + X));
      elsif Family = "alg4" then
         return 1.0 / (1.0 + X * X * X * X);
      elsif Family = "expcos" then
         return H.Exp (-X) * H.Cos (X);
      elsif Family = "bose" then
         return (if X > 700.0 then 0.0 else X / H.Exp_M1 (X));
      end if;
      return Nan;
   end Tail;

   --  The fixture integrands of tools/oracle/problems.py (float64 code).
   function Catalog
     (Family : String; P0, P1, X : Long_Float) return Long_Float;
   function Catalog (Family : String; P0, P1, X : Long_Float) return Long_Float
   is
   begin
      if Family = "power" then
         return Pow (X, P0);
      elsif Family = "exp" then
         return H.Exp (P0 * X);
      elsif Family = "runge" then
         return 1.0 / (1.0 + P0 * X * X);
      elsif Family = "cos" then
         return H.Cos (P0 * X);
      elsif Family = "xsin" then
         return X * H.Sin (P0 * X);
      elsif Family = "lorentz" then
         return 1.0 / ((X - P0) * (X - P0) + P1 * P1);
      elsif Family = "gpeak" then
         return H.Exp (-(((X - P0) / P1)**2));
      elsif Family = "sqrt1p" then
         return H.Sqrt (1.0 + X);
      elsif Family = "sinc" then
         return H.Sin (X) / X;
      elsif Family = "logabs" then
         return H.Ln (abs (X - P0));
      elsif Family = "absk" then
         return abs (X - P0);
      elsif Family = "invsqrtabs" then
         return 1.0 / H.Sqrt (abs (X - P0));
      elsif Family = "step" then
         return (if X < P0 then 0.0 else 1.0);
      end if;
      return Tail (Family, P0, X);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Nan;
   end Catalog;

   type Problem is record
      Family : String (1 .. 12) := [others => ' '];
      Id     : String (1 .. 24) := [others => ' '];
      P0, P1 : Long_Float := 0.0;
      A, B   : Long_Float := 0.0;
      O      : Long_Float := 0.0;
   end record;
   type Problem_Array is array (1 .. 100) of Problem;

   function Pad (S : String; N : Positive) return String
   is (S & [1 .. N - S'Length => ' ']);

   --  Reads a number; an infinity needs a run-time value.
   function Num (Text : String) return Long_Float;
   function Num (Text : String) return Long_Float is
      N : constant Number := Parse (Text);
   begin
      case N.Kind is
         when Finite            =>
            return N.Value;

         when Positive_Infinity =>
            return Huge;

         when Negative_Infinity =>
            return -Huge;

         when others            =>
            return Nan;
      end case;
   end Num;

   Problems : Problem_Array;
   Count    : Natural := 0;

   procedure Load (Columns, Data : Row; Line : Positive);
   procedure Load (Columns, Data : Row; Line : Positive) is
      pragma Unreferenced (Line);
      Params : constant String := Field (Columns, Data, "params");
      Comma  : Natural := 0;
   begin
      Count := Count + 1;
      for I in Params'Range loop
         if Params (I) = ',' then
            Comma := I;
         end if;
      end loop;
      Problems (Count) :=
        (Family => Pad (Field (Columns, Data, "family"), 12),
         Id     => Pad (Field (Columns, Data, "id"), 24),
         P0     =>
           (if Params = "-"
            then 0.0
            else
              Num
                (Params
                   (Params'First
                    .. (if Comma = 0 then Params'Last else Comma - 1)))),
         P1     =>
           (if Comma = 0
            then 0.0
            else Num (Params (Comma + 1 .. Params'Last))),
         A      => Num (Field (Columns, Data, "a")),
         B      => Num (Field (Columns, Data, "b")),
         O      => Num (Field (Columns, Data, "o")));
   end Load;

   --  The replay and the ported Rust tests, for one float type.
   generic
      type Real is digits <>;
      with package Types is new Ricemath_Quad.Generic_Types (Real);
      with package Floats is new Ricemath_Quad.Generic_Floats (Real);
      Suffix : String;
      Converged_Exp_Sinh : Natural;
      Converged_Qag : Natural;
      Converged_Romberg : Natural;
      Converged_Tanh : Natural;
   procedure Check_All;

   procedure Check_All is
      package Simpson is new
        Ricemath_Quad.Generic_Adaptive_Simpson (Real, Types, Floats);
      package Exp_Sinh is new
        Ricemath_Quad.Generic_Exp_Sinh (Real, Types, Floats);
      package Gauss is new Ricemath_Quad.Generic_Gauss (Real, Types, Floats);
      package Kronrod is new
        Ricemath_Quad.Generic_Kronrod (Real, Types, Floats, Gauss);
      package Qag_Pkg is new
        Ricemath_Quad.Generic_Qag (Real, Types, Floats, Gauss, Kronrod);
      package Romberg_Pkg is new
        Ricemath_Quad.Generic_Romberg (Real, Types, Floats);
      package Sinh_Pkg is new
        Ricemath_Quad.Generic_Sinh_Sinh (Real, Types, Floats);
      package Tanh_Pkg is new
        Ricemath_Quad.Generic_Tanh_Sinh (Real, Types, Floats);
      use Types;
      Opts  : Options := Default_Options;
      Calls : Natural := 0;
      Cur   : Problem;
      Rows  : Natural;
      Conv  : Natural;

      function Integrand (X : Real) return Real;
      function Integrand (X : Real) return Real is
      begin
         Calls := Calls + 1;
         return
           Real
             (Catalog
                (Ada.Strings.Fixed.Trim (Cur.Family, Ada.Strings.Right),
                 Cur.P0,
                 Cur.P1,
                 Long_Float (X)));
      end Integrand;

      function Cubic (X : Real) return Real
      is (X * X * X);
      function Boom (X : Real) return Real;
      function Boom (X : Real) return Real is
      begin
         raise Program_Error with "called f";
         return X;
      end Boom;

      function Real_Of (V : Long_Float) return Real;
      function Real_Of (V : Long_Float) return Real is
      begin
         return Real (V);
      exception
         when Constraint_Error =>
            return (if V < 0.0 then -Real'Last else Real'Last);
      end Real_Of;

      procedure Replay_Routine (Routine : String; Want, Want_Conv : Natural);
      procedure Replay_Routine (Routine : String; Want, Want_Conv : Natural) is
         procedure Visit (Columns, Data : Row; Line : Positive);
         procedure Visit (Columns, Data : Row; Line : Positive) is
            pragma Unreferenced (Line);
            Id  : constant String := Field (Columns, Data, "id");
            Tol : constant Long_Float := Num (Field (Columns, Data, "tol"));
            X   : constant Number := Parse (Field (Columns, Data, "x"));
            R   : Outcome;
            Opt : Options;
         begin
            if Field (Columns, Data, "routine") /= Routine then
               return;
            end if;
            Rows := Rows + 1;
            for P of Problems (1 .. Count) loop
               if P.Id = Pad (Id, 24) then
                  Cur := P;
               end if;
            end loop;
            Opt :=
              (Epsabs          =>
                 Real_Of (Num (Field (Columns, Data, "epsabs"))),
               Epsrel          =>
                 Real_Of (Num (Field (Columns, Data, "epsrel"))),
               Max_Evaluations =>
                 Natural (Num (Field (Columns, Data, "max_evals"))));
            Calls := 0;
            R :=
              (if Routine = "qag"
               then
                 Qag_Pkg.Qag
                   (Integrand'Unrestricted_Access,
                    Real_Of (Cur.A),
                    Real_Of (Cur.B),
                    Generated_Tables.Gk21,
                    Opt)
               elsif Routine = "romberg"
               then
                 Romberg_Pkg.Romberg
                   (Integrand'Unrestricted_Access,
                    Real_Of (Cur.A),
                    Real_Of (Cur.B),
                    Opt)
               elsif Routine = "sinh_sinh"
               then Sinh_Pkg.Sinh_Sinh (Integrand'Unrestricted_Access, Opt)
               elsif Routine = "tanh_sinh"
               then
                 Tanh_Pkg.Tanh_Sinh
                   (Integrand'Unrestricted_Access,
                    Real_Of (Cur.A),
                    Real_Of (Cur.B),
                    Opt)
               elsif Routine = "exp_sinh"
               then
                 Exp_Sinh.Exp_Sinh
                   (Integrand'Unrestricted_Access,
                    Real_Of (Cur.A),
                    Real_Of (Cur.B),
                    Opt)
               else
                 Simpson.Adaptive_Simpson
                   (Integrand'Unrestricted_Access,
                    Real_Of (Cur.A),
                    Real_Of (Cur.B),
                    Opt));
            Assert (Calls <= Opt.Max_Evaluations, Id & ": call budget");
            if not R.Ok then
               Assert
                 (Field (Columns, Data, "expect") = "any", Id & ": error");
               return;
            end if;
            Assert (R.Value.Evaluations = Calls, Id & ": evaluations");
            Assert (Floats.Is_Finite (R.Value.Value), Id & ": value");
            if Field (Columns, Data, "expect") /= "converged" then
               return;
            end if;
            Conv := Conv + 1;
            declare
               V : constant Long_Float := Long_Float (R.Value.Value);
            begin
               Assert (R.Value.Result_Status = Converged, Id & ": status");
               Assert
                 (Within (V, Cur.O, Tol),
                  Id
                  & ": value vs oracle"
                  & V'Image
                  & Cur.O'Image
                  & Tol'Image
                  & Cur.Family
                  & Cur.A'Image
                  & Cur.B'Image
                  & Calls'Image);
               Assert
                 (R.Value.Abserr <= Tolerance (Opt, R.Value.Value),
                  Id & ": error estimate");
               Assert
                 (X.Kind /= Finite
                  or else Within (V, X.Value, Tol + abs (X.Value - Cur.O)),
                  Id & ": route X");
            end;
         end Visit;
         Total : Natural;
      begin
         Rows := 0;
         Conv := 0;
         Total :=
           Read ("tests/fixtures/cases" & Suffix & ".tsv", Visit'Access);
         Assert (Total > 0, "rows");
         Assert (Rows = Want and Conv = Want_Conv, Routine & ": row counts");
      end Replay_Routine;

      --  The replay of rules.tsv: Gauss-Legendre (gl) and Gauss-Kronrod (gk).
      procedure Replay_Rules (Want_Gl, Want_Gk : Natural);
      procedure Replay_Rules (Want_Gl, Want_Gk : Natural) is
         Eps    : constant Long_Float := Long_Float (Floats.Epsilon);
         Gl, Gk : Natural := 0;
         procedure Visit (Columns, Data : Row; Line : Positive);
         procedure Visit (Columns, Data : Row; Line : Positive) is
            pragma Unreferenced (Line);
            Name  : constant String := Field (Columns, Data, "rule");
            Id    : constant String := Field (Columns, Data, "id");
            Want  : constant Long_Float :=
              Num (Field (Columns, Data, "o_rule"));
            Tol   : constant Long_Float := Num (Field (Columns, Data, "tol"));
            Found : Boolean := False;
            Fa    : Real;
            Fb    : Real;
         begin
            for P of Problems (1 .. Count) loop
               if P.Id = Pad (Id, 24) then
                  Cur := P;
                  Found := True;
               end if;
            end loop;
            if not Found or else Name'Length < 3 then
               return;
            end if;
            Fa := Real_Of (Cur.A);
            Fb := Real_Of (Cur.B);
            Calls := 0;
            if Name (Name'First .. Name'First + 1) = "gl" then
               declare
                  N : constant Natural :=
                    Natural'Value (Name (Name'First + 2 .. Name'Last));
                  R : constant Gauss.Value_Result :=
                    Gauss.Gauss_Legendre
                      (Integrand'Unrestricted_Access, Fa, Fb, N);
                  S : constant Gauss.Value_Result :=
                    Gauss.Gauss_Legendre
                      (Integrand'Unrestricted_Access, Fb, Fa, N);
               begin
                  Gl := Gl + 1;
                  Assert (R.Ok and S.Ok, Name & " " & Id & ": ok");
                  Assert (Calls = 2 * N, Name & " " & Id & ": calls");
                  Assert
                    (Within (Long_Float (R.Value), Want, Tol),
                     Name & " " & Id & ": value vs o_rule");
                  Assert (S.Value = -R.Value, Name & " " & Id & ": reversed");
               end;
            elsif Name (Name'First .. Name'First + 1) = "gk" then
               declare
                  P    : constant Kronrod.Pair_Id :=
                    Kronrod.Pair_Id'Value (Name);
                  R    : constant Kronrod.Estimate_Result :=
                    Kronrod.Gauss_Kronrod
                      (Integrand'Unrestricted_Access, Fa, Fb, P);
                  N    : constant Natural := Calls;
                  S    : constant Kronrod.Estimate_Result :=
                    Kronrod.Gauss_Kronrod
                      (Integrand'Unrestricted_Access, Fb, Fa, P);
                  Asc  : constant Long_Float :=
                    Num (Field (Columns, Data, "resasc"));
                  Lo   : constant Long_Float :=
                    Num (Field (Columns, Data, "abserr_lo"));
                  Hi   : constant Long_Float :=
                    Num (Field (Columns, Data, "abserr_hi"));
                  Roab : constant Long_Float :=
                    Num (Field (Columns, Data, "resabs"));
               begin
                  Gk := Gk + 1;
                  Assert (R.Ok and S.Ok, Name & " " & Id & ": ok");
                  Assert
                    (N = Kronrod.Kronrod_Points (P)
                     and R.Value.Evaluations = N,
                     Name & " " & Id & ": calls");
                  Assert
                    (Within (Long_Float (R.Value.Result), Want, Tol),
                     Name & " " & Id & ": result");
                  Assert
                    (Within (Long_Float (R.Value.Resabs), Roab, Tol),
                     Name & " " & Id & ": resabs");
                  Assert
                    (Within
                       (Long_Float (R.Value.Resasc),
                        Asc,
                        3.0 * Tol + 256.0 * Eps * Asc),
                     Name & " " & Id & ": resasc");
                  Assert
                    (Lo <= Long_Float (R.Value.Abserr)
                     and Long_Float (R.Value.Abserr) <= Hi,
                     Name & " " & Id & ": abserr range");
                  Assert
                    (Field (Columns, Data, "est_ok") /= "1"
                     or else abs (Long_Float (R.Value.Result) - Cur.O)
                             <= Long_Float (R.Value.Abserr) + Tol,
                     Name & " " & Id & ": error estimate holds");
                  Assert
                    (S.Value.Result = -R.Value.Result
                     and S.Value.Abserr = R.Value.Abserr
                     and S.Value.Resabs = R.Value.Resabs
                     and S.Value.Resasc = R.Value.Resasc,
                     Name & " " & Id & ": reversed");
               end;
            end if;
         end Visit;
      begin
         Assert
           (Read ("tests/fixtures/rules" & Suffix & ".tsv", Visit'Access) > 0,
            "rules");
         Assert (Gl = Want_Gl and Gk = Want_Gk, "rules: row counts");
      end Replay_Rules;

      --  Ports of the Rust tests of gauss.rs and kronrod.rs.
      procedure Check_Ports;
      procedure Check_Ports is
         Inf          : Real := Real'Last;
         Not_A_Number : Real;
         function Recip (X : Real) return Real
         is (1.0 / X);
         function Id_Fn (X : Real) return Real
         is (X);
         function Half_Nan (X : Real) return Real
         is (if X = 0.5 then Not_A_Number else X);
         R1           : Gauss.Value_Result;
         R2           : Kronrod.Estimate_Result;
      begin
         Inf := Inf * 2.0;
         Not_A_Number := Inf - Inf;
         --  Given the six pairs, then key, Gauss and Kronrod points agree.
         for P in Kronrod.Pair_Id loop
            Assert
              (Kronrod.Key (P) = Kronrod.Pair_Id'Pos (P) + 1
               and Kronrod.Name (P)
                   = "gk"
                     & Ada.Strings.Fixed.Trim
                         (Natural'Image (Kronrod.Kronrod_Points (P)),
                          Ada.Strings.Left),
               "pair facts");
         end loop;
         Assert
           (Kronrod.Gauss_Points (Generated_Tables.Gk15) = 7
            and Kronrod.Kronrod_Points (Generated_Tables.Gk61) = 61,
            "pair counts");
         --  Given a bad order or limit, then Invalid_Input.
         for Bad in 1 .. 5 loop
            R1 :=
              Gauss.Gauss_Legendre
                (Id_Fn'Unrestricted_Access,
                 (if Bad = 3 then Not_A_Number else 0.0),
                 (if Bad = 4 then Inf else 1.0),
                 (if Bad = 1 then 0 elsif Bad = 2 then 21 else 5));
            Assert
              (Bad = 5
               xor (not R1.Ok and then R1.Failure.Kind = Invalid_Input),
               "gl invalid input");
         end loop;
         --  Given a = b, then 0 and no call of f.
         R1 := Gauss.Gauss_Legendre (Boom'Unrestricted_Access, 1.0, 1.0, 5);
         Assert (R1.Ok and then R1.Value = 0.0, "gl a = b");
         R2 :=
           Kronrod.Gauss_Kronrod
             (Boom'Unrestricted_Access, 2.0, 2.0, Generated_Tables.Gk61);
         Assert
           (R2.Ok
            and then R2.Value.Result = 0.0
            and then R2.Value.Evaluations = 0,
            "gk a = b");
         --  Given 1 / x, then a node at 0 is an error and none is fine.
         R1 := Gauss.Gauss_Legendre (Recip'Unrestricted_Access, 0.0, 1.0, 3);
         Assert (R1.Ok and then Floats.Is_Finite (R1.Value), "gl 1/x [0,1]");
         R1 := Gauss.Gauss_Legendre (Recip'Unrestricted_Access, -1.0, 1.0, 3);
         Assert
           (not R1.Ok
            and then R1.Failure.Kind = Non_Finite_Value
            and then R1.Failure.X = 0.0,
            "gl 1/x [-1,1]");
         --  Given f NaN at 0.5, then the error carries x = 0.5.
         R2 :=
           Kronrod.Gauss_Kronrod
             (Half_Nan'Unrestricted_Access, 0.0, 1.0, Generated_Tables.Gk21);
         Assert
           (not R2.Ok
            and then R2.Failure.Kind = Non_Finite_Value
            and then R2.Failure.X = 0.5,
            "gk nan at 0.5");
         R2 :=
           Kronrod.Gauss_Kronrod
             (Id_Fn'Unrestricted_Access, 0.0, -Inf, Generated_Tables.Gk15);
         Assert
           (not R2.Ok and then R2.Failure.Kind = Invalid_Input,
            "gk infinite limit");
      end Check_Ports;

      --  Ports of the Rust tests of src/sinh_sinh.rs.
      Node_Count : Natural := 0;
      Fail_Mode  : Boolean := False;

      function Gaussian (X : Real) return Real;
      function Gaussian (X : Real) return Real is
         Big : Real := Real'Last;
      begin
         Node_Count := Node_Count + 1;
         if Fail_Mode then
            Big := Big * 2.0;
            return Big;
         end if;
         return Floats.Exp (-X * X);
      end Gaussian;

      procedure Check_Sinh_Sinh;
      procedure Check_Sinh_Sinh is
         Sqrt_Pi_64 : constant Long_Float := 1.7724538509055160;
         O          : Options := Default_Options;
         R          : Outcome;
         Budget     : Natural;

         type Value_List is array (1 .. 4) of Natural;
         Budget_Values : constant Value_List := [1, 13, 30, 60];
      begin
         --  Given exp (-x^2), then the value is sqrt (pi) within tolerance.
         R := Sinh_Pkg.Sinh_Sinh (Gaussian'Unrestricted_Access, O);
         Assert
           (R.Ok
            and then abs (R.Value.Value - Real (Sqrt_Pi_64))
                     <= Tolerance (O, R.Value.Value),
            "sinh_sinh gaussian");
         --  Given a zero budget, then the options are invalid.
         O.Max_Evaluations := 0;
         Node_Count := 0;
         R := Sinh_Pkg.Sinh_Sinh (Gaussian'Unrestricted_Access, O);
         Assert
           (not R.Ok
            and then R.Failure.Kind = Invalid_Input
            and then Node_Count = 0,
            "sinh_sinh invalid options");
         --  Given an infinite integrand, then the error names x = 0.
         O.Max_Evaluations := 100;
         Fail_Mode := True;
         R := Sinh_Pkg.Sinh_Sinh (Gaussian'Unrestricted_Access, O);
         Fail_Mode := False;
         Assert
           (not R.Ok
            and then R.Failure.Kind = Non_Finite_Value
            and then R.Failure.X = 0.0,
            "sinh_sinh non-finite");
         --  Given small budgets, then the status is the evaluation limit.
         O.Epsabs := 1.0e-30;
         O.Epsrel := 0.0;
         for K in Budget_Values'Range loop
            Budget := Budget_Values (K);
            O.Max_Evaluations := Budget;
            Node_Count := 0;
            R := Sinh_Pkg.Sinh_Sinh (Gaussian'Unrestricted_Access, O);
            Assert
              (R.Ok
               and then R.Value.Result_Status = Evaluation_Limit
               and then R.Value.Evaluations = Node_Count
               and then Node_Count <= Budget
               and then Floats.Is_Finite (R.Value.Value)
               and then Floats.Is_Finite (R.Value.Abserr),
               "sinh_sinh budget");
         end loop;
      end Check_Sinh_Sinh;

      --  Ports of the Rust tests of src/tanh_sinh.rs.
      type Budget_Tanh_List is array (1 .. 4) of Natural;
      Budget_Values_Tanh : constant Budget_Tanh_List := [1, 4, 13, 60];
      Triple             : array (1 .. 3) of Real := [others => 0.0];
      Triple_Next        : Natural := 0;

      function Prescribed (X : Real) return Real;
      function Prescribed (X : Real) return Real is
         pragma Unreferenced (X);
      begin
         Triple_Next := Triple_Next + 1;
         return Triple (Triple_Next);
      end Prescribed;

      function Square (X : Real) return Real
      is (X * X);

      procedure Check_Fit_Case (V1, V2, V3 : Real; Accepted : Boolean);
      procedure Check_Fit_Case (V1, V2, V3 : Real; Accepted : Boolean) is
         T      : Tanh_Pkg.Tail;
         Failed : Boolean;
         Bx, Bv : Real;
      begin
         Triple := [V1, V2, V3];
         Triple_Next := 0;
         Tanh_Pkg.Fit
           (Prescribed'Unrestricted_Access,
            1.0,
            2.0,
            4.0,
            0.0,
            T,
            Failed,
            Bx,
            Bv);
         Assert (not Failed and then Triple_Next = 3, "fit calls");
         Assert (T.Radius = (if Accepted then 1.0 else 0.0), "fit radius");
         if Accepted then
            Assert
              (T.Value = V1 and then abs (T.Power + 0.5) < 1.0e-6,
               "fit power");
         end if;
      end Check_Fit_Case;

      Bad_Fits : constant array (1 .. 7, 1 .. 3) of Real :=
        [[1.0, 0.5, 0.25],
         [1.0, 1.0, 1.0],
         [1.0, 2.0, 4.0],
         [1.0, -0.5, 0.25],
         [1.0, 0.0, 0.0],
         [1.0, 0.75, 0.25],
         [1.0, 0.75, 0.75]];

      procedure Check_Tanh_Sinh;
      procedure Check_Tanh_Sinh is
         Half        : constant Real := Floats.Sqrt (0.5);
         O           : Options := Default_Options;
         R           : Outcome;
         Big         : Real := Real'Last;
         Ratio       : Real;
         Y           : Real;
         T           : Tanh_Pkg.Tail;
         Failed      : Boolean;
         Bx, Bv      : Real;
         L, Rt, W, D : Real;
         Ok          : Boolean;
      begin
         --  Given three probes, then each must be strictly inside.
         for K in 0 .. 6 loop
            declare
               P : constant array (0 .. 6, 1 .. 3) of Real :=
                 [[2.0, 3.0, 4.0],
                  [1.0, 3.0, 4.0],
                  [5.0, 3.0, 4.0],
                  [2.0, 1.0, 4.0],
                  [2.0, 5.0, 4.0],
                  [2.0, 3.0, 1.0],
                  [2.0, 3.0, 5.0]];
            begin
               Assert
                 (Tanh_Pkg.Anchor_Usable
                    (P (K, 1), P (K, 2), P (K, 3), 1.0, 1.0, 5.0)
                  = (K = 0),
                  "anchor");
            end;
         end loop;
         --  Given a tail of radius 1, then the cover is strict.
         T := (Radius => 1.0, Value => 1.0, Power => -0.5);
         Assert
           (Tanh_Pkg.Covers (T, 0.5)
            and then not Tanh_Pkg.Covers (T, 1.0)
            and then not Tanh_Pkg.Covers (T, 2.0)
            and then not Tanh_Pkg.Covers ((others => 0.0), 0.0),
            "tail radius is strict");
         --  Given prescribed values at distances 1, 2, 4, then only a
         --  stable integrable growth is accepted.
         Check_Fit_Case (1.0, Half, 0.5, True);
         Check_Fit_Case (-1.0, -Half, -0.5, True);
         for K in Bad_Fits'Range (1) loop
            Check_Fit_Case
              (Bad_Fits (K, 1), Bad_Fits (K, 2), Bad_Fits (K, 3), False);
         end loop;
         --  Given a growth exponent at sqrt (epsilon), then it is excluded.
         Ratio := 1.0 - Real (2.0)**(-28);
         Y := Floats.Exp (-Floats.Ln (Ratio) * Real (2.0)**26);
         Triple := [1.0, Ratio, Ratio * Ratio];
         Triple_Next := 0;
         Tanh_Pkg.Fit
           (Prescribed'Unrestricted_Access,
            1.0,
            Y,
            2.0 * Y,
            0.0,
            T,
            Failed,
            Bx,
            Bv);
         Assert (T.Radius = 0.0, "boundary power");
         --  Given a zero distance or a tiny weight, then the node stops.
         Ok :=
           Tanh_Pkg.Node
             (0.0,
              2.0,
              1.0,
              Real (3.14159265358979323846),
              1000.0,
              L,
              Rt,
              W,
              D);
         Assert (not Ok, "node zero distance");
         Ok :=
           Tanh_Pkg.Node
             (0.0, 2.0, Floats.Min_Positive, 0.5, 0.0, L, Rt, W, D);
         Assert (not Ok, "node tiny weight");
         Ok :=
           Tanh_Pkg.Node
             (0.0, 2.0, 4.0 * Floats.Min_Positive, 0.5, 0.0, L, Rt, W, D);
         Assert
           (Ok
            and then W = Floats.Min_Positive
            and then D = 4.0 * Floats.Min_Positive
            and then L = D
            and then Rt = 2.0,
            "node exact");
         --  Given x^2 on [0, 1], then the value is 1/3, and reversed
         --  limits negate it.
         R := Tanh_Pkg.Tanh_Sinh (Square'Unrestricted_Access, 0.0, 1.0, O);
         Assert
           (R.Ok
            and then R.Value.Result_Status = Converged
            and then abs (R.Value.Value - Real (1.0 / 3.0))
                     <= Tolerance (O, R.Value.Value),
            "tanh_sinh square");
         Y := R.Value.Value;
         R := Tanh_Pkg.Tanh_Sinh (Square'Unrestricted_Access, 1.0, 0.0, O);
         Assert (R.Ok and then R.Value.Value = -Y, "tanh_sinh reversed");
         --  Given equal limits, then zero and no call.
         Node_Count := 0;
         R := Tanh_Pkg.Tanh_Sinh (Gaussian'Unrestricted_Access, 1.0, 1.0, O);
         Assert
           (R.Ok
            and then R.Value.Value = 0.0
            and then R.Value.Abserr = 0.0
            and then Node_Count = 0
            and then R.Value.Result_Status = Converged,
            "tanh_sinh equal limits");
         --  Given a non-finite limit or a zero budget, then Invalid_Input
         --  and f is not called.
         Big := Big * 2.0;
         R := Tanh_Pkg.Tanh_Sinh (Gaussian'Unrestricted_Access, 0.0, Big, O);
         Assert
           (not R.Ok
            and then R.Failure.Kind = Invalid_Input
            and then Node_Count = 0,
            "tanh_sinh infinite limit");
         O.Max_Evaluations := 0;
         R := Tanh_Pkg.Tanh_Sinh (Gaussian'Unrestricted_Access, 0.0, 1.0, O);
         Assert
           (not R.Ok
            and then R.Failure.Kind = Invalid_Input
            and then Node_Count = 0,
            "tanh_sinh zero budget");
         --  Given an infinite integrand, then the error is Non_Finite_Value.
         O.Max_Evaluations := 1000;
         Fail_Mode := True;
         R := Tanh_Pkg.Tanh_Sinh (Gaussian'Unrestricted_Access, 0.0, 1.0, O);
         Fail_Mode := False;
         Assert
           (not R.Ok and then R.Failure.Kind = Non_Finite_Value,
            "tanh_sinh non-finite");
         --  Given small budgets, then a completed level is returned and the
         --  calls never exceed the budget.
         O.Epsabs := 1.0e-30;
         O.Epsrel := 0.0;
         for K in Budget_Values_Tanh'Range loop
            O.Max_Evaluations := Budget_Values_Tanh (K);
            Node_Count := 0;
            R :=
              Tanh_Pkg.Tanh_Sinh (Gaussian'Unrestricted_Access, 0.0, 1.0, O);
            Assert
              (R.Ok
               and then R.Value.Result_Status = Evaluation_Limit
               and then R.Value.Evaluations = Node_Count
               and then Node_Count <= O.Max_Evaluations
               and then Floats.Is_Finite (R.Value.Value),
               "tanh_sinh budget");
         end loop;
      end Check_Tanh_Sinh;

      type Budget_List is array (1 .. 4) of Natural;
      Budgets      : constant Budget_List := [1, 13, 30, 60];
      Inf          : Real := Real'Last;
      Out_1, Out_2 : Outcome;
   begin
      Count := 0;
      Assert
        (Read ("tests/fixtures/problems" & Suffix & ".tsv", Load'Access) > 0,
         "problems");
      Inf := Inf * 2.0;
      Replay_Routine ("adaptive_simpson", 48, 22);
      Replay_Routine ("qag", 58, Converged_Qag);
      Replay_Routine ("romberg", 48, Converged_Romberg);
      Replay_Routine ("exp_sinh", 19, Converged_Exp_Sinh);
      Replay_Routine ("sinh_sinh", 5, 5);
      Replay_Routine ("tanh_sinh", 58, Converged_Tanh);
      Replay_Rules (27 * 58, 6 * 58);
      Check_Ports;
      Check_Sinh_Sinh;
      Check_Tanh_Sinh;
      --  Given x^3 on [0, 2], then the answer is exact in five calls.
      Out_1 :=
        Simpson.Adaptive_Simpson
          (Cubic'Unrestricted_Access, 0.0, 2.0, Default_Options);
      Assert
        (Out_1.Ok
         and then Out_1.Value.Value = 4.0
         and then Out_1.Value.Evaluations = 5
         and then Out_1.Value.Steps = 1,
         "cubic");
      --  Given bad limits or options, then f is never called.
      Out_1 :=
        Simpson.Adaptive_Simpson
          (Boom'Unrestricted_Access, Inf, 1.0, Default_Options);
      Assert
        (not Out_1.Ok and then Out_1.Failure.Kind = Invalid_Input,
         "infinite limit");
      Out_1 :=
        Simpson.Adaptive_Simpson
          (Boom'Unrestricted_Access, 2.0, 2.0, Default_Options);
      Assert (Out_1.Ok and then Out_1.Value.Value = 0.0, "empty interval");
      Opts.Max_Evaluations := 0;
      Out_1 := Exp_Sinh.Exp_Sinh (Boom'Unrestricted_Access, 0.0, Inf, Opts);
      Assert (not Out_1.Ok, "bad options");
      for K in 1 .. 3 loop
         Out_1 :=
           Exp_Sinh.Exp_Sinh
             (Boom'Unrestricted_Access,
              (if K = 2 then -Inf elsif K = 3 then Inf else 0.0),
              (if K = 1 then 1.0 else Inf),
              Default_Options);
         Assert
           (not Out_1.Ok and then Out_1.Failure.Kind = Invalid_Input,
            "limits");
      end loop;
      --  Given a reversed infinite range, then the value is negated.
      Cur.Family := Pad ("exp", 12);
      Cur.P0 := -1.0;
      Out_1 :=
        Exp_Sinh.Exp_Sinh
          (Integrand'Unrestricted_Access, 0.0, Inf, Default_Options);
      Out_2 :=
        Exp_Sinh.Exp_Sinh
          (Integrand'Unrestricted_Access, Inf, 0.0, Default_Options);
      Assert
        (Out_1.Ok
         and then Out_2.Ok
         and then Out_2.Value.Value = -Out_1.Value.Value
         and then Out_2.Value.Evaluations = Out_1.Value.Evaluations,
         "orientation");
      --  Given a small budget, then the status is the evaluation limit.
      Opts := Default_Options;
      Opts.Epsabs := 1.0e-30;
      Opts.Epsrel := 0.0;
      for K in 1 .. 4 loop
         Opts.Max_Evaluations := Budgets (K);
         Calls := 0;
         Out_1 :=
           Exp_Sinh.Exp_Sinh (Integrand'Unrestricted_Access, 0.0, Inf, Opts);
         Assert
           (Out_1.Ok
            and then Out_1.Value.Result_Status = Evaluation_Limit
            and then Out_1.Value.Evaluations = Calls
            and then Calls <= Budgets (K),
            "budget");
      end loop;
   end Check_All;

   procedure Check_Double is new
     Check_All
       (Long_Float,
        Ricemath_Quad.Long_Float_Types,
        Ricemath_Quad.Long_Float_Helpers,
        "",
        18,
        33,
        22,
        34);
   procedure Check_Single is new
     Check_All
       (Float,
        Ricemath_Quad.Float_Types,
        Ricemath_Quad.Float_Helpers,
        "_f32",
        13,
        28,
        22,
        22);

   procedure Test_Double (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Double (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Double;
   end Test_Double;

   procedure Test_Single (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Single (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Single;
   end Test_Single;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Adaptive Simpson and exp-sinh");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Double'Access, "Replay and tests, Long_Float");
      Register_Routine (T, Test_Single'Access, "Replay and tests, Float");
   end Register_Tests;
begin
   Huge := Huge * 2.0;
   Nan := Huge - Huge;
end Quad_Tests;
