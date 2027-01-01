# Excel XLL add-in

This folder provides the stateless add-in for 64-bit Excel on Windows.
See [the XLL guide](../docs/excel-xll.md) for installation, numerical functions,
uncertain forms, and the Windows harness build commands.

The metadata functions call the C library directly:

| Worksheet function | Arguments | Result |
| --- | --- | --- |
| `TEOS10.VERSION` | none | Library version text. |
| `TEOS10.BULK_FUNCTION_ID` | name | ID for an exact ASCII C catalogue name, such as `rho_t`; -1 for an unknown name. |
| `TEOS10.BULK_INPUT_COUNT` | function | Number of input columns; -1 for an unknown uint32 ID. |
| `TEOS10.BULK_OUTPUT_COUNT` | function | Number of output columns; -1 for an unknown uint32 ID. |
| `TEOS10.BULK_STATS_SIZE` | none | Native statistics structure size in bytes. |

Names must be text of at most 255 ASCII characters without embedded NULs.
IDs must be integers from 0 through 4294967295. Invalid arguments give `#NUM!`.
The C catalogue lookup remains case-sensitive, although worksheet function names
are case-insensitive.

The native bulk calls that mutate statistics records are excluded for the
technical reasons in [language coverage](../docs/language-coverage.md).
No record handles or mutable statistics state are stored by the add-in.

`tests/metadata.h`, included by `tests/harness.c`, replays the function names in
the existing generated numerical result stream against C metadata queries.
It also compares version text and structure size directly with the linked C
library and checks invalid strings, numeric conversion boundaries, and unknown IDs.
The registration harness verifies each metadata function's name, signature and help.
