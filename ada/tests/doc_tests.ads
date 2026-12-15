with AUnit.Test_Cases;

--  Checks of docs/ada.md: the example and the list of functions.

package Doc_Tests is
   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String;
   overriding
   procedure Register_Tests (T : in out Case_Type);
end Doc_Tests;
