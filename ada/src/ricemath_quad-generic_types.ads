--  Types that depend on the float type: error, options and integral result.

generic
   type Real is digits <>;
package Ricemath_Quad.Generic_Types with
    SPARK_Mode => Off  --  float formatting and access components
is
   --  An error is a value, not an exception.
   type Error (Kind : Error_Kind := Invalid_Input) is record
      case Kind is
         when Invalid_Input =>
            Reason : String_Access;

         when Non_Finite_Value =>
            X     : Real;
            Value : Real;
      end case;
   end record;

   --  The Rust Display text of an error.
   function Message (E : Error) return String;

   --  Shortest decimal text that reads back to V (Rust float Display).
   function Image (V : Real) return String;

   type Options is record
      Epsabs          : Real;
      Epsrel          : Real;
      Max_Evaluations : Natural := Default_Max_Evaluations;
   end record;

   --  The default options; the tolerance depends on the mantissa size.
   function Default_Options return Options;

   type Integral is record
      Value         : Real;
      Abserr        : Real;
      Evaluations   : Natural;
      Steps         : Natural;
      Result_Status : Status;
   end record;

   --  A routine gives an integral or an error, never an exception.
   type Outcome (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Integral;

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The tolerance max (epsabs, epsrel * |V|) of the options.
   function Tolerance (O : Options; V : Real) return Real;

   --  Null when the options are valid, else the reason (Options::validate).
   function Invalid_Options (O : Options) return String_Access;

   --  The result with no value and no work done.
   function Blank return Integral;
end Ricemath_Quad.Generic_Types;
