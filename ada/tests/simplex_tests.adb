with AUnit.Assertions;
with Fixture_Support;
with Ricemath_Quad.Generic_Gauss;
with Ricemath_Quad.Generic_Simplex;
with Ricemath_Quad.Long_Float_Helpers;
with Ricemath_Quad.Long_Float_Types;

package body Simplex_Tests is
   use AUnit.Assertions;
   use Fixture_Support;
   package H renames Ricemath_Quad.Long_Float_Helpers;
   package Gauss is new
     Ricemath_Quad.Generic_Gauss
       (Long_Float,
        Ricemath_Quad.Long_Float_Types,
        Ricemath_Quad.Long_Float_Helpers);
   package Simplex is new
     Ricemath_Quad.Generic_Simplex
       (Long_Float,
        Ricemath_Quad.Long_Float_Types,
        Ricemath_Quad.Long_Float_Helpers,
        Gauss);

   --  The exponents of the monomial under test.
   type Exponents is array (1 .. 3) of Natural;
   Power : Exponents := [0, 0, 0];

   function Mono (P : Simplex.Point) return Long_Float;
   function Mono (P : Simplex.Point) return Long_Float is
      R : Long_Float := 1.0;
   begin
      for K in P'Range loop
         R := R * P (K) ** Power (K);
      end loop;
      return R;
   end Mono;

   function Exp_Tri (P : Simplex.Point) return Long_Float;
   function Exp_Tri (P : Simplex.Point) return Long_Float is
   begin
      return H.Exp (0.3 * P (1) - 0.2 * P (2));
   end Exp_Tri;

   function Exp_Tet (P : Simplex.Point) return Long_Float;
   function Exp_Tet (P : Simplex.Point) return Long_Float is
   begin
      return H.Exp (P (1) + P (2) + P (3));
   end Exp_Tet;

   function Not_Finite (P : Simplex.Point) return Long_Float;
   function Not_Finite (P : Simplex.Point) return Long_Float is
      Inf : Long_Float := Long_Float'Last;
   begin
      Inf := Inf * 2.0;
      return Inf + P (1) * 0.0;
   end Not_Finite;

   Unit_Tri : constant Simplex.Corners (1 .. 3, 1 .. 2) :=
     [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
   Tri      : constant Simplex.Corners (1 .. 3, 1 .. 2) :=
     [[0.0, 0.0], [2.0, 0.0], [1.0, 3.0]];
   Unit_Tet : constant Simplex.Corners (1 .. 4, 1 .. 3) :=
     [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

   function Num (Text : String) return Long_Float;
   function Num (Text : String) return Long_Float is
      N : constant Number := Parse (Text);
   begin
      return (if N.Kind = Finite then N.Value else Long_Float'Last);
   end Num;

   --  Reads the digits after the prefix of a key such as trimono_1_2.
   procedure Set_Power (Key : String; Prefix : String);
   procedure Set_Power (Key : String; Prefix : String) is
      K : Natural := 1;
   begin
      Power := [0, 0, 0];
      for I in Key'First + Prefix'Length .. Key'Last loop
         if Key (I) = '_' then
            K := K + 1;
         else
            Power (K) := Power (K) * 10 + Character'Pos (Key (I)) - 48;
         end if;
      end loop;
   end Set_Power;

   --  Given the reference rows of cubature.tsv, when the four rules run, then
   --  they agree within the tolerance of the Rust test.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rows : Natural := 0;

      procedure Visit (Columns, Data : Row; Line : Positive);
      procedure Visit (Columns, Data : Row; Line : Positive) is
         pragma Unreferenced (Line);
         Key  : constant String := Field (Columns, Data, "key");
         Want : constant Long_Float := Num (Field (Columns, Data, "o"));
         Sum  : Natural;
      begin
         if Key'Length > 8
           and then Key (Key'First .. Key'First + 7) = "trimono_"
         then
            Set_Power (Key, "trimono_");
            Sum := Power (1) + Power (2);
            declare
               G : constant Gauss.Value_Result :=
                 Simplex.Triangle_Gauss (Mono'Access, Unit_Tri, 4);
            begin
               Assert (G.Ok and then Within (G.Value, Want, 1.0e-15), Key);
            end;
            if Sum <= 2 then
               declare
                  S : constant Gauss.Value_Result :=
                    Simplex.Triangle_Sym2 (Mono'Access, Unit_Tri);
               begin
                  Assert
                    (S.Ok and then Within (S.Value, Want, 1.0e-15),
                     Key & " sym2");
               end;
            end if;
            Rows := Rows + 1;
         elsif Key'Length > 8
           and then Key (Key'First .. Key'First + 7) = "tetmono_"
         then
            Set_Power (Key, "tetmono_");
            Sum := Power (1) + Power (2) + Power (3);
            declare
               G : constant Gauss.Value_Result :=
                 Simplex.Tetrahedron_Gauss (Mono'Access, Unit_Tet, 4);
            begin
               Assert (G.Ok and then Within (G.Value, Want, 1.0e-15), Key);
            end;
            if Sum <= 2 then
               declare
                  S : constant Gauss.Value_Result :=
                    Simplex.Tetrahedron_Sym2 (Mono'Access, Unit_Tet);
               begin
                  Assert
                    (S.Ok and then Within (S.Value, Want, 1.0e-15),
                     Key & " sym2");
               end;
            end if;
            Rows := Rows + 1;
         elsif Key = "tri_exp" then
            declare
               G : constant Gauss.Value_Result :=
                 Simplex.Triangle_Gauss (Exp_Tri'Access, Tri, 12);
            begin
               Assert (G.Ok and then Within (G.Value, Want, 1.0e-13), Key);
            end;
            Rows := Rows + 1;
         elsif Key = "tet_exp" then
            declare
               G : constant Gauss.Value_Result :=
                 Simplex.Tetrahedron_Gauss (Exp_Tet'Access, Unit_Tet, 12);
            begin
               Assert (G.Ok and then Within (G.Value, Want, 1.0e-13), Key);
            end;
            Rows := Rows + 1;
         end if;
      end Visit;
   begin
      Assert
        (Read ("tests/fixtures/cubature.tsv", Visit'Access) > 0, "no rows");
      Assert (Rows >= 8, "too few simplex rows");
   end Test_Replay;

   --  Given invalid input, when a rule runs, then the caller gets the error
   --  value and not an exception.
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nan_Tri : Simplex.Corners (1 .. 3, 1 .. 2) := Unit_Tri;
      Inf_Tet : Simplex.Corners (1 .. 4, 1 .. 3) := Unit_Tet;
      Huge    : Long_Float := Long_Float'Last;
      Bad     : constant Simplex.Corners (1 .. 2, 1 .. 2) :=
        [[0.0, 0.0], [1.0, 0.0]];
   begin
      Huge := Huge * 2.0;
      Nan_Tri (3, 1) := Huge - Huge;
      Inf_Tet (3, 2) := Huge;
      Power := [1, 1, 0];
      Assert
        (not Simplex.Triangle_Sym2 (Mono'Access, Nan_Tri).Ok, "NaN corner");
      Assert
        (not Simplex.Tetrahedron_Sym2 (Mono'Access, Inf_Tet).Ok,
         "infinite corner");
      Assert
        (not Simplex.Triangle_Gauss (Mono'Access, Unit_Tri, 21).Ok,
         "order 21 has no rule");
      Assert
        (not Simplex.Tetrahedron_Gauss (Mono'Access, Unit_Tet, 0).Ok,
         "order 0");
      Assert (not Simplex.Triangle_Sym2 (Mono'Access, Bad).Ok, "wrong shape");
      Assert
        (not Simplex.Triangle_Gauss (Not_Finite'Access, Unit_Tri, 3).Ok,
         "f not finite");
      Assert
        (not Simplex.Tetrahedron_Sym2 (Not_Finite'Access, Unit_Tet).Ok,
         "f not finite");
   end Test_Invalid;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Triangle and tetrahedron rules");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "Replay cubature.tsv");
      Register_Routine (T, Test_Invalid'Access, "Invalid input");
   end Register_Tests;
end Simplex_Tests;
