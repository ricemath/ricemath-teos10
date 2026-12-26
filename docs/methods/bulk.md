# Methods of bulk.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions (`read: none` in the register).

## call_batch_stats

What it calculates: The running statistics (count, failed rows, mean, spread, extremes and histogram percentiles) of the results of one formula over many rows, with an optional split into groups.

Equation:

```text
mean = sum(x_i) / n,  variance = sum((x_i - mean)^2) / (n - 1)
```

Steps: It checks the call, runs the formula for each row as `call_batch` does, drops a failed row (status not 0 or result not finite) from every statistic except the failed count, and updates the running summary of the row group.

Range and errors: Returns `BulkError` as `call_batch` does, and `BulkError::Statistics` for a bad group number or a group list too short for the rows. A bad call writes and records nothing.

Definition: The statistics are the standard running count, mean, variance and extremes of the finite results; a percentile from a histogram is a range between two bin edges.
