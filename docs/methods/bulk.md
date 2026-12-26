# Methods of bulk.rs

Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the definition or derivation. No source was read for these functions unless the section says so (`read: none` in the register). The functions of the forms `_u` and `_propagate` have the method of the plain function.

## call_batch

What it calculates: Runs one plain f64 function of the bulk table on many rows.

Equation:

```text
out[i] = f(inputs[.][i]) for each row i
```

Steps: Looks up the function id in the table, checks the input and output counts and lengths, and runs the plain function row by row; each row writes a status code.

Range and errors: `BulkError::UnknownFunction`, `InputCount`, `OutputCount`, `LengthMismatch`; a failing row gets its status code (`status_code`) and the call does not fail.

Definition: the function only selects and runs plain functions of the table; it has no formula of its own.

## call_batch_f32

What it calculates: Runs one plain f32 function of the bulk table on many rows.

Equation:

```text
out[i] = f(inputs[.][i]) for each row i
```

Steps: As `call_batch` with the f32 function of the table.

Range and errors: As `call_batch`.

Definition: the function only selects and runs plain functions of the table; it has no formula of its own.

## call_batch_stats

What it calculates: Runs one plain function of the bulk table on many rows and adds the results to running statistics.

Equation:

```text
out[i] = f(inputs[.][i]); the statistics of the successful rows
```

Steps: Looks up the function id, checks the input count and lengths (each input has `rows` values or one), runs the rows, and feeds the results to the `BulkStatistics` accumulator.

Range and errors: `BulkError::UnknownFunction`, `InputCount`, `LengthMismatch`; failing rows are counted by status.

Definition: the function only selects and runs plain functions of the table; it has no formula of its own. The formulas of the statistics are derived in the source comments of `RunningSummary` in `ricemath-core`.

## function_count

What it calculates: Number of functions in the bulk table.

Equation:

```text
count = length of the table
```

Steps: Returns the table length as u32.

Range and errors: No error.

Definition: the function only selects and runs plain functions of the table; it has no formula of its own.

## function_id

What it calculates: Id of a bulk function from its name.

Equation:

```text
id = position of the name in the table
```

Steps: Searches the table for the name and returns its index as u32, or None.

Range and errors: None for an unknown name.

Definition: the function only selects and runs plain functions of the table; it has no formula of its own.

## function_info

What it calculates: Name and input names of a bulk function from its id.

Equation:

```text
info = table entry id
```

Steps: Returns the table entry (id, name, inputs, outputs) or None.

Range and errors: None for an unknown id.

Definition: the function only selects and runs plain functions of the table; it has no formula of its own.

## status_code

What it calculates: Row status code of a library error.

Equation:

```text
InvalidInput, NoValue, NoConvergence map to three fixed codes
```

Steps: Matches the error kind and returns the code constant.

Range and errors: No error.

Definition: the function only selects and runs plain functions of the table; it has no formula of its own.
