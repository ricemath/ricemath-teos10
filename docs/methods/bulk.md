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

## call_batch

What it calculates: One plain `f64` function of the bulk table, run on many rows.

Equation:

```text
out[i] = f(inputs[.][i])
```

Steps: It looks up the function id, checks the input count and lengths (each input has `rows` values or one), runs each row and writes the result and a status code to `row_status[i]`.

Range and errors: Returns `BulkError::UnknownFunction` for a bad id and the other `BulkError` values for a bad call. A bad row gets a status code and no result; the other rows are not changed.

Definition: The function only selects and runs plain functions of the table; it has no formula of its own. No source was read.

## call_batch_f32

What it calculates: The same as `call_batch`, with `f32` columns.

Equation:

```text
out[i] = f(inputs[.][i])   (T = f32)
```

Steps: As `call_batch`, but it runs the `f32` entry of the table.

Range and errors: As `call_batch`.

Definition: The function only selects and runs plain functions of the table. No source was read.

## function_count

What it calculates: The number of functions in the bulk table.

Equation:

```text
n = len(TABLE)
```

Steps: It converts the table length to `u32` (the largest `u32` if the length is too big).

Range and errors: No error.

Definition: A count of table entries. No source was read.

## function_id

What it calculates: The id (the table position) of a function name.

Equation:

```text
id = index of the entry with name == name
```

Steps: It searches the table for the name and converts the position to `u32`.

Range and errors: An unknown name gives `None`. No other error.

Definition: A table lookup. No source was read.

## function_info

What it calculates: The name, the input names and the result names of the function with a given id.

Equation:

```text
info = TABLE[id]
```

Steps: It reads the table entry at the id and copies its name and input list.

Range and errors: An id outside the table gives `None`. No other error.

Definition: A table lookup. No source was read.

## status_code

What it calculates: The integer status code of an `Error`.

Equation:

```text
code = STATUS_<kind>(error kind)
```

Steps: It matches the error kind and returns the code constant.

Range and errors: No error.

Definition: A fixed mapping from the error kind to a code constant. No source was read.
