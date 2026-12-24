# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent calls with serial bits and independent error details."""

from __future__ import annotations

import struct
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier
from time import monotonic
from typing import TYPE_CHECKING

import pyrmathteos10 as rm

from .test_replay import expect, read_rows, row_call

if TYPE_CHECKING:
    from collections.abc import Callable

    Call = tuple[Callable[..., float | rm.Profile], tuple[object, ...]]


TIME_LIMIT = 20


def outcome(call: Call) -> bytes | tuple[type[rm.Teos10Error], int, str]:
    """Capture exact floating bits or the exception class, code and field."""
    function, arguments = call
    try:
        result = function(*arguments)
    except rm.Teos10Error as error:
        return type(error), error.code, error.field
    values = (
        (*result.n2, *result.p_mid) if isinstance(result, rm.Profile) else (result,)
    )
    return struct.pack(f"<{len(values)}d", *values)


def test_threaded_fixture_calls() -> None:
    """Given eight threads, when all rows run four times, then serial bits match."""
    start = monotonic()
    rows, _ = read_rows()
    calls: list[Call] = [row_call(row) for row in rows]
    profile_args = ((35.0, 35.1, 35.2), (10.0, 8.0, 5.0), (0.0, 500.0, 1000.0), 9.81)
    calls.extend(
        (function, profile_args)
        for function in (rm.n_squared_profile, rm.n_squared_profile_f32)
    )
    serial = [outcome(call) for call in calls]
    # docs/c-api.md, "Caller-owned error details": C holds no shared mutable
    # state. Each Python call owns its detail struct; ctypes releases the Python
    # lock during the C call, so native calls can overlap on these workers.
    with ThreadPoolExecutor(max_workers=8) as executor:
        for _ in range(4):
            for index, actual in enumerate(executor.map(outcome, calls)):
                expect(
                    ok=actual == serial[index], message=f"threaded call {index} differs"
                )
    elapsed = monotonic() - start
    expect(
        ok=elapsed < TIME_LIMIT,
        message=f"thread replay took {elapsed:.3f} s (limit 20 s)",
    )


def test_error_details_are_per_call() -> None:
    """Given two failing workers, when calls overlap, then details stay independent."""
    barrier = Barrier(2, timeout=5)

    def worker(*, order_error: bool) -> None:
        function = rm.gibbs if order_error else rm.rho_t
        args = (2, 1, 0, 35.0, 10.0, 1000.0) if order_error else (-1.0, 10.0, 1000.0)
        expected = (
            (rm.InvalidInputError, 1, "order")
            if order_error
            else (rm.InvalidInputError, 257, "sa")
        )
        for _ in range(100):
            barrier.wait()
            actual = outcome((function, args))
            expect(ok=actual == expected, message=f"mixed error details: {actual!r}")

    with ThreadPoolExecutor(max_workers=8) as executor:
        futures = [
            executor.submit(worker, order_error=order_error)
            for order_error in (False, True)
        ]
        for future in futures:
            future.result(timeout=10)
