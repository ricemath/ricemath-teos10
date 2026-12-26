# Copyright (c) 2026 Kevin J. Rice
"""Bulk calls: one call into the library for a whole column (ctypes form or compiled form).

`call_batch` takes any object with the buffer protocol and needs no other package.
`call_array` takes lists, NumPy arrays and pandas columns; NumPy is the optional extra `numpy`.

Both take optional statistics keywords: `summary=True`, `limits=[...]`, `histogram=(low, high,
bins)`, `groups=[...]`, `values=False` (statistics only, no result array), `first_row=n` and
`stats=` (a `BulkStatistics` from an earlier chunk). The library calculates them in the same pass.
The statistics describe the results of the formula, not the uncertainty of the inputs; a failed
row is counted and left out; a percentile from a histogram is a range between two bin edges.

Sources: Welford, B. P. (1962), doi:10.1080/00401706.1962.10490022 (locator "missing", read:
none); Chan, T. F., Golub, G. H. and LeVeque, R. J. (1983), doi:10.1080/00031305.1983.10483115
(the merge of two parts; locator "missing", read: none). The same as the Rust `call_batch_stats`.
"""

from __future__ import annotations

import array
import ctypes
import importlib
from typing import TYPE_CHECKING, Any

from pyrmathteos10._bulk_stats import BulkStatistics, raise_for
from pyrmathteos10._native import LIB

if TYPE_CHECKING:
    from collections.abc import Buffer, Callable, Sequence

EXTRA = "numpy"
_DOUBLE = ctypes.c_double
_INT = ctypes.c_int32
_PTR = ctypes.c_void_p

LIB.rm_teos10_bulk_function_id.argtypes = (ctypes.c_char_p,)
LIB.rm_teos10_bulk_function_id.restype = ctypes.c_int64
LIB.rm_teos10_bulk_input_count.argtypes = (ctypes.c_uint32,)
LIB.rm_teos10_bulk_input_count.restype = ctypes.c_int32
LIB.rm_teos10_bulk_output_count.argtypes = (ctypes.c_uint32,)
LIB.rm_teos10_bulk_output_count.restype = ctypes.c_int32
LIB.rm_teos10_bulk_call.argtypes = (
    ctypes.c_uint32,
    ctypes.c_size_t,
    ctypes.POINTER(_PTR),
    ctypes.c_size_t,
    ctypes.POINTER(_PTR),
    ctypes.c_size_t,
    _PTR,
)
LIB.rm_teos10_bulk_call.restype = ctypes.c_int32


def function_id(name: str) -> int:
    """Return the id of a function of the bulk table; ValueError when the name is not in it."""
    found = LIB.rm_teos10_bulk_function_id(name.encode("utf-8"))
    if found < 0:
        msg = f"unknown bulk function: {name!r}"
        raise ValueError(msg)
    return int(found)


def _view(buffer: Buffer, *, writable: bool, what: str) -> memoryview:
    """Return a flat float64 view of a buffer; ValueError for another item type."""
    view: Any = memoryview(buffer)
    if view.ndim != 1:
        view = view.cast("B")
        view = view.cast("d")
    if view.format not in ("d", "=d", "<d", "@d"):
        msg = f"{what} must hold float64 values, found format {view.format!r}"
        raise ValueError(msg)
    if writable and view.readonly:
        msg = f"{what} must be writable"
        raise ValueError(msg)
    return view


def _address(view: memoryview, keep: list[Any]) -> int:
    """Return the address of the data of a view; a read-only buffer is copied first."""
    if view.readonly:
        copy = array.array("d")
        copy.frombytes(view.tobytes())
        keep.append(copy)
        view = memoryview(copy)
    holder = (_DOUBLE * len(view)).from_buffer(view) if view else (_DOUBLE * 1)()
    keep.append(holder)
    return ctypes.addressof(holder)


def _check(
    function: int, inputs: Sequence[Buffer], outputs: Sequence[Buffer], status: Buffer
) -> int:
    """Check the whole call before a value is written; return the number of rows."""
    wanted = LIB.rm_teos10_bulk_input_count(function)
    if wanted < 0:
        msg = f"unknown bulk function id: {function}"
        raise ValueError(msg)
    if len(inputs) != wanted:
        msg = f"expected {wanted} input columns, found {len(inputs)}"
        raise ValueError(msg)
    if len(outputs) != LIB.rm_teos10_bulk_output_count(function):
        msg = f"expected 1 output column, found {len(outputs)}"
        raise ValueError(msg)
    state = memoryview(status)
    if state.format not in ("i", "=i", "<i", "@i") or state.readonly or state.ndim != 1:
        msg = "status must be a writable buffer of int32 values"
        raise ValueError(msg)
    count = len(state)
    for column in outputs:
        if len(_view(column, writable=True, what="output")) != count:
            msg = f"output length differs from the {count} rows of status"
            raise ValueError(msg)
    for column in inputs:
        size = len(_view(column, writable=False, what="input"))
        if size not in (1, count):
            msg = f"input length {size} is not 1 or the {count} rows of status"
            raise ValueError(msg)
    return count


def _resolve(function: int | str) -> int:
    """Return the id of a function given by name or by id."""
    return function_id(function) if isinstance(function, str) else int(function)


def _full(column: Buffer, rows: int) -> memoryview:
    """Return a view of `rows` values; a column of length 1 is repeated."""
    view = _view(column, writable=False, what="input")
    if len(view) == 1 and rows != 1:
        return memoryview(array.array("d", [view[0]]) * rows)
    return view


def call_batch_ctypes(
    function: int | str,
    inputs: Sequence[Buffer],
    outputs: Sequence[Buffer],
    status: Buffer,
) -> None:
    """Run one function for all rows with one call of the C library (the GIL is released)."""
    fid = _resolve(function)
    rows = _check(fid, inputs, outputs, status)
    keep: list[Any] = []
    in_ptrs = (_PTR * len(inputs))(*[_address(_full(c, rows), keep) for c in inputs])
    out_views = [_view(c, writable=True, what="output") for c in outputs]
    out_ptrs = (_PTR * len(outputs))(*[_address(v, keep) for v in out_views])
    state = memoryview(status)
    holder = (_INT * max(rows, 1)).from_buffer(state) if rows else (_INT * 1)()
    code = LIB.rm_teos10_bulk_call(
        fid,
        rows,
        in_ptrs,
        len(inputs),
        out_ptrs,
        len(outputs),
        ctypes.addressof(holder),
    )
    if code != 0:
        msg = f"bulk call failed with code {code}"
        raise ValueError(msg)


def _compiled() -> Callable[..., None] | None:
    """Return `call_batch` of the compiled module, or None when it is absent."""
    try:
        native = importlib.import_module("pyrmathteos10._native_pyo3")
    except ImportError:
        return None
    return getattr(native, "call_batch", None)


def call_batch_compiled(
    function: int | str,
    inputs: Sequence[Buffer],
    outputs: Sequence[Buffer],
    status: Buffer,
) -> None:
    """Run one function for all rows with the compiled module; ImportError when it is absent."""
    compiled = _compiled()
    if compiled is None:
        msg = "the compiled module pyrmathteos10._native_pyo3 has no call_batch"
        raise ImportError(msg)
    fid = _resolve(function)
    _check(fid, inputs, outputs, status)
    compiled(fid, list(inputs), list(outputs), status)


_OPTIONS = ("summary", "limits", "histogram", "groups", "values", "first_row", "stats")


def _stats_from(options: dict[str, Any]) -> tuple[BulkStatistics | None, bool]:
    """Return the statistics object that the keywords ask for (or None) and `values`."""
    unknown = sorted(set(options) - set(_OPTIONS))
    if unknown:
        msg = f"unexpected keyword argument(s): {', '.join(unknown)}"
        raise TypeError(msg)
    values = bool(options.get("values", True))
    given = options.get("stats")
    asked = [k for k in ("summary", "limits", "histogram", "groups") if options.get(k)]
    if given is not None:
        if asked or "first_row" in options:
            msg = "stats= continues an existing object: give no other statistics keyword"
            raise TypeError(msg)
        return given, values
    if not asked and values:
        return None, values
    return (
        BulkStatistics(
            summary=bool(options.get("summary")) or not asked,
            limits=options.get("limits") or (),
            histogram=options.get("histogram"),
            groups=options.get("groups"),
            first_row=int(options.get("first_row", 0)),
        ),
        values,
    )


def _run_stats(
    function: int | str,
    inputs: Sequence[Buffer],
    outputs: Sequence[Buffer] | None,
    status: Buffer | None,
    stats: BulkStatistics,
) -> None:
    """Run one function with the statistics call of the C library (the GIL is released)."""
    fid = _resolve(function)
    if outputs is not None and status is not None:
        rows = _check(fid, inputs, outputs, status)
    else:
        wanted = LIB.rm_teos10_bulk_input_count(fid)
        if wanted < 0 or len(inputs) != wanted:
            msg = f"expected {wanted} input columns, found {len(inputs)}"
            raise ValueError(msg)
        sizes = {len(_view(c, writable=False, what="input")) for c in inputs} - {1}
        if len(sizes) > 1:
            msg = f"input lengths differ: {sorted(sizes)}"
            raise ValueError(msg)
        rows = sizes.pop() if sizes else (1 if inputs else 0)
    keep: list[Any] = []
    in_ptrs = (_PTR * len(inputs))(*[_address(_full(c, rows), keep) for c in inputs])
    out_ptrs = None
    out_n = 0
    code_ptr = None
    if outputs is not None and status is not None:
        views = [_view(c, writable=True, what="output") for c in outputs]
        out_ptrs = (_PTR * len(outputs))(*[_address(v, keep) for v in views])
        out_n = len(outputs)
        state = memoryview(status)
        holder = (_INT * max(rows, 1)).from_buffer(state) if rows else (_INT * 1)()
        code_ptr = ctypes.addressof(holder)
    code = LIB.rm_teos10_bulk_call_stats(
        fid,
        rows,
        ctypes.addressof(in_ptrs),
        len(inputs),
        ctypes.addressof(out_ptrs) if out_ptrs is not None else None,
        out_n,
        code_ptr,
        stats.pointer(),
    )
    raise_for(code)


def call_batch(
    function: int | str,
    inputs: Sequence[Buffer],
    outputs: Sequence[Buffer] | None,
    status: Buffer | None,
    **options: object,
) -> BulkStatistics | None:
    """Run one function (name or id) over buffers; the compiled form when present.

    With a statistics keyword (see the module text) it returns a `BulkStatistics`; with
    `values=False` give `outputs=None` and `status=None`: no result is stored. With no
    statistics keyword the call and its return value (None) are the same as before.
    """
    stats, values = _stats_from(options)
    if stats is not None:
        if values and (outputs is None or status is None):
            msg = "outputs and status are needed unless values=False"
            raise ValueError(msg)
        _run_stats(function, inputs, outputs if values else None, status if values else None, stats)
        return stats
    if outputs is None or status is None:
        msg = "outputs and status are needed unless values=False"
        raise ValueError(msg)
    if _compiled() is not None:
        call_batch_compiled(function, inputs, outputs, status)
    else:
        call_batch_ctypes(function, inputs, outputs, status)
    return None


def call_array(
    name: str, inputs: Sequence[Buffer | Sequence[float]], **options: object
) -> tuple[Any, ...]:
    """Return `(results, status)` as NumPy arrays for lists, NumPy arrays and pandas columns.

    With a statistics keyword it returns `(results, status, stats)`; with `values=False` it
    returns `(None, None, stats)` and makes no result array.
    """
    try:
        np = importlib.import_module("numpy")
    except ImportError as error:
        msg = f"call_array needs NumPy: install the extra, pip install 'pyrmathteos10[{EXTRA}]'"
        raise ImportError(msg) from error
    stats, values = _stats_from(options)
    fid = function_id(name)
    columns = [np.ascontiguousarray(np.asarray(c, dtype=np.float64)).ravel() for c in inputs]
    sizes = {len(c) for c in columns} - {1}
    if len(sizes) > 1:
        msg = f"input lengths differ: {sorted(sizes)}"
        raise ValueError(msg)
    rows = sizes.pop() if sizes else (len(columns[0]) if columns else 0)
    if stats is not None and not values:
        _run_stats(fid, columns, None, None, stats)
        return None, None, stats
    result = np.empty(rows, dtype=np.float64)
    status = np.zeros(rows, dtype=np.int32)
    if stats is None:
        call_batch(fid, columns, [result], status)
        return (result,), status
    _run_stats(fid, columns, [result], status, stats)
    return (result,), status, stats
