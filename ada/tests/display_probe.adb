with Ada.Text_IO;
with Ricemath_Quad_Float;
with Ricemath_Quad_Long_Float;

procedure Display_Probe with SPARK_Mode => Off is
   --  This test exercises floating error data and text input.
begin
   while not Ada.Text_IO.End_Of_File loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line;
         Text : constant String := Line (2 .. Line'Last);
      begin
         if Line (1) = 's' then
            declare
               use Ricemath_Quad_Float;
            begin
               Ada.Text_IO.Put_Line
                 (Display
                    ((Non_Finite_Value, 0, Float'Value (Text), Infinity)));
            end;
         else
            declare
               use Ricemath_Quad_Long_Float;
            begin
               Ada.Text_IO.Put_Line
                 (Display
                    ((Non_Finite_Value,
                      0,
                      Long_Float'Value (Text),
                      Infinity)));
            end;
         end if;
      end;
   end loop;
end Display_Probe;
