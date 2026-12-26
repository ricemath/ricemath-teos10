# Copyright (c) 2026 Kevin J. Rice
"""Statistics in the bulk call: a second pass over the stored results, chunks, groups, threads."""

from __future__ import annotations

import array
import math
import re
import runpy
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any

import pytest

from pyrmathteos10 import _bulk
from pyrmathteos10._bulk_stats import BulkStatistics

np = pytest.importorskip("numpy")

ROWS = 400
LIMITS = [1020.0, 1026.0]
HIST = (1015.0, 1035.0, 8)


def inputs(rows: int = ROWS) -> list[Any]:
    """Return three input columns; some rows are out of range, so they fail."""
    i = np.arange(rows, dtype=np.float64)
    sa = 30.0 + 7.0 * np.sin(i / 7.0)
    sa[::37] = -5.0
    return [sa, np.full(rows, 10.0) + (i % 5), np.zeros(rows)]


def second_pass(result: object, status: object) -> tuple[list[float], list[int]]:
    """Return the valid values and their rows from the stored results."""
    rows = [k for k in range(len(status)) if status[k] == 0 and math.isfinite(result[k])]  # type: ignore[index, arg-type]
    return [float(result[k]) for k in rows], rows  # type: ignore[index]


def check_summary(summary: object, values: list[float], rows: list[int], failed: int) -> None:
    """Compare a summary with the exact values of a second pass."""
    assert summary.count == len(values)  # type: ignore[attr-defined]
    assert summary.failed == failed  # type: ignore[attr-defined]
    assert summary.mean == pytest.approx(math.fsum(values) / len(values), rel=1e-12)  # type: ignore[attr-defined]
    assert summary.variance == pytest.approx(float(np.var(values, ddof=1)), rel=1e-9)  # type: ignore[attr-defined]
    assert summary.min_value == min(values)  # type: ignore[attr-defined]
    assert summary.max_value == max(values)  # type: ignore[attr-defined]
    assert summary.min_row == rows[values.index(min(values))]  # type: ignore[attr-defined]
    assert summary.max_row == rows[values.index(max(values))]  # type: ignore[attr-defined]


def test_summary_limits_histogram_equal_a_second_pass() -> None:
    """Given failed rows, when call_array gets the statistics, then they equal a second pass."""
    (result,), status, stats = _bulk.call_array(
        "rho", inputs(), summary=True, limits=LIMITS, histogram=HIST
    )
    values, rows = second_pass(result, status)
    failed = ROWS - len(values)
    assert failed > 0
    check_summary(stats.summary, values, rows, failed)
    for limit in stats.limits:
        assert limit.below == sum(v < limit.limit for v in values)
        assert limit.at_or_above == sum(v >= limit.limit for v in values)
    h = stats.histogram
    assert h.below == sum(v < HIST[0] for v in values)
    assert h.above == sum(v >= HIST[1] for v in values)
    assert sum(h.counts) + h.below + h.above == len(values)
    edges = [h.edge(k) for k in range(HIST[2] + 1)]
    for k, count in enumerate(h.counts):
        assert count == sum(edges[k] <= v < edges[k + 1] for v in values)
    low, high = h.quantile_bounds(0.5)
    assert low < sorted(values)[len(values) // 2] <= high or low <= np.median(values) <= high


def test_values_false_makes_no_array_and_equals_stored_values() -> None:
    """Given values=False, when the call runs, then no array is made and the statistics agree."""
    cols = inputs()
    stored = _bulk.call_array("rho", cols, summary=True, limits=LIMITS, histogram=HIST)[2]
    results, status, only = _bulk.call_array(
        "rho", cols, summary=True, limits=LIMITS, histogram=HIST, values=False
    )
    assert results is None
    assert status is None
    assert only.summary == stored.summary
    assert only.limits == stored.limits
    assert only.histogram == stored.histogram
    plain = _bulk.call_array("rho", cols, values=False)[2]
    assert plain.summary == stored.summary


def test_no_statistics_keyword_gives_the_old_return_value() -> None:
    """Given no statistics keyword, when the call runs, then the return value is the old one."""
    cols = inputs(30)
    out = _bulk.call_array("rho", cols)
    assert len(out) == 2
    assert isinstance(out[0], tuple)
    res = array.array("d", bytes(8 * 30))
    st = array.array("i", bytes(4 * 30))
    assert _bulk.call_batch("rho", [array.array("d", c) for c in cols], [res], st) is None
    assert [x.hex() for x in res] == [float(x).hex() for x in out[0][0]]
    with pytest.raises(TypeError):
        _bulk.call_array("rho", cols, nonsense=1)


def test_call_batch_with_buffers_returns_statistics() -> None:
    """Given buffers, when call_batch gets summary=True, then it returns statistics."""
    cols = [array.array("d", c) for c in inputs(50)]
    res = array.array("d", bytes(8 * 50))
    st = array.array("i", bytes(4 * 50))
    stats = _bulk.call_batch("rho", cols, [res], st, summary=True)
    values, rows = second_pass(res, st)
    only = _bulk.call_batch("rho", cols, None, None, summary=True, values=False)
    assert stats is not None
    assert only is not None
    check_summary(stats.summary, values, rows, 50 - len(values))
    assert only.summary == stats.summary


def test_groups_have_the_summary_of_their_rows() -> None:
    """Given a group number for each row, when the call runs, then each group is right."""
    ids = [k % 3 for k in range(ROWS)]
    (result,), status, stats = _bulk.call_array("rho", inputs(), groups=ids)
    assert len(stats.groups) == 3
    for g in range(3):
        sel = [k for k in range(ROWS) if ids[k] == g]
        values = [float(result[k]) for k in sel if status[k] == 0]
        rows = [k for k in sel if status[k] == 0]
        check_summary(stats.groups[g], values, rows, len(sel) - len(values))


def test_chunks_continue_and_merge_equal_one_call() -> None:
    """Given chunks, when statistics continue or merge, then the result equals one call."""
    cols = inputs()
    whole = _bulk.call_array("rho", cols, limits=LIMITS, histogram=HIST, values=False)[2]
    cont = BulkStatistics(limits=LIMITS, histogram=HIST)
    for a, b in ((0, 150), (150, 151), (151, ROWS)):
        _bulk.call_array("rho", [c[a:b] for c in cols], stats=cont, values=False)
    assert cont.first_row == ROWS
    assert cont.summary.count == whole.summary.count
    assert cont.summary.failed == whole.summary.failed
    assert cont.summary.max_row == whole.summary.max_row
    assert cont.summary.min_row == whole.summary.min_row
    assert cont.limits == whole.limits
    assert cont.histogram == whole.histogram
    assert cont.summary.mean == pytest.approx(whole.summary.mean, rel=1e-12)


def test_four_threads_merge_equal_one_call() -> None:
    """Given four threads over four parts, when merged, then the result equals one call."""
    cols = inputs()
    whole = _bulk.call_array("rho", cols, limits=LIMITS, histogram=HIST, values=False)[2]
    cuts = [0, 100, 200, 300, ROWS]

    def part(k: int) -> BulkStatistics:
        stats = BulkStatistics(limits=LIMITS, histogram=HIST, first_row=cuts[k])
        _bulk.call_array("rho", [c[cuts[k] : cuts[k + 1]] for c in cols], stats=stats, values=False)
        return stats

    with ThreadPoolExecutor(4) as pool:
        parts = list(pool.map(part, range(4)))
    total = parts[0]
    for other in parts[1:]:
        total.merge(other)
    assert total.summary.count == whole.summary.count
    assert total.summary.failed == whole.summary.failed
    assert total.summary.max_row == whole.summary.max_row
    assert total.summary.max_value == whole.summary.max_value
    assert total.limits == whole.limits
    assert total.histogram == whole.histogram
    assert total.summary.mean == pytest.approx(whole.summary.mean, rel=1e-12)
    with pytest.raises(ValueError, match="do not match"):
        total.merge(BulkStatistics(limits=[1.0]))


def test_all_rows_failed_and_zero_rows_invent_no_value() -> None:
    """Given all rows failed or zero rows, when the call runs, then the counts are right."""
    bad = [np.full(5, -5.0), np.full(5, 10.0), np.zeros(5)]
    stats = _bulk.call_array("rho", bad, summary=True, histogram=HIST, values=False)[2]
    s = stats.summary
    assert (s.count, s.failed) == (0, 5)
    assert s.mean is None
    assert s.min_value is None
    assert s.max_row is None
    assert s.variance is None
    assert sum(stats.histogram.counts) == 0
    assert stats.histogram.quantile_bounds(0.5) is None
    empty = [np.zeros(0), np.zeros(0), np.zeros(0)]
    (res,), st, zero = _bulk.call_array("rho", empty, summary=True)
    assert len(res) == 0
    assert len(st) == 0
    assert (zero.summary.count, zero.summary.failed) == (0, 0)
    assert zero.summary.mean is None


def test_bad_histogram_is_a_value_error() -> None:
    """Given a bad histogram, when the call runs, then ValueError is raised."""
    with pytest.raises(ValueError, match="histogram"):
        _bulk.call_array("rho", inputs(5), histogram=(2.0, 1.0, 4))


def test_guide_statistics_example_runs(tmp_path: Path) -> None:
    """Given the guide, when its Python statistics example runs, then it passes."""
    root = Path(__file__).resolve().parents[2]
    text = (root / "docs" / "guide" / "bulk-data.md").read_text(encoding="utf-8")
    section = text.split("## Statistics in the call (Python)", 1)[1]
    blocks = re.findall(r"^```python\n(.*?)^```$", section, re.MULTILINE | re.DOTALL)
    assert len(blocks) == 1
    script = tmp_path / "guide_example.py"
    script.write_text(blocks[0], encoding="utf-8")
    runpy.run_path(str(script))
