package body Ricemath_Quad
  with SPARK_Mode => Off  --  String building with 'Image
is
   function Img (N : Natural) return String;

   function Img (N : Natural) return String is
      S : constant String := N'Image;
   begin
      return S (S'First + 1 .. S'Last);
   end Img;

   function Message (E : Batch_Error) return String is
   begin
      case E.Kind is
         when Length_Mismatch =>
            return
              E.Argument.all
              & ": expected "
              & Img (E.Expected)
              & " lanes, found "
              & Img (E.Found);

         when Sample_Layout   =>
            return
              "cannot divide "
              & Img (E.Len)
              & " samples into "
              & Img (E.Series)
              & " series";
      end case;
   end Message;
end Ricemath_Quad;
