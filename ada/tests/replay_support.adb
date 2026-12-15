with Fixture_Reader;

package body Replay_Support
  with SPARK_Mode => Off
is
   use Fixture_Reader;

   procedure Replay
     (Func     : String;
      Single   : Boolean;
      Eps      : Long_Float;
      Eval     : Evaluator;
      Failures : out Natural;
      Rows     : out Natural;
      Report   : out String;
      Source   : String := "values")
   is
      Path    : constant String :=
        (if Source = "values" then "tests/fixtures/" else "tests/data/")
        & Source
        & (if Single then "_f32.tsv" else ".tsv");
      Item    : constant Table := Read (Path);
      C_Func  : constant Natural := Column (Item, "function");
      C_Err   : constant Natural := Column (Item, "error");
      C_O     : constant Natural := Column (Item, "o");
      C_Scale : constant Natural := Column (Item, "scale");
      C_K     : constant Natural := Column (Item, "k");
      C_X     : constant Natural := Column (Item, "x");
      C_Var   : constant Natural := Column (Item, "variant");
      C_A1    : constant Natural := Column (Item, "a1");
      Last    : Natural := 0;

      procedure Fail (Row : Positive; Why : String);
      procedure Fail (Row : Positive; Why : String) is
         Text : constant String :=
           "row" & Row'Image & " " & Func & " " & Why & ";";
      begin
         Failures := Failures + 1;
         if Last + Text'Length <= Report'Length then
            Report
              (Report'First + Last .. Report'First + Last + Text'Length - 1) :=
              Text;
            Last := Last + Text'Length;
         end if;
      end Fail;

      procedure Check_Row (Row : Positive);
      procedure Check_Row (Row : Positive) is
         Args  : Arg_Array := [others => 0.0];
         N     : Natural := 0;
         Error : constant String := Field (Item, Row, C_Err);
      begin
         for I in 1 .. (if C_Var = 0 then C_Err - C_A1 else 7) loop
            declare
               Text : constant String := Field (Item, Row, C_A1 + I - 1);
            begin
               if Text /= "-" then
                  N := N + 1;
                  Args (N) := To_Float (Text);
               end if;
            end;
         end loop;
         declare
            Got : constant Outcome :=
              Eval
                (Func,
                 (if C_Var = 0 then "-" else Field (Item, Row, C_Var)),
                 Args);
         begin
            if Error /= "-" then
               if Error = "NoValue" then
                  if Got.Kind /= No_Value then
                     Fail (Row, "want NoValue");
                  end if;
               elsif Error'Length < 13
                 or else Error (Error'First .. Error'First + 12)
                         /= "InvalidInput:"
                 or else Got.Kind /= Invalid_Input
                 or else Got.Name /= Error (Error'First + 13 .. Error'Last)
               then
                  Fail (Row, "want " & Error);
               end if;
               return;
            end if;
            if Got.Kind /= Ok then
               Fail (Row, "unexpected error");
               return;
            end if;
            declare
               O     : constant Long_Float :=
                 To_Float (Field (Item, Row, C_O));
               Bound : constant Long_Float :=
                 To_Float (Field (Item, Row, C_K))
                 * Eps
                 * To_Float (Field (Item, Row, C_Scale));
            begin
               if not (abs (Got.Value - O) <= Bound) then
                  Fail (Row, "route O");
               end if;
               if Field (Item, Row, C_X) /= "-" then
                  declare
                     X : constant Long_Float :=
                       To_Float (Field (Item, Row, C_X));
                  begin
                     if not (abs (Got.Value - X) <= Bound + abs (X - O)) then
                        Fail (Row, "route X");
                     end if;
                  end;
               end if;
            end;
         end;
      end Check_Row;
   begin
      Failures := 0;
      Rows := 0;
      Report := [others => ' '];
      for Row in 1 .. Row_Count (Item) loop
         if Field (Item, Row, C_Func) = Func then
            Rows := Rows + 1;
            Check_Row (Row);
         end if;
      end loop;
   end Replay;
end Replay_Support;
