//! Given / When / Then checks of the bulk call in Go, Java and C# (the native tests run in the
//! language of each folder: `go/bulk_test.go`, `BulkTest.java`, `csharp/tests/Program.cs`).

use std::fs;

fn text(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn given_a_column_when_the_bulk_call_runs_then_the_c_library_is_called_one_time() {
    // Java and C# have one call site of the C bulk call and no loop around the plain functions.
    // The plain call and the statistics call (second function) have one call site each.
    let java = text("java/src/main/java/com/ricemath/teos10/Bulk.java");
    assert_eq!(java.matches("(int) CALL.invoke").count(), 1);
    assert_eq!(java.matches("BulkStatistics.CALL.invoke").count(), 1);
    assert_eq!(java.matches("CALL.invoke").count(), 2);
    assert_eq!(
        text("csharp/src/Bulk.cs")
            .matches("Native.BulkCall(")
            .count(),
        1
    );
}

#[test]
fn given_the_go_table_when_it_is_compared_with_the_rust_table_then_the_ids_match() {
    let go = text("go/bulk_table.go");
    let rows = go.lines().filter(|l| l.starts_with("\t{\"")).count();
    assert_eq!(rows, ricemath_teos10::bulk::function_count() as usize);
    for id in 0..ricemath_teos10::bulk::function_count() {
        let info = ricemath_teos10::bulk::function_info(id).unwrap();
        let line = format!("\t{{\"{}\", {}, ", info.name, info.inputs.len());
        assert_eq!(
            go.lines().filter(|l| l.starts_with(&line)).count(),
            1,
            "{}",
            info.name
        );
    }
}

#[test]
fn given_each_language_when_the_files_are_read_then_the_bulk_tests_exist() {
    assert!(text("go/bulk_test.go").contains("TestBulkConstantInputIsUsedForEveryRow"));
    assert!(
        text("java/src/test/java/com/ricemath/teos10/BulkTest.java").contains("constant input")
    );
    assert!(text("csharp/tests/Program.cs").contains("constant input row"));
}
