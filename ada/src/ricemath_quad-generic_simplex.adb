with Ricemath_Quad.Generated_Tables;

package body Ricemath_Quad.Generic_Simplex
  with SPARK_Mode => Off --  Float arithmetic is not proved in SPARK.
is
   Shape_Reason  : aliased constant String :=
     "the corners must be 3 by 2 (triangle) or 4 by 3 (tetrahedron)";
   Finite_Reason : aliased constant String := "the corners must be finite";
   Order_Reason  : aliased constant String :=
     "no Gauss-Legendre rule of this order (see GAUSS_LEGENDRE_ORDERS)";

   function Fail_Reason
     (Reason : not null Ricemath_Quad.String_Access) return Gauss.Value_Result
   is (Ok => False, Failure => (Invalid_Input, Reason));

   --  True when V has Rows corners of Cols values, counted from 1.
   function Has_Shape (V : Corners; Rows, Cols : Positive) return Boolean
   is (V'First (1) = 1
       and then V'First (2) = 1
       and then V'Length (1) = Rows
       and then V'Length (2) = Cols);

   function All_Finite (V : Corners) return Boolean;
   function All_Finite (V : Corners) return Boolean is
   begin
      for I in V'Range (1) loop
         for J in V'Range (2) loop
            if not Floats.Is_Finite (V (I, J)) then
               return False;
            end if;
         end loop;
      end loop;
      return True;
   end All_Finite;

   --  Calls F and notes the first value that is not finite.
   type Guard is record
      Failed : Boolean := False;
      X      : Real := 0.0;
      Value  : Real := 0.0;
   end record;

   procedure Call (F : Integrand; P : Point; G : in out Guard; V : out Real);
   procedure Call (F : Integrand; P : Point; G : in out Guard; V : out Real) is
   begin
      V := 0.0;
      if not G.Failed then
         V := F (P);
         if not Floats.Is_Finite (V) then
            G := (Failed => True, X => P (P'First), Value => V);
            V := 0.0;
         end if;
      end if;
   end Call;

   function Result (G : Guard; Value : Real) return Gauss.Value_Result
   is (if G.Failed
       then
         (Ok      => False,
          Failure => (Kind => Non_Finite_Value, X => G.X, Value => G.Value))
       else (Ok => True, Value => Value));

   function Triangle_Det (V : Corners) return Real
   is (abs ((V (2, 1) - V (1, 1))
            * (V (3, 2) - V (1, 2))
            - (V (3, 1) - V (1, 1)) * (V (2, 2) - V (1, 2))));

   function Tetra_Det (V : Corners) return Real;
   function Tetra_Det (V : Corners) return Real is
      A : constant array (1 .. 3) of Real :=
        [V (2, 1) - V (1, 1), V (2, 2) - V (1, 2), V (2, 3) - V (1, 3)];
      B : constant array (1 .. 3) of Real :=
        [V (3, 1) - V (1, 1), V (3, 2) - V (1, 2), V (3, 3) - V (1, 3)];
      C : constant array (1 .. 3) of Real :=
        [V (4, 1) - V (1, 1), V (4, 2) - V (1, 2), V (4, 3) - V (1, 3)];
   begin
      return
        abs (A (1)
             * (B (2) * C (3) - B (3) * C (2))
             - A (2) * (B (1) * C (3) - B (3) * C (1))
             + A (3) * (B (1) * C (2) - B (2) * C (1)));
   end Tetra_Det;

   --  The point with barycentric weights W (1 .. 4) on a tetrahedron.
   function Lin3 (V : Corners; W : Point) return Point
   is [for K in 1 .. 3 =>
         W (1)
         * V (1, K)
         + W (2) * V (2, K)
         + W (3) * V (3, K)
         + W (4) * V (4, K)];

   --  The full rule on [0, 1]: nodes T and weights Wt.
   type Real_Vector is array (Positive range <>) of Real;

   function Triangle_Sym2
     (F : Integrand; V : Corners) return Gauss.Value_Result
   is
      G   : Guard;
      Sum : Real := 0.0;
      Fv  : Real;
      Mid : constant array (1 .. 3, 1 .. 2) of Positive :=
        [[1, 2], [2, 3], [1, 3]];
   begin
      if not Has_Shape (V, 3, 2) then
         return Fail_Reason (Shape_Reason'Unchecked_Access);
      elsif not All_Finite (V) then
         return Fail_Reason (Finite_Reason'Unchecked_Access);
      end if;
      for K in Mid'Range (1) loop
         declare
            P : constant Positive := Mid (K, 1);
            Q : constant Positive := Mid (K, 2);
         begin
            Call
              (F,
               [(V (P, 1) + V (Q, 1)) * 0.5, (V (P, 2) + V (Q, 2)) * 0.5],
               G,
               Fv);
            Sum := Sum + Fv;
         end;
      end loop;
      return Result (G, Triangle_Det (V) * 0.5 * Sum / 3.0);
   end Triangle_Sym2;

   function Tetrahedron_Sym2
     (F : Integrand; V : Corners) return Gauss.Value_Result
   is
      G   : Guard;
      Sum : Real := 0.0;
      Fv  : Real;
      S   : constant Real := (5.0 - Floats.Sqrt (5.0)) / 20.0;
      Big : constant Real := 1.0 - 3.0 * S;
   begin
      if not Has_Shape (V, 4, 3) then
         return Fail_Reason (Shape_Reason'Unchecked_Access);
      elsif not All_Finite (V) then
         return Fail_Reason (Finite_Reason'Unchecked_Access);
      end if;
      for Hot in 1 .. 4 loop
         declare
            W : constant Point (1 .. 4) :=
              [for K in 1 .. 4 => (if K = Hot then Big else S)];
         begin
            Call (F, Lin3 (V, W), G, Fv);
            Sum := Sum + Fv;
         end;
      end loop;
      return Result (G, Tetra_Det (V) / 6.0 * Sum / 4.0);
   end Tetrahedron_Sym2;

   --  Nodes and weights of the rule of order N on [0, 1]; Count is the number.
   procedure Unit_Rule
     (Order : Natural;
      Found : out Boolean;
      Count : out Natural;
      T, W  : out Real_Vector);
   procedure Unit_Rule
     (Order : Natural;
      Found : out Boolean;
      Count : out Natural;
      T, W  : out Real_Vector)
   is
      Rule : constant Generated_Tables.Rule :=
        Generated_Tables.Gauss_Legendre (Order);
   begin
      Found := Rule.Found;
      Count := 0;
      T := [others => 0.0];
      W := [others => 0.0];
      if not Rule.Found then
         return;
      end if;
      for I in Rule.X'Range loop
         if Rule.X (I) = 0.0 then
            Count := Count + 1;
            T (Count) := 0.5;
            W (Count) := 0.5 * Real (Rule.W (I));
         else
            Count := Count + 1;
            T (Count) := 0.5 - 0.5 * Real (Rule.X (I));
            W (Count) := 0.5 * Real (Rule.W (I));
            Count := Count + 1;
            T (Count) := 0.5 + 0.5 * Real (Rule.X (I));
            W (Count) := 0.5 * Real (Rule.W (I));
         end if;
      end loop;
   end Unit_Rule;

   Max_Order : constant := 128;

   function Triangle_Gauss
     (F : Integrand; V : Corners; Order : Natural) return Gauss.Value_Result
   is
      G     : Guard;
      Total : Real := 0.0;
      Fv    : Real;
      Found : Boolean;
      Count : Natural;
      T, W  : Real_Vector (1 .. Max_Order);
   begin
      if not Has_Shape (V, 3, 2) then
         return Fail_Reason (Shape_Reason'Unchecked_Access);
      elsif not All_Finite (V) then
         return Fail_Reason (Finite_Reason'Unchecked_Access);
      end if;
      Unit_Rule (Order, Found, Count, T, W);
      if not Found then
         return Fail_Reason (Order_Reason'Unchecked_Access);
      end if;
      for I in 1 .. Count loop
         declare
            U     : constant Real := T (I);
            Wd    : constant Real := 1.0 - U;
            Inner : Real := 0.0;
         begin
            for J in 1 .. Count loop
               declare
                  S : constant Real := T (J) * Wd;
                  B : constant Point (1 .. 3) := [1.0 - U - S, U, S];
                  P : constant Point (1 .. 2) :=
                    [for K in 1 .. 2 =>
                       B (1) * V (1, K) + B (2) * V (2, K) + B (3) * V (3, K)];
               begin
                  Call (F, P, G, Fv);
                  Inner := Inner + W (J) * Fv * Wd;
               end;
            end loop;
            Total := Total + W (I) * Inner;
         end;
      end loop;
      return Result (G, Total * Triangle_Det (V));
   end Triangle_Gauss;

   function Tetrahedron_Gauss
     (F : Integrand; V : Corners; Order : Natural) return Gauss.Value_Result
   is
      G     : Guard;
      Total : Real := 0.0;
      Fv    : Real;
      Found : Boolean;
      Count : Natural;
      T, W  : Real_Vector (1 .. Max_Order);
   begin
      if not Has_Shape (V, 4, 3) then
         return Fail_Reason (Shape_Reason'Unchecked_Access);
      elsif not All_Finite (V) then
         return Fail_Reason (Finite_Reason'Unchecked_Access);
      end if;
      Unit_Rule (Order, Found, Count, T, W);
      if not Found then
         return Fail_Reason (Order_Reason'Unchecked_Access);
      end if;
      for I in 1 .. Count loop
         declare
            U   : constant Real := T (I);
            Wu  : constant Real := 1.0 - U;
            Mid : Real := 0.0;
         begin
            for J in 1 .. Count loop
               declare
                  S0    : constant Real := T (J);
                  S     : constant Real := S0 * Wu;
                  Wv    : constant Real := 1.0 - S0;
                  Inner : Real := 0.0;
               begin
                  for K in 1 .. Count loop
                     declare
                        T1 : constant Real := T (K) * Wu * Wv;
                        P  : constant Point :=
                          Lin3 (V, [1.0 - U - S - T1, U, S, T1]);
                     begin
                        Call (F, P, G, Fv);
                        Inner := Inner + W (K) * Fv * Wu * Wu * Wv;
                     end;
                  end loop;
                  Mid := Mid + W (J) * Inner;
               end;
            end loop;
            Total := Total + W (I) * Mid;
         end;
      end loop;
      return Result (G, Total * Tetra_Det (V));
   end Tetrahedron_Gauss;
end Ricemath_Quad.Generic_Simplex;
