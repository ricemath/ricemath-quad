with Ada.Containers.Indefinite_Vectors;

package Fixture_Support
  with SPARK_Mode => Off --  Test IO, containers and float comparisons.
is
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   subtype Row is Fields.Vector;
   function Read
     (Path  : String;
      Visit : access procedure (Columns, Data : Row; Line : Positive) := null)
      return Natural;
   function Field (Columns, Data : Row; Name : String) return String;
   type Number_Kind is
     (Finite, Missing, Not_A_Number, Positive_Infinity, Negative_Infinity);
   type Number (Kind : Number_Kind := Missing) is record
      case Kind is
         when Finite =>
            Value : Long_Float;

         when others =>
            null;
      end case;
   end record;
   function Parse (Text : String; Line : Positive := 1) return Number;
   function Within (Value, Expected, Tolerance : Long_Float) return Boolean;
   type Solver is access function (Columns, Data : Row) return Long_Float;
   --  Shared O and X comparisons. The caller supplies the algorithm callback.
   function Replay (Path : String; Solve : not null Solver) return Natural;
end Fixture_Support;
