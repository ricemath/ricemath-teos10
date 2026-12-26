# Copyright (c) 2026 Kevin J. Rice
"""Run the replay rows on four threads and keep the GIL state across the import."""

from __future__ import annotations

import multiprocessing
from concurrent.futures import ThreadPoolExecutor
from typing import TYPE_CHECKING

from .gil_probe import probe
from .test_replay import expect, read_rows, row_call
from .test_threads import outcome

if TYPE_CHECKING:
    from .test_threads import Call

THREADS = 4


def test_four_threads_equal_one_thread() -> None:
    """Given the replay rows, when 4 threads run them, then each result has the serial bits."""
    rows, _ = read_rows()
    calls: list[Call] = [row_call(row) for row in rows]
    serial = [outcome(call) for call in calls]
    with ThreadPoolExecutor(max_workers=THREADS) as executor:
        for index, actual in enumerate(executor.map(outcome, calls)):
            expect(ok=actual == serial[index], message=f"four-thread call {index} differs")


def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, when the package loads, then it is still off."""
    context = multiprocessing.get_context("spawn")
    queue = context.Queue()
    child = context.Process(target=probe, args=(queue,))
    child.start()
    before, after = queue.get(timeout=30)
    child.join(timeout=30)
    # A build without `sys._is_gil_enabled` gives None twice; a build with the GIL on gives True.
    expect(ok=not (before is False and after is not False), message=f"GIL turned on: {after}")
