"""Measure a Python loop, one bulk call and a Rust loop; write docs/bulk-facts.json.

Run from the repository root after `cargo build --release -p ricemath-teos10-capi`:
  RICEMATH_TEOS10_LIB=target/release/libricemath_teos10_capi.so PYTHONPATH=python \
  python3 -I tools/bench_bulk.py
It runs `cargo test --offline --release --bench bulk_calls -- --nocapture` for the Rust numbers.
The file holds no machine name. Every number comes from this run.
"""
import array
import json
import re
import statistics
import subprocess
import sys
import time
from pathlib import Path

ROWS = (1000, 100000)
OUT = Path("docs/bulk-facts.json")


def median_ns(rows, fn):
    samples = []
    for _ in range(5):
        start = time.perf_counter()
        fn()
        samples.append((time.perf_counter() - start) * 1e9 / rows)
    return statistics.median(samples)


def python_times():
    sys.path.insert(0, "python")
    import pyrmathteos10 as m
    from pyrmathteos10 import _bulk

    out = {}
    for name, args in (("rho", 3), ("sa_from_sp", 2)):
        plain = getattr(m, name)
        fid = _bulk.function_id(name)
        for rows in ROWS:
            cols = [array.array("d", [30.0 + (i % 100) * 0.1 for i in range(rows)])]
            cols.append(array.array("d", [0.5 + (i % 50) * 0.4 for i in range(rows)]))
            if args == 3:
                cols.append(array.array("d", [(i % 40) * 100.0 for i in range(rows)]))
            else:
                cols = [cols[0], array.array("d", [0.002] * rows)]
            res = array.array("d", bytes(8 * rows))
            status = array.array("i", bytes(4 * rows))

            def loop(plain=plain, cols=cols, rows=rows):
                for i in range(rows):
                    plain(*[c[i] for c in cols])

            def bulk(fid=fid, cols=cols, res=res, status=status):
                _bulk.call_batch(fid, cols, [res], status)

            out[(name, rows)] = (median_ns(rows, loop), median_ns(rows, bulk))
    return out


def rust_times():
    cmd = ["cargo", "test", "--offline", "--release", "--bench", "bulk_calls", "--", "--nocapture"]
    text = subprocess.run(cmd, check=True, capture_output=True, text=True).stdout
    found = {}
    for m in re.finditer(r"bulk_bench (\w+) (\d+) rust_loop ([\d.]+) bulk ([\d.]+) ns/row", text):
        found[(m.group(1), int(m.group(2)))] = (float(m.group(3)), float(m.group(4)))
    return found


def main():
    py, rs = python_times(), rust_times()
    rows = []
    for (name, n), (loop, bulk) in sorted(py.items()):
        rust_loop, rust_bulk = rs[(name, n)]
        rows.append({"function": name, "rows": n, "python_loop_ns_per_row": round(loop, 1),
                     "python_bulk_ns_per_row": round(bulk, 1),
                     "rust_loop_ns_per_row": round(rust_loop, 1),
                     "rust_bulk_ns_per_row": round(rust_bulk, 1)})
    facts = {
        "functions_with_bulk_call": int(sys.argv[1]) if len(sys.argv) > 1 else count_functions(),
        "languages": ["C", "Python", "Rust"],
        "command": "python3 -I tools/bench_bulk.py",
        "measurements": rows,
    }
    OUT.write_text(json.dumps(facts, indent=2) + "\n", encoding="utf-8")
    print("| Function | Rows | Python loop ns/row | Python bulk ns/row | Rust loop ns/row | Rust bulk ns/row |")
    print("|---|---|---|---|---|---|")
    for r in rows:
        print(f"| `{r['function']}` | {r['rows']} | {r['python_loop_ns_per_row']} | {r['python_bulk_ns_per_row']} | {r['rust_loop_ns_per_row']} | {r['rust_bulk_ns_per_row']} |")


def count_functions():
    text = Path("src/bulk.rs").read_text(encoding="utf-8")
    table = text.split("static TABLE", 1)[1].split("\n];", 1)[0]
    return len(re.findall(r"^    e!\(", table, re.MULTILINE))


if __name__ == "__main__":
    main()
