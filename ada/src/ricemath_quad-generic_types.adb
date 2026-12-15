with Ada.Text_IO;

package body Ricemath_Quad.Generic_Types
  with SPARK_Mode => Off  --  float formatting
is
   package Real_IO is new Ada.Text_IO.Float_IO (Real);

   --  C64 constants of Rust are built from a Long_Float value.
   Tol_Double : constant Long_Float := 1.49e-8;
   Tol_Single : constant Long_Float := 3.45e-4;

   function Default_Options return Options is
      Tol : constant Real :=
        Real ((if Real'Machine_Mantissa = 53 then Tol_Double else Tol_Single));
   begin
      return
        (Epsabs          => Tol,
         Epsrel          => Tol,
         Max_Evaluations => Default_Max_Evaluations);
   end Default_Options;

   function Tolerance (O : Options; V : Real) return Real is
      R : constant Real := O.Epsrel * abs V;
   begin
      return (if O.Epsabs >= R or else R /= R then O.Epsabs else R);
   end Tolerance;

   R_Abs   : aliased constant String := "epsabs must be finite and at least 0";
   R_Rel   : aliased constant String := "epsrel must be finite and at least 0";
   R_Floor : aliased constant String :=
     "epsabs <= 0 needs epsrel >= max(50 * EPSILON, 0.5e-28)";
   R_Max   : aliased constant String := "max_evaluations must be at least 1";

   function Invalid_Options (O : Options) return String_Access is
      Floor : constant Real :=
        Real'Max (50.0 * Real'Model_Epsilon, Real (0.5e-28));
   begin
      if not (abs O.Epsabs <= Real'Last and then O.Epsabs >= 0.0) then
         return R_Abs'Unchecked_Access;
      elsif not (abs O.Epsrel <= Real'Last and then O.Epsrel >= 0.0) then
         return R_Rel'Unchecked_Access;
      elsif O.Epsabs <= 0.0 and then O.Epsrel < Floor then
         return R_Floor'Unchecked_Access;
      elsif O.Max_Evaluations = 0 then
         return R_Max'Unchecked_Access;
      end if;
      return null;
   end Invalid_Options;

   function Blank return Integral
   is (Value         => 0.0,
       Abserr        => 0.0,
       Evaluations   => 0,
       Steps         => 0,
       Result_Status => Converged);

   function Trim (S : String) return String;
   function Index_E (S : String) return Natural;
   function Plain (Sci : String; Negative : Boolean) return String;

   function Trim (S : String) return String is
      F : Natural := S'First;
   begin
      while F < S'Last and then S (F) = ' ' loop
         F := F + 1;
      end loop;
      return S (F .. S'Last);
   end Trim;

   function Index_E (S : String) return Natural is
   begin
      for I in S'Range loop
         if S (I) = 'E' or else S (I) = 'e' then
            return I;
         end if;
      end loop;
      return S'Last + 1;
   end Index_E;

   --  Expand "d.ddde+XX" to plain decimal text without trailing zeros.
   function Plain (Sci : String; Negative : Boolean) return String is
      E_Pos       : constant Natural := Index_E (Sci);
      Mant        : constant String := Sci (Sci'First .. E_Pos - 1);
      Exp         : constant Integer :=
        Integer'Value (Sci (E_Pos + 1 .. Sci'Last));
      Digits_Only : String (1 .. Mant'Length) := [others => '0'];
      N           : Natural := 0;
   begin
      for C of Mant loop
         if C in '0' .. '9' then
            N := N + 1;
            Digits_Only (N) := C;
         end if;
      end loop;
      while N > 1 and then Digits_Only (N) = '0' loop
         N := N - 1;
      end loop;
      declare
         D     : constant String := Digits_Only (1 .. N);
         Point : constant Integer := Exp + 1;  --  digits before the point
         Sign  : constant String := (if Negative then "-" else "");
      begin
         if D = "0" then
            return Sign & "0";
         elsif Point <= 0 then
            return Sign & "0." & [1 .. -Point => '0'] & D;
         elsif Point >= D'Length then
            return Sign & D & [1 .. Point - D'Length => '0'];
         else
            return Sign & D (1 .. Point) & "." & D (Point + 1 .. D'Last);
         end if;
      end;
   end Plain;

   function Image (V : Real) return String is
      A : constant Real := abs V;
   begin
      if V /= V then
         return "NaN";
      elsif A > Real'Last then
         return (if V < 0.0 then "-inf" else "inf");
      end if;
      for P in 1 .. Real'Digits + 3 loop
         declare
            Buf : String (1 .. P + 12);
         begin
            Real_IO.Put (Buf, A, Aft => P - 1, Exp => 3);
            if Real'Value (Buf) = A then
               return Plain (Trim (Buf), V < 0.0);
            end if;
         exception
            when Ada.Text_IO.Layout_Error =>
               null;
         end;
      end loop;
      return Trim (Real'Image (V));
   end Image;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input    =>
            return "invalid input: " & E.Reason.all;

         when Non_Finite_Value =>
            return
              "the integrand returned "
              & Image (E.Value)
              & " at x = "
              & Image (E.X);
      end case;
   end Message;
end Ricemath_Quad.Generic_Types;
