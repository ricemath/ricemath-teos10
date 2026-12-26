Plan: read bulk row 1 (R/MATLAB/Fortran) + Rust/C bulk, add Go/Java/C# bulk, tests/bulk_other_languages-like test.
Go: pure port -> table in go/bulk.go; Java/C#: one C call rm_teos10_bulk_call by name.
Go bulk + test done (go test -run Bulk ok). Next Java, C#.
- 2026-12-26T00:11:59Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: PROVENANCE.md, docs/expansion/x63-air-saturated-freezing-corre.md, docs/sources/teos-10-manual.pdf, docs/worker-notes/demand-787b9ba4f6cf4a3093d4552c58cefc3c.md, go/bulk.go, go/bulk_table.go, go/bulk_test.go, tools/bulk/gen_go_table.py.
Java Bulk.java+BulkTest written; building capi to run it.
C# Bulk.cs + Program.cs test written; running dotnet.
All three languages done and tested; final commit.
- 2026-12-26T00:15:31Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: PROVENANCE.md, csharp/src/Bulk.cs, csharp/tests/Program.cs, docs/expansion/x63-air-saturated-freezing-corre.md, docs/sources/teos-10-manual.pdf, docs/worker-notes/demand-787b9ba4f6cf4a3093d4552c58cefc3c.md, go/bulk.go, go/bulk_table.go, go/bulk_test.go, java/src/main/java/com/ricemath/teos10/Bulk.java, java/src/main/java/com/ricemath/teos10/Native.java, java/src/test/java/com/ricemath/teos10/BulkTest.java.
- 2026-12-26T00:16:31Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: PROVENANCE.md, csharp/src/Bulk.cs, csharp/tests/Program.cs, docs/expansion/x63-air-saturated-freezing-corre.md, docs/sources/teos-10-manual.pdf, docs/worker-notes/demand-787b9ba4f6cf4a3093d4552c58cefc3c.md, go/bulk.go, go/bulk_table.go, go/bulk_test.go, java/src/main/java/com/ricemath/teos10/Bulk.java, java/src/main/java/com/ricemath/teos10/Native.java, java/src/test/java/com/ricemath/teos10/BulkTest.java.
