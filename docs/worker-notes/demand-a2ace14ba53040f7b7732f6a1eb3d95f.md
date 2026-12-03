Plan: write perl/lib/.../Teos10/FFI.pm (loader, detail record), Error.pm (classes), table-driven subs in Teos10.pm, perl/t/02-part2.t.
Fixture bits come from RICEMATH_TEOS10_RESULTS (Rust run output of the gate), no typed values.
Scalar C functions use an `out` pointer, so results are plain numbers; no result struct in this row.
Perl tools (perlcritic, perltidy) are not available here; code is written by hand to the tidy style.
