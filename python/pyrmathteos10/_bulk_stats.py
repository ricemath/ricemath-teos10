# Copyright (c) 2026 Kevin J. Rice
"""Statistics of a bulk call, calculated in the C library (never in a Python loop).

The statistics describe the results of the formula, not the uncertainty of the inputs. A failed
row is counted and left out of the other statistics. A percentile from a histogram is a range
between two bin edges.

Sources: the same as the Rust function `ricemath_teos10::bulk::call_batch_stats`: Welford, B. P.
(1962), Technometrics 4(3), 419-420, doi:10.1080/00401706.1962.10490022 (the update of the mean
and of the sum of squares; locator "missing", read: none); Chan, T. F., Golub, G. H. and
LeVeque, R. J. (1983), The American Statistician 37(3), 242-247,
doi:10.1080/00031305.1983.10483115 (the merge of two parts; locator "missing", read: none).
"""

from __future__ import annotations

import ctypes
import math
from dataclasses import dataclass
from typing import TYPE_CHECKING, ClassVar

from pyrmathteos10._native import LIB

if TYPE_CHECKING:
    from collections.abc import Sequence

_U64 = ctypes.c_uint64
_D = ctypes.c_double


class _CSummary(ctypes.Structure):
    _fields_: ClassVar = (
        ("count", _U64),
        ("failed", _U64),
        ("mean", _D),
        ("m2", _D),
        ("min_row", _U64),
        ("min_value", _D),
        ("max_row", _U64),
        ("max_value", _D),
    )


class _CLimit(ctypes.Structure):
    _fields_: ClassVar = (("limit", _D), ("below", _U64), ("at_or_above", _U64))


class _CStats(ctypes.Structure):
    _fields_: ClassVar = (
        ("size", ctypes.c_size_t),
        ("first_row", _U64),
        ("summary", _CSummary),
        ("limits", ctypes.POINTER(_CLimit)),
        ("n_limits", ctypes.c_size_t),
        ("hist_low", _D),
        ("hist_high", _D),
        ("hist_counts", ctypes.POINTER(_U64)),
        ("hist_bins", ctypes.c_size_t),
        ("hist_below", _U64),
        ("hist_above", _U64),
        ("group_ids", ctypes.POINTER(ctypes.c_uint32)),
        ("n_group_ids", ctypes.c_size_t),
        ("groups", ctypes.POINTER(_CSummary)),
        ("n_groups", ctypes.c_size_t),
    )


LIB.rm_teos10_bulk_stats_size.argtypes = ()
LIB.rm_teos10_bulk_stats_size.restype = ctypes.c_size_t
LIB.rm_teos10_bulk_call_stats.argtypes = (
    ctypes.c_uint32,
    ctypes.c_size_t,
    ctypes.c_void_p,
    ctypes.c_size_t,
    ctypes.c_void_p,
    ctypes.c_size_t,
    ctypes.c_void_p,
    ctypes.POINTER(_CStats),
)
LIB.rm_teos10_bulk_call_stats.restype = ctypes.c_int32
LIB.rm_teos10_bulk_stats_merge.argtypes = (ctypes.POINTER(_CStats), ctypes.POINTER(_CStats))
LIB.rm_teos10_bulk_stats_merge.restype = ctypes.c_int32

_MESSAGES = {
    10: "the statistics structure has an unknown size",
    11: "the statistics parts do not match (limits, histogram or number of groups)",
    12: "bad histogram (edges, bins) or a group number out of range",
}


def raise_for(code: int) -> None:
    """Raise ValueError for a code of the statistics calls that is not 0."""
    if code != 0:
        msg = _MESSAGES.get(code, f"bulk call failed with code {code}")
        raise ValueError(msg)


@dataclass(frozen=True)
class Summary:
    """The summary of the valid rows: count, failed rows, mean, smallest and largest value."""

    count: int
    failed: int
    mean: float | None
    m2: float
    min_row: int | None
    min_value: float | None
    max_row: int | None
    max_value: float | None

    @property
    def variance(self) -> float | None:
        """Return the sample variance, or None for fewer than two values."""
        return self.m2 / (self.count - 1) if self.count > 1 else None

    @property
    def std_dev(self) -> float | None:
        """Return the sample standard deviation, or None for fewer than two values."""
        v = self.variance
        return None if v is None else math.sqrt(v)


def _summary(c: _CSummary) -> Summary:
    """Copy a C summary; no value is invented when no row is valid."""
    if c.count == 0:
        return Summary(0, c.failed, None, 0.0, None, None, None, None)
    return Summary(c.count, c.failed, c.mean, c.m2, c.min_row, c.min_value, c.max_row, c.max_value)


@dataclass(frozen=True)
class LimitCount:
    """The valid rows below a limit and at the limit or above it."""

    limit: float
    below: int
    at_or_above: int


@dataclass(frozen=True)
class Histogram:
    """The counts of equal bins from `low` (included) to `high` (excluded)."""

    low: float
    high: float
    counts: tuple[int, ...]
    below: int
    above: int

    def edge(self, i: int) -> float:
        """Return the edge i of the bins (0 up to the number of bins)."""
        return self.low + (self.high - self.low) * i / len(self.counts)

    def quantile_bounds(self, q: float) -> tuple[float, float] | None:
        """Return the two bin edges between which the quantile q lies, or None."""
        total = self.below + sum(self.counts) + self.above
        if not 0.0 <= q <= 1.0 or total == 0:
            return None
        rank = max(1, math.ceil(q * total))
        if rank <= self.below:
            return None
        seen = self.below
        for i, count in enumerate(self.counts):
            seen += count
            if rank <= seen:
                return (self.edge(i), self.edge(i + 1))
        return None


class BulkStatistics:
    """The statistics of one or more bulk calls, with named fields and `merge`."""

    def __init__(
        self,
        *,
        summary: bool = True,
        limits: Sequence[float] = (),
        histogram: tuple[float, float, int] | None = None,
        groups: Sequence[int] | None = None,
        first_row: int = 0,
    ) -> None:
        """Make empty statistics; `groups` holds the group number of each row of the file."""
        self._with_summary = bool(summary)
        c = _CStats()
        c.size = LIB.rm_teos10_bulk_stats_size()
        if ctypes.sizeof(_CStats) != c.size:
            msg = "the statistics structure of the library has another size"
            raise RuntimeError(msg)
        c.first_row = first_row
        self._keep: list[object] = []
        if limits:
            arr = (_CLimit * len(limits))(*[_CLimit(float(x), 0, 0) for x in limits])
            self._keep.append(arr)
            c.limits = ctypes.cast(arr, ctypes.POINTER(_CLimit))
            c.n_limits = len(limits)
        if histogram is not None:
            low, high, bins = histogram
            counts = (_U64 * max(int(bins), 1))()
            self._keep.append(counts)
            c.hist_low, c.hist_high = float(low), float(high)
            c.hist_counts = ctypes.cast(counts, ctypes.POINTER(_U64))
            c.hist_bins = int(bins)
        if groups is not None:
            ids = (ctypes.c_uint32 * max(len(groups), 1))(*groups)
            count = max(groups) + 1 if len(groups) else 0
            cells = (_CSummary * max(count, 1))()
            self._keep += [ids, cells]
            c.group_ids = ctypes.cast(ids, ctypes.POINTER(ctypes.c_uint32))
            c.n_group_ids = len(groups)
            c.groups = ctypes.cast(cells, ctypes.POINTER(_CSummary))
            c.n_groups = count
        self._c = c

    @property
    def first_row(self) -> int:
        """Return the row number of row 0 of the next call (it grows with each call)."""
        return int(self._c.first_row)

    @property
    def summary(self) -> Summary | None:
        """Return the summary of all rows, or None when it was not asked for."""
        return _summary(self._c.summary) if self._with_summary else None

    @property
    def limits(self) -> tuple[LimitCount, ...]:
        """Return the counts below and above each limit."""
        c = self._c
        return tuple(
            LimitCount(c.limits[i].limit, c.limits[i].below, c.limits[i].at_or_above)
            for i in range(c.n_limits)
        )

    @property
    def histogram(self) -> Histogram | None:
        """Return the histogram, or None when it was not asked for."""
        c = self._c
        if not c.hist_counts:
            return None
        counts = tuple(int(c.hist_counts[i]) for i in range(c.hist_bins))
        return Histogram(c.hist_low, c.hist_high, counts, c.hist_below, c.hist_above)

    @property
    def groups(self) -> tuple[Summary, ...] | None:
        """Return one summary for each group, or None when no groups were given."""
        c = self._c
        if not c.groups:
            return None
        return tuple(_summary(c.groups[i]) for i in range(c.n_groups))

    def merge(self, other: BulkStatistics) -> BulkStatistics:
        """Add the statistics of `other` to these; ValueError when the parts do not match."""
        raise_for(LIB.rm_teos10_bulk_stats_merge(ctypes.byref(self._c), ctypes.byref(other._c)))
        return self

    def _pointer(self) -> ctypes.pointer[_CStats]:
        """Return the pointer for the call of the library."""
        return ctypes.pointer(self._c)
