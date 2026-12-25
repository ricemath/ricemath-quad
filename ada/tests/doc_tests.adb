with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Oscillating_Example;
with Quad_Example;
with Sampled_Example;

package body Doc_Tests is
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;

   Page          : constant String := "docs/ada.md";
   Code_Marker   : constant String :=
     "<!-- code of ada/examples/quad_example.adb -->";
   Output_Marker : constant String :=
     "<!-- expected output of ada/examples/quad_example.adb -->";

   Sampled_Code_Marker   : constant String :=
     "<!-- code of ada/examples/sampled_example.adb -->";
   Sampled_Output_Marker : constant String :=
     "<!-- expected output of ada/examples/sampled_example.adb -->";

   Oscillating_Code_Marker   : constant String :=
     "<!-- code of ada/examples/oscillating_example.adb -->";
   Oscillating_Output_Marker : constant String :=
     "<!-- expected output of ada/examples/oscillating_example.adb -->";

   type Name_List is array (Positive range <>) of access constant String;

   --  The public functions, as the sections of the page name them.
   Gauss_Legendre_Name   : aliased constant String := "Gauss_Legendre";
   Gauss_Kronrod_Name    : aliased constant String := "Gauss_Kronrod";
   Qag_Name              : aliased constant String := "Qag";
   Romberg_Name          : aliased constant String := "Romberg";
   Tanh_Sinh_Name        : aliased constant String := "Tanh_Sinh";
   Exp_Sinh_Name         : aliased constant String := "Exp_Sinh";
   Sinh_Sinh_Name        : aliased constant String := "Sinh_Sinh";
   Adaptive_Simpson_Name : aliased constant String := "Adaptive_Simpson";
   Trapezoid_Name        : aliased constant String := "Trapezoid";
   Trapezoid_X_Name      : aliased constant String := "Trapezoid_X";
   Simpson_Name          : aliased constant String := "Simpson";
   Ooura_Sin_Name        : aliased constant String := "Ooura_Sin";
   Ooura_Cos_Name        : aliased constant String := "Ooura_Cos";
   Filon_Sin_Name        : aliased constant String := "Filon_Sin";
   Filon_Cos_Name        : aliased constant String := "Filon_Cos";
   Names_13              :
     constant array (1 .. 13) of access constant String :=
       [new String'("Weights_Trapezoid_X"),
        new String'("Cumulative_Trapezoid_X"),
        new String'("Cumulative_Trapezoid"),
        new String'("Weights_Simpson_X"),
        new String'("Simpson_X"),
        new String'("Cumulative_Simpson_X"),
        new String'("Weights_Between"),
        new String'("Trapezoid_X_U"),
        new String'("Simpson_X_U"),
        new String'("Integral_U_Cov"),
        new String'("Integral_U_With_Common"),
        new String'("Trapezoid_XY_U"),
        new String'("Peak_Area_With_Baseline")];

   Functions : constant Name_List :=
     [Gauss_Legendre_Name'Access,
      Gauss_Kronrod_Name'Access,
      Qag_Name'Access,
      Romberg_Name'Access,
      Tanh_Sinh_Name'Access,
      Exp_Sinh_Name'Access,
      Sinh_Sinh_Name'Access,
      Adaptive_Simpson_Name'Access,
      Trapezoid_Name'Access,
      Trapezoid_X_Name'Access,
      Simpson_Name'Access,
      Ooura_Sin_Name'Access,
      Ooura_Cos_Name'Access,
      Filon_Sin_Name'Access,
      Filon_Cos_Name'Access];

   type Lines is array (Positive range <>) of Unbounded_String;

   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Sampled_Example
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Test_Oscillating_Example
     (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Section (Doc : Lines; Name : String);
   procedure Check_Section (Doc : Lines; Name : String) is
      Found : Boolean := False;
   begin
      for L of Doc loop
         if To_String (L) = "### " & Name then
            Found := True;
         end if;
      end loop;
      Assert (Found, Page & " has no section for " & Name);
   end Check_Section;

   function Read (Name : String) return Lines;
   function Block (Doc : Lines; Marker : String) return Lines;
   procedure Same (Want, Got : Lines; What : String);

   --  Reads the lines of a text file (path from the project root).
   function Read (Name : String) return Lines is
      File   : Ada.Text_IO.File_Type;
      Result : Lines (1 .. 4000);
      Count  : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Name);
      while not Ada.Text_IO.End_Of_File (File) loop
         Count := Count + 1;
         Result (Count) := To_Unbounded_String (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result (1 .. Count);
   end Read;

   --  The lines inside the fenced block that follows the marker line.
   function Block (Doc : Lines; Marker : String) return Lines is
      Start : Natural := 0;
      Stop  : Natural := 0;
   begin
      for I in Doc'Range loop
         if To_String (Doc (I)) = Marker then
            Start := I + 2;
            exit;
         end if;
      end loop;
      Assert (Start /= 0, Page & ": marker missing: " & Marker);
      for I in Start .. Doc'Last loop
         if To_String (Doc (I)) = "```" then
            Stop := I - 1;
            exit;
         end if;
      end loop;
      Assert (Stop /= 0, Page & ": block is not closed: " & Marker);
      return Doc (Start .. Stop);
   end Block;

   --  Fails with the first line that differs.
   procedure Same (Want, Got : Lines; What : String) is
   begin
      for I in 1 .. Natural'Min (Want'Length, Got'Length) loop
         Assert
           (Want (Want'First + I - 1) = Got (Got'First + I - 1),
            What
            & ", line"
            & Natural'Image (I)
            & ": page has """
            & To_String (Got (Got'First + I - 1))
            & """, program has """
            & To_String (Want (Want'First + I - 1))
            & """");
      end loop;
      Assert
        (Want'Length = Got'Length,
         What
         & ": program has"
         & Natural'Image (Want'Length)
         & " lines, page has"
         & Natural'Image (Got'Length));
   end Same;

   procedure Test_Example (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc    : constant Lines := Read (Page);
      File   : Ada.Text_IO.File_Type;
      Output : Lines (1 .. 100);
      Count  : Natural := 0;
   begin
      Same
        (Read ("ada/examples/quad_example.adb"),
         Block (Doc, Code_Marker),
         "example code");
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "");
      Ada.Text_IO.Set_Output (File);
      Quad_Example;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Reset (File, Ada.Text_IO.In_File);
      while not Ada.Text_IO.End_Of_File (File) loop
         Count := Count + 1;
         Output (Count) := To_Unbounded_String (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      Same (Output (1 .. Count), Block (Doc, Output_Marker), "example output");
   end Test_Example;

   procedure Test_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc : constant Lines := Read (Page);
   begin
      for Name of Functions loop
         Check_Section (Doc, Name.all);
      end loop;
      for Name of Names_13 loop
         Check_Section (Doc, Name.all);
      end loop;
   end Test_Functions;

   procedure Test_Sampled_Example (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Doc    : constant Lines := Read (Page);
      File   : Ada.Text_IO.File_Type;
      Output : Lines (1 .. 100);
      Count  : Natural := 0;
   begin
      Same
        (Read ("ada/examples/sampled_example.adb"),
         Block (Doc, Sampled_Code_Marker),
         "sampled example code");
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "");
      Ada.Text_IO.Set_Output (File);
      Sampled_Example;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Reset (File, Ada.Text_IO.In_File);
      while not Ada.Text_IO.End_Of_File (File) loop
         Count := Count + 1;
         Output (Count) := To_Unbounded_String (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      Same
        (Output (1 .. Count),
         Block (Doc, Sampled_Output_Marker),
         "sampled example output");
   end Test_Sampled_Example;

   procedure Test_Oscillating_Example
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Doc    : constant Lines := Read (Page);
      File   : Ada.Text_IO.File_Type;
      Output : Lines (1 .. 100);
      Count  : Natural := 0;
   begin
      Same
        (Read ("ada/examples/oscillating_example.adb"),
         Block (Doc, Oscillating_Code_Marker),
         "oscillating example code");
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "");
      Ada.Text_IO.Set_Output (File);
      Oscillating_Example;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Reset (File, Ada.Text_IO.In_File);
      while not Ada.Text_IO.End_Of_File (File) loop
         Count := Count + 1;
         Output (Count) := To_Unbounded_String (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      Same
        (Output (1 .. Count),
         Block (Doc, Oscillating_Output_Marker),
         "oscillating example output");
   end Test_Oscillating_Example;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada page");
   end Name;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Example'Access, "Example equals the page");
      Register_Routine (T, Test_Functions'Access, "Page names each function");
      Register_Routine
        (T, Test_Sampled_Example'Access, "Sampled example equals the page");
      Register_Routine
        (T,
         Test_Oscillating_Example'Access,
         "Oscillating example equals the page");
   end Register_Tests;
end Doc_Tests;
