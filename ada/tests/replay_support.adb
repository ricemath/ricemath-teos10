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
      Source   : String := "values";
      Wide     : Evaluator := null)
   is
      Path    : constant String :=
        (if Source = "values" then "tests/fixtures/" else "tests/data/")
        & Source
        & (if Single then "_f32.tsv" else ".tsv");
      Item    : constant Table := Read (Path);
      Variant : constant Natural := Column (Item, "variant");
      First   : constant Natural := Column (Item, "a1");
      Last    : Natural := 0;
      function Cell (Row : Positive; Name : String) return String
      is (Field (Item, Row, Column (Item, Name)));
      function Number (Row : Positive; Name : String) return Long_Float
      is (To_Float (Cell (Row, Name)));
      procedure Check (Passed : Boolean; Row : Positive; Why : String);
      procedure Check (Passed : Boolean; Row : Positive; Why : String) is
         Text : constant String :=
           "row" & Row'Image & " " & Func & " " & Why & ";";
      begin
         if Passed then
            return;
         end if;
         Failures := Failures + 1;
         if Last + Text'Length <= Report'Length then
            Report
              (Report'First + Last .. Report'First + Last + Text'Length - 1) :=
              Text;
            Last := Last + Text'Length;
         end if;
      end Check;
      procedure Check_Row (Row : Positive);
      procedure Check_Row (Row : Positive) is
         Args  : Arg_Array := [others => 0.0];
         Error : constant String := Cell (Row, "error");
         N     : Natural := 0;
      begin
         for I in
           1 .. (if Variant = 0 then Column (Item, "error") - First else 7)
         loop
            declare
               Text : constant String := Field (Item, Row, First + I - 1);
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
                 (if Variant = 0 then "-" else Field (Item, Row, Variant)),
                 Args);
         begin
            if Error = "NoValue" then
               Check (Got.Kind = No_Value, Row, "want NoValue");
            elsif Error /= "-" then
               Check
                 (Error'Length >= 13
                  and then Error (Error'First .. Error'First + 12)
                           = "InvalidInput:"
                  and then Got.Kind = Invalid_Input
                  and then Got.Name = Error (Error'First + 13 .. Error'Last),
                  Row,
                  "want " & Error);
            elsif Got.Kind /= Ok then
               Check (False, Row, "unexpected error");
            else
               declare
                  O     : constant Long_Float := Number (Row, "o");
                  Bound : constant Long_Float :=
                    Number (Row, "k") * Eps * Number (Row, "scale");
               begin
                  Check (abs (Got.Value - O) <= Bound, Row, "route O");
                  if Wide /= null then
                     declare
                        Ref : constant Outcome :=
                          Wide
                            (Func,
                             (if Variant = 0
                              then "-"
                              else Field (Item, Row, Variant)),
                             Args);
                     begin
                        Check
                          (Ref.Kind = Ok
                           and then abs (Got.Value - Ref.Value)
                                    <= 1.0E-4 * abs Ref.Value + 1.0E-4,
                           Row,
                           "f32 near f64");
                     end;
                  end if;
                  if Cell (Row, "x") /= "-" then
                     declare
                        X : constant Long_Float := Number (Row, "x");
                     begin
                        Check
                          (abs (Got.Value - X) <= Bound + abs (X - O),
                           Row,
                           "route X");
                     end;
                  end if;
               end;
            end if;
         end;
      end Check_Row;
   begin
      Failures := 0;
      Rows := 0;
      Report := [others => ' '];
      for Row in 1 .. Row_Count (Item) loop
         if Cell (Row, "function") = Func then
            Rows := Rows + 1;
            Check_Row (Row);
         end if;
      end loop;
   end Replay;
end Replay_Support;
