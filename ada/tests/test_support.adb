with AUnit.Assertions; use AUnit.Assertions;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Fixture_Support;  use Fixture_Support;
with Ricemath_Quad.Float_Helpers;
with Ricemath_Quad.Long_Float_Helpers;

package body Test_Support is
   procedure Equal (Got, Want : Long_Float);
   pragma No_Inline (Equal);
   procedure Equal (Got, Want : Long_Float) is
   begin
      Assert (Got = Want, "Go float constant");
   end Equal;
   function Oracle (Columns, Data : Row) return Long_Float;
   function Wrong (Columns, Data : Row) return Long_Float;
   procedure Empty_Fields (Columns, Data : Row; Line : Positive);
   function Oracle (Columns, Data : Row) return Long_Float
   is (Parse (Field (Columns, Data, "o")).Value);
   function Wrong (Columns, Data : Row) return Long_Float
   is (Oracle (Columns, Data) + 100.0);
   procedure Empty_Fields (Columns, Data : Row; Line : Positive) is
   begin
      Assert (Line = 3 and Field (Columns, Data, "b") = "", "empty field");
      Assert (Parse (Field (Columns, Data, "a"), Line).Value = 1.0, "number");
   end Empty_Fields;

   procedure Bad_Rows;
   procedure Bad_Rows is
      File  : Ada.Text_IO.File_Type;
      Count : Natural;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/bad.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & ASCII.CR);
      Ada.Text_IO.Close (File);
      Count := Read ("target/ada/bad.tsv", Empty_Fields'Access);
      Assert (Count = 1, "CRLF and trailing empty field");
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "target/ada/bad.tsv");
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1");
      Ada.Text_IO.Close (File);
      --  Given a malformed row, when read, then the error names its line.
      begin
         Assert (Read ("target/ada/bad.tsv") = 0, "bad row accepted");
      exception
         when E : Constraint_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 3")
               > 0,
               "missing line number");
      end;
   end Bad_Rows;

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package F renames Ricemath_Quad.Long_Float_Helpers;
      package S renames Ricemath_Quad.Float_Helpers;
      Huge     : Long_Float := Long_Float'Last;
      Inf, Nan : Long_Float;
      procedure Rows (Name : String; Count : Natural);
      procedure Rows (Name : String; Count : Natural) is
      begin
         --  Given each fixture, when read, then match Go TestFixtures counts.
         Assert (Read ("tests/fixtures/" & Name & ".tsv") = Count, Name);
         Assert (Read ("tests/fixtures/" & Name & "_f32.tsv") = Count, Name);
      end Rows;
   begin
      Huge := Huge * 2.0;
      Inf := Huge;
      Nan := Inf - Huge;
      Assert (not F.Is_Finite (Inf) and F.Is_Nan (Nan), "IEEE flags");
      Assert
        (F.Fmin (Nan, 2.0) = 2.0 and F.Fmax (2.0, Nan) = 2.0,
         "Go NaN min/max");
      Assert (not Within (Nan, 0.0, 1.0), "NaN replay fails");
      Assert (F.Ln_1p (Inf) = Inf, "log1p infinity");
      Rows ("problems", 82);
      Rows ("rules", 1914);
      Rows ("cases", 318);
      Rows ("samples", 168);
      Rows ("sequences", 7);
      --  Given real row tolerances, O/X replay accepts and rejects callbacks.
      Assert
        (Replay ("tests/fixtures/sequences.tsv", Oracle'Access) = 0,
         "oracle replay");
      Assert
        (Replay ("tests/fixtures/sequences_f32.tsv", Wrong'Access) = 7,
         "bad replay");
      Equal (F.Epsilon, 2.0**(-52));
      Equal (Long_Float (S.Epsilon), 2.0**(-23));
      Equal (F.Min_Positive, 2.0**(-1022));
      Equal (Long_Float (S.Min_Positive), 2.0**(-126));
      Assert (F.Fmin (1.0, 2.0) = 1.0 and F.Fmax (1.0, 2.0) = 2.0, "min/max");
      --  Given Go TestGaussFloatHelpers values, math agrees within tolerance.
      Assert (F.Sqrt (4.0) = 2.0 and S.Powf (2.0, 10.0) = 1024.0, "roots");
      Assert (F.Exp (0.0) = 1.0 and F.Ln (1.0) = 0.0, "exp/log");
      Assert (F.Exp_M1 (0.0) = 0.0 and F.Ln_1p (0.0) = 0.0, "small");
      Assert (F.Sin (0.0) = 0.0 and F.Cos (0.0) = 1.0, "trig");
      Assert (F.Sinh (0.0) = 0.0 and F.Cosh (0.0) = 1.0, "hyperbolic");
      Assert (F.Tanh (0.0) = 0.0 and F.Floor (-1.5) = -2.0, "round");
      Assert (F.Ceil (1.5) = 2.0 and F.Copy_Sign (2.0, -0.0) = -2.0, "sign");
      Assert (abs (F.Exp_M1 (1.0e-20) - 1.0e-20) < 1.0e-35, "tiny exp");
      Assert (abs (F.Ln_1p (1.0e-20) - 1.0e-20) < 1.0e-35, "tiny log");
      Assert
        (Within (1.0, 1.5, 0.5) and not Within (1.0, 1.5, 0.25),
         "Given tolerance, when at boundary, then accept equality");
      Assert
        (Parse ("NaN").Kind = Not_A_Number
         and Parse ("-inf").Kind = Negative_Infinity
         and Parse ("inf").Kind = Positive_Infinity
         and Parse ("-").Kind = Missing,
         "special numbers");
      Bad_Rows;
   end Run;
end Test_Support;
