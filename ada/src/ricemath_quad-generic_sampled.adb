package body Ricemath_Quad.Generic_Sampled
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   Empty_Reason  : aliased constant String :=
     "at least one sample is required";
   Finite_Reason : aliased constant String :=
     "samples and spacing must be finite";
   Length_Reason : aliased constant String :=
     "coordinates and samples must have equal lengths";

   --  Null when the values are valid, else the reason.
   function Validate (V : Real_Array) return String_Access;
   function Validate (V : Real_Array) return String_Access is
   begin
      if V'Length = 0 then
         return Empty_Reason'Unchecked_Access;
      end if;
      for E of V loop
         if not Floats.Is_Finite (E) then
            return Finite_Reason'Unchecked_Access;
         end if;
      end loop;
      return null;
   end Validate;

   function Both (Y : Real_Array; Dx : Real) return String_Access;
   function Both (Y : Real_Array; Dx : Real) return String_Access is
      R : constant String_Access := Validate (Y);
   begin
      if R /= null then
         return R;
      end if;
      return Validate (Real_Array'(1 => Dx));
   end Both;

   function Both_Arrays (X, Y : Real_Array) return String_Access;
   function Both_Arrays (X, Y : Real_Array) return String_Access is
      R : constant String_Access := Validate (X);
   begin
      if R /= null then
         return R;
      end if;
      return Validate (Y);
   end Both_Arrays;

   function Reject (R : String_Access) return Sample_Result;
   function Reject (R : String_Access) return Sample_Result
   is (Ok => False, Failure => (Kind => Invalid_Input, Reason => R));

   function Trapezoid (Y : Real_Array; Dx : Real) return Sample_Result is
      Bad : constant String_Access := Both (Y, Dx);
      V   : Real := 0.0;
   begin
      if Bad /= null then
         return Reject (Bad);
      end if;
      for I in Y'First .. Y'Last - 1 loop
         V := V + Dx * (Y (I) + Y (I + 1)) * 0.5;
      end loop;
      return (Ok => True, Value => V);
   end Trapezoid;

   function Trapezoid_X (X, Y : Real_Array) return Sample_Result is
      V : Real := 0.0;
   begin
      if X'Length /= Y'Length then
         return Reject (Length_Reason'Unchecked_Access);
      end if;
      declare
         Bad : constant String_Access := Both_Arrays (X, Y);
      begin
         if Bad /= null then
            return Reject (Bad);
         end if;
      end;
      for K in 0 .. X'Length - 2 loop
         V :=
           V
           + (X (X'First + K + 1) - X (X'First + K))
             * (Y (Y'First + K) + Y (Y'First + K + 1))
             * 0.5;
      end loop;
      return (Ok => True, Value => V);
   end Trapezoid_X;

   function Simpson (Y : Real_Array; Dx : Real) return Sample_Result is
      Base : constant Sample_Result := Trapezoid (Y, Dx);
      N    : constant Natural := Y'Length;
      Sum  : Real := 0.0;
      V    : Real;
      K    : Natural := 0;
   begin
      if not Base.Ok or else N < 3 then
         return Base;
      end if;
      while K + 2 < N loop
         Sum :=
           Sum
           + (Y (Y'First + K)
              + 4.0 * Y (Y'First + K + 1)
              + Y (Y'First + K + 2));
         K := K + 2;
      end loop;
      V := Sum * (Dx / 3.0);
      if N mod 2 = 0 then
         V :=
           V
           + (5.0
              * Dx
              / 12.0
              * Y (Y'Last)
              + 2.0 * Dx / 3.0 * Y (Y'Last - 1)
              - Dx / 12.0 * Y (Y'Last - 2));
      end if;
      return (Ok => True, Value => V);
   end Simpson;
end Ricemath_Quad.Generic_Sampled;
