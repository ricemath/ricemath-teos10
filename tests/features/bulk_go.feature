Feature: Bulk column call in Go
  Scenario: one bad row in a column
    Given the reference rows with one bad row
    When the Go bulk call runs on a slice
    Then the good rows equal the plain call and the bad row is marked with its status code
    # go/bulk_test.go: TestBulkGoodRowsEqualPlainAndBadRowHasStatus, TestBulkReplaysReferenceRows
  Scenario: constant input
    Given a constant input
    When the Go bulk call runs
    Then one value is used for every row (go/bulk_test.go: TestBulkConstantInputIsUsedForEveryRow)
