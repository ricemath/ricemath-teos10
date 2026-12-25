Feature: Java reference replay and plain calls
  Scenario: reference table
    Given tests/data/uncertain_reference.tsv
    When java/src/test/java/com/ricemath/teos10/UncertainReferenceTest.java runs
    Then value, stdDev and gradient of each row agree with the table

  Scenario: plain calls stay unambiguous
    Given plain calls with double and float arguments
    When java/src/test/java/com/ricemath/teos10/PlainCallsTest.java compiles and runs
    Then it compiles without a cast and the double result has the bits of the Measured value
