with AUnit.Assertions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Quad.Generated_Tables;

package body Tables_Tests is
   use AUnit.Assertions;
   use Ricemath_Quad.Generated_Tables;

   procedure Test_Source_Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Shapes (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Sums (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Single_Precision
     (T : in out AUnit.Test_Cases.Test_Case'Class);

   --  The table that the Rust name designates (GL<n>_X, GK<n>_XGK, ...).
   function Lookup (Name : String) return Real_Array_Access;
   function Lookup (Name : String) return Real_Array_Access is
      Us   : constant Natural := Ada.Strings.Fixed.Index (Name, "_");
      Num  : constant String := Name (Name'First + 2 .. Us - 1);
      Kind : constant String := Name (Us + 1 .. Name'Last);
   begin
      if Name (Name'First .. Name'First + 1) = "GL" then
         return
           (if Kind = "X"
            then Gauss_Legendre (Natural'Value (Num)).X
            else Gauss_Legendre (Natural'Value (Num)).W);
      end if;
      declare
         P : constant Pair := Gauss_Kronrod (Pair_Id'Value ("GK" & Num));
      begin
         return
           (if Kind = "XGK"
            then P.Xgk
            elsif Kind = "WGK"
            then P.Wgk
            else P.Wg);
      end;
   end Lookup;

   function Number (Line : String) return Long_Float;
   function Number (Line : String) return Long_Float is
      Text : String (1 .. Line'Length);
      Last : Natural := 0;
   begin
      for C of Line loop
         if C in '0' .. '9' | '.' | '-' | 'e' | 'E' | '+' then
            Last := Last + 1;
            Text (Last) := C;
         end if;
      end loop;
      return Long_Float'Value (Text (1 .. Last));
   end Number;

   --  Every table of src/generated/tables.rs is compared with the package.
   procedure Test_Source_Replay (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Seen  : Natural := 0;
      Table : Real_Array_Access := null;
      Index : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "src/generated/tables.rs");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if L'Length > 8 and then L (L'First .. L'First + 5) = "const " then
               Table :=
                 Lookup
                   (L (L'First + 6 .. Ada.Strings.Fixed.Index (L, ":") - 1));
               Index := 0;
               Seen := Seen + 1;
            elsif Table /= null and then L = "];" then
               Assert (Index = Table'Length, "table length");
               Table := null;
            elsif Table /= null then
               Assert (Table (Index) = Number (L), "table value");
               Index := Index + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen = 72, "table count");
   end Test_Source_Replay;

   --  Lengths, order of the nodes and the unknown order.
   procedure Test_Shapes (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for N of Gl_Orders loop
         declare
            R : constant Rule := Gauss_Legendre (N);
         begin
            Assert (R.Found and R.X'Length = (N + 1) / 2, "rule length");
            Assert (R.W'Length = R.X'Length, "weight length");
            for I in R.X'First + 1 .. R.X'Last loop
               Assert (R.X (I) < R.X (I - 1), "nodes descend");
            end loop;
            Assert (N mod 2 = 0 or else R.X (R.X'Last) = 0.0, "center node");
         end;
      end loop;
      Assert (not Gauss_Legendre (21).Found, "order 21 is unknown");
      Assert (not Gauss_Legendre (0).Found, "order 0 is unknown");
      Assert (not Gauss_Legendre (129).Found, "order 129 is unknown");
   end Test_Shapes;

   --  The weights sum to 2, the length of [-1, 1].
   procedure Test_Sums (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Sum : Long_Float;
   begin
      for N of Gl_Orders loop
         declare
            R : constant Rule := Gauss_Legendre (N);
         begin
            Sum := 0.0;
            for I in R.W'Range loop
               Sum := Sum + (if R.X (I) = 0.0 then 1.0 else 2.0) * R.W (I);
            end loop;
            Assert (abs (Sum - 2.0) < 1.0e-13, "Gauss-Legendre weight sum");
         end;
      end loop;
      for Id in Pair_Id loop
         declare
            P : constant Pair := Gauss_Kronrod (Id);
         begin
            Sum := 0.0;
            for I in P.Wgk'Range loop
               Sum := Sum + (if P.Xgk (I) = 0.0 then 1.0 else 2.0) * P.Wgk (I);
            end loop;
            Assert (abs (Sum - 2.0) < 1.0e-13, "Kronrod weight sum");
            Assert (P.Xgk (P.Xgk'Last) = 0.0, "center node last");
            Assert (P.Wgk'Length = P.Xgk'Length, "Kronrod lengths");
         end;
      end loop;
   end Test_Sums;

   --  Each f32 value is the f64 value rounded to Float: relative bound 2**-24.
   procedure Test_Single_Precision
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      procedure Check (Values : Real_Array_Access);
      procedure Check (Values : Real_Array_Access) is
      begin
         for V of Values.all loop
            Assert
              (abs (Long_Float (Float (V)) - V) <= abs V * 6.0e-8,
               "f32 node or weight bound");
         end loop;
      end Check;
   begin
      for N of Gl_Orders loop
         Check (Gauss_Legendre (N).X);
         Check (Gauss_Legendre (N).W);
      end loop;
      for Id in Pair_Id loop
         Check (Gauss_Kronrod (Id).Xgk);
         Check (Gauss_Kronrod (Id).Wgk);
         Check (Gauss_Kronrod (Id).Wg);
      end loop;
   end Test_Single_Precision;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Generated tables");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Source_Replay'Access, "Tables replay source");
      Register_Routine (T, Test_Shapes'Access, "Table shapes");
      Register_Routine (T, Test_Sums'Access, "Weight sums");
      Register_Routine (T, Test_Single_Precision'Access, "f32 bound");
   end Register_Tests;
end Tables_Tests;
