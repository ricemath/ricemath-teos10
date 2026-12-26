r"""Measure a Python loop, one bulk call and a Rust loop; write docs/bulk-facts.json.

Run from the repository root after `cargo build --release -p ricemath-teos10-capi`:
  mkdir -p target/bulk
  cargo test --offline --release --bench bulk_calls -- --nocapture > target/bulk/rust.txt
  RICEMATH_TEOS10_LIB=target/release/libricemath_teos10_capi.so \\
    python3 -I tools/bench_bulk.py target/bulk/rust.txt
The file holds no machine name. Every number comes from this run.
"""

import array
import importlib
import json
import re
import statistics
import sys
import time
from collections.abc import Callable
from pathlib import Path

ROWS = (1000, 100000)
OUT = Path("docs/bulk-facts.json")
LINE = re.compile(r"bulk_bench (\w+) (\d+) rust_loop ([\d.]+) bulk ([\d.]+) ns/row")


def median_ns(rows: int, fn: Callable[[], None]) -> float:
    """Return the median of five samples of `fn`, in nanoseconds per row."""
    samples = []
    for _ in range(5):
        start = time.perf_counter()
        fn()
        samples.append((time.perf_counter() - start) * 1e9 / rows)
    return statistics.median(samples)


def columns(rows: int, count: int) -> list[array.array]:
    """Return the input columns of `rows` rows for a function with `count` inputs."""
    first = array.array("d", [30.0 + (i % 100) * 0.1 for i in range(rows)])
    if count == 2:
        return [first, array.array("d", [0.002] * rows)]
    second = array.array("d", [0.5 + (i % 50) * 0.4 for i in range(rows)])
    return [first, second, array.array("d", [(i % 40) * 100.0 for i in range(rows)])]


def python_times() -> dict[tuple[str, int], tuple[float, float]]:
    """Return the Python loop and bulk times for each function and row count."""
    sys.path.insert(0, "python")
    plain_module = importlib.import_module("pyrmathteos10")
    _bulk = importlib.import_module("pyrmathteos10._bulk")

    out = {}
    for name, count in (("rho", 3), ("sa_from_sp", 2)):
        plain = getattr(plain_module, name)
        fid = _bulk.function_id(name)
        for rows in ROWS:
            cols = columns(rows, count)
            res = array.array("d", bytes(8 * rows))
            status = array.array("i", bytes(4 * rows))

            def loop(
                plain: Callable[..., float] = plain, cols: list = cols, rows: int = rows
            ) -> None:
                for i in range(rows):
                    plain(*[c[i] for c in cols])

            def bulk(
                fid: int = fid,
                cols: list = cols,
                res: array.array = res,
                status: array.array = status,
            ) -> None:
                _bulk.call_batch(fid, cols, [res], status)

            out[(name, rows)] = (median_ns(rows, loop), median_ns(rows, bulk))
    return out


def rust_times(path: str) -> dict[tuple[str, int], tuple[float, float]]:
    """Return the Rust loop and bulk times from the saved output of the bench `bulk_calls`."""
    text = Path(path).read_text(encoding="utf-8")
    return {(m[1], int(m[2])): (float(m[3]), float(m[4])) for m in LINE.finditer(text)}


def count_functions() -> int:
    """Return the number of entries of the table in `src/bulk.rs`."""
    text = Path("src/bulk.rs").read_text(encoding="utf-8")
    table = text.split("static TABLE", 1)[1].split("\n];", 1)[0]
    return len(re.findall(r"^    e!\(", table, re.MULTILINE))


def statistics_facts() -> dict[str, object]:
    """Return the facts about the statistics of a bulk call (no measurement)."""
    return {
        "calls": {
            "Rust": "bulk::call_batch_stats",
            "C": "rm_teos10_bulk_call_stats",
            "Python": "call_batch and call_array with statistics keywords",
            "R": "teos10_bulk with stats, teos10_bulk_merge",
            "MATLAB": "ricemath_teos10_bulk with stats, ricemath_teos10_bulk_merge",
            "Go": "cgo.BulkWithStats, BulkStatistics.Merge",
            "JavaScript": "bulk with an options object, mergeBulkStatistics",
            "Java": "Bulk.callWithStats, BulkStatistics.merge",
            "C#": "Bulk.Call with statistics, BulkStatistics.Merge",
            "Fortran": "teos10_bulk with stats, teos10_bulk_stats_merge",
        },
        "missing": ["Ada", "Perl", "COBOL", "Excel"],
        "parts": ["summary", "limits", "histogram", "groups"],
        "python_keywords": [
            "summary",
            "limits",
            "histogram",
            "groups",
            "values",
            "first_row",
            "stats",
        ],
        "rules": [
            "the statistics describe the results of the formula, not the uncertainty of the inputs",
            "a failed row is counted and left out of the other statistics",
            "a percentile from a histogram is a range between two bin edges",
        ],
        "sources": ["10.1080/00401706.1962.10490022", "10.1080/00031305.1983.10483115"],
    }


def main() -> None:
    """Measure, write `docs/bulk-facts.json` and print the table.

    With `--keep-measurements` the measured rows of the existing file are kept (no run).
    """
    if sys.argv[1:] == ["--keep-measurements"]:
        facts = json.loads(OUT.read_text(encoding="utf-8"))
        facts["functions_with_bulk_call"] = count_functions()
        facts["statistics"] = statistics_facts()
        OUT.write_text(json.dumps(facts, indent=2) + "\n", encoding="utf-8")
        return
    py, rs = python_times(), rust_times(sys.argv[1])
    rows = []
    for (name, n), (loop, bulk) in sorted(py.items()):
        rust_loop, rust_bulk = rs[(name, n)]
        rows.append(
            {
                "function": name,
                "rows": n,
                "python_loop_ns_per_row": round(loop, 1),
                "python_bulk_ns_per_row": round(bulk, 1),
                "rust_loop_ns_per_row": round(rust_loop, 1),
                "rust_bulk_ns_per_row": round(rust_bulk, 1),
            },
        )
    facts = {
        "functions_with_bulk_call": count_functions(),
        "languages": [
            "C",
            "C#",
            "Fortran",
            "Go",
            "Java",
            "JavaScript",
            "MATLAB",
            "Python",
            "R",
            "Rust",
        ],
        "command": "python3 -I tools/bench_bulk.py",
        "measurements": rows,
        "statistics": statistics_facts(),
    }
    OUT.write_text(json.dumps(facts, indent=2) + "\n", encoding="utf-8")
    sys.stdout.write(json.dumps(facts, indent=2) + "\n")


if __name__ == "__main__":
    main()
