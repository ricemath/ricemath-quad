with Ricemath_Quad.Generated_Tables;

package body Ricemath_Quad.Generic_Gauss
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   use Types;

   Limits_Reason : aliased constant String := "the limits must be finite";
   Order_Reason  : aliased constant String :=
     "no Gauss-Legendre rule of this order (see GAUSS_LEGENDRE_ORDERS)";

   function Limits_Error return Types.Error
   is (Kind => Invalid_Input, Reason => Limits_Reason'Unchecked_Access);

   function Midpoint (A, B : Real) return Real is
      Sum : constant Real := A + B;
   begin
      return (if Floats.Is_Finite (Sum) then 0.5 * Sum else 0.5 * A + 0.5 * B);
   end Midpoint;

   function Gauss_Legendre
     (F : Integrand; A, B : Real; N : Natural) return Value_Result
   is
      Rule   : constant Generated_Tables.Rule :=
        Generated_Tables.Gauss_Legendre (N);
      Failed : Boolean := False;
      Fail_X : Real := 0.0;
      Fail_V : Real := 0.0;
      Centr  : Real;
      Hlgth  : Real;
      Sum    : Real := 0.0;

      procedure Eval (X : Real; V : out Real);
      procedure Eval (X : Real; V : out Real) is
      begin
         V := 0.0;
         if not Failed then
            V := F (X);
            if not Floats.Is_Finite (V) then
               Failed := True;
               Fail_X := X;
               Fail_V := V;
            end if;
         end if;
      end Eval;

      F1, F2 : Real;
   begin
      if not Rule.Found then
         return
           (Ok      => False,
            Failure => (Invalid_Input, Order_Reason'Unchecked_Access));
      elsif not (Floats.Is_Finite (A) and then Floats.Is_Finite (B)) then
         return (Ok => False, Failure => Limits_Error);
      elsif A = B then
         return (Ok => True, Value => 0.0);
      end if;
      Centr := Midpoint (A, B);
      Hlgth := 0.5 * (B - A);
      for I in Rule.X'Range loop
         if Rule.X (I) = 0.0 then
            Eval (Centr, F1);
            Sum := Sum + Real (Rule.W (I)) * F1;
         else
            declare
               Absc : constant Real := Hlgth * Real (Rule.X (I));
            begin
               Eval (Centr - Absc, F1);
               Eval (Centr + Absc, F2);
               Sum := Sum + Real (Rule.W (I)) * (F1 + F2);
            end;
         end if;
      end loop;
      if Failed then
         return
           (Ok      => False,
            Failure =>
              (Kind => Non_Finite_Value, X => Fail_X, Value => Fail_V));
      end if;
      return (Ok => True, Value => Sum * Hlgth);
   end Gauss_Legendre;
end Ricemath_Quad.Generic_Gauss;
