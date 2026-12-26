Feature: Bulk column call in JavaScript (wasm)
  Scenario: one bad row in a column
    Given the reference rows with one bad row
    When the wasm bulk call runs on a Float64Array
    Then the good rows equal the plain call and the bad row is marked with its status code
    # wasm/tests/bulk.mjs: the block "one bad row" and the replay of the reference rows
  Scenario: constant input
    Given a constant input
    When the wasm bulk call runs
    Then one value is used for every row (wasm/tests/bulk.mjs: the block "constant input")
