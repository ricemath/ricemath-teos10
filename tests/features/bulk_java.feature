Feature: Bulk column call in Java
  Scenario: one bad row in a column
    Given the reference rows with one bad row
    When the Java bulk call runs on an array
    Then the good rows equal the plain call and the bad row is marked with its status code
    # java/src/test/java/com/ricemath/teos10/BulkTest.java
