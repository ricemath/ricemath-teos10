Feature: Bulk column call in C#
  Scenario: one bad row in a column
    Given the reference rows with one bad row
    When the C# bulk call runs on an array
    Then the good rows equal the plain call and the bad row is marked with its status code
    # csharp/tests/Program.cs: BulkCall
