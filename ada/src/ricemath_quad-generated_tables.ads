--  Node and weight tables of the Gauss-Legendre rules and of the
--  Gauss-Kronrod pairs. The values are the f64 values of
--  src/generated/tables.rs; the f32 rules convert them to Float.

package Ricemath_Quad.Generated_Tables
  with SPARK_Mode => Off --  Access types to constant tables.
is
   type Real_Array is array (Natural range <>) of Long_Float;
   type Real_Array_Access is access constant Real_Array;

   Gl_Order_Count : constant := 27;
   --  The orders of the Gauss-Legendre rules in the tables.
   Gl_Orders      : constant array (1 .. Gl_Order_Count) of Positive :=
     [1,
      2,
      3,
      4,
      5,
      6,
      7,
      8,
      9,
      10,
      11,
      12,
      13,
      14,
      15,
      16,
      17,
      18,
      19,
      20,
      24,
      32,
      40,
      48,
      64,
      96,
      128];

   --  Nonnegative nodes (largest first, 0 last when N is odd) and their
   --  weights on [-1, 1]. Found is False when no rule has order N.
   type Rule is record
      Found : Boolean;
      X, W  : Real_Array_Access;
   end record;

   --  Formula: the N-point rule. Units: none. Errors: Found = False for an
   --  order that is not in Gl_Orders.
   function Gauss_Legendre (N : Natural) return Rule;

   type Pair_Id is (Gk15, Gk21, Gk31, Gk41, Gk51, Gk61);

   --  Xgk: nonnegative Kronrod nodes, largest first, 0 last. Wgk: their
   --  Kronrod weights. Wg: the Gauss weights, then the center weight when
   --  the Gauss rule has an odd number of points.
   type Pair is record
      Xgk, Wgk, Wg : Real_Array_Access;
   end record;

   --  Formula: the QUADPACK layout of the pair. Units: none. Errors: none.
   function Gauss_Kronrod (Id : Pair_Id) return Pair;
end Ricemath_Quad.Generated_Tables;
