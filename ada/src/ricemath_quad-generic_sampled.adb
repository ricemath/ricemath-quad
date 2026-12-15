package body Ricemath_Quad.Generic_Sampled
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   use Types;

   Empty_Reason  : aliased constant String :=
     "at least one sample is required";
   Finite_Reason : aliased constant String :=
     "samples and spacing must be finite";
   Length_Reason : aliased constant String :=
     "coordinates and samples must have equal lengths";

   --  Null when the values are valid, else the reason.
   function Validate (Values : Real_Array) return String_Access;
   function Validate (Values : Real_Array) return String_Access is
   begin
      if Values'Length = 0 then
         return Empty_Reason'Access;
      end if;
      for V of Values loop
         if not Floats.Is_Finite (V) then
            return Finite_Reason'Access;
         end if;
      end loop;
      return null;
   end Validate;

   function Reject (Reason : String_Access) return Sample_Result
   is (Ok => False, Failure => (Kind => Invalid_Input, Reason => Reason));

   function Trapezoid (Y : Real_Array; Dx : Real) return Sample_Result is
      Bad_Y  : constant String_Access := Validate (Y);
      Bad_Dx : constant String_Access := Validate (Real_Array'(1 => Dx));
      Value  : Real := 0.0;
   begin
      if Bad_Y /= null then
         return Reject (Bad_Y);
      elsif Bad_Dx /= null then
         return Reject (Bad_Dx);
      end if;
      for I in Y'First .. Y'Last - 1 loop
         Value := Value + Dx * (Y (I) + Y (I + 1)) * 0.5;
      end loop;
      return (Ok => True, Value => Value);
   end Trapezoid;

   function Trapezoid_X (X, Y : Real_Array) return Sample_Result is
      Value : Real := 0.0;
   begin
      if X'Length /= Y'Length then
         return Reject (Length_Reason'Access);
      end if;
      declare
         Bad_X : constant String_Access := Validate (X);
         Bad_Y : constant String_Access := Validate (Y);
      begin
         if Bad_X /= null then
            return Reject (Bad_X);
         elsif Bad_Y /= null then
            return Reject (Bad_Y);
         end if;
      end;
      for K in 0 .. X'Length - 2 loop
         declare
            X0 : constant Real := X (X'First + K);
            X1 : constant Real := X (X'First + K + 1);
            Y0 : constant Real := Y (Y'First + K);
            Y1 : constant Real := Y (Y'First + K + 1);
         begin
            Value := Value + (X1 - X0) * (Y0 + Y1) * 0.5;
         end;
      end loop;
      return (Ok => True, Value => Value);
   end Trapezoid_X;

   function Simpson (Y : Real_Array; Dx : Real) return Sample_Result is
      Base  : constant Sample_Result := Trapezoid (Y, Dx);
      N     : constant Natural := Y'Length;
      Sum   : Real := 0.0;
      Value : Real;
      K     : Natural := 0;
   begin
      if not Base.Ok or else N < 3 then
         return Base;
      end if;
      while K + 2 < N loop
         Sum :=
           Sum + (Y (Y'First + K) + 4.0 * Y (Y'First + K + 1)
                  + Y (Y'First + K + 2));
         K := K + 2;
      end loop;
      Value := Sum * (Dx / 3.0);
      if N mod 2 = 0 then
         declare
            Last   : constant Real := Y (Y'Last);
            Second : constant Real := Y (Y'Last - 1);
            Third  : constant Real := Y (Y'Last - 2);
         begin
            Value :=
              Value
              + (5.0 * Dx / 12.0 * Last + 2.0 * Dx / 3.0 * Second
                 - Dx / 12.0 * Third);
         end;
      end if;
      return (Ok => True, Value => Value);
   end Simpson;
end Ricemath_Quad.Generic_Sampled;
