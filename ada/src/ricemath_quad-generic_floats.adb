package body Ricemath_Quad.Generic_Floats is
   function Exp_M1 (X : Real) return Real is
      Term     : Real := X;
      Sum      : Real := X;
      Previous : Real;
   begin
      if abs X > 0.5 then
         return Exp (X) - 1.0;
      end if;
      for N in 2 .. 100 loop
         Previous := Sum;
         Term := Term * X / Real (N);
         Sum := Sum + Term;
         exit when Sum = Previous;
      end loop;
      return Sum;
   end Exp_M1;

   function Ln_1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if not Is_Finite (U) then
         return Ln (U);
      end if;
      if U = 1.0 then
         return X;
      end if;
      --  Correct the rounding lost when forming 1 + X.
      return Ln (U) * (X / (U - 1.0));
   end Ln_1p;
end Ricemath_Quad.Generic_Floats;
