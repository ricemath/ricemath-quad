with Ada.Strings.Fixed;
with Ada.Text_IO;

package body Ricemath_Quad
  with SPARK_Mode => On
is
   package body Numerics
     with SPARK_Mode => Off
   is
      --  Float formatting uses arithmetic and IEEE special values.
      subtype Decimal_Digits is String (1 .. 32);
      function Default_Options return Options is
         C64 : constant Long_Float :=
           (if Mantissa_Digits = 53 then 1.49E-8 else 3.45E-4);
      begin
         return (Real (C64), Real (C64), 100_000);
      end Default_Options;

      function One_Digit (Buffer : String; Value : Real) return String;
      function One_Digit (Buffer : String; Value : Real) return String is
         Position : constant Natural := Ada.Strings.Fixed.Index (Buffer, "E");
         Power    : constant Integer :=
           Integer'Value (Buffer (Position + 1 .. Buffer'Last));
         Digit    : constant Integer :=
           Integer
             (Long_Long_Float'Rounding
                (abs Long_Long_Float (Value) / 10.0**Power));
      begin
         return
           Integer'Image (Digit)
           & "E"
           & Ada.Strings.Fixed.Trim (Integer'Image (Power), Ada.Strings.Both);
      end One_Digit;
      function Expand
        (Digits_Text : Decimal_Digits;
         Length      : Natural;
         Exponent    : Integer;
         Negative    : Boolean) return String;
      function Expand
        (Digits_Text : Decimal_Digits;
         Length      : Natural;
         Exponent    : Integer;
         Negative    : Boolean) return String
      is
         Point : constant Integer := Exponent + 1;
         Sign  : constant String := (if Negative then "-" else "");
      begin
         if Point <= 0 then
            return
              Sign & "0." & [1 .. -Point => '0'] & Digits_Text (1 .. Length);
         elsif Point >= Length then
            return
              Sign & Digits_Text (1 .. Length) & [1 .. Point - Length => '0'];
         else
            return
              Sign
              & Digits_Text (1 .. Point)
              & "."
              & Digits_Text (Point + 1 .. Length);
         end if;
      end Expand;

      function Round_Trips (Text : String; Value : Real) return Boolean;
      function Round_Trips (Text : String; Value : Real) return Boolean is
      begin
         return Real'Value (Text) = abs Value;
      exception
         when Constraint_Error =>
            return False;
      end Round_Trips;

      function Image (Value : Real) return String;
      function Image (Value : Real) return String is
         package IO is new Ada.Text_IO.Float_IO (Long_Long_Float);
         Buffer      : String (1 .. 64);
         Last        : Natural;
         Exponent    : Integer;
         Digits_Text : Decimal_Digits;
         Length      : Natural := 0;
         Negative    : constant Boolean := Real'Copy_Sign (1.0, Value) < 0.0;
      begin
         if Value /= Value then
            return "NaN";
         elsif Value > Max then
            return "inf";
         elsif Value < -Max then
            return "-inf";
         elsif Value = 0.0 then
            return (if Negative then "-0" else "0");
         end if;
         IO.Put (Buffer, abs Long_Long_Float (Value), Aft => 1, Exp => 4);
         declare
            Short : constant String := One_Digit (Buffer, Value);
         begin
            if Round_Trips (Short, Value) then
               IO.Put
                 (Buffer, Long_Long_Float'Value (Short), Aft => 1, Exp => 4);
            else
               for Precision in 1 .. Real'Digits + 2 loop
                  IO.Put
                    (Buffer,
                     abs Long_Long_Float (Value),
                     Aft => Precision,
                     Exp => 4);
                  exit when Round_Trips (Buffer, Value);
               end loop;
            end if;
         end;
         Last := Ada.Strings.Fixed.Index (Buffer, "E");
         Exponent := Integer'Value (Buffer (Last + 1 .. Buffer'Last));
         for C of Buffer (Buffer'First .. Last - 1) loop
            if C in '0' .. '9' then
               Length := Length + 1;
               Digits_Text (Length) := C;
            end if;
         end loop;
         while Length > 1 and then Digits_Text (Length) = '0' loop
            Length := Length - 1;
         end loop;
         return Expand (Digits_Text, Length, Exponent, Negative);
      end Image;

      function Display (Value : Error) return String is
      begin
         case Value.Kind is
            when Invalid_Input    =>
               return "invalid input: " & Value.Reason;

            when Non_Finite_Value =>
               return
                 "the integrand returned "
                 & Image (Value.Value)
                 & " at x = "
                 & Image (Value.X);
         end case;
      end Display;
   end Numerics;
end Ricemath_Quad;
