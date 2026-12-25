Feature: Java Measured, Result and Propagate
  Scenario: invalid stdDev
    Given a Measured built with a negative, infinite or NaN stdDev
    When the constructor runs
    Then it throws an error whose message names stdDev

  Scenario: exact
    Given Measured.exact(x)
    Then value equals x and stdDev is 0

  Scenario: propagate variance
    Given a Propagate call with a null or given correlation matrix
    Then the variance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]

  Scenario: near limit
    Given an input within 2 standard deviations of its range limit
    Then the result has a near_limit warning that names the input and one WARNING is logged

  Scenario: seams
    Given a JUMP seam then reading the output throws and isAvailable() is false
    Given a CORNER seam then stdDev = u + s with the near_limit warning
