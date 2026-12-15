--  Root package of the Ricemath Quad crate: constants and kinds.

package Ricemath_Quad
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";

   --  Maximum number of lanes in a stack chunk (BATCH_CHUNK of src/batch.rs).
   Batch_Chunk : constant := 64;

   --  Default workspace capacity (const N of src/workspace.rs).
   Default_Capacity : constant := 50;

   --  Default limit on integrand evaluations.
   Default_Max_Evaluations : constant := 100_000;

   type Order_Array is array (Positive range <>) of Positive;

   --  Gauss-Legendre orders that have a table.
   Gauss_Legendre_Orders : constant Order_Array (1 .. 27) :=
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

   type Status is
     (Converged,
      Subdivision_Limit,
      Roundoff,
      Bad_Integrand,
      No_Convergence,
      Divergent,
      Evaluation_Limit);

   --  QUADPACK code of a status.
   function Ier (S : Status) return Natural
   is (case S is
         when Converged                            => 0,
         when Subdivision_Limit | Evaluation_Limit => 1,
         when Roundoff                             => 2,
         when Bad_Integrand                        => 3,
         when No_Convergence                       => 4,
         when Divergent                            => 5);

   type Pair is (Gk15, Gk21, Gk31, Gk41, Gk51, Gk61);

   type Error_Kind is (Invalid_Input, Non_Finite_Value);

   type Batch_Error_Kind is (Length_Mismatch, Sample_Layout);

   type String_Access is access constant String;

   --  A batch shape error. Argument names are static strings.
   type Batch_Error (Kind : Batch_Error_Kind := Length_Mismatch) is record
      case Kind is
         when Length_Mismatch =>
            Argument : String_Access;
            Expected : Natural;
            Found    : Natural;

         when Sample_Layout =>
            Len    : Natural;
            Series : Natural;
      end case;
   end record;

   --  The Rust Display text of a batch error.
   function Message (E : Batch_Error) return String
   with SPARK_Mode => Off;
end Ricemath_Quad;
