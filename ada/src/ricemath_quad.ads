with Ada.Unchecked_Conversion;
with Interfaces;

package Ricemath_Quad
  with SPARK_Mode => On
is
   --  Floating arithmetic and IEEE special values are outside SPARK proof.
   package Ricemath_Quad_Kinds
     with SPARK_Mode => On
   is
      type Status is
        (Converged,
         Subdivision_Limit,
         Roundoff,
         Bad_Integrand,
         No_Convergence,
         Divergent,
         Evaluation_Limit);
      type Pair is (Gk15, Gk21, Gk31, Gk41, Gk51, Gk61);
      function Ier (Value : Status) return Natural
      is (if Value = Evaluation_Limit then 1 else Status'Pos (Value));
      function Key (Value : Pair) return Positive
      is (Pair'Pos (Value) + 1);
      function Gauss_Points (Value : Pair) return Positive
      is (5 * Key (Value) + (if Value = Gk15 then 2 else 0));
      function Kronrod_Points (Value : Pair) return Positive
      is (2 * Gauss_Points (Value) + 1);
   end Ricemath_Quad_Kinds;
   generic
      type Real is digits <>;
   package Numerics with SPARK_Mode => Off is
      --  Float types and IEEE special values are outside SPARK proof.
      Version               : constant String := "0.1.1";
      subtype Count is Interfaces.Unsigned_32;
      subtype Status is Ricemath_Quad_Kinds.Status;
      use type Ricemath_Quad_Kinds.Status;
      subtype Pair is Ricemath_Quad_Kinds.Pair;
      Converged             : constant Status := Ricemath_Quad_Kinds.Converged;
      Subdivision_Limit     : constant Status :=
        Ricemath_Quad_Kinds.Subdivision_Limit;
      Roundoff              : constant Status := Ricemath_Quad_Kinds.Roundoff;
      Bad_Integrand         : constant Status :=
        Ricemath_Quad_Kinds.Bad_Integrand;
      No_Convergence        : constant Status :=
        Ricemath_Quad_Kinds.No_Convergence;
      Divergent             : constant Status := Ricemath_Quad_Kinds.Divergent;
      Evaluation_Limit      : constant Status :=
        Ricemath_Quad_Kinds.Evaluation_Limit;
      Gk15                  : constant Pair := Ricemath_Quad_Kinds.Gk15;
      Gk21                  : constant Pair := Ricemath_Quad_Kinds.Gk21;
      Gk31                  : constant Pair := Ricemath_Quad_Kinds.Gk31;
      Gk41                  : constant Pair := Ricemath_Quad_Kinds.Gk41;
      Gk51                  : constant Pair := Ricemath_Quad_Kinds.Gk51;
      Gk61                  : constant Pair := Ricemath_Quad_Kinds.Gk61;
      function Ier (Value : Status) return Natural
      renames Ricemath_Quad_Kinds.Ier;
      function Key (Value : Pair) return Positive
      renames Ricemath_Quad_Kinds.Key;
      function Gauss_Points (Value : Pair) return Positive
      renames Ricemath_Quad_Kinds.Gauss_Points;
      function Kronrod_Points (Value : Pair) return Positive
      renames Ricemath_Quad_Kinds.Kronrod_Points;
      type Pair_Array is array (Pair) of Pair;
      All_Pairs             : constant Pair_Array := [for P in Pair => P];
      type Order_Array is array (Positive range <>) of Positive;
      Gauss_Legendre_Orders : constant Order_Array :=
        [for I in 1 .. 27 =>
           (if I <= 20
            then I
            elsif I <= 24
            then 8 * (I - 18)
            else 32 * (I - 23))];
      Zero                  : constant Real := 0.0;
      One                   : constant Real := 1.0;
      Half                  : constant Real := 0.5;
      Epsilon               : constant Real :=
        2.0**(1 - Real'Machine_Mantissa);
      Min_Positive          : constant Real := 2.0**(Real'Machine_Emin - 1);
      Max                   : constant Real := Real'Last;
      Mantissa_Digits       : constant Positive := Real'Machine_Mantissa;
      Infinity              : constant Real;
      type Error_Kind is (Invalid_Input, Non_Finite_Value);
      type Error
        (Kind          : Error_Kind;
         Reason_Length : Natural)
      is record
         case Kind is
            when Invalid_Input =>
               Reason : String (1 .. Reason_Length);

            when Non_Finite_Value =>
               X, Value : Real;
         end case;
      end record;
      function Display (Value : Error) return String;
      type Options is record
         Epsabs, Epsrel  : Real;
         Max_Evaluations : Count;
      end record;
      function Default_Options return Options;
      type Integral is record
         Value, Abserr      : Real;
         Evaluations, Steps : Count;
         Stop_Status        : Status;
      end record;
      function Is_Converged (Value : Integral) return Boolean
      is (Value.Stop_Status = Converged);
      type Rule_Estimate is record
         Result, Abserr, Resabs, Resasc : Real;
         Evaluations                    : Count;
      end record;
      type Segment is record
         A, B, Result, Abserr : Real;
         Level                : Count;
      end record;
      type Segment_Array is array (Natural range <>) of Segment;
      type Workspace (Capacity : Natural) is record
         Segments : Segment_Array (1 .. Capacity);
         Length   : Natural := 0;
      end record;
      type Extrapolation is record
         Value, Abserr : Real;
      end record;
      type Real_Array is array (Natural range <>) of Real;
      type Epsilon_Table is record
         Epstab  : Real_Array (0 .. 51) := [others => 0.0];
         Res3la  : Real_Array (0 .. 2) := [others => 0.0];
         N, Nres : Natural := 0;
      end record;
      type Integral_Result
        (Success       : Boolean;
         Kind          : Error_Kind;
         Reason_Length : Natural)
      is record
         case Success is
            when True =>
               Output : Integral;

            when False =>
               Fault : Error (Kind, Reason_Length);
         end case;
      end record;
   private
      function To_Float is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
      Infinity : constant Real := Real (To_Float (16#7F80_0000#));
   end Numerics;
end Ricemath_Quad;
